import io
import re
import json
from datetime import datetime, timezone
from pathlib import Path
from typing import Literal

import pandas as pd
from fastapi import HTTPException, UploadFile

from app.database import get_connection

ALLOWED_SCHEMAS = {"bronze", "silver", "gold"}
ALLOWED_MODES = {"append", "replace"}
IDENTIFIER_RE = re.compile(r"^[a-zA-Z_][a-zA-Z0-9_]*$")


def validate_identifier(name: str, label: str = "identificador") -> str:
    clean = name.strip().lower()
    if not clean or not IDENTIFIER_RE.match(clean):
        raise HTTPException(
            status_code=400,
            detail=f"Nombre de {label} inválido. Use solo letras, números y guiones bajos, iniciando con letra o '_'.",
        )
    return clean


def validate_schema(schema_name: str) -> str:
    clean = schema_name.strip().lower()
    if clean not in ALLOWED_SCHEMAS:
        raise HTTPException(
            status_code=400,
            detail="Esquema inválido. Valores permitidos: bronze, silver, gold.",
        )
    return clean


async def import_csv_to_sqlite(
    file: UploadFile,
    schema_name: str,
    table_name: str | None,
    mode: Literal["append", "replace"],
) -> dict:
    schema = validate_schema(schema_name)
    if mode not in ALLOWED_MODES:
        raise HTTPException(status_code=400, detail="Modo inválido. Use 'append' o 'replace'.")

    if not file.filename or not file.filename.lower().endswith(".csv"):
        raise HTTPException(status_code=400, detail="El archivo debe tener extensión .csv.")

    raw_bytes = await file.read()
    if not raw_bytes.strip():
        raise HTTPException(status_code=400, detail="El archivo CSV está vacío.")

    try:
        df = pd.read_csv(io.BytesIO(raw_bytes))
    except Exception as exc:
        raise HTTPException(status_code=400, detail=f"No se pudo leer el CSV: {exc}") from exc

    if df.empty or len(df.columns) == 0:
        raise HTTPException(status_code=400, detail="El CSV no contiene filas o columnas válidas.")

    # Detectar columnas duplicadas (Pandas renombra a col.1, col.2 si hay duplicados)
    raw_header = raw_bytes.splitlines()[0].decode("utf-8", errors="replace")
    header_cols = [c.strip().strip('"').strip("'") for c in raw_header.split(",")]
    if len(header_cols) != len(set(header_cols)):
        raise HTTPException(status_code=400, detail="El CSV contiene columnas duplicadas.")

    target_name = table_name if table_name and table_name.strip() else Path(file.filename).stem
    clean_table = validate_identifier(target_name, "tabla")

    with get_connection(readonly=False) as conn:
        conn.execute("BEGIN IMMEDIATE")
        existing = conn.execute(
            "SELECT id FROM datasets_catalog WHERE schema_name = ? AND table_name = ?",
            (schema, clean_table),
        ).fetchone()
        cross_layer = conn.execute(
            "SELECT schema_name FROM datasets_catalog WHERE table_name = ? AND schema_name <> ?",
            (clean_table, schema),
        ).fetchone()
        if cross_layer:
            raise HTTPException(status_code=409, detail=f"La tabla física '{clean_table}' ya está registrada en la capa '{cross_layer['schema_name']}'. SQLite usa nombres físicos globales.")
        df.to_sql(clean_table, conn, if_exists=mode, index=False)

        total_rows = conn.execute(f'SELECT COUNT(*) FROM "{clean_table}"').fetchone()[0]
        conn.execute(
            """
            INSERT INTO datasets_catalog (schema_name, table_name, row_count)
            VALUES (?, ?, ?)
            ON CONFLICT(schema_name, table_name) DO UPDATE SET
                row_count = excluded.row_count, updated_at = datetime('now')
            """,
            (schema, clean_table, total_rows),
        )
        dataset = conn.execute("SELECT id FROM datasets_catalog WHERE schema_name=? AND table_name=?", (schema, clean_table)).fetchone()
        dataset_id = dataset["id"]
        conn.execute("DELETE FROM dataset_columns WHERE dataset_id=?", (dataset_id,))
        for pos, col in enumerate(df.columns):
            conn.execute("INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?,?,?,?,1)",
                         (dataset_id, str(col), str(df[col].dtype), pos))
        conn.execute("""INSERT INTO dataset_metadata(dataset_id,source_file,file_size_bytes,loaded_at,provenance)
            VALUES(?,?,?,?,?) ON CONFLICT(dataset_id) DO UPDATE SET source_file=excluded.source_file,
            file_size_bytes=excluded.file_size_bytes, loaded_at=excluded.loaded_at, provenance=excluded.provenance""",
            (dataset_id, file.filename, len(raw_bytes), datetime.now(timezone.utc).isoformat(), json.dumps({"operation": mode})))
        conn.execute("""INSERT INTO upload_history(dataset_id,file_name,schema_name,table_name,operation,rows_processed,rows_inserted,status)
            VALUES(?,?,?,?,?,?,?,'Success')""", (dataset_id,file.filename,schema,clean_table,mode,len(df),len(df)))
        conn.commit()

    return {
        "schema_name": schema,
        "table_name": clean_table,
        "mode": mode,
        "rows_inserted": len(df),
        "total_rows": total_rows,
        "columns": [str(c) for c in df.columns],
    }


def get_upload_history(limit: int = 50) -> list[dict]:
    with get_connection(readonly=True) as conn:
        return [dict(r) for r in conn.execute("""SELECT id,file_name,schema_name,table_name,rows_inserted,operation AS mode,
            status,'ACCOUNTADMIN' AS role_used,executed_at AS created_at FROM upload_history ORDER BY id DESC LIMIT ?""", (limit,))]
