//! 逐日页面：从今天开始的多日预报。

use gpui_kit::{Context, Entity, IntoElement, ParentElement, Render, Window};
use jiff::civil::Date;

use crate::{
    domain::calendar::weekday_zh,
    features::forecast_table::{ForecastRow, forecast_table},
    repository::weather_repository::WeatherQuery,
    shared::ui::page::{card, page},
};

pub struct DailyView {
    /// 天气查询，与其他页面共用
    weather: Entity<WeatherQuery>,
}

impl DailyView {
    pub fn new(weather: Entity<WeatherQuery>, cx: &mut Context<Self>) -> Self {
        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        Self { weather }
    }
}

/// 日期相对今天的叫法：「今天」「明天」，其余显示星期。
fn day_name(date: Date, today: Date) -> &'static str {
    if date == today {
        "今天"
    } else if today.tomorrow().is_ok_and(|tomorrow| date == tomorrow) {
        "明天"
    } else {
        weekday_zh(date)
    }
}

impl Render for DailyView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.weather.read(cx);
        let city = query
            .key()
            .map(|city| city.name.clone())
            .unwrap_or_default();
        let subtitle = match query.state().data() {
            Some(weather) => format!("{city} · 未来 {} 天", weather.upcoming().count()),
            None => city.to_string(),
        };

        let content = match query.state().data() {
            Some(weather) => {
                let rows = weather.upcoming().map(|day| ForecastRow {
                    time: day_name(day.date, weather.today).into(),
                    note: Some(format!("{}月{}日", day.date.month(), day.date.day()).into()),
                    icon: day.icon,
                    summary: day.summary.clone(),
                    temp: format!("{}° / {}°", day.high, day.low).into(),
                    rain_chance: day.rain_chance,
                    wind: day.wind_max.map(|wind| format!("最大 {wind} km/h").into()),
                    uv: day.uv_max,
                });
                forecast_table(rows, cx)
            }
            None => card(cx).child(query.state().status_text()),
        };
        page("daily-page", "逐日预报", subtitle, cx).child(content)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn day_names_are_relative_to_today() {
        let today = date(2026, 12, 31);
        assert_eq!(day_name(today, today), "今天");
        // 跨年也算明天
        assert_eq!(day_name(date(2027, 1, 1), today), "明天");
        assert_eq!(day_name(date(2027, 1, 2), today), "星期六");
    }
}
