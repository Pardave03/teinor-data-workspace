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


def _migrate_v5(conn: sqlite3.Connection) -> None:
    """Add descriptive Governance metadata without replacing existing records."""
    tables = {row["name"] for row in conn.execute("SELECT name FROM sqlite_master WHERE type='table'")}
    metadata_additions = {
        "display_name": "TEXT NOT NULL DEFAULT ''",
        "purpose": "TEXT NOT NULL DEFAULT ''",
        "responsible_area": "TEXT NOT NULL DEFAULT ''",
        "responsible_contact": "TEXT NOT NULL DEFAULT ''",
        "classification": "TEXT NOT NULL DEFAULT 'Interno' CHECK(classification IN ('Público','Interno','Confidencial','Restringido'))",
        "additional_metadata_json": "TEXT NOT NULL DEFAULT '{}'",
        "updated_at": "TEXT NOT NULL DEFAULT ''",
    }
    if "dataset_metadata" in tables:
        metadata_columns = {
            row["name"] for row in conn.execute("PRAGMA table_info(dataset_metadata)")
        }
        for name, definition in metadata_additions.items():
            if name not in metadata_columns:
                conn.execute(f"ALTER TABLE dataset_metadata ADD COLUMN {name} {definition}")

    column_additions = {
        "description": "TEXT NOT NULL DEFAULT ''",
        "detected_type": "TEXT",
        "is_sensitive": "INTEGER NOT NULL DEFAULT 0 CHECK(is_sensitive IN (0,1))",
        "classification": "TEXT NOT NULL DEFAULT 'Interno' CHECK(classification IN ('Público','Interno','Confidencial','Restringido'))",
    }
    if "dataset_columns" in tables:
        column_names = {
            row["name"] for row in conn.execute("PRAGMA table_info(dataset_columns)")
        }
        for name, definition in column_additions.items():
            if name not in column_names:
                conn.execute(f"ALTER TABLE dataset_columns ADD COLUMN {name} {definition}")

    conn.execute("""CREATE TABLE IF NOT EXISTS dataset_tags (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        dataset_id INTEGER NOT NULL REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        tag TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(tag)) BETWEEN 1 AND 80),
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        UNIQUE(dataset_id, tag)
    )""")
    if "dataset_metadata" in tables:
        conn.execute("""UPDATE dataset_metadata SET updated_at = COALESCE(
            NULLIF(updated_at, ''),
            (SELECT updated_at FROM datasets_catalog WHERE id=dataset_metadata.dataset_id),
            datetime('now'))""")
        conn.execute("INSERT OR IGNORE INTO dataset_metadata(dataset_id) SELECT id FROM datasets_catalog")
    conn.execute("INSERT OR IGNORE INTO schema_migrations(version) VALUES (5)")


def _migrate_v6(conn: sqlite3.Connection) -> None:
    """Add explicit dataset lineage and a durable, non-user-attributed audit log."""
    conn.execute("""CREATE TABLE IF NOT EXISTS dataset_lineage (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        source_dataset_id INTEGER NOT NULL REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        target_dataset_id INTEGER NOT NULL REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        relation_type TEXT NOT NULL CHECK(length(trim(relation_type)) BETWEEN 1 AND 100),
        description TEXT NOT NULL DEFAULT '' CHECK(length(description) <= 4000),
        created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        CHECK(source_dataset_id <> target_dataset_id),
        UNIQUE(source_dataset_id,target_dataset_id,relation_type COLLATE NOCASE)
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_dataset_lineage_target ON dataset_lineage(target_dataset_id,source_dataset_id)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_dataset_lineage_source ON dataset_lineage(source_dataset_id,target_dataset_id)")
    conn.execute("""CREATE TABLE IF NOT EXISTS audit_log (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        event_type TEXT NOT NULL CHECK(length(trim(event_type)) BETWEEN 1 AND 120),
        resource_type TEXT NOT NULL CHECK(length(trim(resource_type)) BETWEEN 1 AND 80),
        resource_id TEXT,
        resource_name TEXT NOT NULL DEFAULT '',
        dataset_id INTEGER REFERENCES datasets_catalog(id) ON DELETE SET NULL,
        related_dataset_id INTEGER REFERENCES datasets_catalog(id) ON DELETE SET NULL,
        actor TEXT,
        occurred_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        description TEXT NOT NULL DEFAULT '',
        details_json TEXT NOT NULL DEFAULT '{}'
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_audit_log_time ON audit_log(occurred_at DESC,id DESC)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_audit_log_type_time ON audit_log(event_type,occurred_at DESC,id DESC)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_audit_log_dataset_time ON audit_log(dataset_id,occurred_at DESC,id DESC)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_audit_log_related_time ON audit_log(related_dataset_id,occurred_at DESC,id DESC)")
    conn.execute("INSERT OR IGNORE INTO schema_migrations(version) VALUES (6)")


def _migrate_v7(conn: sqlite3.Connection) -> None:
    """Persist point-in-time quality evaluations for later trend comparisons."""
    conn.execute("""CREATE TABLE IF NOT EXISTS quality_assessments (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        dataset_id INTEGER REFERENCES datasets_catalog(id) ON DELETE SET NULL,
        schema_name TEXT NOT NULL,
        table_name TEXT NOT NULL,
        assessed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        overall_score REAL CHECK(overall_score IS NULL OR (overall_score >= 0 AND overall_score <= 100)),
        evaluation_status TEXT NOT NULL CHECK(evaluation_status IN ('complete','not_evaluable')),
        report_json TEXT NOT NULL
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_assessments_dataset_time ON quality_assessments(dataset_id,assessed_at DESC,id DESC)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_assessments_identity_time ON quality_assessments(schema_name,table_name,assessed_at DESC,id DESC)")
    conn.execute("INSERT OR IGNORE INTO schema_migrations(version) VALUES (7)")


def _migrate_v8(conn: sqlite3.Connection) -> None:
    """Add custom quality rules and immutable execution/result snapshots."""
    conn.execute("""CREATE TABLE IF NOT EXISTS quality_rules (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        dataset_id INTEGER NOT NULL REFERENCES datasets_catalog(id) ON DELETE CASCADE,
        column_name TEXT,
        name TEXT NOT NULL CHECK(length(trim(name)) BETWEEN 1 AND 255),
        description TEXT NOT NULL DEFAULT '' CHECK(length(description) <= 4000),
        rule_type TEXT NOT NULL CHECK(rule_type IN (
            'not_null','max_null_percentage','no_empty_strings','no_whitespace_only','unique',
            'unique_combination','allowed_values','prohibited_values','regex','range','text_length','expected_type')),
        parameters_json TEXT NOT NULL,
        severity TEXT NOT NULL DEFAULT 'medium' CHECK(severity IN ('low','medium','high')),
        is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
        created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rules_dataset_active ON quality_rules(dataset_id,is_active,id)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rules_dataset_column ON quality_rules(dataset_id,column_name,id)")
    conn.execute("""CREATE TABLE IF NOT EXISTS quality_rule_executions (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        dataset_id INTEGER REFERENCES datasets_catalog(id) ON DELETE SET NULL,
        dataset_schema_name TEXT NOT NULL,
        dataset_table_name TEXT NOT NULL,
        executed_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now')),
        rules_total INTEGER NOT NULL DEFAULT 0 CHECK(rules_total >= 0),
        rules_passed INTEGER NOT NULL DEFAULT 0 CHECK(rules_passed >= 0),
        rules_failed INTEGER NOT NULL DEFAULT 0 CHECK(rules_failed >= 0),
        execution_errors INTEGER NOT NULL DEFAULT 0 CHECK(execution_errors >= 0),
        execution_status TEXT NOT NULL CHECK(execution_status IN ('complete','partial','failed','no_rules')),
        profile_score REAL CHECK(profile_score IS NULL OR (profile_score >= 0 AND profile_score <= 100)),
        rules_score REAL CHECK(rules_score IS NULL OR (rules_score >= 0 AND rules_score <= 100)),
        combined_score REAL CHECK(combined_score IS NULL OR (combined_score >= 0 AND combined_score <= 100)),
        score_method TEXT NOT NULL DEFAULT 'worst_severity_adjusted_failure_v1'
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rule_executions_dataset_time ON quality_rule_executions(dataset_id,executed_at DESC,id DESC)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rule_executions_identity_time ON quality_rule_executions(dataset_schema_name,dataset_table_name,executed_at DESC,id DESC)")
    conn.execute("""CREATE TABLE IF NOT EXISTS quality_rule_results (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        execution_id INTEGER NOT NULL REFERENCES quality_rule_executions(id) ON DELETE CASCADE,
        rule_id INTEGER REFERENCES quality_rules(id) ON DELETE SET NULL,
        rule_id_snapshot INTEGER NOT NULL,
        rule_name TEXT NOT NULL,
        rule_type TEXT NOT NULL,
        column_name TEXT,
        severity TEXT NOT NULL CHECK(severity IN ('low','medium','high')),
        parameters_json TEXT NOT NULL,
        status TEXT NOT NULL CHECK(status IN ('passed','failed','error')),
        affected_count INTEGER NOT NULL DEFAULT 0 CHECK(affected_count >= 0),
        total_count INTEGER NOT NULL DEFAULT 0 CHECK(total_count >= 0),
        failure_percentage REAL CHECK(failure_percentage IS NULL OR (failure_percentage >= 0 AND failure_percentage <= 100)),
        rule_score REAL CHECK(rule_score IS NULL OR (rule_score >= 0 AND rule_score <= 100)),
        message TEXT NOT NULL DEFAULT '',
        details_json TEXT NOT NULL DEFAULT '{}'
    )""")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rule_results_execution ON quality_rule_results(execution_id,id)")
    conn.execute("CREATE INDEX IF NOT EXISTS idx_quality_rule_results_rule ON quality_rule_results(rule_id_snapshot,execution_id)")
    conn.execute("INSERT OR IGNORE INTO schema_migrations(version) VALUES (8)")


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
        if 5 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v5(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
        if 6 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v6(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
        if 7 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v7(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
        if 8 not in applied:
            conn.execute("BEGIN IMMEDIATE")
            try:
                _migrate_v8(conn)
                conn.commit()
            except Exception:
                conn.rollback()
                raise
