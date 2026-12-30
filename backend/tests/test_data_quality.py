import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException

import app.database as db
from app.services.data_quality_service import (
    evaluate_dataset_quality,
    get_dataset_evaluation,
    get_dataset_profile,
    list_dataset_evaluations,
)


class DataQualityTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.old_db_path = db.DB_PATH
        db.DB_PATH = Path(self.temp.name) / "quality.sqlite"
        db.init_db()
        with db.get_connection() as conn:
            conn.execute('''CREATE TABLE "quality_sample" (
                id INTEGER, amount REAL, label TEXT, blank TEXT, all_null TEXT, fixed TEXT
            )''')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('silver','quality_sample',4)"
            )
            self.dataset_id = cursor.lastrowid
            conn.execute("INSERT INTO dataset_metadata(dataset_id) VALUES(?)", (self.dataset_id,))
            conn.executemany(
                "INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?,?,?,?,1)",
                [(self.dataset_id, name, typ, index) for index, (name, typ) in enumerate([
                    ("id", "INTEGER"), ("amount", "REAL"), ("label", "TEXT"),
                    ("blank", "TEXT"), ("all_null", "TEXT"), ("fixed", "TEXT"),
                ])],
            )
            conn.executemany(
                "INSERT INTO quality_sample VALUES(?,?,?,?,?,?)",
                [
                    (1, 10.5, "alpha", "", None, "same"),
                    (2, 10.5, "beta", "   ", None, "same"),
                    (2, 10.5, "beta", "   ", None, "same"),
                    ("bad", "invalid", None, "x", None, "same"),
                ],
            )

    def tearDown(self):
        db.DB_PATH = self.old_db_path
        self.temp.cleanup()

    def test_profile_reports_nulls_duplicates_constants_types_and_blanks(self):
        profile = get_dataset_profile("silver", "quality_sample")
        stats = profile["statistics"]
        self.assertEqual(stats["row_count"], 4)
        self.assertEqual(stats["column_count"], 6)
        self.assertEqual(stats["duplicate_row_count"], 1)
        self.assertEqual(stats["null_value_count"], 5)
        self.assertEqual(stats["fully_empty_column_count"], 1)
        cols = {column["name"]: column for column in profile["columns"]}
        self.assertEqual(cols["id"]["distinct_value_count"], 3)
        self.assertEqual(cols["id"]["unique_value_count"], 2)
        self.assertEqual(cols["id"]["duplicate_value_count"], 1)
        self.assertEqual(cols["amount"]["minimum"], 10.5)
        self.assertEqual(cols["amount"]["maximum"], 10.5)
        self.assertEqual(cols["amount"]["type_conversion_failure_count"], 1)
        self.assertEqual(cols["blank"]["empty_string_count"], 1)
        self.assertEqual(cols["blank"]["whitespace_only_count"], 2)
        self.assertEqual(cols["blank"]["text_length_minimum"], 0)
        self.assertEqual(cols["blank"]["text_length_maximum"], 3)
        self.assertEqual(cols["fixed"]["detected_type"], "text")
        self.assertEqual(cols["fixed"]["distinct_value_count"], 1)
        self.assertTrue(any(item["code"] == "constant_column" and item["column_name"] == "fixed" for item in profile["findings"]))
        self.assertTrue(any(item["code"] == "declared_detected_type_mismatch" and item["column_name"] == "id" for item in profile["findings"]))
        self.assertTrue(any(item["code"] == "duplicate_rows" and item["count"] == 1 for item in profile["findings"]))
        self.assertIsNotNone(profile["quality"]["score"])
        self.assertLess(profile["quality"]["score"], 100)

    def test_nulls_are_findings_not_automatically_described_as_errors(self):
        profile = get_dataset_profile("silver", "quality_sample")
        null_findings = [finding for finding in profile["findings"] if finding["code"] == "null_values"]
        self.assertTrue(null_findings)
        self.assertTrue(all(finding["severity"] == "info" for finding in null_findings))
        self.assertTrue(all("no se asumen como error" in finding["message"] for finding in null_findings))

    def test_empty_and_missing_datasets(self):
        with db.get_connection() as conn:
            conn.execute('CREATE TABLE "empty_table" (only_null TEXT)')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('bronze','empty_table',0)"
            )
            conn.execute("INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?, 'only_null','TEXT',0,1)", (cursor.lastrowid,))
        profile = get_dataset_profile("bronze", "empty_table")
        self.assertEqual(profile["statistics"]["row_count"], 0)
        self.assertEqual(profile["statistics"]["fully_empty_column_count"], 0)
        self.assertIsNone(profile["quality"]["score"])
        self.assertEqual(profile["quality"]["status"], "not_evaluable")
        self.assertTrue(any(finding["code"] == "empty_dataset" for finding in profile["findings"]))
        with self.assertRaises(HTTPException) as missing:
            get_dataset_profile("bronze", "missing")
        self.assertEqual(missing.exception.status_code, 404)

    def test_dataset_without_nulls_has_complete_profile(self):
        with db.get_connection() as conn:
            conn.execute('CREATE TABLE "clean_table" (id INTEGER)')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('gold','clean_table',2)"
            )
            conn.executemany("INSERT INTO clean_table(id) VALUES(?)", [(1,), (2,)])
            conn.execute("INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?, 'id','INTEGER',0,0)", (cursor.lastrowid,))
        profile = get_dataset_profile("gold", "clean_table")
        self.assertEqual(profile["statistics"]["null_value_count"], 0)
        self.assertEqual(profile["statistics"]["null_percentage"], 0)
        self.assertEqual(profile["statistics"]["duplicate_row_count"], 0)
        self.assertEqual(profile["quality"]["score"], 100)

    def test_date_declared_values_have_range_and_conversion_findings(self):
        with db.get_connection() as conn:
            conn.execute('CREATE TABLE "date_table" (event_date DATE)')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('bronze','date_table',2)"
            )
            conn.executemany("INSERT INTO date_table(event_date) VALUES(?)", [("2024-01-02",), ("not-a-date",)])
            conn.execute("INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?, 'event_date','DATE',0,0)", (cursor.lastrowid,))
        column = get_dataset_profile("bronze", "date_table")["columns"][0]
        self.assertEqual(column["date_minimum"], "2024-01-02T00:00:00")
        self.assertEqual(column["date_maximum"], "2024-01-02T00:00:00")
        self.assertEqual(column["type_conversion_failure_count"], 1)

    def test_score_components_and_evaluation_snapshots_persist(self):
        report = evaluate_dataset_quality("silver", "quality_sample")
        self.assertEqual(report["quality"]["status"], "complete")
        self.assertEqual(len(report["quality"]["components"]), 4)
        self.assertGreaterEqual(report["quality"]["score"], 0)
        self.assertLessEqual(report["quality"]["score"], 100)
        db.init_db()
        stored = get_dataset_evaluation("silver", "quality_sample", report["evaluation_id"])
        self.assertEqual(stored["statistics"], report["statistics"])
        history = list_dataset_evaluations("silver", "quality_sample", page=1, page_size=1)
        self.assertEqual(history["total"], 1)
        self.assertEqual(history["items"][0]["id"], report["evaluation_id"])
        with db.get_connection(readonly=True) as conn:
            saved_json = conn.execute("SELECT report_json FROM quality_assessments WHERE id=?", (report["evaluation_id"],)).fetchone()[0]
        self.assertEqual(json.loads(saved_json)["quality"]["score"], report["quality"]["score"])

    def test_quality_routes_are_registered_in_openapi(self):
        from app.main import app

        paths = app.openapi()["paths"]
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/profile", paths)
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/evaluate", paths)
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/evaluations/{evaluation_id}", paths)

    def test_quality_migration_is_registered_with_dataset_fk(self):
        db.init_db()
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM schema_migrations WHERE version=7").fetchone()[0], 1)
            self.assertEqual(conn.execute("PRAGMA foreign_key_list(quality_assessments)").fetchone()["table"], "datasets_catalog")

    @unittest.skipUnless(importlib.util.find_spec("httpx2"), "Starlette TestClient requiere httpx2")
    def test_quality_http_endpoints(self):
        from fastapi.testclient import TestClient
        from app.main import app

        with TestClient(app) as client:
            base = "/api/quality/datasets/silver/quality_sample"
            self.assertEqual(client.get(base + "/profile").status_code, 200)
            self.assertEqual(client.get(base + "/columns").status_code, 200)
            self.assertEqual(client.get(base + "/findings").status_code, 200)
            self.assertEqual(client.get(base + "/score").status_code, 200)
            evaluation = client.post(base + "/evaluate")
            self.assertEqual(evaluation.status_code, 201)
            self.assertEqual(client.get(base + "/evaluations").json()["total"], 1)
            self.assertEqual(client.get(base + f"/evaluations/{evaluation.json()['evaluation_id']}").status_code, 200)
            self.assertEqual(client.get("/api/quality/datasets/silver/missing/profile").status_code, 404)


if __name__ == "__main__":
    unittest.main()
