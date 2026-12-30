import asyncio
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path

from fastapi import HTTPException
from fastapi.testclient import TestClient

import app.database as db
from app.main import app
from app.services.audit_service import list_audit_events, list_dataset_audit, record_event
from app.services.lineage_service import (
    create_lineage_relation,
    delete_lineage_relation,
    get_dataset_lineage,
    list_dependencies,
)
from app.services.upload_service import import_csv_to_sqlite


class UploadStub:
    filename = "source.csv"

    async def read(self):
        return b"id,value\n1,a\n2,b\n"


class LineageAuditTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.old_db_path = db.DB_PATH
        db.DB_PATH = Path(self.temp.name) / "lineage-audit.sqlite"
        db.init_db()
        self.ids = {}
        with db.get_connection() as conn:
            for schema, table in (("bronze", "raw_data"), ("silver", "clean_data"), ("gold", "mart_data")):
                conn.execute(f'CREATE TABLE "{table}" (id INTEGER, value TEXT)')
                cursor = conn.execute(
                    "INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES(?,?,0)",
                    (schema, table),
                )
                self.ids[table] = cursor.lastrowid
                conn.execute("INSERT INTO dataset_metadata(dataset_id) VALUES(?)", (cursor.lastrowid,))

    def tearDown(self):
        db.DB_PATH = self.old_db_path
        self.temp.cleanup()

    def create_edge(self, source="raw_data", target="clean_data", relation_type="transforms"):
        return create_lineage_relation(
            source_schema="bronze" if source == "raw_data" else ("silver" if source == "clean_data" else "gold"),
            source_table=source,
            target_schema="silver" if target == "clean_data" else ("gold" if target == "mart_data" else "bronze"),
            target_table=target,
            relation_type=relation_type,
            description="Transformación registrada explícitamente",
        )

    def test_v6_migration_is_idempotent_and_has_expected_foreign_keys(self):
        db.init_db()
        db.init_db()
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM schema_migrations WHERE version=6").fetchone()[0], 1)
            lineage_fks = conn.execute("PRAGMA foreign_key_list(dataset_lineage)").fetchall()
            self.assertEqual({row["table"] for row in lineage_fks}, {"datasets_catalog"})
            audit_fks = conn.execute("PRAGMA foreign_key_list(audit_log)").fetchall()
            self.assertEqual({row["table"] for row in audit_fks}, {"datasets_catalog"})

    def test_lineage_dependencies_dependents_duplicate_missing_and_cycles(self):
        relation = self.create_edge()
        self.assertEqual(relation["source"]["table_name"], "raw_data")
        self.assertEqual(list_dependencies("silver", "clean_data", direction="dependencies")["items"][0]["id"], relation["id"])
        self.assertEqual(list_dependencies("bronze", "raw_data", direction="dependents")["items"][0]["id"], relation["id"])
        with self.assertRaises(HTTPException) as duplicate:
            self.create_edge()
        self.assertEqual(duplicate.exception.status_code, 409)
        with self.assertRaises(HTTPException) as missing:
            create_lineage_relation(
                source_schema="bronze", source_table="missing", target_schema="silver",
                target_table="clean_data", relation_type="transforms",
            )
        self.assertEqual(missing.exception.status_code, 404)
        self.create_edge("clean_data", "mart_data", "aggregates")
        with self.assertRaises(HTTPException) as cycle:
            create_lineage_relation(
                source_schema="gold", source_table="mart_data", target_schema="bronze",
                target_table="raw_data", relation_type="feeds",
            )
        self.assertEqual(cycle.exception.status_code, 409)
        delete_lineage_relation(relation["id"])
        self.assertEqual(list_dependencies("silver", "clean_data", direction="dependencies")["items"], [])

    def test_origin_is_reported_unavailable_without_source_evidence(self):
        result = get_dataset_lineage("bronze", "raw_data")
        self.assertFalse(result["origin"]["available"])
        self.assertIsNone(result["origin"]["file_name"])
        self.assertEqual(result["upload_history"], [])

    def test_csv_append_replace_and_audit_commit_together(self):
        asyncio.run(import_csv_to_sqlite(UploadStub(), "bronze", "uploaded", "replace"))
        asyncio.run(import_csv_to_sqlite(UploadStub(), "bronze", "uploaded", "append"))
        lineage = get_dataset_lineage("bronze", "uploaded")
        self.assertTrue(lineage["origin"]["available"])
        self.assertEqual(lineage["origin"]["file_name"], "source.csv")
        self.assertEqual(lineage["origin"]["operation"], "append")
        self.assertEqual(len(lineage["upload_history"]), 2)
        history_ids = {entry["id"] for entry in lineage["upload_history"]}
        events = list_dataset_audit("bronze", "uploaded", page_size=20)
        succeeded = [item for item in events["items"] if item["event_type"] == "dataset.upload.succeeded"]
        self.assertEqual(len(succeeded), 2)
        self.assertTrue(all(item["details"]["upload_id"] in history_ids for item in succeeded))
        self.assertEqual(sum(item["event_type"] == "dataset.created" for item in events["items"]), 1)

    def test_audit_filters_pagination_and_transaction_rollback(self):
        cutoff = datetime.now(timezone.utc) - timedelta(days=1)
        with db.get_connection() as conn:
            record_event(
                conn, event_type="test.one", resource_type="dataset", dataset_id=self.ids["raw_data"],
                resource_name="bronze.raw_data", description="first", details={"n": 1},
            )
            record_event(
                conn, event_type="test.two", resource_type="dataset", dataset_id=self.ids["raw_data"],
                resource_name="bronze.raw_data", description="second", details={"n": 2},
            )
        page = list_audit_events(event_type="test.one", start_at=cutoff, page=1, page_size=1)
        self.assertEqual(page["total"], 1)
        self.assertEqual(page["items"][0]["details"], {"n": 1})
        scoped = list_dataset_audit("bronze", "raw_data", event_type="test.two")
        self.assertEqual(scoped["total"], 1)
        self.assertEqual(list_audit_events(event_type="test", page=1, page_size=1)["items"], [])
        with self.assertRaises(RuntimeError):
            with db.get_connection() as conn:
                conn.execute("BEGIN IMMEDIATE")
                record_event(conn, event_type="test.rollback", resource_type="dataset")
                raise RuntimeError("force rollback")
        self.assertEqual(list_audit_events(event_type="test.rollback")["total"], 0)

    def test_dataset_delete_cascades_lineage_but_keeps_audit_snapshot(self):
        self.create_edge()
        with db.get_connection() as conn:
            record_event(
                conn, event_type="dataset.deleted", resource_type="dataset", resource_id=self.ids["raw_data"],
                resource_name="bronze.raw_data", dataset_id=self.ids["raw_data"], description="snapshot",
            )
            conn.execute("DELETE FROM datasets_catalog WHERE id=?", (self.ids["raw_data"],))
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM dataset_lineage").fetchone()[0], 0)
            event = conn.execute("SELECT dataset_id,resource_name FROM audit_log WHERE event_type='dataset.deleted'").fetchone()
        self.assertIsNone(event["dataset_id"])
        self.assertEqual(event["resource_name"], "bronze.raw_data")

    def test_http_lineage_and_audit_endpoints(self):
        with TestClient(app) as client:
            created = client.post("/api/governance/lineage", json={
                "source_schema": "bronze", "source_table": "raw_data",
                "target_schema": "silver", "target_table": "clean_data",
                "relation_type": "transforms", "description": "registered",
            })
            self.assertEqual(created.status_code, 201, created.text)
            self.assertEqual(client.post("/api/governance/lineage", json={
                "source_schema": "bronze", "source_table": "raw_data",
                "target_schema": "silver", "target_table": "clean_data", "relation_type": "transforms",
            }).status_code, 409)
            self.assertEqual(client.post("/api/governance/lineage", json={
                "source_schema": "bronze", "source_table": "missing",
                "target_schema": "silver", "target_table": "clean_data", "relation_type": "transforms",
            }).status_code, 404)
            self.assertEqual(client.post("/api/governance/lineage", json={
                "source_schema": "bronze", "source_table": "raw_data",
                "target_schema": "bronze", "target_table": "raw_data", "relation_type": "same",
            }).status_code, 422)
            self.assertEqual(client.get("/api/governance/datasets/silver/clean_data/lineage/dependencies").status_code, 200)
            audit = client.get("/api/governance/audit?page=1&page_size=1&event_type=lineage.relationship.created")
            self.assertEqual(audit.status_code, 200)
            self.assertEqual(audit.json()["total"], 1)
            self.assertEqual(audit.json()["page_size"], 1)
            self.assertEqual(client.get("/api/governance/audit?page_size=201").status_code, 422)
            self.assertEqual(client.delete(f"/api/governance/lineage/{created.json()['id']}").status_code, 204)

    def test_failed_csv_upload_records_failure_and_never_success(self):
        with TestClient(app) as client:
            response = client.post(
                "/api/upload/csv",
                files={"file": ("empty.csv", b"", "text/csv")},
                data={"schema_name": "bronze", "mode": "replace", "table_name": "failed_upload"},
            )
            self.assertEqual(response.status_code, 400)
        failed = list_audit_events(event_type="dataset.upload.failed")
        succeeded = list_audit_events(event_type="dataset.upload.succeeded")
        self.assertEqual(failed["total"], 1)
        self.assertEqual(succeeded["total"], 0)
        self.assertEqual(failed["items"][0]["details"]["file_name"], "empty.csv")


if __name__ == "__main__":
    unittest.main()
