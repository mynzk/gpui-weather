//! 普通页面的骨架：标题、副标题和可以滚动的内容。

use gpui_kit::{
    App, Div, ElementId, FontWeight, InteractiveElement, ParentElement, SharedString, Stateful,
    StatefulInteractiveElement, Styled, div,
};

use crate::shared::theme::SchemeExt;

/// 创建一个页面，调用方用 `.child(..)` 继续添加内容。
pub fn page(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    cx: &App,
) -> Stateful<Div> {
    let s = cx.scheme();
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .child(
            div()
                .flex_none()
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(s.text)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(s.text_muted)
                        .child(subtitle.into()),
                ),
        )
}

/// 页面中的卡片容器。
pub fn card(cx: &App) -> Div {
    let s = cx.scheme();
    div()
        .flex_none()
        .flex()
        .flex_col()
        .p_5()
        .rounded_3xl()
        .border_1()
        .border_color(s.card_border)
        .bg(s.card_bg)
}
