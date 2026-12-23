//! 水平分隔线。

use gpui_kit::{App, Div, Styled, div};

use crate::shared::theme::SchemeExt;

/// 1 像素高、占满宽度的分隔线。
fn divider(cx: &App) -> Div {
    div().h_px().w_full().bg(cx.scheme().outline_variant)
}
