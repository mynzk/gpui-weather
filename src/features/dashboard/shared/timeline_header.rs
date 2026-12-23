//! 时间线卡片的头部：日出日落时间与时段数量。

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px,
    svg,
};

use crate::shared::theme::SchemeExt;

/// 时间线头部。
#[derive(IntoElement)]
pub struct TimelineHeader {
    /// 日出时间
    pub sunrise: SharedString,
    /// 日落时间
    pub sunset: SharedString,
    /// 时段数量
    pub slot_count: usize,
}

impl RenderOnce for TimelineHeader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let s = _cx.scheme();
        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    // 左侧胶囊：太阳图标 + 日出至日落时间
                    .h(px(34.))
                    .px_3()
                    .rounded_full()
                    .border_1()
                    .border_color(s.card_border)
                    .bg(s.surface)
                    .child(
                        svg()
                            .path("icons/sun.svg")
                            .size(px(18.))
                            .text_color(s.accent),
                    )
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(s.text)
                            .child(format!("{} – {}", self.sunrise, self.sunset)),
                    ),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child(format!("全天 {} 个时段", self.slot_count)),
            )
    }
}
