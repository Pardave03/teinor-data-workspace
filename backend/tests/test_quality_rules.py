import importlib.util
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException

import app.database as db
from app.services.quality_rules_service import (
    compare_executions,
    create_rule,
    delete_rule,
    get_rule,
    list_executions,
    list_rules,
    rule_history,
    run_rules,
    set_rule_active,
    update_rule,
)


class QualityRulesTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.old_db_path = db.DB_PATH
        db.DB_PATH = Path(self.temp.name) / "quality-rules.sqlite"
        db.init_db()
        with db.get_connection() as conn:
            conn.execute('''CREATE TABLE "rule_sample" (
                id INTEGER, amount REAL, label TEXT, blank TEXT, fixed TEXT
            )''')
            cursor = conn.execute(
                "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('silver','rule_sample',4)"
            )
            self.dataset_id = cursor.lastrowid
            conn.execute("INSERT INTO dataset_metadata(dataset_id) VALUES(?)", (self.dataset_id,))
            conn.executemany(
                "INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?,?,?,?,1)",
                [(self.dataset_id, name, typ, pos) for pos, (name, typ) in enumerate([
                    ("id", "INTEGER"), ("amount", "REAL"), ("label", "TEXT"),
                    ("blank", "TEXT"), ("fixed", "TEXT"),
                ])],
            )
            conn.executemany(
                "INSERT INTO rule_sample VALUES(?,?,?,?,?)",
                [(1, 10.5, "alpha", "", "x"), (2, 10.5, "beta", "   ", "x"),
                 (2, 10.5, "beta", "   ", "x"), (3, "bad", None, "ok", "x")],
            )

    def tearDown(self):
        db.DB_PATH = self.old_db_path
        self.temp.cleanup()

    def add(self, name, kind, column=None, params=None, severity="medium", active=True):
        return create_rule("silver", "rule_sample", {
            "name": name, "description": "test rule", "column_name": column,
            "rule_type": kind, "parameters": params or {}, "severity": severity, "is_active": active,
        })

    def test_rule_crud_activation_and_column_validation(self):
        rule = self.add("Label required", "not_null", "label")
        self.assertTrue(rule["is_active"])
        self.assertEqual(get_rule("silver", "rule_sample", rule["id"])["name"], "Label required")
        patched = update_rule("silver", "rule_sample", rule["id"], {"name": "Label is required", "severity": "high"})
        self.assertEqual(patched["severity"], "high")
        self.assertEqual(set_rule_active("silver", "rule_sample", rule["id"], False)["is_active"], False)
        self.assertEqual(list_rules("silver", "rule_sample", active=True)["items"], [])
        self.assertEqual(set_rule_active("silver", "rule_sample", rule["id"], True)["is_active"], True)
        delete_rule("silver", "rule_sample", rule["id"])
        with self.assertRaises(HTTPException) as missing:
            get_rule("silver", "rule_sample", rule["id"])
        self.assertEqual(missing.exception.status_code, 404)
        with self.assertRaises(HTTPException) as missing_column:
            self.add("Bad column", "not_null", "not_here")
        self.assertEqual(missing_column.exception.status_code, 404)
        with self.assertRaises(HTTPException) as missing_dataset:
            create_rule("silver", "not_here", {"name": "x", "rule_type": "not_null", "parameters": {}, "column_name": "x"})
        self.assertEqual(missing_dataset.exception.status_code, 404)

    def test_rule_parameters_are_validated(self):
        invalid = [
            ("max_null_percentage", "label", {"max_percentage": 101}),
            ("range", "amount", {"min": 10, "max": 2}),
            ("text_length", "label", {"min": -1}),
            ("allowed_values", "label", {"values": []}),
            ("regex", "label", {"pattern": "["}),
            ("expected_type", "label", {"expected_type": "money"}),
            ("unique_combination", None, {"columns": ["id", "missing"]}),
        ]
        for kind, column, params in invalid:
            with self.subTest(kind=kind, params=params):
                with self.assertRaises(HTTPException) as rejected:
                    self.add("invalid", kind, column, params)
                self.assertIn(rejected.exception.status_code, (404, 422))
        with self.assertRaises(HTTPException) as unsafe_regex:
            self.add("unsafe", "regex", "label", {"pattern": "(a+)+$"})
        self.assertEqual(unsafe_regex.exception.status_code, 422)

    def test_all_rule_families_evaluate_real_rows_with_counts(self):
        rules = [
            self.add("required", "not_null", "label"),
            self.add("null cap", "max_null_percentage", "label", {"max_percentage": 0}),
            self.add("no empty", "no_empty_strings", "blank"),
            self.add("no spaces", "no_whitespace_only", "blank"),
            self.add("unique label", "unique", "label"),
            self.add("unique pair", "unique_combination", None, {"columns": ["id", "amount"]}),
            self.add("allowed", "allowed_values", "label", {"values": ["alpha"]}),
            self.add("prohibited", "prohibited_values", "label", {"values": ["beta"]}),
            self.add("pattern", "regex", "label", {"pattern": "^(alpha|beta)$"}),
            self.add("range", "range", "amount", {"min": 0, "max": 20}),
            self.add("length", "text_length", "label", {"min": 2, "max": 5}),
            self.add("numeric", "expected_type", "amount", {"expected_type": "numeric"}),
        ]
        result = run_rules("silver", "rule_sample")
        self.assertEqual(result["rules_total"], len(rules))
        self.assertEqual(result["execution_status"], "complete")
        by_name = {item["rule_name"]: item for item in result["results"]}
        self.assertEqual(by_name["required"]["affected_count"], 1)
        self.assertEqual(by_name["no empty"]["affected_count"], 1)
        self.assertEqual(by_name["no spaces"]["affected_count"], 2)
        self.assertEqual(by_name["unique label"]["affected_count"], 2)
        self.assertEqual(by_name["unique pair"]["affected_count"], 2)
        self.assertEqual(by_name["range"]["affected_count"], 1)
        self.assertEqual(by_name["numeric"]["affected_count"], 1)
        self.assertLessEqual(len(by_name["unique label"]["details"]["sample_rowids"]), 5)
        self.assertLess(result["rules_score"], 100)
        self.assertLessEqual(result["combined_score"], result["profile_score"])

    def test_execution_history_comparison_and_deleted_rule_snapshot(self):
        rule = self.add("Unique labels", "unique", "label", severity="high")
        baseline = run_rules("silver", "rule_sample")
        with db.get_connection() as conn:
            conn.execute("UPDATE rule_sample SET label='gamma' WHERE rowid=3")
        current = run_rules("silver", "rule_sample")
        comparison = compare_executions("silver", "rule_sample", baseline["execution_id"], current["execution_id"])
        self.assertEqual(comparison["rules"][0]["change"], "improved")
        self.assertGreater(comparison["score_deltas"]["rules_score"], 0)
        reversed_comparison = compare_executions("silver", "rule_sample", current["execution_id"], baseline["execution_id"])
        self.assertEqual(reversed_comparison["rules"][0]["change"], "worsened")
        history = rule_history("silver", "rule_sample", rule["id"], page=1, page_size=10)
        self.assertEqual(history["total"], 2)
        self.assertEqual(list_executions("silver", "rule_sample")["total"], 2)
        delete_rule("silver", "rule_sample", rule["id"])
        self.assertEqual(rule_history("silver", "rule_sample", rule["id"])["total"], 2)
        detail = list_executions("silver", "rule_sample")["items"][0]
        self.assertEqual(detail["score_method"], "worst_severity_adjusted_failure_v1")

    def test_missing_column_at_execution_is_an_error_not_a_pass(self):
        self.add("Column required", "not_null", "label")
        with db.get_connection() as conn:
            conn.execute("ALTER TABLE rule_sample DROP COLUMN label")
        result = run_rules("silver", "rule_sample")
        self.assertEqual(result["execution_errors"], 1)
        self.assertEqual(result["results"][0]["status"], "error")
        self.assertEqual(result["execution_status"], "failed")

    def test_no_active_rules_and_http_routes_registered(self):
        self.add("inactive", "not_null", "label", active=False)
        result = run_rules("silver", "rule_sample")
        self.assertEqual(result["execution_status"], "no_rules")
        self.assertEqual(result["rules_total"], 0)
        from app.main import app
        paths = app.openapi()["paths"]
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/rules", paths)
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/rules/evaluate", paths)
        self.assertIn("/api/quality/datasets/{schema_name}/{table_name}/rule-evaluations/compare/{baseline_id}/{comparison_id}", paths)

    def test_v8_migration_is_idempotent_and_relations_are_constrained(self):
        db.init_db()
        db.init_db()
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM schema_migrations WHERE version=8").fetchone()[0], 1)
            self.assertEqual({row["table"] for row in conn.execute("PRAGMA foreign_key_list(quality_rules)")}, {"datasets_catalog"})
            self.assertEqual({row["table"] for row in conn.execute("PRAGMA foreign_key_list(quality_rule_results)")}, {"quality_rules", "quality_rule_executions"})

    @unittest.skipUnless(importlib.util.find_spec("httpx2"), "Starlette TestClient requiere httpx2")
    def test_rules_http_endpoints(self):
        from fastapi.testclient import TestClient
        from app.main import app

        base = "/api/quality/datasets/silver/rule_sample"
        with TestClient(app) as client:
            response = client.post(base + "/rules", json={
                "name": "Required label", "rule_type": "not_null", "column_name": "label", "parameters": {},
            })
            self.assertEqual(response.status_code, 201)
            rule_id = response.json()["id"]
            self.assertEqual(client.post(f"{base}/rules/{rule_id}/deactivate").json()["is_active"], False)
            self.assertEqual(client.patch(f"{base}/rules/{rule_id}", json={"severity": "high"}).status_code, 200)
            run = client.post(base + "/rules/evaluate")
            self.assertEqual(run.status_code, 201)
            self.assertEqual(client.get(base + "/rule-evaluations").json()["total"], 1)
            self.assertEqual(client.delete(f"{base}/rules/{rule_id}").status_code, 204)


if __name__ == "__main__":
    unittest.main()
