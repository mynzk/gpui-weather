//! 逐小时页面：未来 24 小时的预报。

use gpui_kit::{Context, Entity, IntoElement, ParentElement, Render, Window};

use crate::{
    features::forecast_table::{ForecastRow, forecast_table},
    repository::weather_repository::WeatherQuery,
    shared::ui::page::{card, page},
};

pub struct HourlyView {
    /// 天气查询，与其他页面共用
    weather: Entity<WeatherQuery>,
}

impl HourlyView {
    pub fn new(weather: Entity<WeatherQuery>, cx: &mut Context<Self>) -> Self {
        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        Self { weather }
    }
}

impl Render for HourlyView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.weather.read(cx);
        let city = query.key().map(|city| city.name.clone());
        let subtitle = format!("{} · 未来 24 小时（当地时间）", city.unwrap_or_default());

        let content = match query.state().data() {
            Some(weather) => {
                let rows = weather
                    .hourly
                    .iter()
                    .enumerate()
                    .map(|(i, hour)| ForecastRow {
                        time: hour.time.clone(),
                        note: match i {
                            0 => Some("现在".into()),
                            // 只在跨过零点的那一行标注
                            _ if hour.date != weather.hourly[i - 1].date => Some("明天".into()),
                            _ => None,
                        },
                        icon: hour.icon,
                        summary: hour.summary.clone(),
                        temp: format!("{}°", hour.temp).into(),
                        rain_chance: hour.rain_chance,
                        wind: Some(hour.wind.clone()),
                        uv: hour.uv,
                    });
                forecast_table(rows, cx)
            }
            None => card(cx).child(query.state().status_text()),
        };
        page("hourly-page", "逐小时预报", subtitle, cx).child(content)
    }
}
