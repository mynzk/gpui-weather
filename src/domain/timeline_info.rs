//! 天气时间线的数据，以及紫外线（UV）等级的划分。

use gpui_kit::{Rgba, SharedString, rgb};

use crate::domain::period::Period;

/// 某个时段的天气信息。
#[derive(Clone, Debug)]
pub struct TimelineInfo {
    /// 所属时段
    pub period: Period,
    /// 气温（摄氏度）
    pub temp: i32,
    /// 天气概述，如「多云」
    pub summary: SharedString,
    /// 图标的资源路径
    pub icon: &'static str,
    /// 风向与风速的显示文本
    pub wind: SharedString,
    /// 紫外线指数
    pub uv: f32,
}

/// 紫外线等级对应的建议文案与配色。
pub struct UvLevel {
    /// 防护建议
    advice: &'static str,
    /// 标签背景色
    bg: Rgba,
    /// 标签文字颜色
    fg: Rgba,
}

/// 根据紫外线指数返回对应等级。
///
/// 等级按整数划分，因此先四舍五入，避免 2.5 这样的小数落在两个区间之间。
pub fn uv_level(uv: f32) -> UvLevel {
    match uv.round() {
        0.0..=2.0 => UvLevel {
            advice: "可放心外出",
            bg: rgb(0xE3F4E8),
            fg: rgb(0x1F6B3A),
        },
        3.0..=5.0 => UvLevel {
            advice: "建议涂抹防晒霜",
            bg: rgb(0xFFF3D6),
            fg: rgb(0x7A5A00),
        },
        6.0..=7.0 => UvLevel {
            advice: "建议佩戴太阳镜",
            bg: rgb(0xFCE9DC),
            fg: rgb(0x7A3A12),
        },
        8.0..=10.0 => UvLevel {
            advice: "减少日晒，注意遮挡",
            bg: rgb(0xFADADA),
            fg: rgb(0x8A1F1F),
        },
        _ => UvLevel {
            advice: "避免正午外出",
            bg: rgb(0xEBDDF7),
            fg: rgb(0x4B1F7A),
        },
    }
}

impl UvLevel {
    pub fn advice(&self) -> &'static str {
        self.advice
    }

    pub fn bg(&self) -> Rgba {
        self.bg
    }

    pub fn fg(&self) -> Rgba {
        self.fg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uv_level_covers_integer_boundaries() {
        assert_eq!(uv_level(0.0).advice(), "可放心外出");
        assert_eq!(uv_level(2.0).advice(), "可放心外出");
        assert_eq!(uv_level(3.0).advice(), "建议涂抹防晒霜");
        assert_eq!(uv_level(5.0).advice(), "建议涂抹防晒霜");
        assert_eq!(uv_level(6.0).advice(), "建议佩戴太阳镜");
        assert_eq!(uv_level(7.0).advice(), "建议佩戴太阳镜");
        assert_eq!(uv_level(8.0).advice(), "减少日晒，注意遮挡");
        assert_eq!(uv_level(10.0).advice(), "减少日晒，注意遮挡");
        assert_eq!(uv_level(11.0).advice(), "避免正午外出");
    }

    #[test]
    fn uv_level_rounds_fractions_between_ranges() {
        // 区间之间的小数曾被误判为最高等级
        assert_eq!(uv_level(2.4).advice(), "可放心外出");
        assert_eq!(uv_level(2.5).advice(), "建议涂抹防晒霜");
        assert_eq!(uv_level(5.5).advice(), "建议佩戴太阳镜");
        assert_eq!(uv_level(7.5).advice(), "减少日晒，注意遮挡");
        assert_eq!(uv_level(10.5).advice(), "避免正午外出");
    }
}
