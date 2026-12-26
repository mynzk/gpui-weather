//! tokio <-> GPUI 的桥接，取自 Zed 的 `gpui_tokio`，只保留本应用用到的部分：
//! 自行实现 `defer`（代替 `util::defer`），并去掉了 `spawn_result`、
//! `init_from_handle` 和 `handle`。如果 `gpui_kit` 没有重新导出下面这些名称，
//! 把 `gpui_kit` 改成 `gpui` 即可。

use std::future::Future;

use gpui_kit::{App, AppContext, Global, Task};

pub use tokio::task::JoinError;

/// 新建一个带 2 个工作线程的 Tokio 运行时，并用它初始化桥接。
pub fn init(cx: &mut App) {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        // 现在同时存在两个执行器，因此尽量减少资源占用
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("初始化 Tokio 失败");

    cx.set_global(GlobalTokio(runtime));
}

/// 存放在 GPUI 全局状态中的运行时。
struct GlobalTokio(tokio::runtime::Runtime);

impl Global for GlobalTokio {}

/// 被 drop 时执行闭包。代替 Zed 的 `util::defer`。
struct Defer<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Drop for Defer<F> {
    fn drop(&mut self) {
        if let Some(f) = self.0.take() {
            f();
        }
    }
}

/// 创建一个在离开作用域时执行 `f` 的守卫。
fn defer<F: FnOnce()>(f: F) -> Defer<F> {
    Defer(Some(f))
}

/// 对外的调用入口。
pub struct Tokio {}

impl Tokio {
    /// 在 Tokio 线程池上运行指定的 future，并通过 GPUI 任务返回结果。
    /// 注意：GPUI 任务被 drop 时，对应的 Tokio 任务也会被取消。
    pub fn spawn<C, Fut, R>(cx: &C, f: Fut) -> Task<Result<R, JoinError>>
    where
        C: AppContext,
        Fut: Future<Output = R> + Send + 'static,
        R: Send + 'static,
    {
        cx.read_global(|tokio: &GlobalTokio, cx| {
            let join_handle = tokio.0.spawn(f);
            let abort_handle = join_handle.abort_handle();
            // GPUI 任务被提前 drop 时，守卫随之 drop，从而中止 Tokio 任务
            let cancel = defer(move || {
                abort_handle.abort();
            });
            cx.background_spawn(async move {
                let result = join_handle.await;
                drop(cancel);
                result
            })
        })
    }
}
