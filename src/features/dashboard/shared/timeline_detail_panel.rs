//! 时段详情面板：风力、紫外线指数与防护建议。

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, Styled, Window, div, px, svg,
};

use crate::{
    domain::timeline_info::{TimelineInfo, uv_level},
    shared::theme::SchemeExt,
};

/// 选中时段的详情。
#[derive(IntoElement)]
pub struct TimelineDetailPanel {
    pub timeline: TimelineInfo,
}

impl RenderOnce for TimelineDetailPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let uv = uv_level(self.timeline.uv);
        let s = _cx.scheme();
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_3()
            .min_h(px(56.))
            .rounded_2xl()
            .border_1()
            .border_color(s.card_border)
            .bg(s.surface)
            .child(
                // 风力图标
                svg()
                    .path("icons/wind.svg")
                    .size(px(20.))
                    .flex_none()
                    .text_color(s.accent),
            )
            .child(
                div()
                    // 说明文字：初始宽度为 0 再增长，占满剩余空间
                    .w(px(0.))
                    .flex_grow(1.0)
                    .text_color(s.text)
                    .text_sm()
                    .child(format!(
                        "{}：{}，紫外线指数 {} — {}。",
                        self.timeline.period.label(),
                        self.timeline.wind,
                        self.timeline.uv,
                        uv.advice(),
                    )),
            )
            .child(
                div()
                    // 右侧的紫外线等级标签
                    .flex_none()
                    .px_3()
                    .py_1()
                    .rounded_full()
                    .bg(uv.bg())
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(uv.fg())
                    .child(format!("UV {}", self.timeline.uv)),
            )
    }
}
