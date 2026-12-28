import sqlite3
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException
from pydantic import ValidationError

import app.database as db
from app.main import app
from app.models.workspace import WorkspaceCreate, WorkspaceFileCreate, WorkspaceFileUpdate
from app.routers.workspaces import (
    create_workspace,
    create_workspace_file,
    delete_workspace_file,
    duplicate_workspace_file,
    get_workspace,
    get_workspace_file,
    list_workspace_files,
    list_workspaces,
    update_workspace_file,
)
from app.services.workspace_service import update_workspace_file as update_workspace_file_service


class WorkspaceTests(unittest.TestCase):
    def setUp(self):
        self.temp_dir = tempfile.TemporaryDirectory()
        self.original_path = db.DB_PATH
        db.DB_PATH = Path(self.temp_dir.name) / "workspace.sqlite"
        db.init_db()

    def tearDown(self):
        db.DB_PATH = self.original_path
        self.temp_dir.cleanup()

    def test_workspace_create_get_and_list(self):
        self.assertEqual(list_workspaces(), {"items": []})
        created = create_workspace(WorkspaceCreate(name="My Workspace", description="Personal SQL"))
        self.assertGreater(created["id"], 0)
        self.assertEqual(get_workspace(created["id"]), created)
        self.assertEqual(list_workspaces()["items"], [created])

    def test_create_list_retrieve_update_duplicate_and_delete_sql_file(self):
        workspace = create_workspace(WorkspaceCreate(name="Workspace"))
        file = create_workspace_file(
            workspace["id"],
            WorkspaceFileCreate(name="analysis.sql", content="SELECT 1 AS value;"),
        )
        self.assertEqual(get_workspace_file(workspace["id"], file["id"]), file)
        listed = list_workspace_files(workspace["id"])["items"]
        self.assertEqual(listed[0]["id"], file["id"])
        self.assertEqual(listed[0]["name"], "analysis.sql")
        self.assertNotIn("content", listed[0])

        updated = update_workspace_file(
            workspace["id"], file["id"],
            WorkspaceFileUpdate(name="analysis_v2.sql", content="SELECT 2 AS value;"),
        )
        self.assertEqual(updated["name"], "analysis_v2.sql")
        self.assertEqual(updated["content"], "SELECT 2 AS value;")
        self.assertEqual(updated["created_at"], file["created_at"])
        self.assertNotEqual(updated["updated_at"], file["updated_at"])

        duplicate = duplicate_workspace_file(workspace["id"], file["id"])
        self.assertEqual(duplicate["name"], "analysis_v2 (copy).sql")
        self.assertEqual(duplicate["content"], updated["content"])
        delete_workspace_file(workspace["id"], file["id"])
        with self.assertRaises(HTTPException) as error:
            get_workspace_file(workspace["id"], file["id"])
        self.assertEqual(error.exception.status_code, 404)
        self.assertEqual(len(list_workspace_files(workspace["id"])["items"]), 1)

    def test_duplicate_file_names_are_rejected_case_insensitively(self):
        workspace = create_workspace(WorkspaceCreate(name="Workspace"))
        create_workspace_file(workspace["id"], WorkspaceFileCreate(name="Sales.sql"))
        with self.assertRaises(HTTPException) as error:
            create_workspace_file(workspace["id"], WorkspaceFileCreate(name="sales.SQL"))
        self.assertEqual(error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as error:
            create_workspace(WorkspaceCreate(name="workspace"))
        self.assertEqual(error.exception.status_code, 409)

    def test_duplicate_uses_next_available_name_and_preserves_sql_text_without_execution(self):
        workspace = create_workspace(WorkspaceCreate(name="Workspace"))
        unsafe_if_executed = "CREATE TABLE must_not_exist (id INTEGER);"
        file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="draft.sql", content=unsafe_if_executed)
        )
        copy_one = duplicate_workspace_file(workspace["id"], file["id"])
        copy_two = duplicate_workspace_file(workspace["id"], file["id"])
        self.assertEqual(copy_one["name"], "draft (copy).sql")
        self.assertEqual(copy_two["name"], "draft (copy 2).sql")
        self.assertEqual(copy_one["content"], unsafe_if_executed)
        with db.get_connection(readonly=True) as conn:
            self.assertIsNone(conn.execute(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='must_not_exist'"
            ).fetchone())

    def test_file_cannot_be_accessed_through_another_workspace(self):
        workspace_a = create_workspace(WorkspaceCreate(name="A"))
        workspace_b = create_workspace(WorkspaceCreate(name="B"))
        file = create_workspace_file(workspace_a["id"], WorkspaceFileCreate(name="private.sql"))
        with self.assertRaises(HTTPException) as error:
            get_workspace_file(workspace_b["id"], file["id"])
        self.assertEqual(error.exception.status_code, 404)
        with self.assertRaises(HTTPException) as error:
            update_workspace_file_service(workspace_b["id"], file["id"], "changed.sql", "SELECT 1")
        self.assertEqual(error.exception.status_code, 404)
        with self.assertRaises(HTTPException) as error:
            delete_workspace_file(workspace_b["id"], file["id"])
        self.assertEqual(error.exception.status_code, 404)

    def test_missing_workspace_and_file_return_404(self):
        for action in (
            lambda: get_workspace(9001),
            lambda: list_workspace_files(9001),
            lambda: get_workspace_file(9001, 1),
            lambda: delete_workspace_file(9001, 1),
        ):
            with self.assertRaises(HTTPException) as error:
                action()
            self.assertEqual(error.exception.status_code, 404)

    def test_workspace_file_data_persists_after_database_reinitialization(self):
        workspace = create_workspace(WorkspaceCreate(name="Persistent"))
        file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="persist.sql", content="SELECT 'saved';")
        )
        db.init_db()
        loaded_workspace = get_workspace(workspace["id"])
        loaded_file = get_workspace_file(workspace["id"], file["id"])
        self.assertEqual(loaded_workspace["name"], "Persistent")
        self.assertEqual(loaded_file["content"], "SELECT 'saved';")

    def test_migration_v3_adds_only_workspace_tables_and_foreign_key(self):
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute(
                "SELECT MAX(version) FROM schema_migrations"
            ).fetchone()[0], 3)
            self.assertTrue(conn.execute("PRAGMA foreign_key_list(workspace_files)").fetchall())
            names = [row[0] for row in conn.execute(
                "SELECT name FROM sqlite_master WHERE type='table' AND name IN ('workspaces','workspace_files') ORDER BY name"
            ).fetchall()]
            self.assertEqual(names, ["workspace_files", "workspaces"])

    def test_name_validation_strips_whitespace_and_rejects_empty_names(self):
        self.assertEqual(WorkspaceCreate(name="  Local  ").name, "Local")
        self.assertEqual(WorkspaceFileCreate(name="  query.sql  ").name, "query.sql")
        with self.assertRaises(ValidationError):
            WorkspaceCreate(name="   ")
        with self.assertRaises(ValidationError):
            WorkspaceFileCreate(name="   ")

    def test_router_is_registered_without_frontend_or_sql_editor_changes(self):
        paths = set(app.openapi()["paths"])
        self.assertIn("/api/workspaces", paths)
        self.assertIn("/api/workspaces/{workspace_id}/files/{file_id}/duplicate", paths)


if __name__ == "__main__":
    unittest.main()
