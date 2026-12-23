//! 应用外壳：左侧导航栏 + 右侧当前页面。

use gpui_kit::component::*;
use gpui_kit::*;

use super::nav_rail::{NavRail, Page};
use crate::features::dashboard::DashboardView;

/// 应用外壳，记录当前页面。
pub struct Scaffold {
    /// 当前显示的页面
    page: Page,
    /// 仪表盘视图；长期持有，切换页面后状态不会丢失
    dashboard: Entity<DashboardView>,
}

impl Scaffold {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            page: Page::Dashboard,
            dashboard: cx.new(|cx| DashboardView::new(window, cx)),
        }
    }
    /// 根据当前页面返回对应内容；除仪表盘外都还是占位文字。
    fn current_page(&self) -> AnyElement {
        match self.page {
            Page::Dashboard => self.dashboard.clone().into_any_element(),
            Page::Hourly => div().child("逐小时视图").into_any_element(),
            Page::Daily => div().child("逐日视图").into_any_element(),
            Page::Locations => div().child("地点视图").into_any_element(),
            Page::Settings => div().child("设置视图").into_any_element(),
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
                view.update(cx, |this, cx| {
                    if this.page != page {
                        this.page = page;
                        cx.notify();
                    }
                })
                .ok();
            }))
            .child(div().flex_1().h_full().child(self.current_page()))
    }
}
