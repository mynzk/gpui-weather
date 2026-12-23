//! 主题管理：保存当前配色方案，并同步给组件库。

mod kit;
mod scheme;

use gpui_kit::component::*;
use gpui_kit::*;

pub use scheme::ColorScheme;

/// 当前生效的配色方案，存放在 GPUI 全局状态中。
struct ActiveScheme(ColorScheme);

impl Global for ActiveScheme {}

/// 初始化主题，默认使用浅色方案。
pub fn init(cx: &mut App) {
    set_scheme(ColorScheme::LIGHT_NAME, cx);
}

/// 按名称切换配色方案；名称不存在时返回 `false`，不做任何修改。
pub fn set_scheme(name: &str, cx: &mut App) -> bool {
    let Some(scheme) = ColorScheme::by_name(name) else {
        return false;
    };
    let mode = if scheme.is_dark {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };

    cx.set_global(ActiveScheme(scheme));

    // 先切换组件库的明暗模式，再用我们的配色覆盖其颜色
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| theme.colors = scheme.kit_colors(theme.colors));
    true
}

/// 扩展 trait：可以直接用 `cx.scheme()` 取得当前配色。
pub trait SchemeExt {
    /// 当前生效的配色方案。
    fn scheme(&self) -> ColorScheme;
}

impl SchemeExt for App {
    fn scheme(&self) -> ColorScheme {
        self.global::<ActiveScheme>().0
    }
}

impl ColorScheme {
    /// 根据气温返回对应的颜色，从冷色到暖色。
    pub fn temp_color(&self, celsius: f32) -> Hsla {
        self.temp[temp_step(celsius)]
    }
}

/// 把气温（摄氏度）划分为 5 档，返回 `temp` 数组的下标。
fn temp_step(celsius: f32) -> usize {
    match celsius {
        c if c < 24.0 => 0,
        c if c < 30.0 => 1,
        c if c < 34.0 => 2,
        c if c < 38.0 => 3,
        _ => 4,
    }
}
