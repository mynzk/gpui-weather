//! 左侧导航栏。

use std::rc::Rc;

use gpui_kit::component::{tooltip::Tooltip, *};
use gpui_kit::*;

use crate::shared::theme::{ColorScheme, SchemeExt};

/// 应用的所有页面。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Hourly,
    Daily,
    Locations,
    Settings,
}

impl Page {
    /// 显示在导航栏上半部分的页面；设置页单独放在底部。
    pub const MAIN: [Page; 4] = [Page::Dashboard, Page::Hourly, Page::Daily, Page::Locations];

    /// 导航项的唯一元素 id。
    pub fn key(self) -> &'static str {
        match self {
            Page::Dashboard => "nav-dashboard",
            Page::Hourly => "nav-hourly",
            Page::Daily => "nav-daily",
            Page::Locations => "nav-locations",
            Page::Settings => "nav-settings",
        }
    }

    /// 页面的显示名称。
    pub fn title(self) -> &'static str {
        match self {
            Page::Dashboard => "总览",
            Page::Hourly => "逐小时",
            Page::Daily => "逐日",
            Page::Locations => "地点",
            Page::Settings => "设置",
        }
    }
}

/// 页面对应图标的资源路径。
fn icon_for(page: Page) -> &'static str {
    match page {
        Page::Dashboard => "icons/layout-dashboard.svg",
        Page::Hourly => "icons/clock.svg",
        Page::Daily => "icons/calendar.svg",
        Page::Locations => "icons/map-pin.svg",
        Page::Settings => "icons/settings.svg",
    }
}

/// 选中页面时的回调；用 `Rc` 以便多个导航项共享。
type OnSelect = Rc<dyn Fn(Page, &mut Window, &mut App)>;

/// 导航栏组件。
#[derive(IntoElement)]
pub struct NavRail {
    /// 当前页面
    active: Page,
    on_select: OnSelect,
}

impl NavRail {
    /// 创建导航栏，点击导航项时调用 `on_select`。
    pub fn new(active: Page, on_select: impl Fn(Page, &mut Window, &mut App) + 'static) -> Self {
        Self {
            active,
            on_select: Rc::new(on_select),
        }
    }
}

impl RenderOnce for NavRail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let s = cx.scheme();
        let item = |page: Page| nav_item(page, page == self.active, &s, self.on_select.clone());

        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_shrink_0()
            .w_24()
            .h_full()
            .py_4()
            .gap_6()
            .bg(s.surface)
            .border_r_1()
            .border_color(s.outline_variant)
            .child(brand(&s))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .children(Page::MAIN.into_iter().map(&item)),
            )
            // 弹性占位，把设置项推到底部
            .child(div().flex_1())
            .child(item(Page::Settings))
    }
}

/// 顶部的品牌图标与名称。
fn brand(s: &ColorScheme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(56.))
                .rounded_2xl()
                .bg(s.apricot_accent.opacity(0.15))
                .text_color(s.primary)
                .child(Icon::new(IconName::Sun).size_6()),
        )
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(s.on_surface)
                .child("晴历"),
        )
}

/// 单个导航项，`active` 表示是否为当前页面。
fn nav_item(page: Page, active: bool, s: &ColorScheme, on_select: OnSelect) -> AnyElement {
    let base = div()
        .id(page.key())
        .test_support()
        .flex()
        .items_center()
        .justify_center()
        .size(px(56.))
        .rounded_2xl()
        .cursor_pointer()
        .on_click(move |_, window, cx| on_select(page, window, cx))
        .tooltip(move |window, cx| Tooltip::new(page.title()).build(window, cx))
        .child(Icon::empty().path(icon_for(page)).size_5());

    // 当前页高亮显示，其余项只有悬停效果
    if active {
        base.text_color(s.navy_surface)
            .bg(s.apricot_accent)
            .shadow_md()
            .into_any_element()
    } else {
        let hover_bg = s.surface_container;
        base.text_color(s.on_surface_variant)
            .hover(move |style| style.bg(hover_bg))
            .into_any_element()
    }
}
