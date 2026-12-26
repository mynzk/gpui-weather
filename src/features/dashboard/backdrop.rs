//! 天气卡片的背景：随天空状况和昼夜变化。

use gpui_kit::{Rgba, rgb};

use crate::domain::weather::{Sky, Weather};

/// 深色文字与白色文字，按背景的明暗选用。
const DARK_TEXT: u32 = 0x1E253B;
const LIGHT_TEXT: u32 = 0xFFFFFF;

/// 卡片背景及其上的文字颜色。
///
/// 背景描绘的是真实的天空，不随应用的明暗主题变化，因此文字颜色也由这里决定，
/// 不能使用主题中的颜色，否则在深色主题下会看不清。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Backdrop {
    /// 背景图；没有时使用渐变色加天气图标
    pub image: Option<&'static str>,
    /// 渐变色，从上到下
    pub from: Rgba,
    pub to: Rgba,
    /// 直接显示在背景上的文字颜色
    pub text: Rgba,
}

impl Backdrop {
    /// 根据天气选择背景；还没有数据时使用晴天的图片。
    pub fn of(weather: Option<&Weather>) -> Self {
        let (sky, is_day) = weather.map_or((Sky::Clear, true), |w| (w.sky, w.is_day));
        let (from, to, text) = match (sky, is_day) {
            (Sky::Clear, true) => (0x9FD3F5, 0xC4E6EF, DARK_TEXT),
            (Sky::Clear, false) => (0x141B34, 0x3A4672, LIGHT_TEXT),
            (Sky::Cloudy | Sky::Fog, true) => (0xC9D3DF, 0xE9EDF2, DARK_TEXT),
            (Sky::Snow, true) => (0xCFE0F0, 0xF4F8FC, DARK_TEXT),
            (Sky::Rain, true) => (0x3A5470, 0x54718E, LIGHT_TEXT),
            (Sky::Cloudy | Sky::Fog | Sky::Rain | Sky::Snow, false) => {
                (0x1B2336, 0x3B465E, LIGHT_TEXT)
            }
            (Sky::Thunder, _) => (0x26233F, 0x4A456F, LIGHT_TEXT),
        };
        Self {
            image: (sky == Sky::Clear && is_day).then_some("image/sunny_bg.png"),
            from: rgb(from),
            to: rgb(to),
            text: rgb(text),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 相对亮度。
    fn luminance(c: Rgba) -> f32 {
        let f = |v: f32| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
    }

    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn text_is_readable_on_every_backdrop() {
        for sky in [
            Sky::Clear,
            Sky::Cloudy,
            Sky::Fog,
            Sky::Rain,
            Sky::Snow,
            Sky::Thunder,
        ] {
            for is_day in [true, false] {
                let b = Backdrop::of(Some(&Weather {
                    sky,
                    is_day,
                    ..Weather::sample()
                }));
                for bg in [b.from, b.to] {
                    // WCAG AA 对正文的要求
                    assert!(contrast(b.text, bg) >= 4.5, "{sky:?} is_day={is_day}");
                }
            }
        }
    }

    #[test]
    fn sunny_image_is_only_for_clear_days() {
        let image = |sky, is_day| {
            Backdrop::of(Some(&Weather {
                sky,
                is_day,
                ..Weather::sample()
            }))
            .image
        };
        assert!(image(Sky::Clear, true).is_some());
        assert!(image(Sky::Clear, false).is_none());
        assert!(image(Sky::Rain, true).is_none());
        assert!(Backdrop::of(None).image.is_some());
    }
}
