// Copyright 2025 Kappa-Apk @nsu.ru
// SPDX-License-Identifier: Apache-2.0

use pyo3::prelude::*;

// Core modules
mod api_policy;
mod entity_files;
mod label_sync;
mod client;
mod traits;
mod models;
mod inference_writer;
mod model_artifacts;
mod models_api;
mod pipeline_detect;
mod users;
mod benchmarks;
mod utils;
mod compat;
mod upload_limits;
mod ml_tags;
pub mod transforms;

// Public API modules
pub mod datasets;

// Re-export main types for external use
use client::KappaApkClient;
use compat::{compatibility_info, min_backend_version};
use ml_tags::{ensure_primary_ml_tag_first, join_ml_tags, validate_ml_tags};
use datasets::dataloader_helper::DataLoaderHelper;
use datasets::datasets::KappaDataset;
use datasets::kappa_dataloader::KappaDataLoader;
use models::datasets_model::{
    BulkMutationJob, BulkUploadJob, DatasetLabel, DeleteDatasetEntities, NewDataset,
    NewDatasetEntity, NewDatasetVersion, UpdateDatasetEntity, UpdateDatasetLabel,
    UpdateDatasetRequest, VersionBuildJob,
};
use models::datasets_model::{
    Dataset, DatasetDownloadDetails, DatasetItem, DatasetVersionDetails, ItemFile,
};
use models::users_model::{OrgDetails, User, UserTypeDetails};
pub use traits::*;
use crate::benchmarks::verifications::BenchmarkVerification;

/// Returns the version of the kf-sdk / kappa_apk library.
#[pyfunction]
fn version() -> PyResult<String> {
    Ok(env!("CARGO_PKG_VERSION").to_string())
}

/// A Python module implemented in Rust.
#[pymodule]
fn kappa_apk(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(min_backend_version, m)?)?;
    m.add_function(wrap_pyfunction!(compatibility_info, m)?)?;
    m.add_function(wrap_pyfunction!(join_ml_tags, m)?)?;
    m.add_function(wrap_pyfunction!(ensure_primary_ml_tag_first, m)?)?;
    m.add_function(wrap_pyfunction!(validate_ml_tags, m)?)?;
    m.add_class::<KappaApkClient>()?;
    m.add_class::<User>()?;
    m.add_class::<UserTypeDetails>()?;
    m.add_class::<OrgDetails>()?;
    m.add_class::<BenchmarkVerification>()?;
    m.add_class::<KappaDataset>()?;
    m.add_class::<KappaDataLoader>()?;
    m.add_class::<DataLoaderHelper>()?;
    m.add_class::<Dataset>()?;
    m.add_class::<DatasetVersionDetails>()?;
    m.add_class::<DatasetDownloadDetails>()?;
    m.add_class::<DatasetItem>()?;
    m.add_class::<ItemFile>()?;
    m.add_class::<DatasetLabel>()?;
    m.add_class::<NewDataset>()?;
    m.add_class::<UpdateDatasetRequest>()?;
    m.add_class::<NewDatasetEntity>()?;
    m.add_class::<UpdateDatasetEntity>()?;
    m.add_class::<UpdateDatasetLabel>()?;
    m.add_class::<DeleteDatasetEntities>()?;
    m.add_class::<NewDatasetVersion>()?;
    m.add_class::<BulkUploadJob>()?;
    m.add_class::<BulkMutationJob>()?;
    m.add_class::<VersionBuildJob>()?;
    transforms::vision::register(m)?;
    transforms::text::register(m)?;
    transforms::audio::register(m)?;
    Ok(())
}
