use async_trait::async_trait;
use fat_rust::{
    client::{ClientError, CodeFetcher},
    models::CodeSystem,
    services::{CacheState, CodeSystemCache},
};
use serde_json::json;
use std::sync::Arc;

struct StubClient {
    payload: Vec<serde_json::Value>,
}

impl StubClient {
    fn new(payload: Vec<serde_json::Value>) -> Self {
        Self { payload }
    }
}

#[async_trait]
impl CodeFetcher for StubClient {
    async fn fetch_all_codes(&self) -> Result<Vec<serde_json::Value>, ClientError> {
        Ok(self.payload.clone())
    }
}

#[tokio::test]
async fn cache_warmup_loads_data() {
    let payload = vec![json!({
        "codeValue": "A00",
        "nameNorwegian": "Cholera",
        "active": true,
        "statusChangeDate": "2024-01-01",
        "hierarchyLevel": 1,
        "path": ["A00"],
        "isLeafNode": true,
        "reportableNpr": true,
        "compactCode": "A00",
        "parentCode": "ROOT",
        "validFrom": "2024-01-01"
    })];

    let client: Arc<dyn CodeFetcher> = Arc::new(StubClient::new(payload));
    let cache = CodeSystemCache::new(client, CodeSystem::ICD10);

    assert!(matches!(cache.get_state().await, CacheState::Uninitialized));

    cache.ensure_loaded().await.expect("cache should load");

    match cache.get_state().await {
        CacheState::Ready => {}
        other => panic!("cache should be ready, found {:?}", other),
    }

    let (data, total_pages, total_records) = cache
        .get_paginated(1, 10, false, false)
        .await
        .expect("page 1 should exist");

    assert_eq!(total_pages, 1);
    assert_eq!(total_records, 1);
    assert_eq!(data.len(), 1);
    assert_eq!(data[0]["codeValue"], "A00");
}

#[tokio::test]
async fn include_inactive_flag_changes_counts() {
    let payload = vec![
        json!({
            "codeValue": "A00",
            "nameNorwegian": "Cholera",
            "active": true,
            "statusChangeDate": "2024-01-01",
            "hierarchyLevel": 1,
            "path": ["A00"],
            "isLeafNode": true,
            "reportableNpr": true,
            "compactCode": "A00",
            "parentCode": "ROOT",
            "validFrom": "2024-01-01"
        }),
        json!({
            "codeValue": "A01",
            "nameNorwegian": "Inactive sample",
            "active": false,
            "statusChangeDate": "2024-01-01",
            "hierarchyLevel": 1,
            "path": ["A01"],
            "isLeafNode": true,
            "reportableNpr": false,
            "compactCode": "A01",
            "parentCode": "ROOT",
            "validFrom": "2024-01-01"
        }),
    ];

    let client: Arc<dyn CodeFetcher> = Arc::new(StubClient::new(payload));
    let cache = CodeSystemCache::new(client, CodeSystem::ICD10);
    cache.ensure_loaded().await.expect("cache should load");

    let (_, _, total_records_active) = cache
        .get_paginated(1, 10, false, false)
        .await
        .expect("active page");
    assert_eq!(total_records_active, 1);

    let (_, _, total_records_all) = cache
        .get_paginated(1, 10, true, false)
        .await
        .expect("all page");
    assert_eq!(total_records_all, 2);
}

#[tokio::test]
async fn icpc2_enriched_filter_obeys_flag() {
    let payload = vec![
        json!({
            "codeValue": "B01",
            "nameNorwegian": "Base",
            "active": true,
            "statusChangeDate": "2024-01-01",
            "hierarchyLevel": 1,
            "path": ["B01"],
            "sortIndex": 1,
            "isLeafNode": true,
            "validFrom": "2024-01-01",
            "isEnrichedCode": false,
            "nonEnrichedIndex": 1
        }),
        json!({
            "codeValue": "B01a",
            "nameNorwegian": "Enriched",
            "active": true,
            "statusChangeDate": "2024-01-01",
            "hierarchyLevel": 2,
            "path": ["B01", "B01a"],
            "sortIndex": 2,
            "isLeafNode": true,
            "validFrom": "2024-01-01",
            "isEnrichedCode": true,
            "nonEnrichedIndex": 1
        }),
    ];

    let client: Arc<dyn CodeFetcher> = Arc::new(StubClient::new(payload));
    let cache = CodeSystemCache::new(client, CodeSystem::ICPC2);
    cache.ensure_loaded().await.expect("cache should load");

    let (data_default, _, total_default) = cache
        .get_paginated(1, 10, false, false)
        .await
        .expect("default page");
    assert_eq!(total_default, 1);
    assert_eq!(data_default[0]["isEnrichedCode"], false);

    let (data_all, _, total_all) = cache
        .get_paginated(1, 10, false, true)
        .await
        .expect("all page");
    assert_eq!(total_all, 2);
    assert_eq!(data_all.len(), 2);
}
