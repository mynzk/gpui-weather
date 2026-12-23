//! 应用配置：从环境变量或 `.env` 文件读取。

use std::env;

/// 应用运行所需的配置项。
pub struct AppConfig {
    /// NASA API 的密钥，对应环境变量 `NASA_API_KEY`。
    pub nasa_api_key: String,
}

impl AppConfig {
    /// 从环境变量构造配置；缺少 `NASA_API_KEY` 时会 panic。
    pub fn from_env() -> Self {
        // 尝试加载 .env 文件，文件不存在也不算错误
        dotenvy::dotenv().ok();

        Self {
            nasa_api_key: env::var("NASA_API_KEY").expect("缺少环境变量 NASA_API_KEY"),
        }
    }
}
