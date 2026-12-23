//! 窗口的根视图。

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window,
    div,
};

use super::scaffold::Scaffold;

/// 根视图，只负责承载应用外壳 `Scaffold`。
pub struct BootstrapView {
    scaffold: Entity<Scaffold>,
}

impl BootstrapView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let scaffold = cx.new(|cx| Scaffold::new(window, cx));
        Self { scaffold }
    }
}

impl Render for BootstrapView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.scaffold.clone())
    }
}
