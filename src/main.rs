//! 应用入口：初始化组件库、主题和 Tokio 运行时，然后打开主窗口。

// 各层模块：静态资源、领域模型、功能页面、数据仓库、共享基础设施
mod assets;
mod domain;
mod features;
mod repository;
mod shared;

use gpui_kit::{AppContext, QuitMode, WindowOptions, px, size};

use crate::{
    repository::settings_repository::settings_store, shared::ui::bootstrap_view::BootstrapView,
};

fn main() {
    gpui_kit::application()
        // 注册静态资源（图标、图片）的加载来源
        .with_assets(assets::AppAssets)
        // macOS 默认关闭窗口后进程仍保留，但本应用只有一个窗口且无法重新打开，因此直接退出
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            // 以下初始化必须在创建窗口之前完成：组件库 -> 主题 -> Tokio 运行时
            gpui_kit::init(cx);
            shared::theme::init(cx);
            // 恢复上次选择的外观，必须在窗口出现之前，否则会先闪一下默认配色
            let settings = settings_store().load().unwrap_or_default();
            shared::theme::apply(settings.theme, cx);
            shared::gpui_tokio::init(cx);

            // 打开主窗口，根视图为 BootstrapView
            let options = WindowOptions {
                // 再窄就放不下固定宽度的日历和天气卡片了
                window_min_size: Some(size(px(1000.), px(640.))),
                ..Default::default()
            };
            let window = gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| BootstrapView::new(window, cx))
            });
            // 窗口是异步打开的；失败时必须退出，否则会留下一个没有窗口的进程
            cx.spawn(async move |cx| {
                if let Err(error) = window.await {
                    eprintln!("打开窗口失败：{error:#}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}
