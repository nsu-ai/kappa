// Copyright 2025 Kappa-Apk @nsu.ru
// SPDX-License-Identifier: Apache-2.0

//! SDK ↔ Kappa-framework version compatibility helpers.

use crate::upload_limits::{
    BULK_ARCHIVE_MAX_BYTES, BULK_CSV_BE_DEFAULT_BYTES, BULK_CSV_MAX_BYTES, ENTITY_FILE_MAX_BYTES,
};
use pyo3::prelude::*;
use pyo3::types::PyDict;

/// Minimum Kappa-framework product version required by this SDK release.
pub const MIN_BACKEND_VERSION: &str = "2.11.0";

/// Notes shown to users about why 2.11.0+ is required.
pub const COMPAT_NOTES: &[&str] = &[
    "Kappa >= 3.0.1: tabular entities support one optional input file; upload_type=csv accepts .csv or a ZIP with root manifest.csv and input_file references, with no archive_layout. ZIP cap is 50 GB; locked schema required. Entity file metadata includes nullable fileSizeBytes; version exports include schema/input_files.csv and files/<entityId>/<fileId>.<extension>",
    "Bulk mutations (self-verify, auto-verify, mark-labeled, delete/recover/files): async 202 + job poll",
    "Mark-labeled dual envelope: poll only if start JSON has jobId (2.11–2.12 any size; 2.13 multi/allEligible). Kappa ≥ 2.13 single-ID may return 200 (no jobId) or 422 completeness",
    "Bulk job: status=failed or failedCount>0 is 2.13 completeness failure; succeeded with 0 processed remains valid on 2.11–2.12",
    "Kappa ≥ 2.13: required outputs gated at Labelled/Verified, not at create; get_dataset_fields merges dataset_outputs",
    "Version create/refresh: archive build jobs; wait until buildStatus=ready before publish/download",
    "Version package: sharded manifest + shard download (legacy single-zip archive still available)",
    "Bulk upload: staging/retry, archiveLayout, admission (429), large zip (up to 50 GB)",
    "Entity files: file_category input|output; single-file max 2 GB",
    "CSV bulk: client allows up to 2 GB; backend default BULK_UPLOAD_MAX_CSV_BYTES is 50 MB",
    "Archive dataset_schema: input_output needs inputDataPath; classes needs classes[]",
    "Tabular custom-schema + entity split; Dataset Admin / dataset.delete",
    "Model inference artifacts + file_category 1–5; Kappa ≥ 2.14 also 6 (prediction output) with entityId/fieldName",
    "ML tags: first tag must be predefined for dataset_type/model_type (dataset_tags_{id})",
    "PUT datasetShortInfo max 10k; PATCH /datasets/{id}/tags; entity_source max 100 (Kappa ≥ 2.13)",
    "Kappa ≥ 2.14: predicted keys follow dataset outputs (label/output_text); original is not required; inference pipeline draft auto-detect on submit",
    "Kappa ≥ 2.15: client rejects micro-services/v1 and /api/v1; publish_type is 0–3 (open visibility is 2 and 3); login lockout is LOGIN_TEMPORARILY_BLOCKED (429) and the device cap is TOO_MANY_ACTIVE_DEVICES (403); anonymous calls return AUTHENTICATED_SESSION_REQUIRED; a later 401 means create a new KappaApkClient",
    "Kappa ≥ 3.0.0: active-device cap defaults to 5 (MAX_ACTIVE_DEVICES); the same User-Agent replaces its token instead of taking another slot; tabular array columns use JSON-array CSV cells; preview_label_sync/apply_label_sync stay on dataset entities. Resource search, discovery, ranking, and paper search are not called",
];

/// Return the minimum supported Kappa-framework version (`"2.11.0"`).
#[pyfunction]
pub fn min_backend_version() -> &'static str {
    MIN_BACKEND_VERSION
}

/// Return `{ sdk_version, min_backend_version, notes }` for scripts and CI.
#[pyfunction]
pub fn compatibility_info(py: Python<'_>) -> PyResult<PyObject> {
    let d = PyDict::new(py);
    d.set_item("sdk_version", env!("CARGO_PKG_VERSION"))?;
    d.set_item("min_backend_version", MIN_BACKEND_VERSION)?;
    d.set_item("bulk_csv_max_bytes", BULK_CSV_MAX_BYTES)?;
    d.set_item("bulk_csv_be_default_bytes", BULK_CSV_BE_DEFAULT_BYTES)?;
    d.set_item("entity_file_max_bytes", ENTITY_FILE_MAX_BYTES)?;
    d.set_item("bulk_archive_max_bytes", BULK_ARCHIVE_MAX_BYTES)?;
    let notes: Vec<&str> = COMPAT_NOTES.to_vec();
    d.set_item("notes", notes)?;
    Ok(d.into())
}
