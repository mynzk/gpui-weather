//! 应用外壳：左侧导航栏 + 右侧当前页面。

use std::time::Duration;

use gpui_kit::component::*;
use gpui_kit::*;

use super::nav_rail::{NavRail, Page};
use crate::{
    domain::weather::City,
    features::{
        daily::DailyView,
        dashboard::DashboardView,
        hourly::HourlyView,
        locations::{CitySelected, LocationsView},
        settings::SettingsView,
    },
    repository::{
        city_repository::CityStore,
        settings_repository::settings_store,
        weather_repository::{WeatherQuery, WeatherRepository},
    },
    shared::{storage::data_dir, theme},
};

/// 天气数据的有效期。接口的当前天气每 15 分钟更新一次。
const WEATHER_TTL: Duration = Duration::from_secs(15 * 60);

/// 应用外壳，记录当前页面。各页面长期持有，切换页面后状态不会丢失。
pub struct Scaffold {
    /// 当前显示的页面
    page: Page,
    dashboard: Entity<DashboardView>,
    hourly: Entity<HourlyView>,
    daily: Entity<DailyView>,
    locations: Entity<LocationsView>,
    settings: Entity<SettingsView>,
}

impl Scaffold {
    /// 创建各页面，并开始加载天气。所有页面共用同一个天气查询。
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let city_store = || CityStore::new(data_dir().join("city.json"));
        // 恢复上次选择的城市
        let city = city_store().load().unwrap_or_else(City::ho_chi_minh);

        let repository = WeatherRepository::new();
        let weather = cx.new(|cx| {
            let mut query = WeatherQuery::new(WEATHER_TTL, move |city| {
                let repository = repository.clone();
                Box::pin(async move { repository.fetch(city).await })
            });
            query.ensure_fresh(city, cx);
            query
        });

        let locations = cx.new(|cx| LocationsView::new(weather.clone(), city_store(), window, cx));
        // 在地点页面选好城市后，回到总览查看天气
        let list = locations.read(cx).list().clone();
        cx.subscribe(&list, |this, _, _: &CitySelected, cx| {
            this.open(Page::Dashboard, cx);
        })
        .detach();

        cx.observe_window_appearance(window, |_, _, cx| theme::system_appearance_changed(cx))
            .detach();

        Self {
            page: Page::Dashboard,
            dashboard: cx.new(|cx| DashboardView::new(weather.clone(), city_store(), window, cx)),
            hourly: cx.new(|cx| HourlyView::new(weather.clone(), cx)),
            daily: cx.new(|cx| DailyView::new(weather, cx)),
            locations,
            settings: cx.new(|_| SettingsView::new(settings_store())),
        }
    }

    /// 切换页面。
    fn open(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            cx.notify();
        }
    }

    /// 当前页面的视图。
    fn current_page(&self) -> AnyView {
        match self.page {
            Page::Dashboard => self.dashboard.clone().into(),
            Page::Hourly => self.hourly.clone().into(),
            Page::Daily => self.daily.clone().into(),
            Page::Locations => self.locations.clone().into(),
            Page::Settings => self.settings.clone().into(),
        }
    }
}

impl Render for Scaffold {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // 使用弱引用，避免回调与视图之间形成循环引用
        let view = cx.weak_entity();

        div()
            .flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(NavRail::new(self.page, move |page, _window, cx| {
                view.update(cx, |this, cx| this.open(page, cx)).ok();
            }))
            // `min_w_0` 不能省：否则内容会把页面撑得比窗口还宽，右侧被裁掉
            .child(div().flex_1().min_w_0().h_full().child(self.current_page()))
    }
}
