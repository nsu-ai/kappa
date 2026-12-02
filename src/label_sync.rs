// Copyright 2026 Kappa-Apk @nsu.ru
// SPDX-License-Identifier: Apache-2.0

//! Manual Label Studio label sync for dataset entities (Kappa-framework ≥ 3.0.0).
//!
//! Resource search, discovery, ranking, and paper search are not wrapped.
//! Those routes are informative catalogue features. This client stays on
//! dataset and model operations.

use crate::traits::ApiClient;
use pyo3::prelude::*;

fn authed<T: ApiClient>(client: &T) -> PyResult<String> {
    client.require_token()
}

fn label_sync_url(dataset_id: i32, entity_id: &str, suffix: &str) -> String {
    format!(
        "/data-micro-services/v2/datasets/datasetEntities/{}/{}/labels/{}",
        dataset_id,
        urlencoding::encode(entity_id),
        suffix
    )
}

pub fn preview_label_sync<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    entity_id: &str,
    job_id: Option<i32>,
    draft_info_json: Option<&str>,
    view_modified_on: Option<&str>,
) -> PyResult<PyObject> {
    let mut body = serde_json::Map::new();
    if let Some(id) = job_id {
        body.insert("jobId".to_string(), serde_json::json!(id));
    }
    if let Some(raw) = draft_info_json {
        let draft: serde_json::Value = serde_json::from_str(raw).map_err(|e| {
            PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
                "draft_info must be a JSON object: {}",
                e
            ))
        })?;
        body.insert("draftInfo".to_string(), draft);
    }
    if let Some(stamp) = view_modified_on {
        body.insert("viewModifiedOn".to_string(), serde_json::json!(stamp));
    }
    client.make_request(
        "POST".to_string(),
        label_sync_url(dataset_id, entity_id, "sync/preview"),
        Some(serde_json::Value::Object(body).to_string()),
        Some(authed(client)?),
    )
}

pub fn apply_label_sync<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    entity_id: &str,
    direction: &str,
    job_id: i32,
    local_revision: &str,
    remote_revision: &str,
    resolve_conflict: bool,
) -> PyResult<PyObject> {
    if direction != "get" && direction != "send" {
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "direction must be 'get' or 'send'",
        ));
    }
    let body = serde_json::json!({
        "direction": direction,
        "jobId": job_id,
        "localRevision": local_revision,
        "remoteRevision": remote_revision,
        "resolveConflict": resolve_conflict,
    });
    client.make_request(
        "POST".to_string(),
        label_sync_url(dataset_id, entity_id, "sync"),
        Some(body.to_string()),
        Some(authed(client)?),
    )
}

pub fn label_sync_history<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    entity_id: &str,
) -> PyResult<PyObject> {
    client.make_request(
        "GET".to_string(),
        label_sync_url(dataset_id, entity_id, "sync/history"),
        None,
        Some(authed(client)?),
    )
}

pub fn push_entity_labels<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    entity_id: &str,
    mode: &str,
    job_id: Option<i32>,
) -> PyResult<PyObject> {
    if mode != "annotation" && mode != "prediction" {
        return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "mode must be 'annotation' or 'prediction'",
        ));
    }
    let mut body = serde_json::json!({ "mode": mode });
    if let Some(id) = job_id {
        body["jobId"] = serde_json::json!(id);
    }
    client.make_request(
        "POST".to_string(),
        label_sync_url(dataset_id, entity_id, "push"),
        Some(body.to_string()),
        Some(authed(client)?),
    )
}

#[cfg(test)]
mod tests {
    use super::label_sync_url;

    #[test]
    fn label_sync_url_stays_on_dataset_entities() {
        let url = label_sync_url(7, "abc/uuid", "sync/preview");
        assert!(url.starts_with(
            "/data-micro-services/v2/datasets/datasetEntities/7/"
        ));
        assert!(url.ends_with("/labels/sync/preview"));
        assert!(!url.contains("resources/search"));
        assert!(url.contains("abc%2Fuuid"));
    }
}
