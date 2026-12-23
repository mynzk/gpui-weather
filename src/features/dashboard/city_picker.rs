//! 城市选择器：显示当前城市，点击后弹出面板，可选择常用城市或搜索。

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputEvent, InputState},
    popover::Popover,
};
use gpui_kit::{
    AppContext as _, Context, Entity, Focusable as _, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::{
    domain::weather::City,
    features::dashboard::{CityQuery, WeatherQuery},
    repository::city_repository::CityStore,
    shared::theme::SchemeExt,
};

/// 至少输入几个字才联网搜索；少于两个字时接口不返回结果。
const MIN_SEARCH_CHARS: usize = 2;

/// 城市选择器的状态。当前城市就是天气查询的 key，这里不再另存一份。
pub struct CityPicker {
    /// 天气查询，切换城市即切换它的 key
    weather: Entity<WeatherQuery>,
    /// 城市搜索，以输入的文字为 key
    search: Entity<CityQuery>,
    /// 搜索框
    input: Entity<InputState>,
    /// 保存所选城市
    store: CityStore,
    /// 面板是否打开
    open: bool,
}

impl CityPicker {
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
            open: false,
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

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if open {
            // 每次打开都从常用城市列表开始
            self.input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        cx.notify();
    }

    /// 切换到指定城市：保存选择、加载天气、关闭面板。
    fn select(&mut self, city: City, window: &mut Window, cx: &mut Context<Self>) {
        // 保存失败只影响下次启动时的默认城市，不妨碍本次切换
        if let Err(error) = self.store.save(&city) {
            eprintln!("保存所选城市失败：{error}");
        }
        self.weather
            .update(cx, |weather, cx| weather.ensure_fresh(city, cx));
        self.set_open(false, window, cx);
    }

    /// 弹出面板的内容：搜索框 + 城市列表 + 提示。
    fn render_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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
            .w(px(280.))
            .flex()
            .flex_col()
            .gap_2()
            .child(Input::new(&self.input).id("city-search"))
            .child(
                div()
                    .id("city-list")
                    .test_support()
                    .max_h(px(280.))
                    .overflow_y_scroll()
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

impl Render for CityPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let name = self
            .weather
            .read(cx)
            .key()
            .map_or_else(|| "选择城市".into(), |city| city.name.clone());
        let view = cx.weak_entity();

        Popover::new("city-popover")
            .open(self.open)
            .on_open_change(move |open, window, cx| {
                view.update(cx, |this, cx| this.set_open(*open, window, cx))
                    .ok();
            })
            // 打开后焦点直接进入搜索框
            .track_focus(&self.input.focus_handle(cx))
            .trigger(
                Button::new("city-trigger")
                    .text()
                    .small()
                    .label(name)
                    .dropdown_caret(true),
            )
            .children(self.open.then(|| self.render_panel(cx)))
    }
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        sync::{Arc, Mutex},
        time::Duration,
    };

    use gpui_kit::{AnyWindowHandle, TestAppContext, WindowOptions, test::TestWindowExt as _};

    use super::*;
    use crate::{
        domain::weather::Weather, features::dashboard::weather_card::WeatherCard,
        shared::api::ApiError,
    };

    /// 测试环境：真实的天气卡片 + 假的网络请求。
    struct Fixture {
        window: AnyWindowHandle,
        weather: Entity<WeatherQuery>,
        /// 依次记录请求过天气的城市名
        requests: Arc<Mutex<Vec<String>>>,
        path: PathBuf,
    }

    fn sample_weather() -> Weather {
        Weather {
            observed_at: "14:30".into(),
            description: "晴".into(),
            temp: 20,
            feels_like: 20,
            temp_max: 25,
            temp_min: 15,
            pressure: 1010,
            humidity: 50,
            visibility_km: None,
            aqi: None,
            sunrise: "06:00".into(),
            sunset: "18:00".into(),
            timeline: vec![],
            daily: vec![],
        }
    }

    fn paris() -> City {
        City {
            name: "巴黎".into(),
            region: "法国".into(),
            latitude: 48.85,
            longitude: 2.35,
        }
    }

    fn setup(name: &str, cx: &mut TestAppContext) -> Fixture {
        // Tokio 在真实线程上运行，需要允许测试执行器等待它
        cx.executor().allow_parking();
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::shared::theme::init(cx);
            crate::shared::gpui_tokio::init(cx);
        });

        let path = std::env::temp_dir().join(format!("picker-{}-{name}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);

        let requests = Arc::new(Mutex::new(vec![]));
        let log = requests.clone();
        let weather = cx.new(|cx| {
            let mut query = WeatherQuery::new(Duration::from_secs(60), move |city: City| {
                log.lock().unwrap().push(city.name.to_string());
                Box::pin(async { Ok(sample_weather()) })
            });
            query.ensure_fresh(City::ho_chi_minh(), cx);
            query
        });
        let search = cx.new(|_| {
            CityQuery::new(Duration::from_secs(60), |name: String| {
                Box::pin(async move {
                    match name.as_str() {
                        "巴黎" => Ok(vec![paris()]),
                        "断网" => Err(ApiError::Network),
                        _ => Ok(vec![]),
                    }
                })
            })
        });

        let store = CityStore::new(&path);
        let query = weather.clone();
        let opening = cx.update(|cx| {
            gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
                let picker = cx.new(|cx| CityPicker::new(query.clone(), search, store, window, cx));
                cx.new(|cx| WeatherCard::new(query, picker, cx))
            })
        });
        let (window, _) = cx.foreground_executor().block_test(opening).unwrap();
        let fixture = Fixture {
            window,
            weather,
            requests,
            path,
        };
        fixture.settle(cx);
        fixture
    }

    impl Fixture {
        /// 在窗口中执行操作，然后等待异步任务完成。
        fn act(&self, cx: &mut TestAppContext, f: impl FnOnce(&mut Window, &mut gpui_kit::App)) {
            cx.update_window(self.window, |_, window, cx| f(window, cx))
                .unwrap();
            self.settle(cx);
        }

        fn settle(&self, cx: &mut TestAppContext) {
            // 假请求会立即完成，只需给 Tokio 线程一点时间把结果送回来
            for _ in 0..10 {
                cx.run_until_parked();
                std::thread::sleep(Duration::from_millis(5));
            }
            cx.update_window(self.window, |_, window, cx| window.render_frame(cx))
                .unwrap();
        }

        fn exists(&self, id: impl Into<gpui_kit::ElementId>, cx: &mut TestAppContext) -> bool {
            let id = id.into();
            cx.update_window(self.window, |_, window, _| window.try_find(id).is_some())
                .unwrap()
        }

        fn city(&self, cx: &mut TestAppContext) -> City {
            self.weather.read_with(cx, |q, _| q.key().cloned().unwrap())
        }

        fn requests(&self) -> Vec<String> {
            self.requests.lock().unwrap().clone()
        }
    }

    #[gpui_kit::test]
    fn choosing_a_preset_switches_and_saves(cx: &mut TestAppContext) {
        let f = setup("preset", cx);
        assert!(!f.exists("city-list", cx));

        f.act(cx, |w, cx| w.click("city-trigger", cx));
        assert!(f.exists("city-list", cx));

        // 常用城市的第 2 项是河内
        f.act(cx, |w, cx| w.click(("city-option", 1usize), cx));
        assert_eq!(f.city(cx).name.as_ref(), "河内");
        assert_eq!(f.requests(), ["胡志明市", "河内"]);
        assert!(!f.exists("city-list", cx), "选择后面板应关闭");
        // 相当于重启应用后读取
        assert_eq!(CityStore::new(&f.path).load(), Some(f.city(cx)));
    }

    #[gpui_kit::test]
    fn searching_and_pressing_enter_selects_the_result(cx: &mut TestAppContext) {
        let f = setup("search", cx);
        f.act(cx, |w, cx| w.click("city-trigger", cx));
        // 不点击搜索框，直接输入：打开面板后焦点应已在搜索框中
        f.act(cx, |w, cx| w.input("巴黎", cx));
        assert!(f.exists(("city-option", 0usize), cx));
        assert!(!f.exists(("city-option", 1usize), cx));

        f.act(cx, |w, cx| w.press("enter", cx));
        assert_eq!(f.city(cx), paris());

        // 再次打开时搜索框已清空，恢复为常用城市列表
        f.act(cx, |w, cx| w.click("city-trigger", cx));
        assert!(f.exists(("city-option", 1usize), cx));
    }

    #[gpui_kit::test]
    fn failed_search_shows_a_hint_and_keeps_the_city(cx: &mut TestAppContext) {
        let f = setup("failure", cx);
        f.act(cx, |w, cx| w.click("city-trigger", cx));
        f.act(cx, |w, cx| w.input("断网", cx));
        assert!(f.exists("city-hint", cx));
        // 没有候选城市时，回车不做任何事
        f.act(cx, |w, cx| w.press("enter", cx));
        assert_eq!(f.city(cx).name.as_ref(), "胡志明市");
        assert!(f.exists("city-list", cx));
    }

    #[gpui_kit::test]
    fn refresh_button_reloads_the_current_city(cx: &mut TestAppContext) {
        let f = setup("refresh", cx);
        f.act(cx, |w, cx| w.click("weather-refresh", cx));
        assert_eq!(f.requests(), ["胡志明市", "胡志明市"]);
    }
}
