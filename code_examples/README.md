# Code Examples

This directory contains practical examples of how to use the kf-sdk Rust + Python library.

## Setup

```bash
./code_examples/setup_venv.sh
source code_examples/.venv/bin/activate
```

Upgrade after pulling repo changes:

```bash
./code_examples/upgrade_venv.sh
source code_examples/.venv/bin/activate
```

## Base URL — API gateway, not the web UI

Every example takes the **Traefik API gateway** URL (`--base-url` or `KAPPA_URL`):
the local docker-compose stack serves it at `http://127.0.0.1:8060`, the NSU
deployment at `https://kappa.nsu.ru:8061`. `https://kappa.nsu.ru` (port 443) is
the React web UI — only some user routes are proxied there, so dataset calls
return the HTML app page and the SDK fails with a JSON parse error.

## Examples

### `mnist_kappa_training_example.py`

**Purpose**: Train a small CNN on **Fashion-MNIST** loaded from Kappa via `KappaDataLoader` (no Feedbacks).

**Requirements**: `torch`, `torchvision`, `matplotlib`, `kappa_apk`, local Kappa with Fashion-MNIST uploaded.

**Upload dataset first** (one-time):

```bash
source code_examples/.venv/bin/activate
python upload_torchvision_to_kappa_example.py --dataset fashion_mnist \
  --base-url http://127.0.0.1:8060 --login-id admin --password '***' \
  --limit-per-class 50
```

**Train**:

```bash
python mnist_kappa_training_example.py \
  --base-url http://127.0.0.1:8060 --login-id admin --password '***'

python mnist_kappa_training_example.py --epochs 3 --max-batches 20
```

Output: `code_examples/output/mnist_kappa_training_curves.png` and `mnist_kappa_training_metrics.json`

### `upload_torchvision_to_kappa_example.py`

**Purpose**: Export Fashion-MNIST (or CIFAR-100) from torchvision and upload to Kappa.

**Shared helpers**: `upload_kappa_helpers.py`

```bash
python upload_torchvision_to_kappa_example.py --dataset fashion_mnist \
  --limit-per-class 20 --export-only   # PNG export only, no API
```

### `http_client_authentication_example.py`

**Purpose**: Demonstrates HTTP client authentication and API calls.

```bash
python code_examples/http_client_authentication_example.py \
  --base-url http://127.0.0.1:8060 --login-id admin --password '***'
```

`make_request` needs `client.get_token()`. Do not call `connect()` again inside
`with KappaApkClient(...)`: the context manager already signed in and cleared
the password. Each example keeps **one** session. This SDK's User-Agent is one
device, so a second login replaces that token instead of using another of the
five slots (Kappa ≥ 3.0.0). `close()`, or leaving the `with` block, releases
the slot even when a later call fails. `publish_type` is 0–3 (open visibility
is 2 and 3). Entity filter pages are 1-based. Wait until a version build is
ready before publish. Tabular array columns travel as one JSON-array CSV
field, for example `"[1, 2, 3]"`.

### `bulk_upload.py`

**Purpose**: Async bulk entity upload (CSV ≤ 2 GB client / BE default 50 MB, or zip ≤ 50 GB) with transfer % and job polling (`BulkUploadJob`). Requires Kappa-framework **≥ 2.11.0**.

Archive `input_output` needs `dataset_schema.inputDataPath` (use `--input-data-path`).

```bash
source code_examples/.venv/bin/activate
export KAPPA_URL=http://127.0.0.1:8060
export KAPPA_USER=admin
export KAPPA_PASSWORD='***'
python code_examples/bulk_upload.py --dataset-id 42 --file ./data.zip \
  --upload-type archive --archive-layout input_output --input-data-path input
```

### `bulk_mutation_and_version_build.py`

**Purpose**: Async bulk mutations (mark-labeled / self-verify / auto-verify) and version archive builds (create → wait → publish / package download). Requires Kappa-framework **≥ 2.11.0**.

```bash
python code_examples/bulk_mutation_and_version_build.py --dataset-id 42 --mark-labeled-all
python code_examples/bulk_mutation_and_version_build.py --dataset-id 42 --create-version --download-package
```

### `benchmark_and_model_artifacts.py`

**Purpose**: Benchmark evaluation-set download (package → benchmark proxy → legacy zip), submitting predictions with artifact upload and inference linking (Kappa ≥ 2.14 also PUTs a pipeline draft before version create), report PDF download, schema-driven `write_model_inference()` (`predicted.label` / `output_text`; `original` optional), and artifact upload/download including the resumable multipart session used for large weights. Requires Kappa-framework **≥ 2.11.0**.

```bash
python code_examples/benchmark_and_model_artifacts.py --benchmark-id <uuid> --run --model-path ./model
python code_examples/benchmark_and_model_artifacts.py --benchmark-id <uuid> --report report.pdf --report-lang ru
python code_examples/benchmark_and_model_artifacts.py --model-id <uuid> --write-inference --model-path ./model
python code_examples/benchmark_and_model_artifacts.py --model-id <uuid> --inference-id 12 \
  --upload ./llm-70b --file-category 3 --download-artifacts ./artifacts
```

### `dataset_operations_example.py`

**Purpose**: End-to-end dataset scripting flow — create/lookup dataset, labels, single entity (`file_category` + `split`), filter, version, optional publish, RBAC check.

```bash
source code_examples/.venv/bin/activate
export KAPPA_URL=http://127.0.0.1:8060
export KAPPA_USER=admin
export KAPPA_PASSWORD='***'
python code_examples/dataset_operations_example.py \
  --dataset-name apk-demo-dataset --image ./sample.jpg
```

### `dataset_lifecycle_example.py`

**Purpose**: Lifecycle ops on an existing dataset — filter/list, custom schema, mark-labeled, soft-delete/recover entities (and optional dataset), version refresh/recover, entity file download.

```bash
source code_examples/.venv/bin/activate
export KAPPA_URL=http://127.0.0.1:8060
export KAPPA_USER=admin
export KAPPA_PASSWORD='***'
python code_examples/dataset_lifecycle_example.py --dataset-name apk-demo-dataset \
  --mark-labeled --soft-delete-entity --recover-entity
```

## Directory Structure

```
code_examples/
├── README.md
├── mnist_kappa_training_example.py      # CNN + KappaDataLoader (Fashion-MNIST)
├── upload_torchvision_to_kappa_example.py
├── upload_kappa_helpers.py
├── http_client_authentication_example.py
├── bulk_upload.py                       # Bulk upload + job progress (Kappa ≥ 2.11)
├── dataset_operations_example.py        # Dataset CUD → entities → version flow
├── dataset_lifecycle_example.py         # Schema, mark-labeled, soft-delete/recover
├── setup_venv.sh
├── upgrade_venv.sh
├── requirements.txt
└── output/                              # Generated artifacts (gitignored)
```
