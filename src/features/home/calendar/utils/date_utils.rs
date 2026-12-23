//! 本地存储。模型只认识 `CalendarStore` trait，不关心文件或 JSON。
//! 将来想换成 SQLite，只需新写一个实现。

use std::{fs, io, path::PathBuf, sync::Mutex};

use crate::{domain::calendar::CalendarData, shared::storage::write_atomic};

/// 存储层的错误，文案会直接显示给用户。
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("无法读写数据：{0}")]
    Io(#[from] io::Error),
    #[error("无法编码数据：{0}")]
    Encode(serde_json::Error),
    /// JSON 文件损坏。已改名保留以免丢失数据，应用以空日历启动。
    #[error("数据文件已损坏，已备份到 {backup}")]
    Corrupt { backup: String },
}

/// 日历数据的存储接口。
pub trait CalendarStore: Send + Sync + 'static {
    /// 读取全部数据。
    fn load(&self) -> Result<CalendarData, StoreError>;
    /// 保存全部数据。
    fn save(&self, data: &CalendarData) -> Result<(), StoreError>;
}

// ───────────── JSON 文件 ─────────────

/// 把数据保存为单个 JSON 文件。
pub struct JsonFileStore {
    path: PathBuf,
}

impl JsonFileStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// 损坏文件的备份路径。已有备份时依次加上编号，不覆盖之前的备份。
    fn backup_path(&self) -> PathBuf {
        let mut backup = self.path.with_extension("json.corrupt");
        let mut n = 1;
        while backup.exists() {
            backup = self.path.with_extension(format!("json.corrupt.{n}"));
            n += 1;
        }
        backup
    }
}

impl CalendarStore for JsonFileStore {
    fn load(&self) -> Result<CalendarData, StoreError> {
        // 按字节读取：编码损坏（不是合法 UTF-8）的文件也交给下面的解析步骤判断并备份
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            // 首次运行：文件不存在是正常情况
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(CalendarData::default()),
            Err(e) => return Err(e.into()),
        };

        match serde_json::from_slice::<CalendarData>(&bytes) {
            Ok(data) => Ok(data),
            Err(_) => {
                // 解析失败：改名备份原文件，而不是覆盖它
                let backup = self.backup_path();
                fs::rename(&self.path, &backup)?;
                Err(StoreError::Corrupt {
                    backup: backup.display().to_string(),
                })
            }
        }
    }

    fn save(&self, data: &CalendarData) -> Result<(), StoreError> {
        let json = serde_json::to_string_pretty(data).map_err(StoreError::Encode)?;
        write_atomic(&self.path, json)?;
        Ok(())
    }
}

// ───────────── 内存存储：用于测试和预览 ─────────────

/// 只保存在内存中，程序退出后数据即丢失。
#[derive(Default)]
pub struct MemoryStore {
    data: Mutex<CalendarData>,
}

impl CalendarStore for MemoryStore {
    fn load(&self) -> Result<CalendarData, StoreError> {
        Ok(self.data.lock().unwrap().clone())
    }
    fn save(&self, data: &CalendarData) -> Result<(), StoreError> {
        *self.data.lock().unwrap() = data.clone();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::calendar::Mark;
    use jiff::civil::date;

    /// 为每个测试生成独立的临时路径，并清理上次的残留。
    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cal-test-{}-{}", std::process::id(), name));
        let _ = fs::remove_dir_all(&dir);
        dir.join("nested").join("calendar.json")
    }

    #[test]
    fn missing_file_loads_empty() {
        let store = JsonFileStore::new(temp_path("missing"));
        assert_eq!(store.load().unwrap(), CalendarData::default());
    }

    #[test]
    fn save_creates_dirs_and_roundtrips() {
        let path = temp_path("roundtrip");
        let store = JsonFileStore::new(&path);

        let mut data = CalendarData::default();
        let day = date(2026, 12, 2);
        data.set_mark(day, Some(Mark::Circle));
        data.set_note(day, "约了喝咖啡");

        store.save(&data).unwrap();
        assert!(path.exists());
        assert!(!path.with_extension("json.tmp").exists()); // 临时文件已被改名
        assert_eq!(store.load().unwrap(), data);
    }

    #[test]
    fn corrupt_file_is_backed_up_not_destroyed() {
        let path = temp_path("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ 不是 json").unwrap();

        let store = JsonFileStore::new(&path);
        let err = store.load().unwrap_err();
        assert!(matches!(err, StoreError::Corrupt { .. }));

        let backup = path.with_extension("json.corrupt");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{ 不是 json");
        assert!(!path.exists());

        // 再次损坏（这次是非法 UTF-8）：同样备份，且不覆盖上一份备份
        fs::write(&path, [0xFF, 0xFE]).unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt { .. })));
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{ 不是 json");
        let second = path.with_extension("json.corrupt.1");
        assert_eq!(fs::read(second).unwrap(), [0xFF, 0xFE]);
    }
}
