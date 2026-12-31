import io
import re
from pathlib import Path
from typing import Literal

import pandas as pd
from fastapi import HTTPException, UploadFile

from app.database import get_connection
from app.authz import require_capability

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
    role: str = "ACCOUNTADMIN",
) -> dict:
    role = require_capability(role, "upload")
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
        existing = conn.execute(
            "SELECT schema_name FROM datasets_catalog WHERE table_name = ?",
            (clean_table,),
        ).fetchone()

        if existing and existing["schema_name"] != schema:
            raise HTTPException(
                status_code=400,
                detail=f"La tabla '{clean_table}' ya existe en el esquema '{existing['schema_name']}'.",
            )

        df.to_sql(clean_table, conn, if_exists=mode, index=False)

        total_rows = conn.execute(f'SELECT COUNT(*) FROM "{clean_table}"').fetchone()[0]
        conn.execute(
            """
            INSERT INTO datasets_catalog (schema_name, table_name, row_count)
            VALUES (?, ?, ?)
            ON CONFLICT(table_name) DO UPDATE SET
                schema_name = excluded.schema_name,
                row_count = excluded.row_count
            """,
            (schema, clean_table, total_rows),
        )
        conn.execute("INSERT INTO import_history(file_name, schema_name, table_name, rows_inserted, mode, status, role_used) VALUES (?, ?, ?, ?, ?, ?, ?)",
                     (file.filename, schema, clean_table, len(df), mode, "Success", role))
        conn.execute("INSERT INTO activity_log(actor, action, resource, details) VALUES (?, ?, ?, ?)",
                     (role, "CSV imported", f"{schema}.{clean_table}", f"{len(df)} filas desde {file.filename}"))
        conn.commit()

    return {
        "schema_name": schema,
        "table_name": clean_table,
        "mode": mode,
        "rows_inserted": len(df),
        "total_rows": total_rows,
        "columns": [str(c) for c in df.columns],
    }
