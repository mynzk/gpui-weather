//! 天气时间线卡片：切换时段并查看对应详情。

use gpui_kit::{
    ClickEvent, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, rgb,
};

use crate::{
    domain::period::Period,
    features::dashboard::{
        WeatherQuery,
        shared::{
            timeline_detail_panel::TimelineDetailPanel, timeline_header::TimelineHeader,
            timeline_picker::TimelinePicker,
        },
    },
    shared::theme::SchemeExt,
};

/// 时间线卡片的状态。
pub struct WeatherTimelineCard {
    /// 天气查询，与当前天气卡片共用
    query: Entity<WeatherQuery>,
    /// 当前选中的时段。保存时段而不是下标，刷新数据后选中项不会错位
    selected: Period,
}

impl WeatherTimelineCard {
    /// 创建卡片，默认选中「中午」。
    pub fn new(query: Entity<WeatherQuery>, cx: &mut Context<Self>) -> Self {
        // 查询状态变化时重绘
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        Self {
            query,
            selected: Period::Noon,
        }
    }
}

impl Render for WeatherTimelineCard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let state = self.query.read(cx).state();
        // 没有数据时在卡片中显示的提示
        let placeholder = match state.error() {
            Some(error) => error.to_string(),
            None => "正在获取天气…".to_string(),
        };
        // 只借用、不克隆：`Weather` 里还有一百多天的逐日数据，每次重绘都复制没有必要
        let weather = state.data();

        let root = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_1()
            .flex_col()
            .border_1()
            .gap_4()
            .p_5()
            .rounded_3xl()
            .border_color(rgb(0x000000))
            .bg(s.card_bg);

        let Some(weather) = weather else {
            return root.child(div().text_color(s.text_muted).child(placeholder));
        };

        // 选中的时段缺数据时，退回第一个时段
        let selected = weather
            .timeline
            .iter()
            .position(|t| t.period == self.selected)
            .unwrap_or(0);
        // 为每个时段生成一个选项卡
        let tabs = weather.timeline.iter().enumerate().map(|(i, t)| {
            let period = t.period;
            TimelinePicker {
                index: i,
                timeline: t.clone(),
                selected: i == selected,
                on_select: Box::new(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    // 选中项变化时才触发重绘
                    if this.selected != period {
                        this.selected = period;
                        cx.notify();
                    }
                })),
            }
        });

        root.child(TimelineHeader {
            sunrise: weather.sunrise.clone(),
            sunset: weather.sunset.clone(),
            slot_count: weather.timeline.len(),
        })
        .child(div().flex().gap_3().children(tabs))
        // 显示选中时段的详情；列表为空时不显示
        .children(
            weather
                .timeline
                .get(selected)
                .cloned()
                .map(|timeline| TimelineDetailPanel { timeline }),
        )
    }
}
