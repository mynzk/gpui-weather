//! 预报表格：逐小时和逐日两个页面共用的列与行。

use gpui_kit::{App, Div, FontWeight, ParentElement, SharedString, Styled, div, px, svg};

use crate::shared::{theme::SchemeExt, ui::page::card};

/// 没有数据时代替数值显示的占位符。
const NO_VALUE: &str = "--";

/// 表格中的一行。
pub struct ForecastRow {
    /// 时间，如 `14:00` 或「今天」
    pub time: SharedString,
    /// 时间旁的补充说明，如日期
    pub note: Option<SharedString>,
    /// 天气图标的资源路径
    pub icon: &'static str,
    /// 天气概述
    pub summary: SharedString,
    /// 气温
    pub temp: SharedString,
    /// 降雨概率（%）
    pub rain_chance: Option<i32>,
    /// 风力
    pub wind: Option<SharedString>,
    /// 紫外线指数
    pub uv: Option<i32>,
}

/// 各列等分宽度，表头和内容使用同一个函数，保证对齐。
fn column() -> Div {
    div().flex_1().min_w_0().truncate()
}

fn text(value: Option<impl ToString>, unit: &str) -> String {
    value.map_or_else(
        || NO_VALUE.to_string(),
        |value| format!("{}{unit}", value.to_string()),
    )
}

/// 渲染整个表格。
pub fn forecast_table(rows: impl IntoIterator<Item = ForecastRow>, cx: &App) -> Div {
    let s = cx.scheme();
    let header = div()
        .flex()
        .gap_3()
        .pb_2()
        .text_sm()
        .text_color(s.text_muted)
        .children(
            ["时间", "天气", "气温", "降雨概率", "风力", "紫外线"]
                .map(|title| column().child(title)),
        );

    let rows = rows.into_iter().map(|row| {
        div()
            .flex()
            .items_center()
            .gap_3()
            .py_2()
            .border_t_1()
            .border_color(s.card_border)
            .text_sm()
            .text_color(s.text)
            .child(
                column()
                    .flex()
                    .items_baseline()
                    .gap_2()
                    .child(div().font_weight(FontWeight::MEDIUM).child(row.time))
                    .children(
                        row.note
                            .map(|note| div().text_xs().text_color(s.text_muted).child(note)),
                    ),
            )
            .child(
                column()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        svg()
                            .path(row.icon)
                            .size(px(20.))
                            .flex_none()
                            .text_color(s.accent),
                    )
                    .child(row.summary),
            )
            .child(column().font_weight(FontWeight::SEMIBOLD).child(row.temp))
            .child(column().child(text(row.rain_chance, "%")))
            .child(column().child(text(row.wind, "")))
            .child(column().child(text(row.uv, "")))
    });

    card(cx).child(header).children(rows)
}
