"""HTTP contract checks for Framework 3.0.1; run against a freshly built wheel.

    python -m unittest discover -s tests -p 'test_framework_3_0_1.py'

The stub runs in a separate process because synchronous SDK calls hold the GIL.
It checks SDK transport, not real framework storage or validation behavior.
"""

import contextlib
import io
import os
import email.parser
import email.policy
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile
from http.server import BaseHTTPRequestHandler, HTTPServer


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, body, status=200):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def read_body(self):
        if self.headers.get("Transfer-Encoding") != "chunked":
            return self.rfile.read(int(self.headers.get("Content-Length", 0)))
        chunks = []
        while True:
            size = int(self.rfile.readline().split(b";", 1)[0], 16)
            if not size:
                self.rfile.readline()
                return b"".join(chunks)
            chunks.append(self.rfile.read(size))
            self.rfile.read(2)

    def do_POST(self):
        body = self.read_body()
        if self.path.endswith("/session/new"):
            self.reply({"userId": 1, "userTypeId": 1,
                        "userTypeDetails": {"userTypeId": 1}, "token": "test-token"})
            return
        self.multipart(body)

    def do_PATCH(self):
        self.multipart(self.read_body())

    def multipart(self, body):
        if self.headers.get("Authorization") != "Bearer test-token":
            self.reply({"detail": "missing bearer"}, 401)
            return
        if "/bulk/400?" in self.path:
            self.reply({"jobId": "correction-job", "status": "needs_correction",
                        "detail": "Choose an archive directory",
                        "message": "Проверьте путь к файлу",
                        "availableArchiveDirectories": ["actual-input"]}, 400)
            return
        if "/bulk/429?" in self.path:
            self.reply({"detail": {"code": "TOO_MANY_ACTIVE_DEVICES",
                                    "message": "Configured device limit: seven"},
                        "errors": ["Close a session in account settings"]}, 403)
            return
        if "/bulk/403?" in self.path:
            self.reply({"detail": "Row 2 input_file: missing files/recording.csv"}, 422)
            return
        message = email.parser.BytesParser(policy=email.policy.default).parsebytes(
            ("Content-Type: " + self.headers["Content-Type"] + "\r\n\r\n").encode() + body
        )
        fields = {}
        for part in message.iter_parts():
            name = part.get_param("name", header="Content-Disposition")
            content = part.get_payload(decode=True)
            fields[name] = {
                "filename": part.get_filename(), "contentType": part.get_content_type(),
                "hex": content.hex(),
            }
            if name == "sources":
                fields[name] = json.loads(content)
        self.reply({"jobId": "bulk-job", "status": "queued", "path": self.path,
                    "method": self.command, "fields": fields,
                    "key": self.headers.get("X-Idempotency-Key")})

    def do_GET(self):
        if self.headers.get("Authorization") != "Bearer test-token":
            self.reply({"detail": "missing bearer"}, 401)
        elif "/bulk/jobs/" in self.path:
            self.reply({"jobId": "bulk-job", "status": "failed", "phase": "failed",
                        "errors": [{"row": 2, "field": "input_file",
                                    "reason": "Missing files/recording.csv"}]})
        elif "/datasetEntities/42/entity" == self.path.split("/v2/datasets")[-1]:
            self.reply({"files": [{"fileId": "old", "fileName": "recording.csv",
                                   "fileSizeBytes": None}]})
        elif "missing" in self.path:
            self.reply({"detail": "File not found"}, 404)
        elif "truncated" in self.path:
            self.send_response(200)
            self.send_header("Content-Length", "1000")
            self.end_headers()
            self.wfile.write(b"short")
            self.close_connection = True
        elif self.path in (
            "/data-micro-services/v2/datasets/datasetEntities/files/42/file",
            "/data-micro-services/v2/datasets/datasetEntities/files/42/file?download=true",
        ):
            data = b"sample,value\n0,42\n" * 10000
            self.send_response(200)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        else:
            self.reply({"detail": "Unexpected route"}, 404)

    def do_DELETE(self):
        self.read_body()
        self.reply({"jobId": "delete-job"})


class FrameworkPatchTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import kappa_apk
        cls.sdk = kappa_apk
        cls.server = subprocess.Popen(
            [sys.executable, str(Path(__file__).resolve()), "--serve"],
            stdout=subprocess.PIPE, text=True,
        )
        cls.base = "http://127.0.0.1:" + cls.server.stdout.readline().strip()

    @classmethod
    def tearDownClass(cls):
        cls.server.terminate()
        cls.server.wait(timeout=10)
        cls.server.stdout.close()

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.client = self.sdk.KappaApkClient(self.base, "test", "secret")
        self.client.connect()
        self.addCleanup(self.client.close)

    def upload(self, path, upload_type="csv", **kwargs):
        return self.client.bulk_upload_dataset_entities(
            42, str(path), upload_type, "default", **kwargs
        )

    def test_tabular_manifest_zip_keeps_csv_transport_and_split(self):
        archive = self.root / "rows.zip"
        with zipfile.ZipFile(archive, "w") as z:
            z.writestr("manifest.csv", "value,input_file\n42,files/recording.csv\n")
            z.writestr("files/recording.csv", "0,42\n")
        result = self.upload(archive, bulk_split="train", strict=False,
                             idempotency_key="manifest-import")
        self.assertEqual(result["fields"]["sources"], {
            "uploadType": "csv", "labelingAlgo": "default", "bulkSplit": "train"})
        self.assertEqual(result["fields"]["file"]["hex"], archive.read_bytes().hex())
        self.assertEqual(result["path"].split("?")[1], "strict=false")
        self.assertEqual(result["key"], "manifest-import")

    def test_legacy_csv_and_archive_contracts(self):
        csv = self.root / "rows.csv"
        csv.write_text("value\n42\n")
        self.assertEqual(self.upload(csv)["fields"]["sources"]["uploadType"], "csv")
        archive = self.root / "legacy.zip"
        archive.write_bytes(b"nonempty")
        with self.assertRaisesRegex(ValueError, "archive_layout is required"):
            self.upload(archive, "archive")
        result = self.upload(archive, "archive", archive_layout="input_output",
                             dataset_schema={"inputDataPath": "input"})
        self.assertEqual(result["fields"]["sources"]["archiveLayout"], "input_output")
        invalid = self.root / "rows.xlsx"
        invalid.write_bytes(b"nonempty")
        with self.assertRaisesRegex(ValueError, "requires a .csv"):
            self.upload(invalid)

    def test_input_replacement_uses_framework_patch_field_and_path(self):
        path = self.root / "new.csv"
        path.write_text("0,42\n")
        result = self.client.replace_dataset_entity_file(42, "entity", "old", str(path))
        self.assertEqual(result["method"], "PATCH")
        self.assertEqual(result["path"],
                         "/data-micro-services/v2/datasets/42/entity/old?file_category=input")
        self.assertEqual(set(result["fields"]), {"updated_entity_file"})
        self.assertEqual(result["fields"]["updated_entity_file"]["hex"], path.read_bytes().hex())
        self.assertEqual(result["fields"]["updated_entity_file"]["contentType"], "text/csv")

    def test_download_streams_bytes_and_preserves_target_on_failure(self):
        target = self.root / "nested" / "recording.csv"
        self.assertEqual(self.client.download_dataset_entity_file(42, "file", str(target)),
                         str(target))
        expected = b"sample,value\n0,42\n" * 10000
        self.assertEqual(target.read_bytes(), expected)
        self.client.download_dataset_entity_file(42, "file", str(target), as_attachment=True)
        self.assertEqual(target.read_bytes(), expected)
        for file_id in ("missing", "truncated"):
            with self.assertRaises((ValueError, ConnectionError)):
                self.client.download_dataset_entity_file(42, file_id, str(target))
            self.assertEqual(target.read_bytes(), expected)
            self.assertEqual(list(self.root.rglob(".*.part")), [])

    def test_callback_exceptions_are_reported_without_interrupting_jobs(self):
        path = self.root / "rows.csv"
        path.write_text("value\n42\n")

        def broken_progress(*_):
            raise RuntimeError("progress callback failed visibly")

        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            self.upload(path, on_upload_progress=broken_progress)
            final = self.client.wait_for_bulk_upload_job(
                42, "bulk-job", on_progress=broken_progress)
        self.assertEqual(final.status, "failed")
        self.assertGreaterEqual(stderr.getvalue().count("progress callback failed visibly"), 2)

    def test_friendly_error_keeps_server_details_and_correction_example_prints_guidance(self):
        path = self.root / "rows.zip"
        path.write_bytes(b"nonempty")
        with self.assertRaises(PermissionError) as raised:
            self.client.bulk_upload_dataset_entities(429, str(path), "csv", "default")
        self.assertIn("Configured device limit: seven", str(raised.exception))
        self.assertIn("Close a session in account settings", str(raised.exception))
        example = Path(__file__).resolve().parents[1] / "code_examples/bulk_upload.py"
        for encoding in ("utf-8", "cp1252"):
            with self.subTest(encoding=encoding):
                result = subprocess.run(
                    [sys.executable, str(example), "--dataset-id", "400", "--file", str(path),
                     "--upload-type", "csv"],
                    env=dict(os.environ, KAPPA_URL=self.base, KAPPA_USER="test",
                             KAPPA_PASSWORD="secret", PYTHONIOENCODING=encoding),
                    encoding=encoding, capture_output=True, timeout=20,
                )
                self.assertEqual(result.returncode, 1, result.stderr)
                self.assertNotIn("Traceback", result.stderr)
                self.assertIn("Choose an archive directory", result.stdout, result.stderr)
                self.assertIn("actual-input", result.stdout)
                self.assertNotIn("Job details:", result.stdout)
                response = json.loads(result.stdout.split("Start response:", 1)[1])
                self.assertEqual(response["message"], "Проверьте путь к файлу")

    def test_metadata_and_persisted_errors_remain_visible(self):
        entity = self.client.get_dataset_entity(42, "entity")
        self.assertIsNone(entity["files"][0]["fileSizeBytes"])
        final = self.client.wait_for_bulk_upload_job(42, "bulk-job")
        self.assertEqual(final.status, "failed")
        self.assertEqual(final.as_dict()["errors"][0]["field"], "input_file")
        path = self.root / "rows.zip"
        path.write_bytes(b"nonempty")
        with self.assertRaisesRegex(ValueError, "Row 2 input_file: missing"):
            self.client.bulk_upload_dataset_entities(403, str(path), "csv", "default")
        self.assertEqual(self.sdk.min_backend_version(), "2.11.0")


if __name__ == "__main__":
    if "--serve" in sys.argv:
        server = HTTPServer(("127.0.0.1", 0), Handler)
        print(server.server_port, flush=True)
        server.serve_forever()
    else:
        unittest.main()
