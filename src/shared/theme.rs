//! 主题管理：保存当前配色方案，并同步给组件库。

mod kit;
mod scheme;

use gpui_kit::component::*;
use gpui_kit::*;
use serde::{Deserialize, Serialize};

pub use scheme::ColorScheme;

/// 用户选择的外观，会保存到设置文件中。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    Light,
    Dark,
    /// 跟随系统的明暗模式
    System,
}

/// 当前的外观选择及对应的配色方案，存放在 GPUI 全局状态中。
struct ActiveTheme {
    choice: ThemeChoice,
    scheme: ColorScheme,
}

impl Global for ActiveTheme {}

/// 使用默认外观初始化主题。
pub fn init(cx: &mut App) {
    apply(ThemeChoice::default(), cx);
}

/// 当前的外观选择。
pub fn choice(cx: &App) -> ThemeChoice {
    cx.global::<ActiveTheme>().choice
}

/// 切换外观，所有窗口随之重绘。
pub fn apply(choice: ThemeChoice, cx: &mut App) {
    let dark = match choice {
        ThemeChoice::Light => false,
        ThemeChoice::Dark => true,
        ThemeChoice::System => matches!(
            cx.window_appearance(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    };
    let (mode, scheme) = if dark {
        (ThemeMode::Dark, ColorScheme::dark())
    } else {
        (ThemeMode::Light, ColorScheme::light())
    };

    cx.set_global(ActiveTheme { choice, scheme });

    // 先切换组件库的明暗模式，再用我们的配色覆盖其颜色
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.colors = scheme.kit_colors(theme.colors);
        // 本应用使用系统标题栏，抽屉不需要为自绘标题栏留出空间
        theme.sheet.margin_top = px(0.);
    });
}

/// 系统的明暗模式变化时调用；只有选择了「跟随系统」才会生效。
pub fn system_appearance_changed(cx: &mut App) {
    if choice(cx) == ThemeChoice::System {
        apply(ThemeChoice::System, cx);
    }
}

/// 扩展 trait：可以直接用 `cx.scheme()` 取得当前配色。
pub trait SchemeExt {
    /// 当前生效的配色方案。
    fn scheme(&self) -> ColorScheme;
}

impl SchemeExt for App {
    fn scheme(&self) -> ColorScheme {
        self.global::<ActiveTheme>().scheme
    }
}
