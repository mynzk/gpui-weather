//! 城市选择器：显示当前城市，点击后弹出可搜索的城市列表。

use gpui_kit::component::{
    Sizable as _,
    button::{Button, ButtonCustomVariant, ButtonVariants as _},
    popover::Popover,
};
use gpui_kit::{
    AppContext as _, Context, Entity, Focusable as _, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::{
    features::{
        dashboard::backdrop::Backdrop,
        locations::{CityList, CityQuery, CitySelected},
    },
    repository::{city_repository::CityStore, weather_repository::WeatherQuery},
};

/// 城市选择器的状态。
pub struct CityPicker {
    /// 天气查询，它的 key 就是当前城市
    weather: Entity<WeatherQuery>,
    /// 弹出面板中的城市列表
    list: Entity<CityList>,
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
        let list = cx.new(|cx| CityList::new(weather.clone(), search, store, window, cx));

        cx.observe(&weather, |_, _, cx| cx.notify()).detach();
        // 选好城市后关闭面板
        cx.subscribe_in(&list, window, |this, _, _: &CitySelected, window, cx| {
            this.set_open(false, window, cx);
        })
        .detach();

        Self {
            weather,
            list,
            open: false,
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.open = open;
        if open {
            // 每次打开都从常用城市列表开始
            self.list.update(cx, |list, cx| list.reset(window, cx));
        }
        cx.notify();
    }
}

impl Render for CityPicker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.weather.read(cx);
        let name = query
            .key()
            .map_or_else(|| "选择城市".into(), |city| city.name.clone());
        // 按钮直接显示在天气卡片的背景上，文字颜色要与背景搭配
        let color = Backdrop::of(query.state().data()).text;
        let view = cx.weak_entity();

        Popover::new("city-popover")
            .open(self.open)
            .on_open_change(move |open, window, cx| {
                view.update(cx, |this, cx| this.set_open(*open, window, cx))
                    .ok();
            })
            // 打开后焦点直接进入搜索框
            .track_focus(&self.list.focus_handle(cx))
            .trigger(
                Button::new("city-trigger")
                    // `custom` 的前景色同时作用于文字和下拉箭头
                    .custom(ButtonCustomVariant::new(cx).foreground(color.into()))
                    .small()
                    .px_0()
                    .label(name)
                    .dropdown_caret(true),
            )
            .children(self.open.then(|| {
                div()
                    .id("city-panel")
                    .w(px(280.))
                    .max_h(px(340.))
                    .overflow_y_scroll()
                    .child(self.list.clone())
            }))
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
        domain::weather::{City, Weather},
        features::dashboard::weather_card::WeatherCard,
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
                Box::pin(async { Ok(Weather::sample()) })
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
