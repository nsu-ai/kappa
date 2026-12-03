# Datasets

**Русская версия:** [ru/Datasets.md](ru/Datasets.md)

Guide to dataset operations with `kappa_apk`. For HTTP path details see [KappaApkClient.md](KappaApkClient.md).

---

## List and search

```python
# Paginated JSON
page = client.list_datasets(page=1, size=50, order_by="modifiedOn", order_keyword="DESC")
items = page["items"]

# Typed
datasets = client.list_datasets_typed()

# Rich filter
results = client.filter_datasets(
    dataset_tags="Image Classification",
    dataset_type=1,
    dataset_status=1,
    publish_type=1,
    search="pizza",
    page=1,
    size=20,
)

# Only what you own / are assigned / were shared, with per-item build status
mine = client.filter_datasets(query_all=False, selected_version_no="1.0.0")
for item in mine["items"]:
    print(item["datasetName"], item.get("selectedVersionBuildStatus"))
```

Pages are 1-based and the envelope is `{items, total, page, size, pages}`. `query_all` defaults to `True`, which also lists the public catalogue. Passing `selected_version_id` or `selected_version_no` adds `selectedVersionNo` and `selectedVersionBuildStatus` to each item — cheaper than a version call per dataset when you only need to know whether a version is `ready`.

---

## Create, update, delete

```python
from kappa_apk import NewDataset, UpdateDatasetRequest, join_ml_tags

# Tags: first must be a predefined ML tag for dataset_type (catalog:
# GET …/system/config/dataset_tags_{type}). Extra custom tags are allowed after it.
result = client.add_dataset(NewDataset(
    dataset_name="MyDataset",
    dataset_type=1,  # Computer Vision → dataset_tags_1
    dataset_short_info="Image classification",
    dataset_tags=join_ml_tags("Image Classification", "my-project", "batch-a"),
    dataset_verification_type=1,
))

client.update_dataset(42, UpdateDatasetRequest(dataset_name="MyDataset-v2", remark="Renamed"))
# Kappa ≥ 2.13: edit the blurb (omit dataset_short_info to leave it). Max 10 000 chars.
client.update_dataset(42, UpdateDatasetRequest(dataset_short_info="Image classification — pizza vs not"))
client.patch_dataset_tags(42, add=["my-batch"], remove=["old-tag"])  # cannot drop the primary ML tag
client.delete_dataset(42, remark="Obsolete")   # soft-delete; recover until expiry (then status 5)
```

**Tag rules (backend + FE):** catalog is `GET …/system/config/dataset_tags_{dataset_type}` (same list for model create). Backend requires ≥1 predefined ML tag (`ml_tags_config_fields_info` after normalizing display labels). Put that predefined tag **first** — Label Studio / CVAT use the first predefined tag in order. Custom tags (`torchvision`, project names, …) may follow.

```python
from kappa_apk import join_ml_tags

# Or: client.list_predefined_ml_tags(1)  → ["Image Classification", …]
tags = join_ml_tags("Image Classification", "torchvision", "my-batch")
client.add_dataset(NewDataset(..., dataset_type=1, dataset_tags=tags))
# Same for models: create_model({..., "mlModelType": 1, "mlModelTags": tags})
```

---

## Labels

```python
client.add_dataset_labels(42, ["cat", "dog", "bird"])
labels = client.get_dataset_labels(42)
names = client.get_dataset_label_names(42)
client.update_dataset_label(42, label_id=7, label="feline")
```

---

## Entities (upload samples)

```python
from kappa_apk import NewDatasetEntity, UpdateDatasetEntity, DeleteDatasetEntities

client.add_dataset_entity(
    dataset_id=42,
    entity=NewDatasetEntity(
        ds_entity_name="sample_001",
        collected_on="2026-01-15T10:00:00",
        labeling_algo="manual",
        ds_entity_info={"label": "cat"},
    ),
    file_paths=["/data/img001.jpg"],   # files, directory, or URLs
)

client.update_dataset_entity(42, "entity-uuid", UpdateDatasetEntity(remark="Fixed label"))
entities = client.list_dataset_entities(42, version_id=7)
page = client.filter_dataset_entities(42, entity_name="sample", page=1, size=20)

# Only entities assigned to you, newest first
mine = client.filter_dataset_entities(
    42, assignment_filter="assigned", order_by="modifiedOn", order="DESC",
)

client.delete_dataset_entities(["uuid-1", "uuid-2"], remark="Duplicates removed")
```

Entity pages are **1-based** like dataset pages, and sort direction uses `order` (not `order_keyword`). You can also pass `entity_id`, `location_id`, `start_date` and `end_date`. There is no server-side split filter — read `dsEntityInfo.split` from each item.

Pass `file_category="input"|"output"` and optional `split="train"|"validation"|"test"` on create/update. Single entity files are capped at **2 GB** each. `entity_source` is 3–100 characters (Kappa ≥ 2.13; older backends truncated at 50).

On Kappa ≥ 2.13, create / bulk **do not** require output JSON fields or output files (`label`, `output_text`, …). Those are gated when you mark labeled or self-verify Pass. `get_dataset_fields` merges `dataset_outputs` (strictest `nullable`). Tabular single create/update uses the same schema validator as bulk (`422 COLUMN_REQUIRED:{col}`). Dataset names are unique **case-insensitively**; a permanently deleted (status **5**) name may be reused.

---

## Bulk upload (requires Kappa ≥ 2.11.0)

Async job API — same flow as the React bulk dialog. Full script: [`code_examples/bulk_upload.py`](../code_examples/bulk_upload.py).

| Upload | Max size | Notes |
|---|---|---|
| CSV | **2 GB** client | Backend default is **50 MB** (`BULK_UPLOAD_MAX_CSV_BYTES`); raise that env for larger CSVs |
| Archive `.zip` | **50 GB** | `upload_type="archive"` + `archive_layout` + `dataset_schema` |

`archive_layout` must be `input_output` or `classes`. For `input_output`, pass `dataset_schema={"inputDataPath": "input", ...}` where paths are **relative to the zip root** (include a parent folder if the zip wraps one, e.g. `"abc/input"`). For `classes`, pass a non-empty `classes` list. Do **not** send an empty `{}` schema — the server treats that as missing and returns 422. The file is **streamed** from disk (not loaded fully into RAM).

If folder paths are wrong, the backend may respond with HTTP 400 and `status=needs_correction` plus `jobId` / `availableArchiveDirectories`. The SDK returns that JSON (does not raise) so you can call `retry_bulk_upload_job` with corrected `datasetSchema` without re-uploading the zip. `wait_for_bulk_upload_job` also stops on `needs_correction`.

Also see [`code_examples/dataset_operations_example.py`](../code_examples/dataset_operations_example.py), [`code_examples/dataset_lifecycle_example.py`](../code_examples/dataset_lifecycle_example.py), and [`code_examples/bulk_mutation_and_version_build.py`](../code_examples/bulk_mutation_and_version_build.py) (mutations + version builds).

```python
from kappa_apk import compatibility_info, min_backend_version

print(min_backend_version())   # "2.11.0"
print(compatibility_info())

# Optional RBAC check (also available via check_permission=True on upload)
if not client.has_permission("dataset.write", dataset_id=42):
    print(client.get_my_permissions(dataset_id=42))
    raise SystemExit("no write access")

def on_upload(sent, total, percent):
    print(f"transfer {percent}%")

start = client.bulk_upload_dataset_entities(
    dataset_id=42,
    file_path="/data/entities.zip",
    upload_type="archive",
    labeling_algo="default",
    source="lab-batch-1",
    archive_layout="input_output",  # or "classes"
    dataset_schema={"inputDataPath": "input"},  # required for input_output
    strict=True,
    on_upload_progress=on_upload,
)
job_id = start["jobId"]

def on_job(job):
    # BulkUploadJob: status, phase, processed_rows, total_rows, percent, can_retry, …
    print(job.status, job.phase, job.percent, f"{job.processed_rows}/{job.total_rows}")

final = client.wait_for_bulk_upload_job(
    42, job_id, poll_interval_secs=2, timeout_secs=3600, on_progress=on_job
)
print(final.status, final.can_retry, final.as_dict())

# Or poll manually:
job = client.get_bulk_upload_job(42, job_id)
if job.is_terminal():
    print(job.status)
```

Helpers: `list_bulk_upload_jobs`, `cancel_bulk_upload_job`, `retry_bulk_upload_job`, `cancel_stale_bulk_upload_jobs`.

HTTP **403** raises `PermissionError` with a hint to inspect permissions. **429** means admission control — retry later.

---

HTTP validation failures raise Python exceptions containing the server details.
Error envelopes keep additional `errors` and `message` fields. The bulk example
prints the full start response (including correction guidance) and final job data.
Progress-callback exceptions are reported through Python's `sys.unraisablehook`
(default: traceback on stderr); the upload or polling operation continues.

## Tabular input files (Kappa ≥ 3.0.1)

A tabular entity can have **one optional input file**, alongside its existing
`dsEntityInfo` fields. Fileless rows and inline JSON arrays still work. A file
does not satisfy a required array column: make that column nullable, give it an
appropriate default, or supply its value. Use `labeling_algo="default"` for CSV
and NumPy input files.

Create with the existing `add_dataset_entity(..., file_paths=[...])`, or attach
with `upload_dataset_entity_files(dataset_id, entity_id, [path], file_category="input")`.
The server enforces the one-file limit. `get_dataset_entity` and entity filters
return lightweight `files` metadata: `fileId`, `fileName`, `fileCategory`,
`contentType`, and `fileSizeBytes`. Historical sizes may be `None`; listing does
not fetch file contents. These raw dictionaries retain the API's camelCase keys.

```python
entity = client.get_dataset_entity(42, entity_id)
attachment = entity["files"][0]
client.download_dataset_entity_file(42, attachment["fileId"], "./recording.csv")
client.replace_dataset_entity_file(42, entity_id, attachment["fileId"], "./new.csv")
# Refresh metadata after replacement: the active file ID can change.
entity = client.get_dataset_entity(42, entity_id)
start = client.delete_dataset_entity_files([entity["files"][0]["fileId"]])
if start.get("jobId"):
    client.wait_for_bulk_mutation_job(42, start["jobId"])
```

Replacement and removal preserve tabular fields. Downloads stream to disk; the
destination's parent directories are created. Failed transfers remove partial files
and preserve an existing destination.

For bulk import, lock the custom schema and ZIP the **directory contents**:

```text
manifest.csv
freight_train/243000101014700.csv
```

```csv
recording_id,input_file
243000101014700,freight_train/243000101014700.csv
243000101014701,
```

The schema in this example defines `recording_id`; `input_file` is a reserved
transport column, not a custom-schema column. Blank cells or an omitted column
produce fileless rows. Standalone CSVs cannot refer to local files; bundle them
in a ZIP. Paths include the full filename and extension, are case-sensitive,
and are relative to the ZIP root. Windows backslashes are accepted. There is no
basename matching or extension guessing. Absolute/traversal paths, encrypted
members, and ambiguous normalized members are rejected.

```python
start = client.bulk_upload_dataset_entities(
    dataset_id=42, file_path="./rows.zip", upload_type="csv",
    labeling_algo="default", bulk_split="train", strict=True,
)  # Omit archive_layout and dataset_schema; use the locked tabular schema.
final = client.wait_for_bulk_upload_job(42, start["jobId"])
print(final.status, final.as_dict())  # Includes saved row/field/path errors.
```

The ZIP uses the **50 GB** archive cap; standalone CSV retains its **2 GB** client
cap and backend default of **50 MB**. The server also enforces uncompressed and
expanded attachment limits: repeated references count once per row's copied file.
`strict=True` rejects an invalid upload before creating entities; `False` skips
invalid rows and reports their errors. Check the final job status and errors,
including `completed_with_errors`, rather than treating transfer completion as
successful import. These new semantics require Framework 3.0.1; the SDK's overall
minimum backend remains 2.11.0.

Ready tabular version packages include attachment bytes at
`files/<entityId>/<fileId>.<extension>`, a `schema/input_files.csv` mapping with
`entityId`, `input_file`, `fileName`, and `fileSizeBytes`, and an `inputFiles`
entry in `schema/manifest.json`. Only attached entities appear in the mapping.
`download_dataset_version_package` extracts these files with the existing package
flow. Read the tabular CSVs and mapping from disk; `load_kappa_dataset` currently
expects per-entity `_info.json` files and is not a tabular CSV reader. Missing
attachment bytes cause a server-side version-build failure; wait for ready before
download. Fileless export layouts remain unchanged.

---

## Bulk mutations (requires Kappa ≥ 2.11.0)

Self-verify, auto-verify, mark-labeled, delete/recover/delete-files enqueue an async **bulk-mutation** job (`202` + `jobId`). Poll with `BulkMutationJob` helpers. Only one active mutation per dataset (HTTP **409** if busy).

**Mark-labeled envelopes** — poll **only if** `jobId` is present (do not assume one ID is sync):

| Response | When |
|---|---|
| `202` + `jobId` | Kappa 2.11–2.12 (any size); Kappa ≥ 2.13 with several IDs or `all_eligible=True` |
| `200` without `jobId` (`processed` / `succeeded` / `failures`) | Kappa ≥ 2.13 **one** entity ID (sync) |
| `422` `Cannot mark labeling done; …` | Kappa ≥ 2.13 one ID, missing required outputs |

**Job outcome** — `wait_for_bulk_mutation_job` still returns on `succeeded` / `failed` / `cancelled`. On 2.11–2.12, `succeeded` with 0 processed is a valid no-op. On ≥ 2.13, completeness misses set `failed_count` and may finish `status=failed`. Use `job.mutation_failed()` for the 2.13 signal without treating the old 0/1 job as an error.

```python
stats = client.get_mark_labeled_stats(42)
start = client.mark_dataset_entities_labeled(42, all_eligible=True, remark="batch")
# or: client.mark_dataset_entities_labeled(42, dataset_entity_ids=["…"])
# Inline ID lists are capped at BULK_MUTATION_INLINE_ID_LIMIT (default 5000) → HTTP 413.
# For whole-dataset runs use all_eligible=True.

job_id = start.get("jobId") if isinstance(start, dict) else None
if job_id:
    def on_mut(job):
        print(job.job_type, job.status, job.percent, job.processed_count, job.total_count,
              job.succeeded_count, job.skipped_count, job.failed_count)

    final = client.wait_for_bulk_mutation_job(42, job_id, on_progress=on_mut)
    print(final.status, final.succeeded_count, final.error_detail)
    if final.mutation_failed():
        raise RuntimeError(final.error_detail or final.status)
else:
    print("sync mark-labeled:", start)

# Default timeout is 1 hour; raise timeout_secs for very large datasets.

# Self-verify (status 1=Pass, 3=Needs Modification + comment) / auto-verify
client.bulk_self_verify_dataset_entities(42, status=1)
client.auto_verify_dataset_entities(42)

# Delete / recover / delete-files also return jobId — wait the same way
# count = client.count_dataset_entities(42, entity_status=3)  # Kappa ≥ 2.13
```

Helpers: `get_bulk_mutation_job`, `list_bulk_mutation_jobs`, `cancel_bulk_mutation_job`, `get_self_verify_stats`, `count_dataset_entities`.

Full script: [`code_examples/bulk_mutation_and_version_build.py`](../code_examples/bulk_mutation_and_version_build.py).

---

## Versions

On Kappa ≥ 2.11, create/refresh **enqueue an archive build**. Wait until the build completes before publish or download.

```python
from kappa_apk import NewDatasetVersion

created = client.create_dataset_version(
    42, NewDatasetVersion(version_availability=1, version_remark="Initial")
)
# created: versionNo, versionId, jobId, buildStatus
build = client.wait_for_version_build_job(created["jobId"], timeout_secs=3600)
assert build.is_ready()

client.publish_dataset_version(42, created["versionNo"], publish_type=2)
versions = client.list_dataset_versions(42)
client.delete_dataset_version(42, "0.9.0")

details = client.get_dataset_version_details(dataset_name="MyDS", version_no="1.0.0")
```

Helpers: `get_version_build_job`, `retry_version_build_job`, `refresh_dataset_version` (also returns `jobId`).

---

## Download & cache

Use `download_dataset_version_package` — it reads the package manifest and pulls shards, falling back to the legacy single zip when the backend has no package (pre-2.11 or single-shard builds).

Archives download to the OS cache (`%LOCALAPPDATA%\kappa-framework\datasets\…` on Windows, `~/.cache/kappa-framework/datasets/…` on Linux). An existing `~/cache/kappa-framework/…` tree is reused if it is already complete. Repeat calls skip re-download when the cache marker is present.

```python
# Manifest + shards, with legacy fallback
info = client.download_dataset_version_package(dataset_name="MyDS", version_no="1.0.0")
print(info.data_path)

# Legacy single zip only (fails with 404 for multi-shard versions)
info = client.download_dataset_version_archive(dataset_name="MyDS", version_no="1.0.0")
```

`load_kappa_dataset` and `get_dataset_loader` use the package path automatically, so training flows work for sharded versions without changes.

On Kappa ≥ 2.11 the backend only keeps the single zip when a version fits in one shard (default 2 GB / 50 000 files), so large versions **must** use the package path.

Publish/download before `buildStatus=ready` → HTTP **409** `VERSION_ARCHIVE_NOT_READY`.

`publish_dataset_version` accepts `publish_type` 0–3 only. Open visibility is 2 (Open Source) and 3 (Public on Demand). Any other value is rejected locally with `INVALID_PUBLISH_TYPE`.

Private versions (`publish_type=1`): non-org callers get **403** `PRIVATE_VERSION_ORG_ONLY` (“This version is private to the owning organization.”).

Zip extraction validates paths (zip-slip protection via prefix check on extract paths).

---

## Load for training

```python
dataset = client.load_kappa_dataset(
    dataset_name="MyDS",
    version_no="1.0.0",
    transform=my_transform,
    transform_input_mode="content",   # or "path"
)

loader = client.get_dataset_loader(
    dataset_name="MyDS",
    version_no="1.0.0",
    loader_type="kappa",
    batch_size=32,
    shuffle=True,
)

for epoch in range(10):
    for batch in loader:
        x = batch[0]   # dict with entity_id + transformed fields
```

See [LoadersAndTransforms.md](LoadersAndTransforms.md) for loader types, dropout, and transforms.

[← Index](README.md)
