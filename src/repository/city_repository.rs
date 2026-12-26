//! 城市仓库：按名称搜索城市，以及在本地保存上次选择的城市。

use serde::Deserialize;

use crate::{
    domain::weather::City,
    shared::{
        api::{ApiClient, ApiError},
        storage::JsonStore,
    },
};

/// 城市搜索，使用 Open-Meteo 的地名接口。
/// 文档：<https://open-meteo.com/en/docs/geocoding-api>
#[derive(Clone)]
pub struct CityRepository {
    geocoding: ApiClient,
}

impl CityRepository {
    pub fn new() -> Self {
        Self {
            geocoding: ApiClient::new("https://geocoding-api.open-meteo.com"),
        }
    }

    /// 按名称搜索城市，没有匹配时返回空列表。
    pub async fn search(&self, name: String) -> Result<Vec<City>, ApiError> {
        let query = [
            ("name", name),
            ("count", "10".to_string()),
            ("language", "zh".to_string()),
        ];
        let dto: SearchDto = self.geocoding.get_json("/v1/search", &query).await?;
        Ok(dto.into_cities())
    }
}

/// 搜索结果。没有匹配时，接口会直接省略 `results` 字段。
#[derive(Deserialize)]
struct SearchDto {
    #[serde(default)]
    results: Vec<PlaceDto>,
}

#[derive(Deserialize)]
struct PlaceDto {
    name: String,
    latitude: f64,
    longitude: f64,
    country: Option<String>,
    /// 一级行政区（省、州等）
    admin1: Option<String>,
    /// GeoNames 的地点类型，`PPL` 开头的是城镇
    feature_code: Option<String>,
}

impl SearchDto {
    fn into_cities(self) -> Vec<City> {
        self.results
            .into_iter()
            // 只保留城镇，去掉机场、山脉等
            .filter(|p| {
                p.feature_code
                    .as_deref()
                    .is_some_and(|c| c.starts_with("PPL"))
            })
            .map(|p| {
                // 如「中国 · 广东」，用来区分同名城市
                let region: Vec<String> = [p.country, p.admin1].into_iter().flatten().collect();
                City {
                    name: p.name.into(),
                    region: region.join(" · ").into(),
                    latitude: p.latitude,
                    longitude: p.longitude,
                }
            })
            .collect()
    }
}

/// 把当前城市保存在本地，下次启动时恢复。
pub type CityStore = JsonStore<City>;

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn search_keeps_only_towns_and_builds_region() {
        let dto: SearchDto = serde_json::from_value(serde_json::json!({ "results": [
            { "name": "河內市", "latitude": 21.0245, "longitude": 105.84117,
              "country": "越南", "admin1": "Hanoi", "feature_code": "PPLC" },
            { "name": "Hanoi / Gialam", "latitude": 21.04, "longitude": 105.88,
              "country": "越南", "admin1": "Hanoi", "feature_code": "AIRP" },
            { "name": "某地", "latitude": 1.0, "longitude": 2.0, "feature_code": "PPL" }
        ]}))
        .unwrap();
        let cities = dto.into_cities();
        assert_eq!(cities.len(), 2);
        assert_eq!(cities[0].region.as_ref(), "越南 · Hanoi");
        assert_eq!(cities[1].region.as_ref(), "");
    }

    #[test]
    fn no_match_is_an_empty_list() {
        let dto: SearchDto = serde_json::from_str(r#"{"generationtime_ms":0.1}"#).unwrap();
        assert!(dto.into_cities().is_empty());
    }

    #[test]
    fn store_roundtrips_and_ignores_bad_files() {
        let dir = std::env::temp_dir().join(format!("city-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("nested").join("city.json");
        let store = CityStore::new(&path);
        assert_eq!(store.load(), None);

        // 每个常用城市存取后都应与原值完全相等，否则列表里无法标出当前城市
        for city in City::presets() {
            store.save(&city).unwrap();
            assert_eq!(store.load(), Some(city));
        }

        fs::write(&path, "not json").unwrap();
        assert_eq!(store.load(), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    /// 访问真实接口，默认跳过。
    #[tokio::test]
    #[ignore = "需要联网"]
    async fn live_search() {
        let repository = CityRepository::new();
        let cities = repository.search("巴黎".to_string()).await.unwrap();
        println!("{cities:#?}");
        assert!(cities.iter().any(|c| c.region.contains("法国")));
        assert!(
            repository
                .search("xyzzyqq".to_string())
                .await
                .unwrap()
                .is_empty()
        );
    }
}
