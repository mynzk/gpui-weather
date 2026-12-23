//! 配色方案的定义：浅色与深色两套。
//!
//! 命名约定：`on_xxx` 表示显示在 `xxx` 背景之上的文字/图标颜色。

use gpui_kit::*;

/// 把 `0xRRGGBB` 转换为 `Hsla`。
fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

/// 一套完整的配色方案。
///
/// 这是设计系统的完整色板，部分颜色暂未使用，因此不检查未读取的字段。
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct ColorScheme {
    /// 是否为深色方案
    pub is_dark: bool,

    // 品牌色与状态色
    pub apricot_accent: Hsla,
    pub lime_accent: Hsla,
    pub navy_surface: Hsla,
    pub on_navy_surface: Hsla,
    pub sky_wash: Hsla,
    pub success: Hsla,
    pub warning: Hsla,

    // 主要色、次要色、第三色
    pub primary: Hsla,
    pub on_primary: Hsla,
    pub primary_container: Hsla,
    pub on_primary_container: Hsla,
    pub secondary: Hsla,
    pub on_secondary: Hsla,
    pub secondary_container: Hsla,
    pub on_secondary_container: Hsla,
    pub tertiary: Hsla,
    pub on_tertiary: Hsla,
    pub tertiary_container: Hsla,
    pub on_tertiary_container: Hsla,
    // 错误色
    pub error: Hsla,
    pub on_error: Hsla,
    pub error_container: Hsla,
    pub on_error_container: Hsla,
    // 背景与各层级表面
    pub background: Hsla,
    pub on_background: Hsla,
    pub surface: Hsla,
    pub surface_dim: Hsla,
    pub surface_bright: Hsla,
    pub surface_container_lowest: Hsla,
    pub surface_container_low: Hsla,
    pub surface_container: Hsla,
    pub surface_container_high: Hsla,
    pub surface_container_highest: Hsla,
    pub on_surface: Hsla,
    pub surface_variant: Hsla,
    pub on_surface_variant: Hsla,
    // 描边
    pub outline: Hsla,
    pub outline_variant: Hsla,
    // 反色
    pub inverse_surface: Hsla,
    pub inverse_on_surface: Hsla,
    pub inverse_primary: Hsla,

    // 应用补充的颜色（不属于设计系统）
    pub info: Hsla,
    pub on_info: Hsla,
    pub on_success: Hsla,
    pub on_warning: Hsla,
    pub on_lime: Hsla,
    pub sky_mid: Hsla,
    // 卡片与通用文字
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub surface_hover: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    // 选中状态
    pub selected_bg: Hsla,
    pub selected_text: Hsla,
    pub selected_sub: Hsla,
    pub selected_icon: Hsla,
    /// 气温色阶，从冷到热共 5 档
    pub temp: [Hsla; 5],
}

impl ColorScheme {
    /// 方案名称，供 `by_name` 查找使用。
    pub const LIGHT_NAME: &'static str = "天气日记 浅色";
    pub const DARK_NAME: &'static str = "天气日记 深色";

    /// 浅色方案。
    pub fn light() -> Self {
        Self {
            is_dark: false,

            apricot_accent: hex(0xEF8B47),
            lime_accent: hex(0xCBE16E),
            navy_surface: hex(0x222940),
            on_navy_surface: hex(0xFFFFFF),
            sky_wash: hex(0xE5F3FB),
            success: hex(0x2E7D32),
            warning: hex(0xD97706),

            primary: hex(0xC25712),
            on_primary: hex(0xFFFFFF),
            primary_container: hex(0xFFE8D9),
            on_primary_container: hex(0x5C2200),
            secondary: hex(0x222940),
            on_secondary: hex(0xFFFFFF),
            secondary_container: hex(0xE8ECF4),
            on_secondary_container: hex(0x1E253B),
            tertiary: hex(0x4E6400),
            on_tertiary: hex(0xFFFFFF),
            tertiary_container: hex(0xE8F4B8),
            on_tertiary_container: hex(0x283500),
            error: hex(0xBA1A1A),
            on_error: hex(0xFFFFFF),
            error_container: hex(0xFFDAD6),
            on_error_container: hex(0x93000A),
            background: hex(0xFFFFFF),
            on_background: hex(0x1E253B),
            surface: hex(0xFFFFFF),
            surface_dim: hex(0xECEEF2),
            surface_bright: hex(0xFFFFFF),
            surface_container_lowest: hex(0xFFFFFF),
            surface_container_low: hex(0xF7F8FA),
            surface_container: hex(0xF1F3F6),
            surface_container_high: hex(0xE8EBEF),
            surface_container_highest: hex(0xDFE3E8),
            on_surface: hex(0x1E253B),
            surface_variant: hex(0xE8EBEF),
            on_surface_variant: hex(0x5A6275),
            outline: hex(0x8A92A6),
            outline_variant: hex(0xDCE0E8),
            inverse_surface: hex(0x222940),
            inverse_on_surface: hex(0xF7F8FA),
            inverse_primary: hex(0xFFB690),

            // 应用补充的颜色（不属于设计系统）
            info: hex(0x2878B0),
            on_info: hex(0xFFFFFF),
            on_success: hex(0xFFFFFF),
            on_warning: hex(0x1E253B),
            on_lime: hex(0x283500),
            sky_mid: hex(0x6BB6E0),
            card_bg: hex(0xF7F8FB),
            card_border: hex(0xE2E5EC),
            surface_hover: hex(0xF1F3F8),
            text: hex(0x2B3049),
            text_muted: hex(0x7A8094),
            accent: hex(0xEF8B47),
            selected_bg: hex(0x353B52),
            selected_text: hex(0xFFFFFF),
            selected_sub: hex(0xFFFFFF).opacity(0.8),
            selected_icon: hex(0xD8E86A),
            temp: [
                hex(0x6BB6E0),
                hex(0xCBE16E),
                hex(0xEF8B47),
                hex(0xC25712),
                hex(0xBA1A1A),
            ],
        }
    }

    /// 深色方案。
    pub fn dark() -> Self {
        Self {
            is_dark: true,

            apricot_accent: hex(0xEF8B47),
            lime_accent: hex(0xCBE16E),
            navy_surface: hex(0x222940),
            on_navy_surface: hex(0xFFFFFF),
            sky_wash: hex(0x1C2B3D),
            success: hex(0x66BB6A),
            warning: hex(0xF59E0B),

            primary: hex(0xFFB690),
            on_primary: hex(0x552100),
            primary_container: hex(0x783100),
            on_primary_container: hex(0xFFDBCB),
            secondary: hex(0xBFC5E3),
            on_secondary: hex(0x1E253B),
            secondary_container: hex(0x323A54),
            on_secondary_container: hex(0xE8ECF4),
            tertiary: hex(0xCBE16E),
            on_tertiary: hex(0x283500),
            tertiary_container: hex(0x3B4D00),
            on_tertiary_container: hex(0xE8F4B8),
            error: hex(0xFFB4AB),
            on_error: hex(0x690005),
            error_container: hex(0x93000A),
            on_error_container: hex(0xFFDAD6),
            background: hex(0x141824),
            on_background: hex(0xF1F3F6),
            surface: hex(0x141824),
            surface_dim: hex(0x0E111A),
            surface_bright: hex(0x262D42),
            surface_container_lowest: hex(0x0E111A),
            surface_container_low: hex(0x1B2030),
            surface_container: hex(0x222940),
            surface_container_high: hex(0x2C344E),
            surface_container_highest: hex(0x363F5E),
            on_surface: hex(0xF1F3F6),
            surface_variant: hex(0x2C344E),
            on_surface_variant: hex(0xB4BCD0),
            outline: hex(0x7E869E),
            outline_variant: hex(0x323A54),
            inverse_surface: hex(0xF1F3F6),
            inverse_on_surface: hex(0x1E253B),
            inverse_primary: hex(0xC25712),

            // 应用补充的颜色（不属于设计系统）
            info: hex(0x6BB6E0),
            on_info: hex(0x0E2230),
            on_success: hex(0x0E2B10),
            on_warning: hex(0x2A1700),
            on_lime: hex(0x283500),
            sky_mid: hex(0x6BB6E0),
            card_bg: hex(0x1B2030),
            card_border: hex(0x323A54),
            surface_hover: hex(0x262D42),
            text: hex(0xF1F3F6),
            text_muted: hex(0xB4BCD0),
            accent: hex(0xEF8B47),
            selected_bg: hex(0x353B52),
            selected_text: hex(0xFFFFFF),
            selected_sub: hex(0xFFFFFF).opacity(0.8),
            selected_icon: hex(0xD8E86A),
            temp: [
                hex(0x6BB6E0),
                hex(0xCBE16E),
                hex(0xEF8B47),
                hex(0xE0662A),
                hex(0xFF6B5E),
            ],
        }
    }

    /// 按名称查找方案，不存在时返回 `None`。
    pub fn by_name(name: &str) -> Option<Self> {
        match name {
            Self::LIGHT_NAME => Some(Self::light()),
            Self::DARK_NAME => Some(Self::dark()),
            _ => None,
        }
    }
}
