//! Entity attachment operations using the existing dataset v2 routes.

use crate::traits::ApiClient;
use crate::upload_limits::{ENTITY_FILE_MAX_BYTES, validate_upload_file};
use pyo3::exceptions::{PyConnectionError, PyIOError, PyValueError};
use pyo3::prelude::*;
use std::path::Path;

pub fn replace<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    entity_id: &str,
    file_id: &str,
    file_path: &str,
) -> PyResult<PyObject> {
    let token = client.require_token()?;
    let path = Path::new(file_path);
    validate_upload_file(path, ENTITY_FILE_MAX_BYTES, "entity file")?;
    let bytes = std::fs::read(path).map_err(|e| PyIOError::new_err(e.to_string()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| PyValueError::new_err("file_path must have a valid filename"))?;
    // This PATCH lives directly under /datasets, and its field name differs
    // from the POST /datasetEntities/files route's repeated `files` field.
    client.submit_named_file(
        "PATCH",
        format!(
            "/data-micro-services/v2/datasets/{}/{}/{}?file_category=input",
            dataset_id,
            urlencoding::encode(entity_id),
            urlencoding::encode(file_id),
        ),
        "updated_entity_file",
        bytes,
        name.to_string(),
        Some(token),
    )
}

/// Stream to a temporary sibling so a failed transfer leaves the destination intact.
pub fn download<T: ApiClient>(
    client: &T,
    dataset_id: i32,
    file_id: &str,
    destination: &str,
    as_attachment: bool,
) -> PyResult<String> {
    let token = client.require_token()?;
    let mut url = format!(
        "{}/data-micro-services/v2/datasets/datasetEntities/files/{}/{}",
        client.get_base_url(),
        dataset_id,
        urlencoding::encode(file_id),
    );
    if as_attachment {
        url.push_str("?download=true");
    }
    let target = Path::new(destination);
    if let Some(parent) = target.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| PyIOError::new_err(e.to_string()))?;
    }
    let name = target
        .file_name()
        .ok_or_else(|| PyValueError::new_err("destination must include a filename"))?;
    let temporary = target.with_file_name(format!(
        ".{}.{}.part",
        name.to_string_lossy(),
        rand::random::<u64>(),
    ));
    let http = client.get_http_client();
    let mut created_temporary = false;
    let result = client.get_runtime().block_on(async {
        use futures_util::StreamExt;
        use tokio::io::AsyncWriteExt;

        let response = http
            .get(url)
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| PyConnectionError::new_err(e.to_string()))?;
        if !response.status().is_success() {
            return Err(crate::api_policy::http_error_to_pyerr(
                response.status(),
                response.text().await.unwrap_or_default(),
            ));
        }
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .map_err(|e| PyIOError::new_err(e.to_string()))?;
        created_temporary = true;
        let mut file = tokio::fs::File::from_std(file);
        let mut stream = response.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| PyConnectionError::new_err(e.to_string()))?;
            file.write_all(&chunk)
                .await
                .map_err(|e| PyIOError::new_err(e.to_string()))?;
        }
        file.flush()
            .await
            .map_err(|e| PyIOError::new_err(e.to_string()))?;
        drop(file);
        tokio::fs::rename(&temporary, target)
            .await
            .map_err(|e| PyIOError::new_err(e.to_string()))?;
        Ok(destination.to_string())
    });
    if result.is_err() && created_temporary {
        let _ = std::fs::remove_file(temporary);
    }
    result
}
