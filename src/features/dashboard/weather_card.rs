//! 当前天气卡片：气温、体感、空气质量，以及气压/能见度/湿度。

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement, IntoElement, ObjectFit, ParentElement, Render,
    StatefulInteractiveElement, Styled, StyledImage, Window, div, img, linear_color_stop,
    linear_gradient, px, rgb, rgba, svg,
};

use crate::{
    features::dashboard::{
        backdrop::Backdrop, city_picker::CityPicker, weather_stat_chip::WeatherStatChip,
    },
    repository::weather_repository::WeatherQuery,
};

/// 没有数据时代替数值显示的占位符。
const NO_VALUE: &str = "--";

// 卡片背景不随应用主题变化（见 `Backdrop`），上面的标签也使用固定颜色
/// 浅色标签上的文字颜色
const BADGE_TEXT: u32 = 0x1E253B;
/// 白色圆底上的天气图标颜色
const ICON: u32 = 0xEF8B47;

/// 把可能缺失的数值转换为显示文本。
fn text(value: Option<impl ToString>) -> String {
    value.map_or_else(|| NO_VALUE.to_string(), |v| v.to_string())
}

/// 当前天气卡片。
pub struct WeatherCard {
    /// 天气查询，与时间线卡片共用
    query: Entity<WeatherQuery>,
    /// 城市选择器，显示在副标题中
    city_picker: Entity<CityPicker>,
}

impl WeatherCard {
    pub fn new(
        query: Entity<WeatherQuery>,
        city_picker: Entity<CityPicker>,
        cx: &mut Context<Self>,
    ) -> Self {
        // 查询状态变化时重绘
        cx.observe(&query, |_, _, cx| cx.notify()).detach();
        Self { query, city_picker }
    }
}

impl Render for WeatherCard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.query.read(cx).state();
        // 刷新中或刷新失败时，这里仍是上一次的数据
        let weather = state.data();

        // 副标题中城市名后面的文字：有数据时为天气概述，否则为加载状态或错误原因
        let subtitle = match (weather, state.error()) {
            (Some(w), _) => w.description.to_string(),
            (None, _) => state.status_text(),
        };
        let backdrop = Backdrop::of(weather);
        let icon = weather.map_or("icons/cloud-sun.svg", |w| w.icon);
        // 右上角按钮：平时显示数据时间，点击可刷新
        let status = if state.is_loading() {
            "更新中…".to_string()
        } else if state.error().is_some() {
            "更新失败，点击重试".to_string()
        } else {
            text(weather.map(|w| &w.observed_at))
        };

        let temp = text(weather.map(|w| w.temp));
        let feels_like = text(weather.map(|w| w.feels_like));
        let temp_max = text(weather.map(|w| w.temp_max));
        let temp_min = text(weather.map(|w| w.temp_min));
        let aqi = text(weather.and_then(|w| w.aqi));
        let pressure = text(weather.map(|w| w.pressure));
        let humidity = text(weather.map(|w| w.humidity));
        let visibility = text(
            weather
                .and_then(|w| w.visibility_km)
                .map(|km| format!("{km:.1}")),
        );

        div()
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .rounded_3xl()
            .overflow_hidden()
            .shadow_md()
            .bg(linear_gradient(
                180.,
                linear_color_stop(backdrop.from, 0.),
                linear_color_stop(backdrop.to, 1.),
            ))
            .text_color(backdrop.text)
            .child(match backdrop.image {
                // 背景图：绝对定位铺满整张卡片
                Some(image) => img(image)
                    .absolute()
                    .inset_0()
                    .rounded_3xl()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element(),
                // 没有背景图时，用淡淡的大号天气图标作装饰
                None => svg()
                    .path(icon)
                    .absolute()
                    .right(px(-16.))
                    .bottom(px(24.))
                    .size(px(200.))
                    .text_color(backdrop.text.alpha(0.12))
                    .into_any_element(),
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    // 顶部：标题与天气描述，右侧为时间
                    .justify_between()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .min_w_0()
                            .gap_2()
                            // 当前天气的图标
                            .child(
                                div()
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(40.))
                                    .rounded_full()
                                    .bg(rgb(0xFFFFFF))
                                    .child(svg().path(icon).size(px(24.)).text_color(rgb(ICON))),
                            )
                            .child(
                                div()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_2xl()
                                            .font_weight(FontWeight::BOLD)
                                            .child("当前天气"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .text_sm()
                                            .child(self.city_picker.clone())
                                            .child(format!("· {subtitle}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .id("weather-refresh")
                            .test_support()
                            .flex_none()
                            .bg(rgb(0xFFFFFF))
                            .text_color(rgb(BADGE_TEXT))
                            .rounded_2xl()
                            .px_2()
                            .py_1()
                            .shadow_sm()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.query.update(cx, |query, cx| {
                                    // 正在加载时忽略点击，避免重复请求
                                    if !query.state().is_loading() {
                                        query.refresh(cx);
                                    }
                                });
                            }))
                            .child(status),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_4()
                    .child(
                        div()
                            .items_start()
                            // 当前气温
                            .text_size(px(56.))
                            .font_weight(FontWeight::BOLD)
                            .child(format!("{temp}°")),
                    )
                    .child(
                        div()
                            .flex_col()
                            .items_start()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_start()
                                    .gap_3()
                                    .child(
                                        div()
                                            .bg(rgb(0xFFFFFF))
                                            .text_color(rgb(BADGE_TEXT))
                                            .rounded_2xl()
                                            .px_2()
                                            .py_1()
                                            .shadow_sm()
                                            .text_sm()
                                            // 体感温度标签
                                            .child(format!("体感 {feels_like}°C")),
                                    )
                                    .child(
                                        div()
                                            .bg(rgb(0xFFD700))
                                            .text_color(rgb(BADGE_TEXT))
                                            .rounded_2xl()
                                            .px_2()
                                            .py_1()
                                            .shadow_sm()
                                            .text_sm()
                                            // 空气质量标签
                                            .child(format!("AQI {aqi}")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    // 当日最高/最低气温
                                    .child(format!("最高 {temp_max}°"))
                                    .child("•")
                                    .child(format!("最低 {temp_min}°")),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    // 底部：三个统计小卡片，推到卡片最下方
                    .mt_auto()
                    .gap_2()
                    .child(
                        WeatherStatChip::new("气压".into(), pressure.into(), Some("hPa".into()))
                            .bg(rgb(0x222940))
                            .text_color(rgb(0xFFFFFF))
                            .flex_1(),
                    )
                    .child(
                        WeatherStatChip::new("能见度".into(), visibility.into(), Some("km".into()))
                            .bg(rgb(0xCBE16E))
                            .text_color(rgb(BADGE_TEXT))
                            .flex_1(),
                    )
                    .child(
                        WeatherStatChip::new("湿度".into(), humidity.into(), Some("%".into()))
                            // 带透明度的颜色必须用 rgba；rgb 会忽略最高字节，变成淡黄色
                            .bg(rgba(0xFFFFFFF2))
                            .text_color(rgb(BADGE_TEXT))
                            .flex_1(),
                    ),
            )
    }
}
