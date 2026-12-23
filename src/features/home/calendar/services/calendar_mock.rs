//! 设计稿中预报条使用的【模拟数据】。数值由日期推算得出（固定，不随机）。
//! 接入真实 API 时：用 `Query` 替换此函数即可，UI 无需改动。

use jiff::civil::Date;

/// 某一天的天气预报。
#[derive(Clone, Debug)]
pub struct DayWeather {
    /// 最高气温（摄氏度）
    pub high: i32,
    /// 最低气温（摄氏度）
    pub low: i32,
    /// 天气描述
    pub description: &'static str,
    /// 降雨概率（百分比）
    pub rain_chance: u8,
}

/// 根据日期生成模拟预报，同一天的结果始终相同。
pub fn sample_weather(date: Date) -> DayWeather {
    const DESC: [&str; 4] = [
        "上午阳光柔和，下午凉风习习",
        "多云，可能有阵雨",
        "全天晴好",
        "天色阴沉，傍晚有雨",
    ];
    // 以「一年中的第几天」作为种子
    let n = date.day_of_year() as u32;
    DayWeather {
        high: 27 + (n % 5) as i32,
        low: 22 + (n % 3) as i32,
        description: DESC[(n % 4) as usize],
        rain_chance: ((n * 37) % 70) as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn deterministic_and_sane() {
        let d = date(2026, 12, 2);
        let a = sample_weather(d);
        let b = sample_weather(d);
        assert_eq!(
            (a.high, a.low, a.rain_chance),
            (b.high, b.low, b.rain_chance)
        );
        assert!(a.high > a.low);
        assert!(a.rain_chance < 100);
    }
}
