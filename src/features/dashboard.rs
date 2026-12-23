//! 仪表盘页面：左侧为天气卡片和时间线，右侧为日历侧边栏。

use gpui_kit::*;

use crate::{
    domain::{calendar::today, weather::City},
    features::{
        dashboard::weather_timeline::WeatherTimelineCard,
        home::calendar::{
            model::calendar::CalendarModel, utils::date_utils::JsonFileStore,
            view::calendar::CalendarSidebar,
        },
    },
    repository::{
        city_repository::{CityRepository, CityStore},
        weather_repository::{WeatherQuery, WeatherRepository},
    },
    shared::api::Query,
};
use std::{sync::Arc, time::Duration};

mod city_picker;
mod shared;
mod weather_card;
mod weather_stat_chip;
mod weather_timeline;

use city_picker::CityPicker;
use weather_card::WeatherCard;

/// 城市搜索：以输入的文字为 key。
type CityQuery = Query<String, Vec<City>>;

/// 搜索结果的有效期。地名几乎不变，可以缓存得久一些。
const CITY_SEARCH_TTL: Duration = Duration::from_secs(60 * 60);

/// 天气数据的有效期。接口的当前天气每 15 分钟更新一次。
const WEATHER_TTL: Duration = Duration::from_secs(15 * 60);

/// 检查日期变化和天气是否过期的间隔。
const TICK: Duration = Duration::from_secs(60);

/// 仪表盘视图，持有各子视图的 Entity 句柄。
pub struct DashboardView {
    weather_card: Entity<WeatherCard>,
    weather_timeline: Entity<WeatherTimelineCard>,
    calendar: Entity<CalendarSidebar>,
}

impl DashboardView {
    /// 创建各子视图，并开始加载天气。
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        // 本地数据保存在系统的用户数据目录；取不到该目录时退回临时目录
        let data_dir = dirs::data_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("gpui-weather");

        // 恢复上次选择的城市
        let city_store = CityStore::new(data_dir.join("city.json"));
        let city = city_store.load().unwrap_or_else(City::ho_chi_minh);

        let repository = WeatherRepository::new();
        let query = cx.new(|cx| {
            let mut query = WeatherQuery::new(WEATHER_TTL, move |city| {
                let repository = repository.clone();
                Box::pin(async move { repository.fetch(city).await })
            });
            query.ensure_fresh(city, cx);
            query
        });

        let repository = CityRepository::new();
        let search = cx.new(|_| {
            CityQuery::new(CITY_SEARCH_TTL, move |name| {
                let repository = repository.clone();
                Box::pin(async move { repository.search(name).await })
            })
        });
        let city_picker =
            cx.new(|cx| CityPicker::new(query.clone(), search, city_store, window, cx));

        let weather = cx.new(|cx| WeatherCard::new(query.clone(), city_picker, cx));
        let timeline = cx.new(|cx| WeatherTimelineCard::new(query.clone(), cx));

        let store_path = data_dir.join("calendar.json");
        let model = cx.new(|_| CalendarModel::new(Arc::new(JsonFileStore::new(store_path))));
        let calendar = cx.new(|cx| CalendarSidebar::new(model, query.clone(), window, cx));

        // 应用可能一直开着：定时更新「今天」，并在天气过期或加载失败时重新获取
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let updated = this.update(cx, |this, cx| {
                    this.calendar
                        .update(cx, |calendar, cx| calendar.refresh_today(today(), cx));
                    query.update(cx, |query, cx| query.refresh_if_stale(cx));
                });
                // 视图已释放，结束循环
                if updated.is_err() {
                    break;
                }
            }
        })
        .detach();

        Self {
            weather_card: weather,
            weather_timeline: timeline,
            calendar,
        }
    }
}

impl Render for DashboardView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_row()
            .p_6()
            .gap_4()
            .overflow_hidden()
            .child(
                div()
                    // 左侧主区域：占满剩余宽度
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .w_full()
                            // 顶部一行：当前天气 + 今日时间线
                            .h(px(260.))
                            .flex()
                            .flex_row()
                            .min_w_0()
                            .gap_4()
                            .child(div().flex_1().h_full().child(self.weather_card.clone()))
                            .child(div().flex_1().h_full().child(self.weather_timeline.clone())),
                    ),
            )
            .child(
                div()
                    // 右侧日历：固定宽度
                    .w(px(380.))
                    .h_full()
                    .flex_none()
                    .overflow_hidden()
                    .child(self.calendar.clone()),
            )
    }
}
