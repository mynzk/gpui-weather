//! API 层：HTTP 客户端、统一错误、加载状态与查询缓存。

pub mod client;
pub mod error;
pub mod load;
pub mod query;

pub use client::ApiClient;
pub use error::ApiError;
pub use query::Query;

/// 代替 `futures::future::BoxFuture`，少引入一个依赖。
pub type BoxFuture<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'static>>;
