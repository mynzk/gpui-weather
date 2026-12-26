//! `Query<K, T>`：面向 GPUI 的「迷你 react-query」。
//! 一个 Entity 持有：loader、当前 key、`Load<T>`、加载时间，以及正在运行的 Task。
//! 每个新 API 只需 `Query::new(ttl, loader)`，不必重写 store。

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui_kit::{Context, Task};

use crate::shared::gpui_tokio::Tokio;

use super::{BoxFuture, error::ApiError, load::Load};

/// 加载函数：传入 key，返回异步结果。
pub type Loader<K, T> = Arc<dyn Fn(K) -> BoxFuture<Result<T, ApiError>> + Send + Sync>;

/// 带缓存的查询，`K` 为查询参数，`T` 为结果类型。
pub struct Query<K, T> {
    loader: Loader<K, T>,
    /// 缓存有效期
    ttl: Duration,
    /// 当前查询的 key
    key: Option<K>,
    /// 当前加载状态
    state: Load<T>,
    /// 最近一次成功加载的时间
    fetched_at: Option<Instant>,
    /// 把任务存在字段里：赋新任务会 DROP 旧任务，而 drop GPUI 任务
    /// 会一并取消底层的 tokio 任务。旧响应永远不会覆盖新响应。
    task: Option<Task<()>>,
}

impl<K, T> Query<K, T>
where
    K: Clone + PartialEq + 'static,
    T: Send + 'static,
{
    /// 创建查询，此时不会发起请求。
    pub fn new(
        ttl: Duration,
        loader: impl Fn(K) -> BoxFuture<Result<T, ApiError>> + Send + Sync + 'static,
    ) -> Self {
        Self {
            loader: Arc::new(loader),
            ttl,
            key: None,
            state: Load::Idle,
            fetched_at: None,
            task: None,
        }
    }

    /// 当前加载状态，供视图渲染。
    pub fn state(&self) -> &Load<T> {
        &self.state
    }

    /// 当前查询的 key，尚未查询过时为 `None`。
    pub fn key(&self) -> Option<&K> {
        self.key.as_ref()
    }

    /// 打开界面或切换 key 时调用。数据仍新鲜，或正在加载同一个 key 时跳过。
    pub fn ensure_fresh(&mut self, key: K, cx: &mut Context<Self>) {
        let same_key = self.key.as_ref() == Some(&key);
        let fresh = self.fetched_at.is_some_and(|t| t.elapsed() < self.ttl);

        if same_key && fresh && matches!(self.state, Load::Ready(_)) {
            return;
        }
        if same_key && self.state.is_loading() {
            return;
        }
        self.fetch(key, cx);
    }

    /// 数据过期或上次失败时，重新加载当前 key；供定时任务调用。
    pub fn refresh_if_stale(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.key.clone() {
            self.ensure_fresh(key, cx);
        }
    }

    /// 用户主动刷新（「重试」按钮、下拉刷新）。
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.key.clone() {
            self.fetch(key, cx);
        }
    }

    /// 真正发起请求，并在完成后更新状态。
    fn fetch(&mut self, key: K, cx: &mut Context<Self>) {
        // 把现有数据从旧状态中取出来继续显示，不克隆（天气里有一百多天的逐日数据）。
        // 切换 key 后，旧数据属于另一个 key，不能当作 stale 使用。
        let key_changed = self.key.as_ref() != Some(&key);
        let previous = std::mem::replace(&mut self.state, Load::Idle).into_data();
        let stale = if key_changed { None } else { previous };

        self.key = Some(key.clone());
        self.state = Load::Loading { stale };
        cx.notify();

        // 请求在 Tokio 上执行（reqwest 依赖 Tokio），结果回到 GPUI 中更新状态
        let job = Tokio::spawn(cx, (self.loader)(key));

        self.task = Some(cx.spawn(async move |this, cx| {
            let result = match job.await {
                Ok(r) => r,
                // 任务崩溃必须报告为失败，否则会永远停在「加载中」，也无法重试
                Err(e) if e.is_panic() => Err(ApiError::Internal),
                Err(_) => Err(ApiError::Cancelled),
            };
            this.update(cx, |this, cx| {
                match result {
                    Ok(value) => {
                        this.state = Load::Ready(value);
                        this.fetched_at = Some(Instant::now());
                    }
                    // 已取消：保持现状，不显示错误
                    Err(ApiError::Cancelled) => return,
                    Err(error) => {
                        // 失败时保留旧数据，界面可以继续显示
                        let stale = std::mem::replace(&mut this.state, Load::Idle).into_data();
                        this.state = Load::Failed { error, stale };
                    }
                }
                cx.notify();
            })
            .ok();
        }));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use gpui_kit::{AppContext as _, TestAppContext};

    use super::*;

    /// 等待 Tokio 线程把结果送回来。
    fn settle(cx: &mut TestAppContext) {
        for _ in 0..10 {
            cx.run_until_parked();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn init(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        cx.update(crate::shared::gpui_tokio::init);
    }

    #[gpui_kit::test]
    fn panicking_loader_fails_and_can_be_retried(cx: &mut TestAppContext) {
        init(cx);
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let query = cx.new(|_| {
            Query::new(Duration::from_secs(60), move |key: u32| {
                let first = counter.fetch_add(1, Ordering::SeqCst) == 0;
                Box::pin(async move {
                    assert!(!first, "模拟加载任务崩溃");
                    Ok(key)
                })
            })
        });

        query.update(cx, |q, cx| q.ensure_fresh(7, cx));
        settle(cx);
        query.read_with(cx, |q, _| {
            assert!(matches!(q.state().error(), Some(ApiError::Internal)));
        });

        query.update(cx, |q, cx| q.refresh_if_stale(cx));
        settle(cx);
        query.read_with(cx, |q, _| assert_eq!(q.state().data(), Some(&7)));
    }

    /// 结果类型不要求 `Clone`：旧数据在状态之间转移，而不是复制。
    #[derive(Debug, PartialEq)]
    struct NotClone(u32);

    #[gpui_kit::test]
    fn failed_refresh_keeps_old_data_until_the_key_changes(cx: &mut TestAppContext) {
        init(cx);
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let query = cx.new(|_| {
            Query::new(Duration::from_secs(60), move |key: u32| {
                let first = counter.fetch_add(1, Ordering::SeqCst) == 0;
                Box::pin(async move {
                    if first {
                        Ok(NotClone(key))
                    } else {
                        Err(ApiError::Network)
                    }
                })
            })
        });

        query.update(cx, |q, cx| q.ensure_fresh(7, cx));
        settle(cx);
        query.read_with(cx, |q, _| assert_eq!(q.state().data(), Some(&NotClone(7))));

        // 刷新期间和刷新失败后，仍然显示上一次的数据
        query.update(cx, |q, cx| {
            q.refresh(cx);
            assert!(q.state().is_loading());
            assert_eq!(q.state().data(), Some(&NotClone(7)));
        });
        settle(cx);
        query.read_with(cx, |q, _| {
            assert!(matches!(q.state().error(), Some(ApiError::Network)));
            assert_eq!(q.state().data(), Some(&NotClone(7)));
        });

        // 换了 key，旧数据不再适用
        query.update(cx, |q, cx| {
            q.ensure_fresh(8, cx);
            assert_eq!(q.state().data(), None);
        });
    }

    #[gpui_kit::test]
    fn refresh_if_stale_respects_ttl(cx: &mut TestAppContext) {
        init(cx);
        // (有效期, 预期的请求次数)
        for (ttl, expected) in [(Duration::from_secs(60), 1), (Duration::ZERO, 2)] {
            let calls = Arc::new(AtomicUsize::new(0));
            let counter = calls.clone();
            let query = cx.new(|_| {
                Query::new(ttl, move |key: u32| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Box::pin(async move { Ok(key) })
                })
            });
            // 还没有查询过任何 key 时什么也不做
            query.update(cx, |q, cx| q.refresh_if_stale(cx));
            assert_eq!(calls.load(Ordering::SeqCst), 0);

            query.update(cx, |q, cx| q.ensure_fresh(1, cx));
            settle(cx);
            query.update(cx, |q, cx| q.refresh_if_stale(cx));
            settle(cx);
            assert_eq!(calls.load(Ordering::SeqCst), expected);
        }
    }
}
