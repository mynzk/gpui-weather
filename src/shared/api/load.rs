//! 异步数据的加载状态。

use super::error::ApiError;

/// 数据的加载状态。`stale` 是上一次成功的旧数据，加载中或失败时仍可继续显示。
#[derive(Clone)]
pub enum Load<T> {
    /// 尚未开始加载
    Idle,
    /// 加载中
    Loading { stale: Option<T> },
    /// 加载成功
    Ready(T),
    /// 加载失败
    Failed { error: ApiError, stale: Option<T> },
}

impl<T> Load<T> {
    /// 取出可显示的数据，包括旧数据。
    pub fn data(&self) -> Option<&T> {
        match self {
            Load::Ready(v) => Some(v),
            Load::Loading { stale } | Load::Failed { stale, .. } => stale.as_ref(),
            Load::Idle => None,
        }
    }
    /// 取走可显示的数据，包括旧数据。状态切换时用它转移数据，不必克隆。
    pub fn into_data(self) -> Option<T> {
        match self {
            Load::Ready(v) => Some(v),
            Load::Loading { stale } | Load::Failed { stale, .. } => stale,
            Load::Idle => None,
        }
    }
    /// 没有数据可显示时的说明：失败原因，或「正在加载」。
    pub fn status_text(&self) -> String {
        match self.error() {
            Some(error) => error.to_string(),
            None => "正在获取天气…".to_string(),
        }
    }
    /// 是否正在加载。
    pub fn is_loading(&self) -> bool {
        matches!(self, Load::Loading { .. })
    }
    /// 失败时返回错误，其余状态返回 `None`。
    pub fn error(&self) -> Option<&ApiError> {
        match self {
            Load::Failed { error, .. } => Some(error),
            _ => None,
        }
    }
}
