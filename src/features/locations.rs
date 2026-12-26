//! 城市的选择：可搜索的城市列表，以及使用它的地点页面。

mod city_list;

use gpui_kit::{AppContext as _, Context, Entity, IntoElement, ParentElement, Render, Window};

use crate::{
    repository::{city_repository::CityStore, weather_repository::WeatherQuery},
    shared::ui::page::{card, page},
};

pub use city_list::{CityList, CityQuery, CitySelected, city_query};

/// 地点页面。
pub struct LocationsView {
    list: Entity<CityList>,
}

impl LocationsView {
    pub fn new(
        weather: Entity<WeatherQuery>,
        store: CityStore,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|_| city_query());
        Self {
            list: cx.new(|cx| CityList::new(weather, search, store, window, cx)),
        }
    }

    /// 城市列表，供外壳订阅「已选择城市」事件。
    pub fn list(&self) -> &Entity<CityList> {
        &self.list
    }
}

impl Render for LocationsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        page("locations-page", "地点", "选择或搜索要查看天气的城市", cx)
            .child(card(cx).child(self.list.clone()))
    }
}
