//! 本地文件的通用读写工具。

use std::{
    fs, io,
    marker::PhantomData,
    path::{Path, PathBuf},
};

use serde::{Serialize, de::DeserializeOwned};

/// 保存本地数据的目录：系统的用户数据目录；取不到时退回临时目录。
pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("gpui-weather")
}

/// 写入文件，必要时创建上级目录。
///
/// 先写临时文件再改名：避免写到一半中断时损坏原文件。
pub fn write_atomic(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, contents)?;
    fs::rename(&tmp, path)
}

/// 把一个值保存为 JSON 文件，用于丢失了也无妨的偏好（所选城市、设置）。
/// 不能丢的数据（日历笔记）使用会备份损坏文件的 `JsonFileStore`。
pub struct JsonStore<T> {
    path: PathBuf,
    value: PhantomData<fn() -> T>,
}

impl<T: Serialize + DeserializeOwned> JsonStore<T> {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            value: PhantomData,
        }
    }

    /// 读取保存的值。文件不存在或无法解析时返回 `None`，由调用方使用默认值。
    pub fn load(&self) -> Option<T> {
        let text = fs::read_to_string(&self.path).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// 保存，覆盖上一次的值。
    pub fn save(&self, value: &T) -> io::Result<()> {
        write_atomic(&self.path, serde_json::to_string_pretty(value)?)
    }
}
