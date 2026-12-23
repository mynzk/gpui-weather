//! 天气统计小卡片：显示名称、数值和单位。

use gpui_kit::base::StyledExt as _;
use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window, div,
};

use crate::shared::theme::SchemeExt;

/// 统计小卡片。实现了 `Styled`，调用方可以链式覆盖背景色、文字颜色等样式。
#[derive(IntoElement)]
pub struct WeatherStatChip {
    /// 名称，如「湿度」
    label: SharedString,
    /// 数值
    value: SharedString,
    /// 单位，可省略
    unit: Option<SharedString>,
    /// 调用方传入的样式，渲染时覆盖默认样式
    style: StyleRefinement,
}

impl WeatherStatChip {
    pub fn new(label: SharedString, value: SharedString, unit: Option<SharedString>) -> Self {
        Self {
            label,
            value,
            unit,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for WeatherStatChip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for WeatherStatChip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();

        div()
            .flex()
            .flex_col()
            .items_start()
            .gap_0p5()
            .px_3()
            .py_2()
            .rounded_2xl()
            .text_color(s.on_surface)
            // 应用调用方的样式，需放在默认样式之后
            .refine_style(&self.style)
            .child(div().text_sm().child(self.label))
            .child(div().text_lg().font_weight(FontWeight::BOLD).child(format!(
                "{} {}",
                self.value,
                self.unit.unwrap_or_default()
            )))
    }
}
