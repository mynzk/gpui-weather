//! 天气的领域模型：城市，以及某个城市的当前天气与当天时间线。

use gpui_kit::SharedString;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::domain::timeline_info::TimelineInfo;

/// 要查询天气的城市。用作 `Query` 的 key，因此需要 `Clone` 和 `PartialEq`；
/// 选中的城市会保存到本地，因此还需要能序列化。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct City {
    /// 界面上显示的名称
    pub name: SharedString,
    /// 所属国家和地区，用于区分同名城市
    pub region: SharedString,
    /// 纬度
    pub latitude: f64,
    /// 经度
    pub longitude: f64,
}

impl City {
    fn new(name: &'static str, region: &'static str, latitude: f64, longitude: f64) -> Self {
        Self {
            name: name.into(),
            region: region.into(),
            latitude,
            longitude,
        }
    }

    /// 首次启动时的默认城市：胡志明市。
    pub fn ho_chi_minh() -> Self {
        Self::new("胡志明市", "越南", 10.823, 106.6296)
    }

    /// 常用城市，不搜索时直接列出。
    pub fn presets() -> Vec<Self> {
        vec![
            Self::ho_chi_minh(),
            Self::new("河内", "越南", 21.0245, 105.8412),
            Self::new("岘港", "越南", 16.0678, 108.2208),
            Self::new("北京", "中国", 39.9075, 116.3972),
            Self::new("上海", "中国", 31.2222, 121.4581),
            Self::new("广州", "中国", 23.1167, 113.25),
            Self::new("深圳", "中国", 22.5455, 114.0683),
            Self::new("东京", "日本", 35.6895, 139.6917),
            Self::new("新加坡", "新加坡", 1.2897, 103.8501),
            Self::new("伦敦", "英国", 51.5085, -0.1257),
            Self::new("纽约", "美国", 40.7143, -74.006),
        ]
    }

    /// 是否为同一个地方：名称相同且位置相近。用于去掉重复的搜索结果。
    pub fn is_same_place(&self, other: &Self) -> bool {
        self.name == other.name
            && (self.latitude - other.latitude).abs() < 0.5
            && (self.longitude - other.longitude).abs() < 0.5
    }
}

/// 天空状况的大类，决定天气卡片的背景。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    /// 晴或少云
    Clear,
    /// 阴
    Cloudy,
    Fog,
    /// 各种降雨
    Rain,
    Snow,
    Thunder,
}

/// 某个城市的天气。
#[derive(Clone, Debug)]
pub struct Weather {
    /// 城市当地的今天；与用户所在时区的日期可能不同
    pub today: Date,
    /// 当前的天空状况
    pub sky: Sky,
    /// 当前是否为白天
    pub is_day: bool,
    /// 当前天气图标的资源路径
    pub icon: &'static str,
    /// 数据对应的当地时间，如 `14:30`
    pub observed_at: SharedString,
    /// 天气概述，如「多云」
    pub description: SharedString,
    /// 气温（摄氏度）
    pub temp: i32,
    /// 体感温度（摄氏度）
    pub feels_like: i32,
    /// 当日最高气温
    pub temp_max: i32,
    /// 当日最低气温
    pub temp_min: i32,
    /// 海平面气压（hPa）
    pub pressure: i32,
    /// 相对湿度（%）
    pub humidity: i32,
    /// 能见度（km），接口可能不提供
    pub visibility_km: Option<f64>,
    /// 空气质量指数（美国标准），来自另一个接口，可能获取失败
    pub aqi: Option<i32>,
    /// 日出时间，如 `06:15`
    pub sunrise: SharedString,
    /// 日落时间，如 `17:50`
    pub sunset: SharedString,
    /// 当天各时段的天气
    pub timeline: Vec<TimelineInfo>,
    /// 从当前这个小时开始的逐小时天气
    pub hourly: Vec<HourForecast>,
    /// 逐日天气，包括过去和未来的一段时间，按日期排序
    pub daily: Vec<DayForecast>,
}

impl Weather {
    /// 查找某一天的天气，超出数据范围时返回 `None`。
    pub fn on(&self, date: Date) -> Option<&DayForecast> {
        self.daily.iter().find(|day| day.date == date)
    }

    /// 从今天开始的逐日预报，不含过去的日子。
    pub fn upcoming(&self) -> impl Iterator<Item = &DayForecast> {
        self.daily.iter().filter(|day| day.date >= self.today)
    }

    /// 测试用的假数据：晴天，没有逐时和逐日数据。
    #[cfg(test)]
    pub fn sample() -> Self {
        Self {
            today: jiff::civil::date(2026, 12, 23),
            sky: Sky::Clear,
            is_day: true,
            icon: "icons/sun.svg",
            observed_at: "14:30".into(),
            description: "晴".into(),
            temp: 20,
            feels_like: 20,
            temp_max: 25,
            temp_min: 15,
            pressure: 1010,
            humidity: 50,
            visibility_km: None,
            aqi: None,
            sunrise: "06:00".into(),
            sunset: "18:00".into(),
            timeline: vec![],
            hourly: vec![],
            daily: vec![],
        }
    }
}

/// 某个小时的天气。
#[derive(Clone, Debug, PartialEq)]
pub struct HourForecast {
    pub date: Date,
    /// 整点时间，如 `14:00`
    pub time: SharedString,
    /// 气温（摄氏度）
    pub temp: i32,
    /// 天气概述，如「多云」
    pub summary: SharedString,
    /// 图标的资源路径
    pub icon: &'static str,
    /// 风向与风速的显示文本
    pub wind: SharedString,
    /// 降雨概率（%）
    pub rain_chance: Option<i32>,
    /// 紫外线指数
    pub uv: Option<i32>,
}

/// 某一天的天气。
#[derive(Clone, Debug, PartialEq)]
pub struct DayForecast {
    pub date: Date,
    /// 最高气温（摄氏度）
    pub high: i32,
    /// 最低气温（摄氏度）
    pub low: i32,
    /// 天气概述，如「多云」
    pub summary: SharedString,
    /// 图标的资源路径
    pub icon: &'static str,
    /// 降雨概率（%），接口可能不提供
    pub rain_chance: Option<i32>,
    /// 降水量（mm）
    pub rain_sum: Option<f64>,
    /// 最大风速（km/h）
    pub wind_max: Option<i32>,
    /// 最高紫外线指数
    pub uv_max: Option<i32>,
    /// 日出时间，如 `06:15`
    pub sunrise: Option<SharedString>,
    /// 日落时间，如 `17:50`
    pub sunset: Option<SharedString>,
}
