import sqlite3
import tempfile
import unittest
from pathlib import Path

from fastapi import HTTPException
from pydantic import ValidationError

import app.database as db
from app.main import app
from app.models.workspace import (
    WorkspaceCreate,
    WorkspaceFileCreate,
    WorkspaceFileUpdate,
)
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
from app.services.workspace_service import (
    create_workspace_folder,
    delete_workspace_folder,
    get_workspace_folder,
    list_folder_files,
    list_workspace_folders,
    move_workspace_file,
    move_workspace_folder,
    rename_workspace_folder,
    save_workspace_editor_file,
    update_workspace_file as update_workspace_file_service,
)
from app.services.query_service import execute_readonly_query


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

    def test_migration_v4_adds_folder_tables_and_foreign_keys(self):
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute(
                "SELECT MAX(version) FROM schema_migrations"
            ).fetchone()[0], 4)
            file_foreign_tables = {row["table"] for row in conn.execute("PRAGMA foreign_key_list(workspace_files)")}
            folder_foreign_tables = {row["table"] for row in conn.execute("PRAGMA foreign_key_list(workspace_folders)")}
            self.assertIn("workspace_folders", file_foreign_tables)
            self.assertIn("workspace_folders", folder_foreign_tables)
            self.assertIn("workspaces", folder_foreign_tables)
            names = [row[0] for row in conn.execute(
                "SELECT name FROM sqlite_master WHERE type='table' AND name IN ('workspaces','workspace_files','workspace_folders') ORDER BY name"
            ).fetchall()]
            self.assertEqual(names, ["workspace_files", "workspace_folders", "workspaces"])

    def test_migration_v4_keeps_existing_v3_files_at_the_workspace_root(self):
        current_path = db.DB_PATH
        db.DB_PATH = Path(self.temp_dir.name) / "version3.sqlite"
        try:
            with db.get_connection() as conn:
                conn.execute("CREATE TABLE schema_migrations(version INTEGER PRIMARY KEY)")
                conn.executemany("INSERT INTO schema_migrations(version) VALUES(?)", [(1,), (2,), (3,)])
                conn.execute("CREATE TABLE workspaces(id INTEGER PRIMARY KEY,name TEXT NOT NULL,description TEXT NOT NULL DEFAULT '',created_at TEXT NOT NULL DEFAULT '',updated_at TEXT NOT NULL DEFAULT '')")
                conn.execute("CREATE TABLE workspace_files(id INTEGER PRIMARY KEY,workspace_id INTEGER NOT NULL REFERENCES workspaces(id),name TEXT NOT NULL,content TEXT NOT NULL,created_at TEXT NOT NULL DEFAULT '',updated_at TEXT NOT NULL DEFAULT '',UNIQUE(workspace_id,name))")
                conn.execute("INSERT INTO workspaces(id,name) VALUES(1,'Legacy workspace')")
                conn.execute("INSERT INTO workspace_files(id,workspace_id,name,content) VALUES(9,1,'legacy.sql','SELECT 9;')")
            db.init_db()
            with db.get_connection(readonly=True) as conn:
                file_row = conn.execute("SELECT folder_id,name,content FROM workspace_files WHERE id=9").fetchone()
                self.assertIsNone(file_row["folder_id"])
                self.assertEqual(file_row["name"], "legacy.sql")
                self.assertEqual(file_row["content"], "SELECT 9;")
                self.assertEqual(conn.execute("SELECT MAX(version) FROM schema_migrations").fetchone()[0], 4)
        finally:
            db.DB_PATH = current_path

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
        self.assertIn("/api/workspaces/{workspace_id}/folders/{folder_id}/move", paths)
        self.assertIn("/api/workspaces/{workspace_id}/files/{file_id}/move", paths)
        self.assertIn("/api/workspaces/{workspace_id}/files/{file_id}/editor-save", paths)

    def test_editor_open_and_save_keep_file_identity_and_folder(self):
        workspace = create_workspace(WorkspaceCreate(name="Editor"))
        folder = create_workspace_folder(workspace["id"], "queries")
        file = create_workspace_file(
            workspace["id"],
            WorkspaceFileCreate(name="draft.sql", content="SELECT 1;", folder_id=folder["id"]),
        )
        opened = get_workspace_file(workspace["id"], file["id"])
        self.assertEqual(
            {key: opened[key] for key in ("id", "name", "content", "workspace_id", "folder_id", "created_at", "updated_at")},
            {key: file[key] for key in ("id", "name", "content", "workspace_id", "folder_id", "created_at", "updated_at")},
        )
        saved = save_workspace_editor_file(
            workspace["id"], file["id"], "SELECT 2;", opened["updated_at"]
        )
        self.assertEqual(saved["id"], file["id"])
        self.assertEqual(saved["workspace_id"], workspace["id"])
        self.assertEqual(saved["folder_id"], folder["id"])
        self.assertEqual(saved["content"], "SELECT 2;")
        self.assertNotEqual(saved["updated_at"], opened["updated_at"])

    def test_editor_save_rejects_stale_file_revision(self):
        workspace = create_workspace(WorkspaceCreate(name="Concurrent editor"))
        file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="shared.sql", content="SELECT 1;")
        )
        tab_a = get_workspace_file(workspace["id"], file["id"])
        tab_b = get_workspace_file(workspace["id"], file["id"])
        first_save = save_workspace_editor_file(
            workspace["id"], file["id"], "SELECT 2;", tab_a["updated_at"]
        )
        with self.assertRaises(HTTPException) as error:
            save_workspace_editor_file(
                workspace["id"], file["id"], "SELECT 3;", tab_b["updated_at"]
            )
        self.assertEqual(error.exception.status_code, 409)
        self.assertEqual(error.exception.detail["current_updated_at"], first_save["updated_at"])
        self.assertEqual(get_workspace_file(workspace["id"], file["id"])["content"], "SELECT 2;")

    def test_editor_revision_advances_monotonically_even_if_clock_does_not(self):
        workspace = create_workspace(WorkspaceCreate(name="Monotonic revision"))
        file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="revision.sql", content="SELECT 1;")
        )
        with db.get_connection() as conn:
            conn.execute(
                "UPDATE workspace_files SET updated_at='2999-12-31 23:59:59.999' WHERE id=?",
                (file["id"],),
            )
        current = get_workspace_file(workspace["id"], file["id"])
        first = save_workspace_editor_file(
            workspace["id"], file["id"], "SELECT 2;", current["updated_at"]
        )
        second = save_workspace_editor_file(
            workspace["id"], file["id"], "SELECT 3;", first["updated_at"]
        )
        self.assertGreater(first["updated_at"], current["updated_at"])
        self.assertGreater(second["updated_at"], first["updated_at"])

    def test_save_as_supports_folder_and_root_and_rejects_duplicate_names(self):
        workspace = create_workspace(WorkspaceCreate(name="Save as"))
        folder = create_workspace_folder(workspace["id"], "saved")
        nested = create_workspace_file(
            workspace["id"],
            WorkspaceFileCreate(name="nested.sql", content="SELECT 1;", folder_id=folder["id"]),
        )
        root = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="root.sql", content="SELECT 2;", folder_id=None)
        )
        self.assertEqual(nested["folder_id"], folder["id"])
        self.assertIsNone(root["folder_id"])
        with self.assertRaises(HTTPException) as error:
            create_workspace_file(
                workspace["id"], WorkspaceFileCreate(name="ROOT.SQL", content="SELECT 3;")
            )
        self.assertEqual(error.exception.status_code, 409)

    def test_editor_open_and_save_do_not_execute_sql_but_explicit_run_uses_query_service(self):
        workspace = create_workspace(WorkspaceCreate(name="Execution boundary"))
        file = create_workspace_file(
            workspace["id"],
            WorkspaceFileCreate(name="read_only.sql", content="SELECT 41 + 1 AS answer;"),
        )
        opened = get_workspace_file(workspace["id"], file["id"])
        saved = save_workspace_editor_file(
            workspace["id"], file["id"], opened["content"], opened["updated_at"]
        )
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT COUNT(*) FROM query_history").fetchone()[0], 0)
        result = execute_readonly_query(saved["content"])
        self.assertEqual(result["rows"], [[42]])
        with self.assertRaises(HTTPException) as error:
            execute_readonly_query("CREATE TABLE should_not_run (id INTEGER)")
        self.assertEqual(error.exception.status_code, 400)
        with db.get_connection(readonly=True) as conn:
            history = conn.execute("SELECT status,query_text FROM query_history ORDER BY id").fetchall()
            self.assertEqual([row["status"] for row in history], ["Success", "Failed"])
            self.assertIsNone(conn.execute(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='should_not_run'"
            ).fetchone())

    def test_create_list_details_and_nested_folders(self):
        workspace = create_workspace(WorkspaceCreate(name="Folders"))
        root = create_workspace_folder(workspace["id"], "reports")
        child = create_workspace_folder(
            workspace["id"], "monthly", parent_folder_id=root["id"]
        )
        listed = list_workspace_folders(workspace["id"])["items"]
        self.assertEqual({row["id"] for row in listed}, {root["id"], child["id"]})
        self.assertIsNone(get_workspace_folder(workspace["id"], root["id"])["parent_folder_id"])
        self.assertEqual(get_workspace_folder(workspace["id"], child["id"])["parent_folder_id"], root["id"])

    def test_rename_and_delete_empty_folders(self):
        workspace = create_workspace(WorkspaceCreate(name="Rename"))
        folder = create_workspace_folder(workspace["id"], "old")
        renamed = rename_workspace_folder(
            workspace["id"], folder["id"], "new"
        )
        self.assertEqual(renamed["name"], "new")
        delete_workspace_folder(workspace["id"], folder["id"])
        with self.assertRaises(HTTPException) as error:
            get_workspace_folder(workspace["id"], folder["id"])
        self.assertEqual(error.exception.status_code, 404)

    def test_nonempty_folders_cannot_be_deleted(self):
        workspace = create_workspace(WorkspaceCreate(name="Nonempty"))
        parent = create_workspace_folder(workspace["id"], "parent")
        child = create_workspace_folder(workspace["id"], "child", parent["id"])
        create_workspace_folder(workspace["id"], "grandchild", child["id"])
        file = create_workspace_file(workspace["id"], WorkspaceFileCreate(name="inside.sql"))
        move_workspace_file(workspace["id"], file["id"], parent["id"])
        for folder_id in (parent["id"], child["id"]):
            with self.subTest(folder_id=folder_id), self.assertRaises(HTTPException) as error:
                delete_workspace_folder(workspace["id"], folder_id)
            self.assertEqual(error.exception.status_code, 409)

    def test_file_moves_between_folders_and_root_preserve_sql_and_metadata(self):
        workspace = create_workspace(WorkspaceCreate(name="Move"))
        folder_a = create_workspace_folder(workspace["id"], "a")
        folder_b = create_workspace_folder(workspace["id"], "b")
        original = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="query.sql", content="SELECT 'intact';")
        )
        first_move = move_workspace_file(workspace["id"], original["id"], folder_a["id"])
        self.assertEqual(list_folder_files(workspace["id"], folder_a["id"])["items"][0]["id"], original["id"])
        second_move = move_workspace_file(workspace["id"], original["id"], folder_b["id"])
        root_move = move_workspace_file(workspace["id"], original["id"], None)
        for moved in (first_move, second_move, root_move):
            self.assertEqual(moved["content"], original["content"])
            self.assertEqual(moved["created_at"], original["created_at"])
            self.assertEqual(moved["updated_at"], original["updated_at"])
        self.assertEqual(first_move["folder_id"], folder_a["id"])
        self.assertEqual(second_move["folder_id"], folder_b["id"])
        self.assertIsNone(root_move["folder_id"])

    def test_cross_workspace_folder_references_are_rejected_by_service_and_sqlite(self):
        workspace_a = create_workspace(WorkspaceCreate(name="Folder Owner"))
        workspace_b = create_workspace(WorkspaceCreate(name="Other Owner"))
        foreign_folder = create_workspace_folder(workspace_b["id"], "foreign")
        with self.assertRaises(HTTPException) as error:
            create_workspace_folder(workspace_a["id"], "bad", foreign_folder["id"])
        self.assertEqual(error.exception.status_code, 404)
        file = create_workspace_file(workspace_a["id"], WorkspaceFileCreate(name="owned.sql"))
        with self.assertRaises(HTTPException) as error:
            move_workspace_file(workspace_a["id"], file["id"], foreign_folder["id"])
        self.assertEqual(error.exception.status_code, 404)
        with db.get_connection() as conn:
            with self.assertRaises(sqlite3.IntegrityError):
                conn.execute(
                    "INSERT INTO workspace_files(workspace_id,folder_id,name) VALUES(?,?,?)",
                    (workspace_a["id"], foreign_folder["id"], "direct-sql.sql"),
                )

    def test_folder_cycles_and_duplicate_names_are_rejected(self):
        workspace = create_workspace(WorkspaceCreate(name="Tree"))
        root = create_workspace_folder(workspace["id"], "same")
        sibling = create_workspace_folder(workspace["id"], "sibling", root["id"])
        child = create_workspace_folder(workspace["id"], "child", root["id"])
        with self.assertRaises(HTTPException) as error:
            create_workspace_folder(workspace["id"], "same")
        self.assertEqual(error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as error:
            create_workspace_folder(workspace["id"], "child", root["id"])
        self.assertEqual(error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as error:
            move_workspace_folder(workspace["id"], root["id"], child["id"])
        self.assertEqual(error.exception.status_code, 409)
        with self.assertRaises(HTTPException) as error:
            move_workspace_folder(workspace["id"], root["id"], root["id"])
        self.assertEqual(error.exception.status_code, 409)
        moved = move_workspace_folder(workspace["id"], sibling["id"], None)
        self.assertIsNone(moved["parent_folder_id"])

    def test_folder_data_and_legacy_root_files_persist_across_reinitialization(self):
        workspace = create_workspace(WorkspaceCreate(name="Migration"))
        folder = create_workspace_folder(workspace["id"], "persisted")
        root_file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="legacy-root.sql", content="SELECT 3;")
        )
        nested_file = create_workspace_file(
            workspace["id"], WorkspaceFileCreate(name="nested.sql", content="SELECT 4;")
        )
        move_workspace_file(workspace["id"], nested_file["id"], folder["id"])
        db.init_db()
        self.assertEqual(get_workspace_folder(workspace["id"], folder["id"])["name"], "persisted")
        self.assertIsNone(get_workspace_file(workspace["id"], root_file["id"])["folder_id"])
        self.assertEqual(get_workspace_file(workspace["id"], nested_file["id"])["folder_id"], folder["id"])
        with db.get_connection(readonly=True) as conn:
            self.assertEqual(conn.execute("SELECT MAX(version) FROM schema_migrations").fetchone()[0], 4)


if __name__ == "__main__":
    unittest.main()
