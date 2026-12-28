import sqlite3
import os
from contextlib import contextmanager
from pathlib import Path
from typing import Iterator

BASE_DIR = Path(__file__).resolve().parent.parent
DATA_DIR = BASE_DIR / "data"
DB_PATH = Path(os.getenv("TEINOR_DB_PATH", str(DATA_DIR / "teinor.db"))).expanduser().resolve()


@contextmanager
def get_connection(readonly: bool = False) -> Iterator[sqlite3.Connection]:
    """Yield a configured SQLite connection and always close it on context exit.

    Writable contexts commit on success and roll back on any exception. Read-only
    contexts use SQLite's URI ``mode=ro`` and never create a missing database.
    """
    if readonly:
        if not DB_PATH.is_file():
            raise FileNotFoundError(f"SQLite database does not exist: {DB_PATH}")
        conn = sqlite3.connect(f"file:{DB_PATH}?mode=ro", uri=True, check_same_thread=False)
    else:
        DB_PATH.parent.mkdir(parents=True, exist_ok=True)
        conn = sqlite3.connect(DB_PATH, check_same_thread=False)
    try:
        conn.row_factory = sqlite3.Row
        conn.execute("PRAGMA foreign_keys = ON")
        if not readonly:
            conn.execute("PRAGMA busy_timeout = 5000")
        yield conn
        if not readonly:
            conn.commit()
    except BaseException:
        try:
            conn.rollback()
        finally:
            raise
    finally:
        conn.close()


def _migrate_v1(conn: sqlite3.Connection) -> None:
    """Add catalog metadata and history tables without replacing user data."""
    conn.execute("CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')))" )
    conn.execute("""CREATE TABLE datasets_catalog_v1 (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        schema_name TEXT NOT NULL CHECK(schema_name IN ('bronze','silver','gold')),
        table_name TEXT NOT NULL,
        row_count INTEGER NOT NULL DEFAULT 0 CHECK(row_count >= 0),
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now')),
        UNIQUE(schema_name, table_name))""")
    conn.execute("""INSERT INTO datasets_catalog_v1(id,schema_name,table_name,row_count,created_at,updated_at)
        SELECT id, CASE WHEN schema_name IN ('bronze','silver','gold') THEN schema_name ELSE 'bronze' END,
        table_name, row_count, created_at, created_at FROM datasets_catalog""")
    conn.execute("DROP TABLE datasets_catalog")
    conn.execute("ALTER TABLE datasets_catalog_v1 RENAME TO datasets_catalog")
    conn.execute("CREATE INDEX idx_datasets_layer_table ON datasets_catalog(schema_name, table_name)")
    conn.execute("""CREATE TABLE dataset_columns (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        dataset_id INTEGER NOT NULL REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        column_name TEXT NOT NULL, data_type TEXT NOT NULL DEFAULT 'TEXT', ordinal_position INTEGER NOT NULL,
        nullable INTEGER NOT NULL DEFAULT 1 CHECK(nullable IN (0,1)), extra_json TEXT,
        UNIQUE(dataset_id,column_name), UNIQUE(dataset_id,ordinal_position))""")
    conn.execute("CREATE INDEX idx_dataset_columns_dataset ON dataset_columns(dataset_id, ordinal_position)")
    conn.execute("""CREATE TABLE dataset_metadata (
        dataset_id INTEGER PRIMARY KEY REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        description TEXT NOT NULL DEFAULT '', source_file TEXT, file_size_bytes INTEGER CHECK(file_size_bytes IS NULL OR file_size_bytes >= 0),
        loaded_at TEXT, provenance TEXT NOT NULL DEFAULT '{}')""")
    conn.execute("""CREATE TABLE upload_history (
        id INTEGER PRIMARY KEY AUTOINCREMENT, dataset_id INTEGER REFERENCES datasets_catalog(id) ON DELETE SET NULL,
        file_name TEXT NOT NULL, schema_name TEXT NOT NULL, table_name TEXT NOT NULL,
        operation TEXT NOT NULL CHECK(operation IN ('append','replace')), rows_processed INTEGER NOT NULL DEFAULT 0,
        rows_inserted INTEGER NOT NULL DEFAULT 0, status TEXT NOT NULL CHECK(status IN ('Success','Failed')),
        error_message TEXT, executed_at TEXT NOT NULL DEFAULT (datetime('now')))""")
    conn.execute("CREATE INDEX idx_upload_history_executed ON upload_history(id DESC)")
    conn.execute("CREATE INDEX idx_upload_history_dataset ON upload_history(dataset_id)")
    # Existing history already contains the requested fields; add migration index only.
    conn.execute("CREATE INDEX IF NOT EXISTS idx_query_history_executed ON query_history(id DESC)")
    conn.execute("""CREATE TABLE saved_queries (
        id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, folder TEXT NOT NULL DEFAULT 'General',
        description TEXT NOT NULL DEFAULT '', sql TEXT NOT NULL,
        created_at TEXT NOT NULL DEFAULT (datetime('now')), updated_at TEXT NOT NULL DEFAULT (datetime('now')))""")
    conn.execute("CREATE INDEX idx_saved_queries_updated ON saved_queries(updated_at DESC)")
    conn.execute("INSERT INTO schema_migrations(version) VALUES (1)")


def _migrate_v2(conn: sqlite3.Connection) -> None:
    """Backfill column metadata for datasets that predate the metadata tables."""
    for dataset in conn.execute("SELECT id,table_name FROM datasets_catalog").fetchall():
        exists = conn.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name=?", (dataset['table_name'],)).fetchone()
        if not exists:
            continue
        info = conn.execute(f'PRAGMA table_info("{dataset["table_name"]}")').fetchall()
        for pos, col in enumerate(info):
            conn.execute("INSERT OR IGNORE INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?,?,?,?,?)",
                         (dataset['id'], col['name'], col['type'] or 'TEXT', pos, 0 if col['notnull'] else 1))
        conn.execute("INSERT OR IGNORE INTO dataset_metadata(dataset_id) VALUES(?)", (dataset['id'],))
    conn.execute("INSERT INTO schema_migrations(version) VALUES (2)")


def _migrate_v3(conn: sqlite3.Connection) -> None:
    """Create persistent local workspaces and SQL files without touching datasets."""
    conn.execute("""CREATE TABLE workspaces (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL COLLATE NOCASE UNIQUE CHECK(length(trim(name)) BETWEEN 1 AND 200),
        description TEXT NOT NULL DEFAULT '' CHECK(length(description) <= 2000),
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    )""")
    conn.execute("""CREATE TABLE workspace_files (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        workspace_id INTEGER NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        name TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(name)) BETWEEN 1 AND 255),
        content TEXT NOT NULL DEFAULT '' CHECK(length(content) <= 2000000),
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now')),
        UNIQUE(workspace_id, name)
    )""")
    conn.execute("CREATE INDEX idx_workspace_files_updated ON workspace_files(workspace_id, updated_at DESC, id DESC)")
    conn.execute("INSERT INTO schema_migrations(version) VALUES (3)")


def _migrate_v4(conn: sqlite3.Connection) -> None:
    """Add nested workspace folders and keep existing files at the root."""
    conn.execute("""CREATE TABLE IF NOT EXISTS workspace_folders (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        workspace_id INTEGER NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
        parent_folder_id INTEGER,
        name TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(name)) BETWEEN 1 AND 255),
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now')),
        CHECK(parent_folder_id IS NULL OR parent_folder_id <> id),
        UNIQUE(workspace_id,id),
        FOREIGN KEY(workspace_id,parent_folder_id)
            REFERENCES workspace_folders(workspace_id,id) ON DELETE RESTRICT
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_workspace_folders_parent ON workspace_folders(workspace_id,parent_folder_id,name)")
    conn.execute("""CREATE UNIQUE INDEX IF NOT EXISTS ux_workspace_folders_location_name
        ON workspace_folders(workspace_id,ifnull(parent_folder_id,0),name COLLATE NOCASE)""")

    columns = {row["name"] for row in conn.execute("PRAGMA table_info(workspace_files)")}
    if "folder_id" not in columns:
        conn.execute("ALTER TABLE workspace_files ADD COLUMN folder_id INTEGER REFERENCES workspace_folders(id) ON DELETE RESTRICT")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_workspace_files_folder ON workspace_files(workspace_id,folder_id,updated_at DESC,id DESC)")
    conn.execute("""CREATE TRIGGER IF NOT EXISTS trg_workspace_file_folder_insert
        BEFORE INSERT ON workspace_files
        WHEN NEW.folder_id IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM workspace_folders WHERE id=NEW.folder_id AND workspace_id=NEW.workspace_id
        )
        BEGIN SELECT RAISE(ABORT,'workspace file folder belongs to another workspace'); END""")
    conn.execute("""CREATE TRIGGER IF NOT EXISTS trg_workspace_file_folder_update
        BEFORE UPDATE OF workspace_id,folder_id ON workspace_files
        WHEN NEW.folder_id IS NOT NULL AND NOT EXISTS (
            SELECT 1 FROM workspace_folders WHERE id=NEW.folder_id AND workspace_id=NEW.workspace_id
        )
        BEGIN SELECT RAISE(ABORT,'workspace file folder belongs to another workspace'); END""")
    conn.execute("INSERT INTO schema_migrations(version) VALUES (4)")


def init_db() -> None:
    DB_PATH.parent.mkdir(parents=True, exist_ok=True)
    with get_connection() as conn:
        conn.execute("""CREATE TABLE IF NOT EXISTS datasets_catalog (
            id INTEGER PRIMARY KEY AUTOINCREMENT, schema_name TEXT NOT NULL,
            table_name TEXT NOT NULL UNIQUE, row_count INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (datetime('now')))""")
        conn.execute("""CREATE TABLE IF NOT EXISTS query_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT, query_text TEXT NOT NULL, status TEXT NOT NULL,
            duration_ms REAL NOT NULL DEFAULT 0, rows_returned INTEGER NOT NULL DEFAULT 0,
            error_message TEXT, executed_at TEXT NOT NULL DEFAULT (datetime('now')))""")
        conn.execute("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')))")
        applied = {r[0] for r in conn.execute("SELECT version FROM schema_migrations")}
        if 1 not in applied:
            # DDL and data copy run atomically; rollback leaves the original catalog intact.
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v1(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
            applied.add(1)
        if 2 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v2(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
        if 3 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v3(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
        if 4 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v4(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
