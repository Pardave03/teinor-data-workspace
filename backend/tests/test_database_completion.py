import asyncio
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import app.database as db
from app.routers.saved_queries import SavedQueryIn, create_saved_query, delete_saved_query, list_saved_queries
from app.services.database_service import get_database_tree, get_table_details
from app.services.query_service import execute_readonly_query
from app.services.upload_service import import_csv_to_sqlite
from app.routers.databases import CreateTableRequest, ColumnDefinition, create_table


class UploadFileStub:
    filename = "demo.csv"
    async def read(self):
        return b"id,name\n1,Ana\n2,Leo\n"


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
            db.get_connection(readonly=True)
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


if __name__ == "__main__":
    unittest.main()
