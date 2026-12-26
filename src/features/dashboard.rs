//! 仪表盘页面：左侧为天气卡片和时间线，右侧为日历侧边栏。

use gpui_kit::component::WindowExt as _;
use gpui_kit::*;

use crate::{
    domain::calendar::{date_title_zh, today},
    features::{
        dashboard::weather_timeline::WeatherTimelineCard,
        home::calendar::{
            model::calendar::CalendarModel,
            utils::store::JsonFileStore,
            view::{
                calendar::{CalendarEvent, CalendarSidebar},
                day_detail::DayDetail,
            },
        },
        locations::city_query,
    },
    repository::{city_repository::CityStore, weather_repository::WeatherQuery},
    shared::storage::data_dir,
};
use std::{sync::Arc, time::Duration};

mod backdrop;
mod city_picker;
mod shared;
mod weather_card;
mod weather_stat_chip;
mod weather_timeline;

use city_picker::CityPicker;
use weather_card::WeatherCard;

/// 检查日期变化和天气是否过期的间隔。
const TICK: Duration = Duration::from_secs(60);

/// 仪表盘视图，持有各子视图的 Entity 句柄。
pub struct DashboardView {
    weather_card: Entity<WeatherCard>,
    weather_timeline: Entity<WeatherTimelineCard>,
    calendar: Entity<CalendarSidebar>,
}

impl DashboardView {
    /// 创建各子视图。天气由外壳加载，各页面共用。
    pub fn new(
        query: Entity<WeatherQuery>,
        city_store: CityStore,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|_| city_query());
        let city_picker =
            cx.new(|cx| CityPicker::new(query.clone(), search, city_store, window, cx));

        let weather = cx.new(|cx| WeatherCard::new(query.clone(), city_picker, cx));
        let timeline = cx.new(|cx| WeatherTimelineCard::new(query.clone(), cx));

        let store_path = data_dir().join("calendar.json");
        let model = cx.new(|_| CalendarModel::new(Arc::new(JsonFileStore::new(store_path))));
        let calendar = cx.new(|cx| CalendarSidebar::new(model.clone(), query.clone(), window, cx));

        // 「展开详情」：在窗口右侧打开抽屉
        let weather_query = query.clone();
        cx.subscribe_in(
            &calendar,
            window,
            move |_, _, CalendarEvent::OpenDetail(date), window, cx| {
                let date = *date;
                let detail =
                    cx.new(|cx| DayDetail::new(date, model.clone(), weather_query.clone(), cx));
                window.open_sheet(cx, move |sheet, _, _| {
                    sheet
                        .title(date_title_zh(date))
                        .size(px(420.))
                        .child(detail.clone())
                });
            },
        )
        .detach();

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
            .overflow_hidden()
            .child(
                div()
                    // 左侧主区域：占满剩余宽度，窗口较矮时可以滚动
                    .id("dashboard-main")
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .overflow_y_scroll()
                    .p_6()
                    .child(
                        div()
                            // 当前天气 + 今日时间线：同一行时等高，宽度不够时换行
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_1()
                                    .flex_basis(px(340.))
                                    .min_h(px(270.))
                                    .child(self.weather_card.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_1()
                                    .flex_basis(px(440.))
                                    .min_w_0()
                                    .child(self.weather_timeline.clone()),
                            ),
                    ),
            )
            // 右侧日历：宽度由侧边栏自己决定
            .child(self.calendar.clone())
    }
}
