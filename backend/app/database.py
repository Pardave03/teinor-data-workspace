import sqlite3
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
DATA_DIR = BASE_DIR / "data"
DB_PATH = DATA_DIR / "teinor.db"


def get_connection(readonly: bool = False) -> sqlite3.Connection:
    """Retorna una conexión SQLite. Usa mode=ro para consultas de solo lectura."""
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    if readonly:
        uri = f"file:{DB_PATH}?mode=ro"
        conn = sqlite3.connect(uri, uri=True, check_same_thread=False)
    else:
        conn = sqlite3.connect(DB_PATH, check_same_thread=False)
    conn.row_factory = sqlite3.Row
    return conn


def init_db() -> None:
    """Crea la base de datos y las tablas de metadatos iniciales si no existen."""
    with get_connection(readonly=False) as conn:
        conn.executescript(
            """
            CREATE TABLE IF NOT EXISTS datasets_catalog (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                schema_name TEXT NOT NULL,
                table_name TEXT NOT NULL UNIQUE,
                row_count INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS query_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                query_text TEXT NOT NULL,
                status TEXT NOT NULL,
                duration_ms REAL NOT NULL DEFAULT 0,
                rows_returned INTEGER NOT NULL DEFAULT 0,
                error_message TEXT,
                executed_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            """
        )
        conn.commit()
