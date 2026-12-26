//! 可搜索的城市列表，由总览页的城市选择器和地点页面共用。

use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
    Window, div,
};

use crate::{
    domain::weather::City,
    repository::{
        city_repository::{CityRepository, CityStore},
        weather_repository::WeatherQuery,
    },
    shared::{api::Query, theme::SchemeExt},
};

/// 城市搜索：以输入的文字为 key。
pub type CityQuery = Query<String, Vec<City>>;

/// 至少输入几个字才联网搜索；少于两个字时接口不返回结果。
const MIN_SEARCH_CHARS: usize = 2;

/// 搜索结果的有效期。地名几乎不变，可以缓存得久一些。
const SEARCH_TTL: Duration = Duration::from_secs(60 * 60);

/// 停止输入多久后才真正发起搜索。
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(300);

/// 创建联网搜索城市的查询。
pub fn city_query() -> CityQuery {
    let repository = CityRepository::new();
    CityQuery::new(SEARCH_TTL, move |name| {
        let repository = repository.clone();
        Box::pin(async move {
            // 防抖：先等一小段时间再请求。继续输入会换成新的 key，
            // `Query` 随即取消这个任务，因此只有最后一次输入会真正发出请求
            tokio::time::sleep(SEARCH_DEBOUNCE).await;
            repository.search(name).await
        })
    })
}

/// 用户选择了一个城市。发出时已保存选择并开始加载天气。
pub struct CitySelected;

/// 城市列表的状态。当前城市就是天气查询的 key，这里不再另存一份。
pub struct CityList {
    /// 天气查询，切换城市即切换它的 key
    weather: Entity<WeatherQuery>,
    /// 城市搜索，以输入的文字为 key
    search: Entity<CityQuery>,
    /// 搜索框
    input: Entity<InputState>,
    /// 保存所选城市
    store: CityStore,
}

impl EventEmitter<CitySelected> for CityList {}

impl Focusable for CityList {
    /// 焦点直接落在搜索框上。
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl CityList {
    pub fn new(
        weather: Entity<WeatherQuery>,
        search: Entity<CityQuery>,
        store: CityStore,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("搜索城市，如 巴黎"));

        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => this.start_search(cx),
            // 回车：选中列表里的第一个城市
            InputEvent::PressEnter { .. } => {
                if let Some(city) = this.candidates(cx).into_iter().next() {
                    this.select(city, window, cx);
                }
            }
            _ => {}
        })
        .detach();

        Self {
            weather,
            search,
            input,
            store,
        }
    }

    /// 搜索框中的文字，已去掉首尾空格。
    fn keyword(&self, cx: &Context<Self>) -> String {
        self.input.read(cx).value().trim().to_string()
    }

    fn start_search(&mut self, cx: &mut Context<Self>) {
        let keyword = self.keyword(cx);
        if keyword.chars().count() >= MIN_SEARCH_CHARS {
            self.search
                .update(cx, |search, cx| search.ensure_fresh(keyword, cx));
        }
        cx.notify();
    }

    /// 面板中列出的城市：先是名称匹配的常用城市，再是联网搜索的结果。
    ///
    /// 常用城市也要参与匹配，因为接口搜不到某些中文名（如「胡志明市」）。
    fn candidates(&self, cx: &Context<Self>) -> Vec<City> {
        let keyword = self.keyword(cx);
        let mut cities = City::presets();
        cities.retain(|city| city.name.contains(&keyword));

        let search = self.search.read(cx);
        // 只使用与当前文字对应的结果，忽略上一次搜索留下的
        if search.key() == Some(&keyword) {
            for city in search.state().data().into_iter().flatten() {
                if !cities.iter().any(|c| c.is_same_place(city)) {
                    cities.push(city.clone());
                }
            }
        }
        cities
    }

    /// 列表下方的提示：搜索中、出错或没有结果。
    fn hint(&self, no_candidates: bool, cx: &Context<Self>) -> Option<String> {
        let keyword = self.keyword(cx);
        if keyword.chars().count() < MIN_SEARCH_CHARS {
            return no_candidates.then(|| format!("请至少输入 {MIN_SEARCH_CHARS} 个字"));
        }
        let state = self.search.read(cx).state();
        if state.is_loading() {
            Some("搜索中…".to_string())
        } else if let Some(error) = state.error() {
            Some(format!("搜索失败：{error}"))
        } else {
            no_candidates.then(|| "没有找到，可换用英文名试试".to_string())
        }
    }

    /// 清空搜索框，回到常用城市列表。
    pub fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    /// 切换到指定城市：保存选择、加载天气，并通知宿主。
    fn select(&mut self, city: City, window: &mut Window, cx: &mut Context<Self>) {
        // 保存失败只影响下次启动时的默认城市，不妨碍本次切换
        if let Err(error) = self.store.save(&city) {
            eprintln!("保存所选城市失败：{error}");
        }
        self.weather
            .update(cx, |weather, cx| weather.ensure_fresh(city, cx));
        self.reset(window, cx);
        cx.emit(CitySelected);
    }
}

impl Render for CityList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let current = self.weather.read(cx).key().cloned();
        let cities = self.candidates(cx);
        let hint = self.hint(cities.is_empty(), cx);

        let rows = cities.into_iter().enumerate().map(|(i, city)| {
            let is_current = current.as_ref() == Some(&city);
            div()
                .id(("city-option", i))
                .test_support()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .px_2()
                .py_1()
                .rounded_lg()
                .cursor_pointer()
                .hover(move |style| style.bg(s.surface_hover))
                // 当前城市用强调色标出
                .text_color(if is_current { s.accent } else { s.text })
                .child(div().flex_none().child(city.name.clone()))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(s.text_muted)
                        .child(city.region.clone()),
                )
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.select(city.clone(), window, cx);
                }))
        });

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap_2()
            .child(Input::new(&self.input).id("city-search"))
            .child(
                div()
                    .id("city-list")
                    .test_support()
                    .flex()
                    .flex_col()
                    .children(rows),
            )
            .children(hint.map(|hint| {
                div()
                    .id("city-hint")
                    .test_support()
                    .px_2()
                    .text_sm()
                    .text_color(s.text_muted)
                    .child(hint)
            }))
    }
}
