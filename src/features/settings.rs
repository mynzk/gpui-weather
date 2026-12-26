//! 设置页面：外观，以及数据来源和存放位置的说明。

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, TestSupportExt as _, Window, div,
};

use crate::{
    repository::settings_repository::{Settings, SettingsStore},
    shared::{
        storage::data_dir,
        theme::{self, SchemeExt, ThemeChoice},
        ui::page::{card, page},
    },
};

/// 外观选项：(选项, 元素 id, 显示名称)。
const THEMES: [(ThemeChoice, &str, &str); 3] = [
    (ThemeChoice::Light, "theme-light", "浅色"),
    (ThemeChoice::Dark, "theme-dark", "深色"),
    (ThemeChoice::System, "theme-system", "跟随系统"),
];

pub struct SettingsView {
    store: SettingsStore,
    /// 最近一次保存失败的原因
    error: Option<SharedString>,
}

impl SettingsView {
    pub fn new(store: SettingsStore) -> Self {
        Self { store, error: None }
    }

    /// 切换外观并保存。保存失败时本次仍然生效，只提示下次启动会恢复原样。
    fn choose_theme(&mut self, choice: ThemeChoice, cx: &mut Context<Self>) {
        theme::apply(choice, cx);
        self.error = self
            .store
            .save(&Settings { theme: choice })
            .err()
            .map(|e| format!("设置没有保存，下次启动时会恢复原样：{e}").into());
        cx.notify();
    }
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = cx.scheme();
        let current = theme::choice(cx);

        let options = THEMES.map(|(choice, id, name)| {
            let active = choice == current;
            let (bg, hover_bg, fg) = if active {
                (s.selected_bg, s.selected_bg, s.selected_text)
            } else {
                (s.surface, s.surface_hover, s.text)
            };
            div()
                .id(id)
                .test_support()
                .px_4()
                .py_2()
                .rounded_2xl()
                .border_1()
                .border_color(s.card_border)
                .bg(bg)
                .text_sm()
                .text_color(fg)
                .cursor_pointer()
                .hover(move |style| style.bg(hover_bg))
                .child(name)
                .on_click(cx.listener(move |this, _, _, cx| this.choose_theme(choice, cx)))
        });

        let title = |text: &'static str| {
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(s.text)
                .child(text)
        };
        let line = |text: String| div().text_sm().text_color(s.text_muted).child(text);

        page("settings-page", "设置", "修改后立即生效", cx)
            .child(
                card(cx)
                    .gap_3()
                    .child(title("外观"))
                    .child(div().flex().flex_wrap().gap_2().children(options))
                    .children(
                        self.error
                            .clone()
                            .map(|error| div().text_sm().text_color(s.error).child(error)),
                    ),
            )
            .child(
                card(cx)
                    .gap_2()
                    .child(title("数据"))
                    .child(line("天气数据由 Open-Meteo.com 提供".to_string()))
                    .child(line(format!("笔记和设置保存在 {}", data_dir().display()))),
            )
    }
}
