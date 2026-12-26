//! 静态资源加载：优先使用项目自带的文件，其次是额外选用的图标，最后回退到 gpui_kit 内置资源。

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets::icon_assets};
use rust_embed::RustEmbed;

/// 通过 `rust_embed` 嵌入的 `src/assets` 目录。
#[derive(RustEmbed)]
#[folder = "src/assets"]
struct LocalFiles;

// gpui_kit 默认只打包组件自身用到的图标，天气相关的图标需要在这里声明，
// 否则加载不到，界面上会是空白。
icon_assets!(
    WeatherIcons,
    [
        Cloud,
        CloudDrizzle,
        CloudFog,
        CloudHail,
        CloudLightning,
        CloudMoon,
        CloudRain,
        CloudRainWind,
        CloudSnow,
        CloudSun,
        Clock,
        MapPin,
        Wind,
    ]
);

/// 应用的资源来源，在 `main` 中注册给 GPUI。
pub struct AppAssets;

impl AssetSource for AppAssets {
    /// 按路径读取资源，本地文件优先。
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(file) = LocalFiles::get(path) {
            return Ok(Some(file.data));
        }
        if let Some(icon) = WeatherIcons.load(path)? {
            return Ok(Some(icon));
        }
        gpui_kit::assets::Assets.load(path)
    }

    /// 列出指定前缀下的所有资源（内置资源 + 天气图标 + 本地文件）。
    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut items = gpui_kit::assets::Assets.list(path)?;
        items.extend(WeatherIcons.list(path)?);
        items.extend(
            LocalFiles::iter()
                .filter(|p| p.starts_with(path))
                .map(|p| SharedString::from(p.to_string())),
        );
        Ok(items)
    }
}
