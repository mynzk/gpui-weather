//! 天气仓库：从 Open-Meteo 获取数据，并转换为领域模型。
//!
//! 接口文档：<https://open-meteo.com/en/docs>，非商业用途免费，不需要 API Key。

use gpui_kit::SharedString;
use jiff::civil::Date;
use serde::Deserialize;

use crate::{
    domain::{
        period::Period,
        timeline_info::TimelineInfo,
        weather::{City, DayForecast, HourForecast, Sky, Weather},
    },
    shared::api::{ApiClient, ApiError, Query},
};

/// 天气查询：以城市为 key，由天气卡片和日历共用，只请求一次。
pub type WeatherQuery = Query<City, Weather>;

/// 逐日天气的范围，均为接口允许的最大值。未来的天数包含今天。
const PAST_DAYS: u32 = 92;
const FORECAST_DAYS: u32 = 16;

/// 逐小时预报显示的小时数。
const HOURS: usize = 24;

/// 天气仓库。天气预报与空气质量是两个独立的服务，地址不同。
#[derive(Clone)]
pub struct WeatherRepository {
    forecast: ApiClient,
    air_quality: ApiClient,
}

impl WeatherRepository {
    pub fn new() -> Self {
        Self {
            forecast: ApiClient::new("https://api.open-meteo.com"),
            air_quality: ApiClient::new("https://air-quality-api.open-meteo.com"),
        }
    }

    /// 获取某个城市的天气。
    ///
    /// 空气质量只是附加信息，获取失败时 `aqi` 为 `None`，不影响其余数据。
    pub async fn fetch(&self, city: City) -> Result<Weather, ApiError> {
        // 几个请求同时发出，总耗时取决于最慢的那个
        let (forecast, daily, air) = tokio::join!(
            self.fetch_forecast(&city),
            self.fetch_daily(&city),
            self.fetch_aqi(&city),
        );
        forecast?.into_weather(daily?, air.ok().flatten())
    }

    async fn fetch_forecast(&self, city: &City) -> Result<ForecastDto, ApiError> {
        let mut query = location_query(city);
        query.extend([
            (
                "current",
                "temperature_2m,apparent_temperature,relative_humidity_2m,\
                 weather_code,pressure_msl,visibility,is_day"
                    .to_string(),
            ),
            (
                "hourly",
                "temperature_2m,weather_code,wind_speed_10m,wind_direction_10m,uv_index,is_day,\
                 precipitation_probability"
                    .to_string(),
            ),
            (
                "daily",
                "temperature_2m_max,temperature_2m_min,sunrise,sunset".to_string(),
            ),
            // 今天和明天：逐小时预报会跨过零点
            ("forecast_days", "2".to_string()),
        ]);
        self.forecast.get_json("/v1/forecast", &query).await
    }

    /// 逐日天气单独请求：天数多，与逐小时数据放在一起会返回大量用不到的内容。
    async fn fetch_daily(&self, city: &City) -> Result<Vec<DayForecast>, ApiError> {
        let mut query = location_query(city);
        query.extend([
            (
                "daily",
                "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max,\
                 precipitation_sum,wind_speed_10m_max,uv_index_max,sunrise,sunset"
                    .to_string(),
            ),
            ("past_days", PAST_DAYS.to_string()),
            ("forecast_days", FORECAST_DAYS.to_string()),
        ]);
        let dto: DailyForecastDto = self.forecast.get_json("/v1/forecast", &query).await?;
        Ok(dto.daily.into_days())
    }

    async fn fetch_aqi(&self, city: &City) -> Result<Option<i32>, ApiError> {
        let mut query = location_query(city);
        query.push(("current", "us_aqi".to_string()));
        let dto: AirQualityDto = self.air_quality.get_json("/v1/air-quality", &query).await?;
        Ok(dto.current.us_aqi.map(round))
    }
}

/// 两个接口共用的参数：经纬度，以及按当地时区返回时间。
fn location_query(city: &City) -> Vec<(&'static str, String)> {
    vec![
        ("latitude", city.latitude.to_string()),
        ("longitude", city.longitude.to_string()),
        ("timezone", "auto".to_string()),
    ]
}

// ---- 接口返回的数据结构（DTO），字段名与接口保持一致 ----

#[derive(Deserialize)]
struct ForecastDto {
    current: CurrentDto,
    hourly: HourlyDto,
    daily: DailyDto,
}

#[derive(Deserialize)]
struct CurrentDto {
    time: String,
    temperature_2m: f64,
    apparent_temperature: f64,
    relative_humidity_2m: f64,
    weather_code: u8,
    pressure_msl: f64,
    /// 单位为米
    visibility: Option<f64>,
    /// 1 为白天，0 为夜晚
    is_day: u8,
}

/// 逐小时数据：各数组按下标一一对应，个别小时可能缺数据（null）。
#[derive(Deserialize)]
struct HourlyDto {
    time: Vec<String>,
    temperature_2m: Vec<Option<f64>>,
    weather_code: Vec<Option<u8>>,
    wind_speed_10m: Vec<Option<f64>>,
    wind_direction_10m: Vec<Option<f64>>,
    uv_index: Vec<Option<f64>>,
    is_day: Vec<Option<u8>>,
    precipitation_probability: Vec<Option<f64>>,
}

/// 逐日数据：请求了两天，只使用第一项（今天）。
#[derive(Deserialize)]
struct DailyDto {
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
}

#[derive(Deserialize)]
struct DailyForecastDto {
    daily: DaysDto,
}

/// 多日数据：各数组按下标一一对应，个别日期可能缺数据（null）。
#[derive(Deserialize)]
struct DaysDto {
    time: Vec<String>,
    weather_code: Vec<Option<u8>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    precipitation_probability_max: Vec<Option<f64>>,
    precipitation_sum: Vec<Option<f64>>,
    wind_speed_10m_max: Vec<Option<f64>>,
    uv_index_max: Vec<Option<f64>>,
    sunrise: Vec<Option<String>>,
    sunset: Vec<Option<String>>,
}

#[derive(Deserialize)]
struct AirQualityDto {
    current: AirQualityCurrentDto,
}

#[derive(Deserialize)]
struct AirQualityCurrentDto {
    us_aqi: Option<f64>,
}

// ---- DTO -> 领域模型 ----

impl ForecastDto {
    fn into_weather(self, days: Vec<DayForecast>, aqi: Option<i32>) -> Result<Weather, ApiError> {
        let missing = || ApiError::Decode("缺少当日数据".to_string());
        let Self {
            current,
            hourly,
            daily,
        } = self;
        let is_day = current.is_day == 1;
        let (description, icon) = describe(current.weather_code, is_day);

        Ok(Weather {
            today: date_of(&current.time).ok_or_else(missing)?,
            sky: sky(current.weather_code),
            is_day,
            icon,
            observed_at: clock(&current.time).to_string().into(),
            description: description.into(),
            temp: round(current.temperature_2m),
            feels_like: round(current.apparent_temperature),
            temp_max: round(*daily.temperature_2m_max.first().ok_or_else(missing)?),
            temp_min: round(*daily.temperature_2m_min.first().ok_or_else(missing)?),
            pressure: round(current.pressure_msl),
            humidity: round(current.relative_humidity_2m),
            visibility_km: current.visibility.map(|meters| meters / 1000.0),
            aqi,
            sunrise: clock(daily.sunrise.first().ok_or_else(missing)?)
                .to_string()
                .into(),
            sunset: clock(daily.sunset.first().ok_or_else(missing)?)
                .to_string()
                .into(),
            timeline: hourly.timeline(),
            hourly: hourly.upcoming(&current.time),
            daily: days,
        })
    }
}

impl DaysDto {
    /// 缺少关键数据的日期会被跳过，日历上显示为没有数据。
    fn into_days(self) -> Vec<DayForecast> {
        let day = |i: usize, time: &String| -> Option<DayForecast> {
            let (summary, icon) = describe(at(&self.weather_code, i)?, true);
            Some(DayForecast {
                date: time.parse::<Date>().ok()?,
                high: round(at(&self.temperature_2m_max, i)?),
                low: round(at(&self.temperature_2m_min, i)?),
                summary: summary.into(),
                icon,
                rain_chance: at(&self.precipitation_probability_max, i).map(round),
                rain_sum: at(&self.precipitation_sum, i),
                wind_max: at(&self.wind_speed_10m_max, i).map(round),
                uv_max: at(&self.uv_index_max, i).map(round),
                sunrise: clock_at(&self.sunrise, i),
                sunset: clock_at(&self.sunset, i),
            })
        };
        self.time
            .iter()
            .enumerate()
            .filter_map(|(i, time)| day(i, time))
            .collect()
    }
}

impl HourlyDto {
    /// 每个时段取一个有代表性的整点；该整点缺数据时跳过这个时段。
    fn timeline(&self) -> Vec<TimelineInfo> {
        [
            (Period::Morning, "08:00"),
            (Period::Noon, "12:00"),
            (Period::Afternoon, "15:00"),
            (Period::Evening, "20:00"),
        ]
        .into_iter()
        .filter_map(|(period, hour)| self.slot(period, hour))
        .collect()
    }

    fn slot(&self, period: Period, hour: &str) -> Option<TimelineInfo> {
        let i = self.time.iter().position(|t| clock(t) == hour)?;
        let code = at(&self.weather_code, i)?;
        let (summary, icon) = describe(code, at(&self.is_day, i)? == 1);

        Some(TimelineInfo {
            period,
            temp: round(at(&self.temperature_2m, i)?),
            summary: summary.into(),
            icon,
            wind: self.wind(i)?.into(),
            // 紫外线指数按惯例以整数呈现
            uv: at(&self.uv_index, i)?.round() as f32,
        })
    }

    /// 从 `now` 所在的小时开始，取 `HOURS` 个小时；缺少关键数据的小时会被跳过。
    fn upcoming(&self, now: &str) -> Vec<HourForecast> {
        // 时间格式固定为 `2026-12-23T14:30`，前 13 个字符精确到小时，可以直接按字典序比较
        let this_hour = now.get(..13).unwrap_or(now);
        let start = self
            .time
            .iter()
            .position(|t| t.as_str() >= this_hour)
            .unwrap_or(self.time.len());
        self.time
            .iter()
            .enumerate()
            .skip(start)
            .take(HOURS)
            .filter_map(|(i, time)| self.hour(i, time))
            .collect()
    }

    fn hour(&self, i: usize, time: &str) -> Option<HourForecast> {
        let (summary, icon) = describe(at(&self.weather_code, i)?, at(&self.is_day, i)? == 1);
        Some(HourForecast {
            date: date_of(time)?,
            time: clock(time).to_string().into(),
            temp: round(at(&self.temperature_2m, i)?),
            summary: summary.into(),
            icon,
            wind: self.wind(i)?.into(),
            rain_chance: at(&self.precipitation_probability, i).map(round),
            uv: at(&self.uv_index, i).map(round),
        })
    }

    /// 第 `i` 个小时的风向与风速，如 `西南风 4 km/h`。
    fn wind(&self, i: usize) -> Option<String> {
        Some(format!(
            "{} {} km/h",
            wind_name(at(&self.wind_direction_10m, i)?),
            round(at(&self.wind_speed_10m, i)?),
        ))
    }
}

/// 读取数组中的第 `i` 项，越界或为 null 时返回 `None`。
fn at<T: Copy>(values: &[Option<T>], i: usize) -> Option<T> {
    values.get(i).copied().flatten()
}

fn round(v: f64) -> i32 {
    v.round() as i32
}

/// 从 `2026-12-23T14:30` 中取出 `14:30`。
fn clock(iso: &str) -> &str {
    iso.split_once('T').map_or(iso, |(_, time)| time)
}

/// 从 `2026-12-23T14:30` 中取出日期。
fn date_of(iso: &str) -> Option<Date> {
    iso.split_once('T')
        .map_or(iso, |(date, _)| date)
        .parse()
        .ok()
}

/// 读取数组中第 `i` 项的时刻，如 `06:07`。
fn clock_at(values: &[Option<String>], i: usize) -> Option<SharedString> {
    let iso = values.get(i)?.as_deref()?;
    Some(clock(iso).to_string().into())
}

/// 把风向角度转换为名称。角度表示风吹来的方向，0° 为正北，顺时针增加。
fn wind_name(degrees: f64) -> &'static str {
    const NAMES: [&str; 8] = [
        "北风",
        "东北风",
        "东风",
        "东南风",
        "南风",
        "西南风",
        "西风",
        "西北风",
    ];
    // 每个方向占 45°；对 8 取余，让 360° 回到北风
    NAMES[(degrees / 45.0).round() as usize % 8]
}

/// 把 WMO 天气代码转换为（概述，图标路径）。晴和少云的图标区分昼夜。
fn describe(code: u8, is_day: bool) -> (&'static str, &'static str) {
    match code {
        0 if is_day => ("晴", "icons/sun.svg"),
        0 => ("晴", "icons/moon.svg"),
        1 | 2 if is_day => ("少云", "icons/cloud-sun.svg"),
        1 | 2 => ("少云", "icons/cloud-moon.svg"),
        3 => ("阴", "icons/cloud.svg"),
        45 | 48 => ("雾", "icons/cloud-fog.svg"),
        51 | 53 | 55 => ("毛毛雨", "icons/cloud-drizzle.svg"),
        56 | 57 | 66 | 67 => ("冻雨", "icons/cloud-hail.svg"),
        61 => ("小雨", "icons/cloud-rain.svg"),
        63 => ("中雨", "icons/cloud-rain.svg"),
        65 => ("大雨", "icons/cloud-rain-wind.svg"),
        71 | 73 | 75 | 77 => ("雪", "icons/cloud-snow.svg"),
        80 | 81 => ("阵雨", "icons/cloud-rain.svg"),
        82 => ("强阵雨", "icons/cloud-rain-wind.svg"),
        85 | 86 => ("阵雪", "icons/cloud-snow.svg"),
        95 | 96 | 99 => ("雷雨", "icons/cloud-lightning.svg"),
        _ => ("未知", "icons/cloud.svg"),
    }
}

/// 把 WMO 天气代码归为几个大类。
fn sky(code: u8) -> Sky {
    match code {
        0..=2 => Sky::Clear,
        45 | 48 => Sky::Fog,
        51..=67 | 80..=82 => Sky::Rain,
        71..=77 | 85 | 86 => Sky::Snow,
        95..=99 => Sky::Thunder,
        _ => Sky::Cloudy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 按接口的真实格式构造返回数据，每小时一条。
    fn sample() -> serde_json::Value {
        let hours: Vec<String> = (0..48)
            .map(|h| format!("2026-12-{}T{:02}:00", 23 + h / 24, h % 24))
            .collect();
        serde_json::json!({
            "current": {
                "time": "2026-12-23T13:30", "temperature_2m": 34.2,
                "apparent_temperature": 38.5, "relative_humidity_2m": 43,
                "weather_code": 51, "pressure_msl": 1010.6,
                "visibility": 25760.0, "is_day": 1
            },
            "hourly": {
                "time": hours,
                // 气温直接用小时数，便于确认取的是哪个整点
                "temperature_2m": (0..48).map(|h| f64::from(h % 24)).collect::<Vec<_>>(),
                "weather_code": vec![0; 48],
                "wind_speed_10m": vec![3.6; 48],
                "wind_direction_10m": vec![225; 48],
                "uv_index": vec![6.25; 48],
                "precipitation_probability": vec![20; 48],
                "is_day": (0..48).map(|h| u8::from((6..18).contains(&(h % 24)))).collect::<Vec<_>>()
            },
            "daily": {
                "temperature_2m_max": [34.3], "temperature_2m_min": [24.0],
                "sunrise": ["2026-12-23T06:07"], "sunset": ["2026-12-23T17:37"]
            }
        })
    }

    fn convert(json: serde_json::Value) -> Result<Weather, ApiError> {
        serde_json::from_value::<ForecastDto>(json)
            .unwrap()
            .into_weather(vec![], Some(121))
    }

    #[test]
    fn converts_current_weather() {
        let w = convert(sample()).unwrap();
        assert_eq!(w.observed_at.as_ref(), "13:30");
        assert_eq!(w.description.as_ref(), "毛毛雨");
        assert_eq!((w.temp, w.feels_like), (34, 39));
        assert_eq!((w.temp_max, w.temp_min), (34, 24));
        assert_eq!((w.pressure, w.humidity), (1011, 43));
        assert_eq!(w.visibility_km, Some(25.76));
        assert_eq!(w.aqi, Some(121));
        assert_eq!((w.sunrise.as_ref(), w.sunset.as_ref()), ("06:07", "17:37"));
    }

    #[test]
    fn timeline_picks_representative_hours() {
        let timeline = convert(sample()).unwrap().timeline;
        let temps: Vec<i32> = timeline.iter().map(|t| t.temp).collect();
        assert_eq!(temps, [8, 12, 15, 20]);
        assert_eq!(timeline[1].wind.as_ref(), "西南风 4 km/h");
        assert_eq!(timeline[1].uv, 6.0);
        // 同样是晴天，夜晚使用月亮图标
        assert_eq!(timeline[1].icon, "icons/sun.svg");
        assert_eq!(timeline[3].icon, "icons/moon.svg");
    }

    #[test]
    fn hourly_starts_now_and_crosses_midnight() {
        let w = convert(sample()).unwrap();
        assert_eq!(w.today, jiff::civil::date(2026, 12, 23));
        assert_eq!(w.hourly.len(), HOURS);
        // 现在是 13:30，第一项应是 13:00 而不是 14:00
        assert_eq!(w.hourly[0].time.as_ref(), "13:00");
        assert_eq!(w.hourly[0].date, w.today);
        assert_eq!(w.hourly[0].rain_chance, Some(20));
        let last = w.hourly.last().unwrap();
        assert_eq!(last.time.as_ref(), "12:00");
        assert_eq!(last.date, w.today.tomorrow().unwrap());
    }

    #[test]
    fn sky_agrees_with_the_description() {
        for code in 0..=99 {
            let (text, _) = describe(code, true);
            let expected = match text {
                "晴" | "少云" => Sky::Clear,
                "雾" => Sky::Fog,
                "雷雨" => Sky::Thunder,
                t if t.contains('雪') => Sky::Snow,
                t if t.contains('雨') => Sky::Rain,
                "阴" => Sky::Cloudy,
                // 没有定义的代码，归类无关紧要
                _ => continue,
            };
            assert_eq!(sky(code), expected, "代码 {code}（{text}）");
        }
    }

    #[test]
    fn null_values_are_tolerated() {
        let mut json = sample();
        json["current"]["visibility"] = serde_json::Value::Null;
        json["hourly"]["temperature_2m"][12] = serde_json::Value::Null;
        let w = convert(json).unwrap();
        assert_eq!(w.visibility_km, None);
        // 中午缺数据，只剩三个时段
        assert_eq!(w.timeline.len(), 3);
        assert!(w.timeline.iter().all(|t| t.period != Period::Noon));
    }

    #[test]
    fn missing_daily_data_is_an_error() {
        let mut json = sample();
        json["daily"]["sunrise"] = serde_json::json!([]);
        assert!(matches!(convert(json), Err(ApiError::Decode(_))));
    }

    #[test]
    fn daily_data_skips_incomplete_days() {
        let dto: DaysDto = serde_json::from_value(serde_json::json!({
            "time": ["2026-12-23", "2026-12-24", "2026-12-25"],
            "weather_code": [3, 0, 61],
            "temperature_2m_max": [3.9, null, -0.3],
            "temperature_2m_min": [-6.4, -5.0, -4.8],
            "precipitation_probability_max": [0, 10, null],
            "precipitation_sum": [0.0, 0.0, 1.2],
            "wind_speed_10m_max": [12.4, 3.0, null],
            "uv_index_max": [7.35, 1.0, 2.0],
            "sunrise": ["2026-12-23T06:07", null, null],
            "sunset": ["2026-12-23T17:37", null, null]
        }))
        .unwrap();
        let days = dto.into_days();
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].date, jiff::civil::date(2026, 12, 23));
        assert_eq!((days[0].high, days[0].low), (4, -6));
        assert_eq!(days[0].rain_chance, Some(0));
        assert_eq!((days[0].wind_max, days[0].uv_max), (Some(12), Some(7)));
        assert_eq!(days[0].sunrise.as_deref(), Some("06:07"));
        assert_eq!((days[1].wind_max, &days[1].sunset), (None, &None));
        assert_eq!(days[1].summary.as_ref(), "小雨");
        assert_eq!(days[1].rain_chance, None);
    }

    #[test]
    fn wind_direction_wraps_around() {
        assert_eq!(wind_name(0.0), "北风");
        assert_eq!(wind_name(90.0), "东风");
        assert_eq!(wind_name(350.0), "北风");
        assert_eq!(wind_name(360.0), "北风");
    }

    /// 所有可能用到的图标都必须存在，否则界面上会是空白。
    #[test]
    fn all_icons_exist() {
        use gpui_kit::AssetSource as _;
        for code in 0..=99 {
            for is_day in [true, false] {
                let (_, icon) = describe(code, is_day);
                let file = crate::assets::AppAssets.load(icon);
                assert!(matches!(file, Ok(Some(_))), "缺少图标 {icon}");
            }
        }
    }

    /// 访问真实接口，默认跳过。手动运行：`cargo test live -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "需要联网"]
    async fn live_fetch() {
        let w = WeatherRepository::new()
            .fetch(City::ho_chi_minh())
            .await
            .unwrap();
        assert_eq!(w.timeline.len(), 4);
        assert!(w.aqi.is_some());
        assert_eq!(w.daily.len(), (PAST_DAYS + FORECAST_DAYS) as usize);
        assert_eq!(w.hourly.len(), HOURS);
        assert_eq!(w.upcoming().count(), FORECAST_DAYS as usize);
    }
}
