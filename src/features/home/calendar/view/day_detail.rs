//! 「展开详情」抽屉的内容：某一天的完整预报、笔记，以及当月的全部记录。

use gpui_kit::{
    Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Styled, TestSupportExt as _, Window, div, px, svg,
};
use jiff::civil::Date;

use super::{super::model::calendar::CalendarModel, calendar::describe_mark};
use crate::{
    domain::{
        calendar::{DayEntry, weekday_zh},
        weather::DayForecast,
    },
    repository::weather_repository::WeatherQuery,
    shared::{
        theme::{ColorScheme, SchemeExt},
        ui::page::card,
    },
};

/// 某一天的详情，只读。
pub struct DayDetail {
    date: Date,
    model: Entity<CalendarModel>,
    weather: Entity<WeatherQuery>,
}

impl DayDetail {
    pub fn new(
        date: Date,
        model: Entity<CalendarModel>,
        weather: Entity<WeatherQuery>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        Self {
            date,
            model,
            weather,
        }
    }
}

/// 预报中有数据的各项指标：(名称, 数值)。
fn metrics(day: &DayForecast) -> Vec<(&'static str, String)> {
    let sun = day.sunrise.as_ref().zip(day.sunset.as_ref());
    [
        ("降雨概率", day.rain_chance.map(|v| format!("{v}%"))),
        ("降水量", day.rain_sum.map(|v| format!("{v:.1} mm"))),
        ("最大风速", day.wind_max.map(|v| format!("{v} km/h"))),
        ("最高紫外线", day.uv_max.map(|v| v.to_string())),
        (
            "日出 – 日落",
            sun.map(|(rise, set)| format!("{rise} – {set}")),
        ),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value?)))
    .collect()
}

/// 小节标题。
fn heading(text: impl Into<SharedString>, s: &ColorScheme) -> Div {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(s.text_muted)
        .child(text.into())
}

/// 一条记录：标记图标 + 左侧文字 + 笔记。
fn entry_row(label: String, entry: &DayEntry, s: &ColorScheme) -> Div {
    let (name, icon) = entry.mark.map(describe_mark).unzip();
    let note = if entry.note.is_empty() {
        // 只有标记、没有笔记的日期，显示标记名称
        div()
            .text_color(s.text_muted)
            .child(name.unwrap_or("没有标记和笔记"))
    } else {
        div().text_color(s.text).child(entry.note.clone())
    };
    div()
        .flex()
        .items_start()
        .gap_3()
        .py_2()
        .text_sm()
        .children(icon.map(|icon| {
            svg()
                .path(icon)
                .flex_none()
                .mt_0p5()
                .size(px(16.))
                .text_color(s.accent)
        }))
        .child(
            div()
                .flex_none()
                .font_weight(FontWeight::MEDIUM)
                .text_color(s.text)
                .child(label),
        )
        .child(note.flex_1().min_w_0())
}

impl Render for DayDetail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let query = self.weather.read(cx);
        let state = query.state();

        let city = query.key().map(|city| city.name.clone());
        let forecast = card(cx)
            .gap_2()
            .child(heading(format!("预报 · {}", city.unwrap_or_default()), &s));
        let forecast = match (state.data(), state.data().and_then(|w| w.on(self.date))) {
            (_, Some(day)) => forecast
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .text_color(s.text)
                        .child(svg().path(day.icon).size(px(32.)).text_color(s.accent))
                        .child(
                            div()
                                .text_xl()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("{}° / {}°", day.high, day.low)),
                        )
                        .child(day.summary.clone()),
                )
                .children(metrics(day).into_iter().map(|(name, value)| {
                    div()
                        .flex()
                        .justify_between()
                        .text_sm()
                        .child(div().text_color(s.text_muted).child(name))
                        .child(div().text_color(s.text).child(value))
                })),
            (Some(_), None) => forecast.child("暂无这一天的预报"),
            (None, None) => forecast.child(state.status_text()),
        };

        let model = self.model.read(cx);
        let note = card(cx).child(heading("当日记录", &s)).child(entry_row(
            weekday_zh(self.date).to_string(),
            &model.entry(self.date),
            &s,
        ));

        let entries = model.month_entries(self.date);
        let month = card(cx).child(heading(
            format!("{}月的全部记录（{}）", self.date.month(), entries.len()),
            &s,
        ));
        let month = if entries.is_empty() {
            month.child(
                div()
                    .py_2()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child("这个月还没有记录"),
            )
        } else {
            month.children(
                entries
                    .iter()
                    .map(|(date, entry)| entry_row(format!("{}日", date.day()), entry, &s)),
            )
        };

        div()
            .id("day-detail")
            .test_support()
            .flex()
            .flex_col()
            .gap_4()
            .pb_4()
            .child(forecast)
            .child(note)
            .child(month)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_skip_missing_values() {
        let mut day = DayForecast {
            date: jiff::civil::date(2026, 12, 23),
            high: 34,
            low: 24,
            summary: "晴".into(),
            icon: "icons/sun.svg",
            rain_chance: Some(30),
            rain_sum: Some(1.25),
            wind_max: None,
            uv_max: None,
            sunrise: Some("06:07".into()),
            sunset: None,
        };
        let names = |day: &DayForecast| metrics(day).iter().map(|m| m.0).collect::<Vec<_>>();
        // 只有日出、没有日落时，不显示半截的时间段
        assert_eq!(names(&day), ["降雨概率", "降水量"]);
        day.sunset = Some("17:37".into());
        assert_eq!(metrics(&day).last().unwrap().1, "06:07 – 17:37");
    }
}
