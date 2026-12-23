import asyncio
import json
import sqlite3
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from fastapi import HTTPException
from pydantic import ValidationError

import app.database as db
from app.routers.saved_queries import SavedQueryIn, create_saved_query, delete_saved_query, list_saved_queries
from app.services.database_service import get_catalog, get_database_tree, get_table_details, update_catalog
from app.services.dashboard_service import get_dashboard_summary
from app.services.query_service import execute_readonly_query
from app.services.upload_service import import_csv_to_sqlite, validate_identifier, validate_schema
from app.services.metadata_utils import decode_provenance
from app.routers.databases import CatalogUpdate, CreateTableRequest, ColumnDefinition, create_table


class UploadFileStub:
    filename = "demo.csv"
    async def read(self):
        return b"id,name\n1,Ana\n2,Leo\n"


class SingleColumnUploadStub:
    filename = "demo_append.csv"
    async def read(self):
        return b"id\n3\n"


class ReplacementUploadStub:
    filename = "demo_replace.csv"
    async def read(self):
        return b"id,total\n4,25.5\n"


class QuotedHeaderUploadStub:
    filename = "quoted.csv"
    async def read(self):
        return b'"a,b",value\n1,2\n'


class DuplicateQuotedHeaderUploadStub:
    filename = "duplicate.csv"
    async def read(self):
        return b'"a,b","a,b"\n1,2\n'


class DatabaseCompletionTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = db.DB_PATH
        db.DB_PATH = Path(self.tmp.name) / "db.sqlite"
        db.init_db()

    def tearDown(self):
        db.DB_PATH = self.path
        self.tmp.cleanup()

    def test_versioned_migration_and_foreign_keys(self):
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("PRAGMA foreign_keys").fetchone()[0], 1)
            self.assertEqual(conn.execute("SELECT version FROM schema_migrations").fetchone()[0], 1)
            self.assertTrue(conn.execute("PRAGMA foreign_key_list(dataset_columns)").fetchall())

    def test_readonly_connection_does_not_create_database_directory(self):
        missing = Path(self.tmp.name) / "missing" / "db.sqlite"
        db.DB_PATH = missing
        with self.assertRaises(FileNotFoundError):
            with db.get_connection(readonly=True):
                self.fail("La conexión de solo lectura no debe abrir una base inexistente.")
        self.assertFalse(missing.parent.exists())

    def test_csv_replace_append_catalog_columns_history_and_restart(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "replace"))
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "append"))
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM demo").fetchone()[0], 4)
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM upload_history").fetchone()[0], 2)
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM dataset_columns").fetchone()[0], 2)
        db.init_db()
        self.assertEqual(get_table_details("bronze", "demo")["row_count"], 4)
        self.assertEqual(get_database_tree()["schemas"]["bronze"], ["demo"])

    def test_saved_query_and_readonly_sql(self):
        row = create_saved_query(SavedQueryIn(name="demo", sql="SELECT 1"))
        self.assertEqual(list_saved_queries()[0]["id"], row["id"])
        result = execute_readonly_query("SELECT 1 AS value")
        self.assertEqual(result["rows"], [[1]])
        delete_saved_query(row["id"])
        self.assertEqual(list_saved_queries(), [])

    def test_create_table_endpoint_service(self):
        result = create_table(CreateTableRequest(schema_name="silver", table_name="new_data", columns=[ColumnDefinition(name="id",type="INTEGER")]))
        self.assertEqual(result["schema_name"], "silver")
        self.assertEqual(get_table_details("silver", "new_data")["columns"][0]["name"], "id")

    def test_provenance_round_trip_preserves_unicode_quotes_and_other_keys(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "replace"))
        owner = 'D\'Ángelo "Data" \\ 東京 🧪'
        description = 'Capa “ventas” — información ñ'
        updated = update_catalog("demo", description, owner)
        self.assertEqual(updated["owner"], owner)
        item = next(row for row in get_catalog() if row["table_name"] == "demo")
        self.assertEqual(item["owner"], owner)
        self.assertEqual(item["description"], description)
        with db.get_connection(readonly=True) as conn:
            metadata = conn.execute("SELECT provenance FROM dataset_metadata WHERE dataset_id=(SELECT id FROM datasets_catalog WHERE table_name='demo')").fetchone()
        provenance = json.loads(metadata["provenance"])
        self.assertEqual(provenance["operation"], "replace")
        self.assertEqual(provenance["owner"], owner)

    def test_invalid_existing_provenance_is_readable_and_preserved_on_update(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "replace"))
        raw_value = 'legacy { "owner": "unclosed ñ \\ '
        with db.get_connection() as conn:
            conn.execute("UPDATE dataset_metadata SET provenance=? WHERE dataset_id=(SELECT id FROM datasets_catalog WHERE table_name='demo')", (raw_value,))
        before = next(row for row in get_catalog() if row["table_name"] == "demo")
        self.assertEqual(before["owner"], "ACCOUNTADMIN")
        update_catalog("demo", "actualizado", "Equipo Ñ")
        with db.get_connection(readonly=True) as conn:
            value = conn.execute("SELECT provenance FROM dataset_metadata WHERE dataset_id=(SELECT id FROM datasets_catalog WHERE table_name='demo')").fetchone()["provenance"]
        decoded = json.loads(value)
        self.assertEqual(decoded["_legacy_raw"], raw_value)
        self.assertEqual(decoded["owner"], "Equipo Ñ")

    def test_append_and_replace_keep_physical_columns_and_metadata_consistent(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "replace"))
        update_catalog("demo", "dataset protegido", "Propietario Ñ")
        asyncio.run(import_csv_to_sqlite(SingleColumnUploadStub(), "bronze", "demo", "append"))
        details = get_table_details("bronze", "demo")
        self.assertEqual([column["name"] for column in details["columns"]], ["id", "name"])
        with db.get_connection(readonly=True) as conn:
            meta = conn.execute("""SELECT c.column_name,c.data_type,c.ordinal_position,m.source_file,m.file_size_bytes,
                m.provenance,d.row_count FROM dataset_columns c JOIN datasets_catalog d ON d.id=c.dataset_id
                JOIN dataset_metadata m ON m.dataset_id=d.id WHERE d.table_name='demo' ORDER BY c.ordinal_position""").fetchall()
        self.assertEqual([row["column_name"] for row in meta], ["id", "name"])
        self.assertEqual(meta[0]["source_file"], "demo_append.csv")
        self.assertEqual(meta[0]["row_count"], 3)
        self.assertEqual(json.loads(meta[0]["provenance"])["operation"], "append")
        self.assertEqual(json.loads(meta[0]["provenance"])["owner"], "Propietario Ñ")
        asyncio.run(import_csv_to_sqlite(ReplacementUploadStub(), "bronze", "demo", "replace"))
        replaced = get_table_details("bronze", "demo")
        self.assertEqual([column["name"] for column in replaced["columns"]], ["id", "total"])
        self.assertEqual(replaced["row_count"], 1)
        with db.get_connection(readonly=True) as conn:
            cols = conn.execute("SELECT column_name FROM dataset_columns WHERE dataset_id=(SELECT id FROM datasets_catalog WHERE table_name='demo') ORDER BY ordinal_position").fetchall()
        self.assertEqual([row["column_name"] for row in cols], ["id", "total"])
        self.assertEqual(next(row for row in get_catalog() if row["table_name"] == "demo")["owner"], "Propietario Ñ")

    def test_provenance_decoder_handles_null_and_non_json_constants_without_loss(self):
        self.assertEqual(decode_provenance(None), {})
        self.assertEqual(decode_provenance("null"), {"_legacy_value": None})
        self.assertEqual(decode_provenance("[1, null, \"ñ\"]"), {"_legacy_value": [1, None, "ñ"]})
        self.assertEqual(decode_provenance("NaN"), {"_legacy_raw": "NaN"})

    def test_invalid_identifiers_layers_and_numeric_bounds_are_rejected(self):
        for value in ("bad-name", "", "name.with.dot", None):
            with self.subTest(value=value), self.assertRaises(HTTPException):
                validate_identifier(value)
        for value in ("platinum", "", None):
            with self.subTest(schema=value), self.assertRaises(HTTPException):
                validate_schema(value)
        with self.assertRaises(ValidationError):
            CatalogUpdate(owner="   ")
        with self.assertRaises(ValidationError):
            SavedQueryIn(name="   ", sql="SELECT 1")
        with db.get_connection() as conn:
            with self.assertRaises(sqlite3.IntegrityError):
                conn.execute("INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('bronze','negative',-1)")
        with db.get_connection() as conn:
            cur = conn.execute("INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('bronze','sized',0)")
            with self.assertRaises(sqlite3.IntegrityError):
                conn.execute("INSERT INTO dataset_metadata(dataset_id,file_size_bytes) VALUES(?,?)", (cur.lastrowid, -1))

    def test_csv_quoted_column_names_and_duplicate_detection(self):
        result = asyncio.run(import_csv_to_sqlite(QuotedHeaderUploadStub(), "gold", "quoted", "replace"))
        self.assertEqual(result["columns"], ["a,b", "value"])
        self.assertEqual([c["name"] for c in get_table_details("gold", "quoted")["columns"]], ["a,b", "value"])
        with self.assertRaises(HTTPException):
            asyncio.run(import_csv_to_sqlite(DuplicateQuotedHeaderUploadStub(), "gold", "duplicate", "replace"))
        with db.get_connection(readonly=True) as conn:
            self.assertIsNone(conn.execute("SELECT id FROM datasets_catalog WHERE table_name='duplicate'").fetchone())

    def test_failed_metadata_update_rolls_back_without_partial_changes(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "demo", "replace"))
        update_catalog("demo", "original", "Owner inicial")
        with db.get_connection() as conn:
            conn.execute("""CREATE TRIGGER reject_metadata_update BEFORE UPDATE ON dataset_metadata
                BEGIN SELECT RAISE(ABORT, 'simulated metadata failure'); END""")
        with self.assertRaises(sqlite3.IntegrityError):
            update_catalog("demo", "parcial", "Owner nuevo")
        item = next(row for row in get_catalog() if row["table_name"] == "demo")
        self.assertEqual(item["description"], "original")
        self.assertEqual(item["owner"], "Owner inicial")

    def test_same_physical_name_cannot_be_reused_across_layers(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "shared", "replace"))
        for operation in ("append", "replace"):
            with self.subTest(operation=operation), self.assertRaises(HTTPException) as error:
                asyncio.run(import_csv_to_sqlite(UploadFileStub(), "silver", "shared", operation))
            self.assertEqual(error.exception.status_code, 409)
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM shared").fetchone()[0], 2)
            self.assertEqual(conn.execute("SELECT schema_name,table_name FROM datasets_catalog WHERE table_name='shared'").fetchall()[0]["schema_name"], "bronze")
            self.assertIsNone(conn.execute("SELECT id FROM datasets_catalog WHERE schema_name='silver' AND table_name='shared'").fetchone())
        self.assertEqual(get_table_details("bronze", "shared")["row_count"], 2)

    def test_append_and_replace_work_for_distinct_tables_in_all_layers(self):
        for schema in ("bronze", "silver", "gold"):
            table = f"{schema}_records"
            replace = asyncio.run(import_csv_to_sqlite(UploadFileStub(), schema, table, "replace"))
            appended = asyncio.run(import_csv_to_sqlite(UploadFileStub(), schema, table, "append"))
            self.assertEqual(replace["total_rows"], 2)
            self.assertEqual(appended["total_rows"], 4)
            detail = get_table_details(schema, table)
            self.assertEqual(detail["row_count"], 4)
            self.assertEqual([column["name"] for column in detail["columns"]], ["id", "name"])
        with db.get_connection(readonly=True) as conn:
            rows = conn.execute("SELECT schema_name,table_name,row_count FROM datasets_catalog WHERE table_name IN ('bronze_records','silver_records','gold_records') ORDER BY schema_name").fetchall()
        self.assertEqual(len(rows), 3)
        self.assertEqual([row["row_count"] for row in rows], [4, 4, 4])

    def test_unregistered_physical_object_is_never_overwritten_or_adopted(self):
        with db.get_connection() as conn:
            conn.execute("CREATE TABLE orphan (value TEXT)")
            conn.execute("INSERT INTO orphan VALUES ('keep me')")
        with self.assertRaises(HTTPException) as upload_error:
            asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "orphan", "replace"))
        self.assertEqual(upload_error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as create_error:
            create_table(CreateTableRequest(schema_name="silver", table_name="orphan", columns=[ColumnDefinition(name="value")]))
        self.assertEqual(create_error.exception.status_code, 409)
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT value FROM orphan").fetchone()[0], "keep me")
            self.assertIsNone(conn.execute("SELECT id FROM datasets_catalog WHERE table_name='orphan'").fetchone())

    def test_explorer_and_dashboard_reject_catalog_entries_without_physical_tables(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "gold", "stale", "replace"))
        with db.get_connection() as conn:
            conn.execute("DROP TABLE stale")
        with self.assertRaises(HTTPException) as detail_error:
            get_table_details("gold", "stale")
        self.assertEqual(detail_error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as tree_error:
            get_database_tree()
        self.assertEqual(tree_error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as dashboard_error:
            get_dashboard_summary("stale")
        self.assertEqual(dashboard_error.exception.status_code, 409)

    def test_ambiguous_catalog_name_is_rejected_instead_of_resolving_wrong_layer(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "bronze", "ambiguous", "replace"))
        with db.get_connection() as conn:
            conn.execute("INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES('silver','ambiguous',2)")
        with self.assertRaises(HTTPException) as error:
            get_table_details("bronze", "ambiguous")
        self.assertEqual(error.exception.status_code, 409)

    def test_replace_can_recreate_only_its_registered_missing_table(self):
        asyncio.run(import_csv_to_sqlite(UploadFileStub(), "silver", "restore_me", "replace"))
        with db.get_connection() as conn:
            conn.execute("DROP TABLE restore_me")
        with self.assertRaises(HTTPException):
            asyncio.run(import_csv_to_sqlite(UploadFileStub(), "silver", "restore_me", "append"))
        restored = asyncio.run(import_csv_to_sqlite(UploadFileStub(), "silver", "restore_me", "replace"))
        self.assertEqual(restored["total_rows"], 2)
        self.assertEqual(get_table_details("silver", "restore_me")["row_count"], 2)


if __name__ == "__main__":
    unittest.main()
