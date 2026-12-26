//! 应用设置：在本地保存用户的偏好。

use serde::{Deserialize, Serialize};

use crate::shared::{
    storage::{JsonStore, data_dir},
    theme::ThemeChoice,
};

/// 用户的偏好设置。缺少的字段使用默认值，因此以后增加字段时仍能读取旧文件。
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 外观
    pub theme: ThemeChoice,
}

/// 设置的本地存储。
pub type SettingsStore = JsonStore<Settings>;

/// 默认位置的设置文件。
pub fn settings_store() -> SettingsStore {
    SettingsStore::new(data_dir().join("settings.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_format_is_stable_and_tolerates_missing_fields() {
        let dark = Settings {
            theme: ThemeChoice::Dark,
        };
        let json = serde_json::to_string(&dark).unwrap();
        assert_eq!(json, r#"{"theme":"dark"}"#);
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), dark);
        assert_eq!(
            serde_json::from_str::<Settings>("{}").unwrap(),
            Settings::default()
        );
    }
}
