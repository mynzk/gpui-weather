//! 时段选项卡：显示时段名称、图标、气温和概述。

use gpui_kit::{
    App, ClickEvent, FontWeight, InteractiveElement, IntoElement, ParentElement, RenderOnce,
    StatefulInteractiveElement, Styled, Window, div, px, svg,
};

use crate::{domain::timeline_info::TimelineInfo, shared::theme::SchemeExt};

/// 点击选项卡时的回调。
type OnSelect = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 单个时段选项卡。
#[derive(IntoElement)]
pub struct TimelinePicker {
    /// 下标，用于生成唯一的元素 id
    pub index: usize,
    /// 该时段的天气
    pub timeline: TimelineInfo,
    /// 是否为当前选中项
    pub selected: bool,
    /// 点击时的回调
    pub on_select: OnSelect,
}

impl RenderOnce for TimelinePicker {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();
        // 根据是否选中决定配色：背景、主文字、次要文字、图标
        let (bg, fg, sub, icon) = if self.selected {
            (
                s.selected_bg,
                s.selected_text,
                s.selected_sub,
                s.selected_icon,
            )
        } else {
            (s.surface, s.text, s.text_muted, s.accent)
        };
        // 悬停时的背景色；已选中的选项卡保持不变
        let hover_bg = if self.selected { bg } else { s.surface_hover };

        div()
            .id(("period-tab", self.index))
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .px_4()
            .py_3()
            .rounded_2xl()
            .bg(bg)
            .cursor_pointer()
            .hover(move |style| style.bg(hover_bg))
            .on_click(self.on_select)
            .child(
                div()
                    .text_sm()
                    .text_color(sub)
                    .child(self.timeline.period.label()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(self.timeline.icon)
                            .size(px(26.))
                            .text_color(icon),
                    )
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(format!("{}°", self.timeline.temp)),
                    ),
            )
            .child(div().text_sm().text_color(sub).child(self.timeline.summary))
    }
}
