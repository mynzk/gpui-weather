//! 把应用的配色方案映射到组件库的主题颜色。

use gpui_kit::component::ThemeColor;
use gpui_kit::*;

use crate::shared::theme::scheme::ColorScheme;

/// 把颜色 `a` 向 `toward` 混合，`t` 为比例（0~1），透明度保持不变。
fn mix(a: Hsla, toward: Hsla, t: f32) -> Hsla {
    let (a, b): (Rgba, Rgba) = (a.into(), toward.into());
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a,
    }
    .into()
}

impl ColorScheme {
    /// 悬停色：深色模式下变亮，浅色模式下变暗。
    fn hover(&self, c: Hsla) -> Hsla {
        if self.is_dark {
            mix(c, hsla(0., 0., 1., 1.), 0.12)
        } else {
            mix(c, hsla(0., 0., 0., 1.), 0.10)
        }
    }

    /// 按下色：规则与悬停色相同，但幅度更大。
    fn pressed(&self, c: Hsla) -> Hsla {
        if self.is_dark {
            mix(c, hsla(0., 0., 1., 1.), 0.24)
        } else {
            mix(c, hsla(0., 0., 0., 1.), 0.20)
        }
    }

    /// 在组件库默认颜色 `c` 的基础上，用当前方案覆盖并返回。
    pub(super) fn kit_colors(&self, mut c: ThemeColor) -> ThemeColor {
        let s = self;

        // 背景、文字、边框
        c.background = s.background;
        c.foreground = s.on_background;
        c.border = s.outline_variant;
        c.input = s.outline_variant;
        c.ring = s.apricot_accent;
        c.selection = s.primary_container;
        c.caret = s.primary;
        c.accent = s.surface_container;
        c.accent_foreground = s.on_surface;
        c.muted = s.surface_container;
        c.muted_foreground = s.on_surface_variant;
        c.popover = s.surface_bright;
        c.popover_foreground = s.on_surface;

        // 主要色
        c.primary = s.primary;
        c.primary_hover = s.hover(s.primary);
        c.primary_active = s.pressed(s.primary);
        c.primary_foreground = s.on_primary;
        c.button_primary = c.primary;
        c.button_primary_hover = c.primary_hover;
        c.button_primary_active = c.primary_active;
        c.button_primary_foreground = c.primary_foreground;

        // 次要色（设计系统用 secondary-container 作为次要按钮的背景）
        c.secondary = s.secondary_container;
        c.secondary_hover = s.hover(s.secondary_container);
        c.secondary_active = s.pressed(s.secondary_container);
        c.secondary_foreground = s.on_secondary_container;
        c.button_secondary = c.secondary;
        c.button_secondary_hover = c.secondary_hover;
        c.button_secondary_active = c.secondary_active;
        c.button_secondary_foreground = c.secondary_foreground;

        // 危险
        c.danger = s.error;
        c.danger_hover = s.hover(s.error);
        c.danger_active = s.pressed(s.error);
        c.danger_foreground = s.on_error;
        c.button_danger = c.danger;
        c.button_danger_hover = c.danger_hover;
        c.button_danger_active = c.danger_active;
        c.button_danger_foreground = c.danger_foreground;

        // 成功
        c.success = s.success;
        c.success_hover = s.hover(s.success);
        c.success_active = s.pressed(s.success);
        c.success_foreground = s.on_success;
        c.button_success = c.success;
        c.button_success_hover = c.success_hover;
        c.button_success_active = c.success_active;
        c.button_success_foreground = c.success_foreground;

        // 警告
        c.warning = s.warning;
        c.warning_hover = s.hover(s.warning);
        c.warning_active = s.pressed(s.warning);
        c.warning_foreground = s.on_warning;
        c.button_warning = c.warning;
        c.button_warning_hover = c.warning_hover;
        c.button_warning_active = c.warning_active;
        c.button_warning_foreground = c.warning_foreground;

        // 信息
        c.info = s.info;
        c.info_hover = s.hover(s.info);
        c.info_active = s.pressed(s.info);
        c.info_foreground = s.on_info;
        c.button_info = c.info;
        c.button_info_hover = c.info_hover;
        c.button_info_active = c.info_active;
        c.button_info_foreground = c.info_foreground;

        // 侧边栏：选中项为杏色背景 + 深蓝文字
        c.sidebar = s.surface;
        c.sidebar_foreground = s.on_surface;
        c.sidebar_border = s.outline_variant;
        c.sidebar_accent = s.surface_container;
        c.sidebar_accent_foreground = s.on_surface;
        c.sidebar_primary = s.apricot_accent;
        c.sidebar_primary_foreground = s.navy_surface;

        // 列表
        c.list = s.surface;
        c.list_even = s.surface_container_low;
        c.list_head = s.surface_container_low;
        c.list_hover = s.surface_container;
        c.list_active = s.apricot_accent.opacity(0.13);
        c.list_active_border = s.apricot_accent;

        // 标签页、标题栏
        c.tab_bar = s.surface_container_low;
        c.tab_active = s.surface;
        c.tab_active_foreground = s.on_surface;
        c.title_bar = s.surface;
        c.title_bar_border = s.outline_variant;

        // 滚动条
        c.scrollbar = s.surface.opacity(0.0);
        c.scrollbar_thumb = s.outline.opacity(0.6);
        c.scrollbar_thumb_hover = s.outline.opacity(0.8);

        // 链接、图表
        c.link = s.primary;
        c.link_hover = c.primary_hover;
        c.link_active = c.primary_active;
        c.chart_1 = s.apricot_accent;
        c.chart_2 = s.secondary;
        c.chart_3 = s.lime_accent;
        c.chart_4 = s.sky_mid;
        c.chart_5 = s.primary;

        c
    }
}
