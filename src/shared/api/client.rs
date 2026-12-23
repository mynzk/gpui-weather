//! HTTP 客户端：对 `reqwest` 的简单封装。

use std::time::Duration;

use serde::de::DeserializeOwned;

use super::error::ApiError;

/// 绑定到某个服务地址的 API 客户端。
#[derive(Clone)]
pub struct ApiClient {
    /// 底层客户端，内部复用连接，克隆成本很低
    http: reqwest::Client,
    /// 服务的基础地址
    base_url: String,
}

impl ApiClient {
    /// 创建客户端，请求超时为 10 秒。
    pub fn new(base_url: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("创建 reqwest 客户端失败");
        Self {
            http,
            base_url: base_url.into(),
        }
    }

    /// 发送 GET 请求，并把响应解析为 `T`。`path` 应以 `/` 开头。
    pub async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, ApiError> {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), path);

        let res = self.http.get(url).query(query).send().await?;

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
