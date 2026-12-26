//! HTTP 客户端：对 `reqwest` 的简单封装。

use std::{sync::LazyLock, time::Duration};

use serde::de::DeserializeOwned;

use super::error::ApiError;

/// 所有 `ApiClient` 共用的底层客户端，请求超时为 10 秒。
///
/// `reqwest::Client` 内部维护连接池和 TLS 配置，官方建议只创建一个并复用；
/// 各个服务地址不同，但没有必要各自初始化一套。
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .expect("创建 reqwest 客户端失败")
});

/// 绑定到某个服务地址的 API 客户端。
#[derive(Clone)]
pub struct ApiClient {
    /// 服务的基础地址，末尾不带 `/`
    base_url: String,
}

impl ApiClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let mut base_url = base_url.into();
        base_url.truncate(base_url.trim_end_matches('/').len());
        Self { base_url }
    }

    /// 发送 GET 请求，并把响应解析为 `T`。`path` 应以 `/` 开头。
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ApiError> {
        let url = format!("{}{}", self.base_url, path);

        let res = HTTP.get(url).query(query).send().await?;

        // 非 2xx 状态码一律视为错误
        let status = res.status();
        if !status.is_success() {
            return Err(ApiError::Status(status.as_u16()));
        }

        // 先取原始字节再解析，便于区分网络错误和解析错误
        let bytes = res.bytes().await?;
        serde_json::from_slice(&bytes).map_err(|e| ApiError::Decode(e.to_string()))
    }
}
