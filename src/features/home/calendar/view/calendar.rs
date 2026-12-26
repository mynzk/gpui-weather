//! 日历侧边栏：月历网格 + 当日详情面板（标记符号、预报、笔记）。
//!
//! 状态分两类：
//!   - 用户数据（标记、笔记）：放在 `CalendarModel` 中，会写入文件
//!   - 界面状态（正在查看的月份、选中的日期、正在输入的内容）：放在本视图中

use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, FontWeight, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Task,
    Window, div, px, svg, transparent_black,
};
use jiff::civil::Date;

use super::super::model::calendar::CalendarModel;
use crate::domain::calendar::{
    Mark, date_title_zh, month_grid, month_title_zh, shift_month, today, weekday_zh,
};
use crate::repository::weather_repository::WeatherQuery;
use crate::shared::theme::SchemeExt;

/// 日历发出的事件，由宿主（主窗口）订阅，用来打开详情抽屉。
#[derive(Clone, Debug)]
pub enum CalendarEvent {
    /// 请求展开某一天的详情
    OpenDetail(Date),
}

/// 标记工具栏：(标记, 显示名称, 图标路径)。
const TOOLS: [(Mark, &str, &str); 4] = [
    (Mark::Circle, "画圈", "icon/tool-circle.svg"),
    (Mark::Underline, "下划线", "icon/tool-underline.svg"),
    (Mark::Highlight, "高亮", "icon/tool-highlight.svg"),
    (Mark::Star, "星标", "icon/tool-star.svg"),
];

/// 标记的显示名称和图标路径。
pub(super) fn describe_mark(mark: Mark) -> (&'static str, &'static str) {
    TOOLS
        .iter()
        .find(|(m, ..)| *m == mark)
        .map(|(_, name, icon)| (*name, *icon))
        .expect("TOOLS 包含所有标记")
}

/// 提交笔记的结果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CommitResult {
    /// 数据有变化，已写入模型
    Saved,
    /// 数据没有变化，无需写入
    Unchanged,
    /// 有笔记内容但没有选择标记，拒绝保存
    MissingMark,
}

/// 详情面板中天气部分的显示内容。
#[derive(Debug, PartialEq)]
struct DayWeatherText {
    /// 图标路径
    icon: &'static str,
    /// 最高 / 最低气温
    temps: String,
    /// 小标题，带城市名
    title: String,
    /// 天气概述；没有数据时说明原因
    summary: String,
    /// 降雨概率，没有数据时不显示
    rain: Option<String>,
}

/// 日历侧边栏视图。
pub struct CalendarSidebar {
    model: Entity<CalendarModel>,
    /// 天气查询，与左侧的天气卡片共用，因此会随所选城市变化
    weather: Entity<WeatherQuery>,
    today: Date,
    /// 当前显示月份的 1 号。
    month: Date,
    /// 当前选中的日期。
    selected: Date,
    /// 笔记输入框（textarea 的状态由组件库维护，这里只持有句柄）。
    note: Entity<TextareaState>,
    /// 是否显示「已保存」提示。
    saved_flash: bool,
    /// 延时隐藏提示的任务；赋新值会取消旧任务，重新计时。
    flash_task: Option<Task<()>>,
    /// 详情面板的操作错误，优先于模型的读写错误显示。
    detail_error: Option<SharedString>,
}

impl EventEmitter<CalendarEvent> for CalendarSidebar {}

impl CalendarSidebar {
    pub fn new(
        model: Entity<CalendarModel>,
        weather: Entity<WeatherQuery>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let today = today();

        let note = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder("写点笔记，例如：下午带伞")
        });

        // 模型变化（写入完成、出错等）-> 重绘
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        // 切换城市、天气加载完成 -> 重绘
        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        // 关闭窗口（视图被释放）或退出应用时，保存正在输入的笔记
        cx.on_release(|this, cx| this.flush_note(cx)).detach();
        cx.on_app_quit(|this, cx| {
            this.flush_note(cx);
            async {}
        })
        .detach();

        let mut this = Self {
            model,
            weather,
            today,
            month: today.first_of_month(),
            selected: today,
            note,
            saved_flash: false,
            flash_task: None,
            detail_error: None,
        };
        this.load_note(window, cx);
        this
    }

    /// 生成某一天的天气显示内容。
    fn day_weather(&self, date: Date, cx: &App) -> DayWeatherText {
        let query = self.weather.read(cx);
        let state = query.state();
        let title = match query.key() {
            Some(city) => format!("当日预报 · {}", city.name),
            None => "当日预报".to_string(),
        };

        if let Some(day) = state.data().and_then(|w| w.on(date)) {
            return DayWeatherText {
                icon: day.icon,
                temps: format!("{}° / {}°", day.high, day.low),
                title,
                summary: day.summary.to_string(),
                rain: day.rain_chance.map(|chance| format!("降雨 {chance}%")),
            };
        }

        // 没有这一天的数据：区分加载失败、加载中，以及日期超出范围
        let summary = if state.data().is_some() {
            "暂无这一天的预报".to_string()
        } else {
            state.status_text()
        };
        DayWeatherText {
            icon: "icons/cloud.svg",
            temps: "--° / --°".to_string(),
            title,
            summary,
            rain: None,
        }
    }

    // ───────────── 操作 ─────────────

    /// 把选中日期已保存的笔记填入输入框。
    fn load_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text: SharedString = self.model.read(cx).entry(self.selected).note.into();
        self.note
            .update(cx, |state, cx| state.set_value(text, window, cx));
    }

    /// 把正在输入的内容写入模型（没有变化时模型会自动跳过）。
    /// 有内容但还没选标记时不保存，只提示错误。
    fn commit_note(&mut self, cx: &mut Context<Self>) -> CommitResult {
        let text = self.note.read(cx).value().to_string();
        let date = self.selected;
        let mark = self.model.read(cx).entry(date).mark;

        if !text.trim().is_empty() && mark.is_none() {
            self.detail_error = Some(SharedString::from("保存笔记前请先选择一个标记"));
            cx.notify();
            return CommitResult::MissingMark;
        }

        let saved = self
            .model
            .update(cx, |m, cx| m.set_entry(date, mark, &text, cx));
        // 走到这里说明「缺少标记」的问题已不存在，即使内容没有变化也要清除旧提示
        self.detail_error = None;
        cx.notify();
        if saved {
            CommitResult::Saved
        } else {
            CommitResult::Unchanged
        }
    }

    /// 视图即将销毁时保存正在输入的内容。此时已无法提示用户，没有标记的笔记只能放弃。
    fn flush_note(&self, cx: &mut App) {
        let text = self.note.read(cx).value().to_string();
        let date = self.selected;
        let mark = self.model.read(cx).entry(date).mark;
        if mark.is_some() {
            self.model
                .update(cx, |m, cx| m.set_entry(date, mark, &text, cx));
        }
    }

    /// 更新「今天」，跨过零点后由宿主定时调用。选中的日期保持不变，以免打断输入。
    pub fn refresh_today(&mut self, today: Date, cx: &mut Context<Self>) {
        if self.today != today {
            self.today = today;
            cx.notify();
        }
    }

    /// 切换选中的日期。
    fn select(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        if date == self.selected {
            return;
        }
        // 切换日期前自动保存正在输入的内容。
        // 如果因缺少标记而无法保存，就留在当天并显示提示，避免文字丢失
        if self.commit_note(cx) == CommitResult::MissingMark {
            return;
        }
        self.selected = date;
        self.month = date.first_of_month();
        self.detail_error = None;
        self.load_note(window, cx);
        cx.notify();
    }

    /// 切换显示的月份，`delta` 为偏移的月数。
    fn change_month(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.month = shift_month(self.month, delta);
        cx.notify();
    }

    /// 再次点击已选中的标记会取消它；`None` 对应清除按钮。
    fn toggle_mark(&mut self, mark: Option<Mark>, window: &mut Window, cx: &mut Context<Self>) {
        let date = self.selected;
        let current = self.model.read(cx).entry(date).mark;
        let next = if mark.is_some() && mark == current {
            None
        } else {
            mark
        };
        self.model.update(cx, |m, cx| m.set_mark(date, next, cx));
        self.detail_error = None;
        // 清除标记会一并清空笔记，输入框也要同步清空
        if next.is_none() {
            self.note.update(cx, |state, cx| {
                state.set_value(SharedString::default(), window, cx)
            });
        }
        cx.notify();
    }

    /// 点击「展开详情」：先保存正在输入的内容，让抽屉显示最新的笔记。
    /// 缺少标记而无法保存时留在原处并显示提示，与切换日期的规则相同。
    fn open_detail(&mut self, cx: &mut Context<Self>) {
        if self.commit_note(cx) != CommitResult::MissingMark {
            cx.emit(CalendarEvent::OpenDetail(self.selected));
        }
    }

    /// 点击「保存笔记」按钮。
    fn save_clicked(&mut self, cx: &mut Context<Self>) {
        if self.commit_note(cx) != CommitResult::Saved {
            return;
        }
        // 只有文件真正写入成功才提示「已保存」，2 秒后自动消失
        self.saved_flash = self.model.read(cx).error().is_none();
        self.flash_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.saved_flash = false;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for CalendarSidebar {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        div()
            .id("calendar-sidebar")
            .w(px(380.))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap_4()
            .p_4()
            .bg(s.card_bg)
            .border_l_1()
            .border_color(s.card_border)
            .child(self.render_calendar(cx))
            .child(self.render_detail(cx))
    }
}

// ───────────────────────── 月历 ─────────────────────────

impl CalendarSidebar {
    /// 渲染月历：标题栏、星期行和日期网格。
    fn render_calendar(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();

        // 标题栏：月份标题 + 上/下月按钮
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(s.text)
                            .child(month_title_zh(self.month)),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text_muted)
                            .child("选择日期查看详情和笔记"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.nav_button("cal-prev", "icon/chevron-left.svg", -1, cx))
                    .child(self.nav_button("cal-next", "icon/chevron-right.svg", 1, cx)),
            );

        const LABELS: [&str; 7] = ["一", "二", "三", "四", "五", "六", "日"];
        let weekday_row = div()
            .flex()
            .children(LABELS.iter().enumerate().map(|(i, l)| {
                div()
                    .flex_1()
                    .py_1()
                    .text_center()
                    .text_xs()
                    // 周六和周日按设计稿使用强调色
                    .text_color(if i >= 5 { s.accent } else { s.text_muted })
                    .child(*l)
            }));

        // 每 7 个格子组成一行；空白格也要占位，保证列对齐
        let cells = month_grid(self.month);
        let mut rows: Vec<AnyElement> = Vec::new();
        for week in cells.chunks(7) {
            let mut row: Vec<AnyElement> = Vec::new();
            for cell in week {
                row.push(match cell {
                    Some(date) => self.day_cell(*date, cx),
                    None => div().flex_1().h(px(44.)).into_any_element(),
                });
            }
            rows.push(div().flex().gap_1().children(row).into_any_element());
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(header)
            .child(weekday_row)
            .child(div().flex().flex_col().gap_1().children(rows))
            .into_any_element()
    }

    /// 上/下月切换按钮。
    fn nav_button(
        &self,
        id: &'static str,
        icon: &'static str,
        delta: i32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let s = cx.scheme();
        let hover_bg = s.surface_hover;
        div()
            .id(id)
            .size(px(36.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(s.card_border)
            .bg(s.surface)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .child(svg().path(icon).size(px(18.)).text_color(s.text_muted))
            .on_click(cx.listener(move |this, _, _, cx| this.change_month(delta, cx)))
            .into_any_element()
    }

    /// 渲染单个日期格子。
    fn day_cell(&self, date: Date, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();
        let entry = self.model.read(cx).entry(date);

        let selected = date == self.selected;
        let is_today = date == self.today;
        let hover_bg = if selected { s.surface } else { s.surface_hover };
        // 今天和选中的日期显示强调色边框
        let ring = if is_today || selected {
            s.accent
        } else {
            transparent_black()
        };

        // 标记图层：绝对定位，先于日期数字绘制
        let mark_layer: Option<AnyElement> = entry.mark.map(|mark| match mark {
            Mark::Circle => svg()
                .path("icon/mark-circle.svg")
                .absolute()
                .inset_0()
                .size_full()
                .text_color(s.accent)
                .into_any_element(),
            Mark::Underline => svg()
                .path("icon/mark-underline.svg")
                .absolute()
                .inset_0()
                .size_full()
                .text_color(s.accent)
                .into_any_element(),
            Mark::Highlight => svg()
                .path("icon/mark-highlight.svg")
                .absolute()
                .text_color(s.lime_accent)
                .inset_0()
                .size_full()
                .into_any_element(),
            Mark::Star => svg()
                .path("icon/mark-star.svg")
                .absolute()
                .top(px(2.))
                .right(px(2.))
                .size(px(20.))
                .text_color(s.accent)
                .into_any_element(),
        });

        // 用小圆点标示今天
        let today_dot = is_today.then(|| {
            div()
                .absolute()
                .bottom(px(3.))
                .size(px(4.))
                .rounded_full()
                .bg(s.accent)
        });

        div()
            .id(("day", date.day() as usize)) // 只显示一个月，所以 `day` 是唯一的
            .flex_1()
            .h(px(44.))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .rounded_2xl()
            .border_1()
            .border_color(ring)
            .bg(s.surface)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .children(mark_layer)
            .child(
                div()
                    .text_sm()
                    .font_weight(if is_today {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(s.text)
                    .child(date.day().to_string()),
            )
            .children(today_dot)
            .on_click(cx.listener(move |this, _, window, cx| this.select(date, window, cx)))
            .into_any_element()
    }
}

// ───────────────────────── 当日详情面板 ─────────────────────────

impl CalendarSidebar {
    /// 渲染选中日期的详情面板。
    fn render_detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = cx.scheme();
        let date = self.selected;
        let entry = self.model.read(cx).entry(date);
        // 优先显示操作错误，其次是模型的读写错误
        let error = self
            .detail_error
            .clone()
            .or_else(|| self.model.read(cx).error().cloned());
        let weather = self.day_weather(date, cx);

        let label = if date == self.today {
            format!("今天 • {}", weekday_zh(date))
        } else {
            weekday_zh(date).to_string()
        };

        // 日期标题 + 气温标签
        let day_header = div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.accent)
                            .child(label),
                    )
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(s.text)
                            .child(date_title_zh(date)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(s.surface_hover)
                    .child(svg().path(weather.icon).size(px(18.)).text_color(s.accent))
                    .child(div().text_sm().text_color(s.text).child(weather.temps)),
            );

        // 标记选择栏
        let tools =
            TOOLS.iter().enumerate().map(|(i, (mark, text, icon))| {
                let mark = *mark;
                let active = entry.mark == Some(mark);
                // 选中时用很淡的强调色作背景，深色方案下同样适用
                let (bg, hover_bg, fg) = if active {
                    let tint = s.accent.opacity(0.08);
                    (tint, tint, s.accent)
                } else {
                    (s.surface, s.surface_hover, s.text)
                };

                div()
                    .id(("mark-tool", i))
                    .flex()
                    .items_center()
                    .gap_1()
                    .px_2()
                    .py_2()
                    .rounded_2xl()
                    .border_1()
                    .border_color(if active { s.accent } else { s.card_border })
                    .bg(bg)
                    .cursor_pointer()
                    .hover(move |st| st.bg(hover_bg))
                    .child(svg().path(*icon).size(px(16.)).text_color(fg))
                    .child(div().text_sm().text_color(fg).child(*text))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.toggle_mark(Some(mark), window, cx)
                    }))
            });
        let hover_bg = s.surface_hover;
        // 清除标记按钮
        let clear_tool = div()
            .id("mark-clear")
            .flex()
            .items_center()
            .justify_center()
            .size(px(44.))
            .rounded_2xl()
            .border_1()
            .border_color(s.card_border)
            .cursor_pointer()
            .hover(move |st| st.bg(hover_bg))
            .child(
                svg()
                    .path("icon/close.svg")
                    .size(px(16.))
                    .text_color(s.text_muted),
            )
            .on_click(cx.listener(|this, _, window, cx| this.toggle_mark(None, window, cx)));

        let mark_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child("在日历上做标记"),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(tools)
                    .child(clear_tool),
            );

        // 当日预报条，数据来自与天气卡片共用的查询
        let weather_strip = div()
            .flex()
            .items_center()
            .justify_between()
            .px_1()
            .py_2()
            .rounded_2xl()
            .bg(s.surface)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_sm()
                            .text_color(s.text_muted)
                            .child(weather.title),
                    )
                    .child(div().text_sm().text_color(s.text).child(weather.summary)),
            )
            .children(
                weather
                    .rain
                    .map(|rain| div().text_sm().text_color(s.accent).child(rain)),
            );

        // 笔记 + 按钮
        let accent = s.accent;
        let hover_bg = s.surface_hover;
        let buttons = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(
                div()
                    // 展开详情按钮：只发出事件，由宿主处理
                    .id("open-drawer")
                    .test_support()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(44.))
                    .rounded_2xl()
                    .bg(s.card_bg)
                    .cursor_pointer()
                    .hover(move |st| st.bg(hover_bg))
                    .child(
                        svg()
                            .path("icon/expand.svg")
                            .size(px(16.))
                            .text_color(s.accent),
                    )
                    .child(div().text_sm().text_color(s.text).child("展开详情"))
                    .on_click(cx.listener(|this, _, _, cx| this.open_detail(cx))),
            )
            .child(
                div()
                    // 保存笔记按钮
                    .id("save-note")
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .h(px(44.))
                    .rounded_2xl()
                    .bg(s.primary)
                    .cursor_pointer()
                    .hover(move |st| st.bg(accent))
                    .child(
                        svg()
                            .path("icon/check.svg")
                            .size(px(16.))
                            .text_color(s.on_primary),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.on_primary)
                            .child("保存笔记"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.save_clicked(cx))),
            );

        let note_block = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.text)
                            .child("当日笔记"),
                    )
                    .children(
                        self.saved_flash
                            .then(|| div().text_sm().text_color(s.success).child("已保存")),
                    ),
            )
            .child(div().w_full().h(px(124.)).child(Textarea::new(&self.note)))
            .child(buttons);

        // 错误横幅（如有）
        let error_banner = error.map(|message| {
            div()
                .px_3()
                .py_2()
                .rounded_lg()
                .border_1()
                .border_color(s.card_border)
                .bg(s.card_bg)
                .text_sm()
                .text_color(s.text)
                .child(message)
        });

        div()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .rounded_3xl()
            .border_1()
            .border_color(s.card_border)
            .bg(s.surface)
            .child(day_header)
            .children(error_banner)
            .child(mark_block)
            .child(weather_strip)
            .child(note_block)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use gpui_kit::{AnyWindowHandle, TestAppContext, WindowOptions};

    use super::super::super::utils::store::{CalendarStore as _, MemoryStore};
    use super::*;
    use crate::{
        domain::weather::{City, DayForecast, Weather},
        shared::api::ApiError,
    };

    /// 假数据：以纬度作为最高气温，便于区分不同城市；只提供今天的数据。
    fn weather_of(city: &City, today: Date) -> Weather {
        let high = city.latitude as i32;
        Weather {
            daily: vec![DayForecast {
                date: today,
                high,
                low: 0,
                summary: "晴".into(),
                icon: "icons/sun.svg",
                rain_chance: Some(30),
                rain_sum: None,
                wind_max: None,
                uv_max: None,
                sunrise: None,
                sunset: None,
            }],
            ..Weather::sample()
        }
    }

    /// 等待 Tokio 线程把结果送回来。
    fn settle(cx: &mut TestAppContext) {
        for _ in 0..10 {
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// 打开只含日历侧边栏的窗口，不请求天气。
    fn open_sidebar(
        store: Arc<MemoryStore>,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<CalendarSidebar>) {
        let opening = cx.update(|cx| {
            gpui_kit::init(cx);
            crate::shared::theme::init(cx);
            let weather = cx.new(|_| {
                WeatherQuery::new(Duration::from_secs(60), |_| {
                    Box::pin(async { Err(ApiError::Network) })
                })
            });
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                let model = cx.new(|_| CalendarModel::new(store));
                cx.new(|cx| CalendarSidebar::new(model, weather, window, cx))
            })
        });
        cx.foreground_executor().block_test(opening).unwrap()
    }

    /// 模拟在笔记框中输入文字。
    fn type_note(
        window: AnyWindowHandle,
        sidebar: &Entity<CalendarSidebar>,
        text: &'static str,
        cx: &mut TestAppContext,
    ) {
        cx.update_window(window, |_, window, cx| {
            let note = sidebar.read(cx).note.clone();
            note.update(cx, |state, cx| state.set_value(text, window, cx));
        })
        .unwrap();
    }

    #[gpui_kit::test]
    fn closing_the_window_saves_the_draft_note(cx: &mut TestAppContext) {
        let store = Arc::new(MemoryStore::default());
        let (window, sidebar) = open_sidebar(store.clone(), cx);
        let day = sidebar.read_with(cx, |view, _| view.selected);
        cx.update_window(window, |_, window, cx| {
            sidebar.update(cx, |view, cx| {
                view.toggle_mark(Some(Mark::Star), window, cx)
            });
        })
        .unwrap();
        type_note(window, &sidebar, "带伞", cx);
        assert_eq!(store.load().unwrap().entry(day).note, "");

        // 不点击保存，直接关闭窗口
        drop(sidebar);
        cx.update_window(window, |_, window, _| window.remove_window())
            .unwrap();
        cx.run_until_parked();
        assert_eq!(store.load().unwrap().entry(day).note, "带伞");
    }

    #[gpui_kit::test]
    fn missing_mark_error_clears_after_the_note_is_removed(cx: &mut TestAppContext) {
        let (window, sidebar) = open_sidebar(Arc::default(), cx);
        type_note(window, &sidebar, "没有标记的笔记", cx);
        sidebar.update(cx, |view, cx| view.save_clicked(cx));
        assert!(sidebar.read_with(cx, |view, _| view.detail_error.is_some()));

        type_note(window, &sidebar, "", cx);
        sidebar.update(cx, |view, cx| view.save_clicked(cx));
        assert!(sidebar.read_with(cx, |view, _| view.detail_error.is_none()));
    }

    #[gpui_kit::test]
    fn opening_details_saves_the_draft_first(cx: &mut TestAppContext) {
        let store = Arc::new(MemoryStore::default());
        let (window, sidebar) = open_sidebar(store.clone(), cx);
        let day = sidebar.read_with(cx, |view, _| view.selected);
        let opened = Arc::new(std::sync::Mutex::new(vec![]));
        let log = opened.clone();
        cx.update(|cx| {
            cx.subscribe(&sidebar, move |_, CalendarEvent::OpenDetail(date), _| {
                log.lock().unwrap().push(*date)
            })
            .detach();
        });

        // 有笔记但没有标记：不打开，只提示
        type_note(window, &sidebar, "带伞", cx);
        sidebar.update(cx, |view, cx| view.open_detail(cx));
        assert!(opened.lock().unwrap().is_empty());
        assert!(sidebar.read_with(cx, |view, _| view.detail_error.is_some()));

        cx.update_window(window, |_, window, cx| {
            sidebar.update(cx, |view, cx| {
                view.toggle_mark(Some(Mark::Star), window, cx);
                view.open_detail(cx);
            });
        })
        .unwrap();
        assert_eq!(*opened.lock().unwrap(), [day]);
        assert_eq!(store.load().unwrap().entry(day).note, "带伞");
    }

    #[gpui_kit::test]
    fn today_moves_on_without_changing_the_selection(cx: &mut TestAppContext) {
        let (_, sidebar) = open_sidebar(Arc::default(), cx);
        sidebar.update(cx, |view, cx| {
            let selected = view.selected;
            let tomorrow = view.today.tomorrow().unwrap();
            view.refresh_today(tomorrow, cx);
            assert_eq!(view.today, tomorrow);
            assert_eq!(view.selected, selected);
        });
    }

    #[gpui_kit::test]
    fn day_weather_follows_the_selected_city(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::shared::theme::init(cx);
            crate::shared::gpui_tokio::init(cx);
        });
        let today = today();
        let weather = cx.new(|_| {
            WeatherQuery::new(Duration::from_secs(60), move |city: City| {
                Box::pin(async move {
                    match city.name.as_ref() {
                        "断网" => Err(ApiError::Network),
                        _ => Ok(weather_of(&city, today)),
                    }
                })
            })
        });
        let query = weather.clone();
        let opening = cx.update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                let model = cx.new(|_| CalendarModel::new(Arc::new(MemoryStore::default())));
                cx.new(|cx| CalendarSidebar::new(model, query, window, cx))
            })
        });
        let (_, sidebar) = cx.foreground_executor().block_test(opening).unwrap();
        let text = |date: Date, cx: &mut TestAppContext| {
            sidebar.read_with(cx, |view, cx| view.day_weather(date, cx))
        };
        let switch = |city: City, cx: &mut TestAppContext| {
            weather.update(cx, |q, cx| q.ensure_fresh(city, cx));
        };

        switch(City::ho_chi_minh(), cx);
        settle(cx);
        let shown = text(today, cx);
        assert_eq!(shown.title, "当日预报 · 胡志明市");
        assert_eq!(shown.temps, "10° / 0°");
        assert_eq!(shown.rain.as_deref(), Some("降雨 30%"));

        // 切换城市：加载期间不能继续显示上一个城市的数据
        let beijing = City::presets().remove(3);
        switch(beijing, cx);
        assert_eq!(text(today, cx).temps, "--° / --°");
        assert_eq!(text(today, cx).summary, "正在获取天气…");
        settle(cx);
        let shown = text(today, cx);
        assert_eq!(shown.title, "当日预报 · 北京");
        assert_eq!(shown.temps, "39° / 0°");

        // 超出范围的日期
        let far = today.checked_add(jiff::Span::new().days(60)).unwrap();
        assert_eq!(text(far, cx).summary, "暂无这一天的预报");
        assert_eq!(text(far, cx).rain, None);

        // 加载失败
        let mut offline = City::ho_chi_minh();
        offline.name = "断网".into();
        switch(offline, cx);
        settle(cx);
        assert_eq!(text(today, cx).summary, "没有网络连接");
    }
}
