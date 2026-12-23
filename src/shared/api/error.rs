//! API 层的统一错误类型。

/// API 请求统一使用的错误类型。
/// 需要 `Clone`，因为它存放在 UI 状态（`Load::Failed`）中，渲染时会被复制出来。
#[derive(Debug, Clone, thiserror::Error)]
pub enum ApiError {
    #[error("没有网络连接")]
    Network,
    #[error("请求超时")]
    Timeout,
    /// 所有非 2xx 的 HTTP 状态码（404、429、500 等）。需要区分时按数值匹配。
    #[error("服务器返回错误（{0}）")]
    Status(u16),
    /// 详细信息仅用于调试，用户只会看到通用提示。
    #[error("无法解析返回的数据")]
    Decode(String),
    /// 任务被取消（切换 key / 视图关闭）。`Query` 会忽略它，不显示错误。
    #[error("已取消")]
    Cancelled,
    /// 加载任务自身崩溃（panic），属于程序缺陷。
    #[error("程序内部错误")]
    Internal,
}

impl From<reqwest::Error> for ApiError {
    fn from(e: reqwest::Error) -> Self {
        // 超时和解析错误单独区分，其余都归为网络错误
        if e.is_timeout() {
            ApiError::Timeout
        } else if e.is_decode() {
            ApiError::Decode(e.to_string())
        } else {
            ApiError::Network
        }
    }
}
