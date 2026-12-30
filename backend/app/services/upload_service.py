import io
import re
import csv
from datetime import datetime, timezone
from pathlib import Path
from typing import Literal

import pandas as pd
from fastapi import HTTPException, UploadFile

from app.database import get_connection
from app.services.dataset_identity import ensure_dataset_binding
from app.services.metadata_utils import decode_provenance, encode_provenance
from app.services.audit_service import record_event

ALLOWED_SCHEMAS = {"bronze", "silver", "gold"}
ALLOWED_MODES = {"append", "replace"}
IDENTIFIER_RE = re.compile(r"^[a-zA-Z_][a-zA-Z0-9_]*$")


def validate_identifier(name: str, label: str = "identificador") -> str:
    if not isinstance(name, str):
        raise HTTPException(status_code=400, detail=f"Nombre de {label} inválido.")
    clean = name.strip().lower()
    if not clean or not IDENTIFIER_RE.match(clean):
        raise HTTPException(
            status_code=400,
            detail=f"Nombre de {label} inválido. Use solo letras, números y guiones bajos, iniciando con letra o '_'.",
        )
    return clean


def validate_schema(schema_name: str) -> str:
    if not isinstance(schema_name, str):
        raise HTTPException(status_code=400, detail="Esquema inválido. Valores permitidos: bronze, silver, gold.")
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

    # Parse the CSV header with CSV quoting rules; a naive comma split rejects
    # legitimate quoted names and can miss duplicate names containing commas.
    try:
        header_cols = next(csv.reader(io.StringIO(raw_bytes.decode("utf-8-sig"), newline="")))
    except (UnicodeDecodeError, csv.Error, StopIteration) as exc:
        raise HTTPException(status_code=400, detail="No se pudo leer la cabecera CSV.") from exc
    if len(header_cols) != len(set(header_cols)):
        raise HTTPException(status_code=400, detail="El CSV contiene columnas duplicadas.")

    target_name = table_name if table_name and table_name.strip() else Path(file.filename).stem
    clean_table = validate_identifier(target_name, "tabla")

    with get_connection(readonly=False) as conn:
        conn.execute("BEGIN IMMEDIATE")
        previous_dataset = conn.execute(
            "SELECT id FROM datasets_catalog WHERE schema_name=? AND table_name=? COLLATE NOCASE",
            (schema, clean_table),
        ).fetchone()
        physical_table = ensure_dataset_binding(conn, schema, clean_table, operation=mode)
        df.to_sql(physical_table, conn, if_exists=mode, index=False)

        total_rows = conn.execute(f'SELECT COUNT(*) FROM "{physical_table}"').fetchone()[0]
        conn.execute(
            """
            INSERT INTO datasets_catalog (schema_name, table_name, row_count)
            VALUES (?, ?, ?)
            ON CONFLICT(schema_name, table_name) DO UPDATE SET
                row_count = excluded.row_count, updated_at = datetime('now')
            """,
            (schema, physical_table, total_rows),
        )
        dataset = conn.execute("SELECT id FROM datasets_catalog WHERE schema_name=? AND table_name=? COLLATE NOCASE", (schema, physical_table)).fetchone()
        dataset_id = dataset["id"]
        existing_columns = {
            row["column_name"].casefold(): dict(row)
            for row in conn.execute(
                "SELECT column_name,description,detected_type,is_sensitive,classification "
                "FROM dataset_columns WHERE dataset_id=?",
                (dataset_id,),
            ).fetchall()
        }
        physical_columns = conn.execute(f'PRAGMA table_info("{physical_table}")').fetchall()
        conn.execute("DELETE FROM dataset_columns WHERE dataset_id=?", (dataset_id,))
        for col in physical_columns:
            previous = existing_columns.get(col["name"].casefold(), {})
            conn.execute(
                """INSERT INTO dataset_columns(
                       dataset_id,column_name,data_type,ordinal_position,nullable,
                       description,detected_type,is_sensitive,classification)
                   VALUES(?,?,?,?,?,?,?,?,?)""",
                (
                    dataset_id,
                    col["name"],
                    col["type"] or "TEXT",
                    col["cid"],
                    0 if col["notnull"] else 1,
                    previous.get("description", ""),
                    previous.get("detected_type"),
                    previous.get("is_sensitive", 0),
                    previous.get("classification", "Interno"),
                ),
            )
        old_metadata = conn.execute("SELECT provenance FROM dataset_metadata WHERE dataset_id=?", (dataset_id,)).fetchone()
        provenance = decode_provenance(old_metadata["provenance"] if old_metadata else None)
        provenance["operation"] = mode
        file_size_bytes = len(raw_bytes)
        rows_processed = len(df)
        if file_size_bytes < 0 or rows_processed < 0 or total_rows < 0:
            raise HTTPException(status_code=400, detail="Tamaño de archivo y cantidades de filas deben ser no negativos.")
        conn.execute("""INSERT INTO dataset_metadata(dataset_id,source_file,file_size_bytes,loaded_at,provenance,updated_at)
            VALUES(?,?,?,?,?,strftime('%Y-%m-%d %H:%M:%f','now'))
            ON CONFLICT(dataset_id) DO UPDATE SET source_file=excluded.source_file,
            file_size_bytes=excluded.file_size_bytes, loaded_at=excluded.loaded_at,
            provenance=excluded.provenance, updated_at=excluded.updated_at""",
            (dataset_id, file.filename, file_size_bytes, datetime.now(timezone.utc).isoformat(), encode_provenance(provenance)))
        upload_cursor = conn.execute("""INSERT INTO upload_history(dataset_id,file_name,schema_name,table_name,operation,rows_processed,rows_inserted,status)
            VALUES(?,?,?,?,?,?,?,'Success')""", (dataset_id,file.filename,schema,physical_table,mode,rows_processed,rows_processed))
        if previous_dataset is None:
            record_event(
                conn,
                event_type="dataset.created",
                resource_type="dataset",
                resource_id=dataset_id,
                resource_name=f"{schema}.{physical_table}",
                dataset_id=dataset_id,
                description="El dataset se creó mediante una carga CSV.",
                details={"schema_name": schema, "table_name": physical_table},
            )
        record_event(
            conn,
            event_type="dataset.upload.succeeded",
            resource_type="dataset",
            resource_id=dataset_id,
            resource_name=f"{schema}.{physical_table}",
            dataset_id=dataset_id,
            description=f"Carga CSV {mode} completada.",
            details={"upload_id": upload_cursor.lastrowid, "file_name": file.filename,
                     "operation": mode, "rows_processed": rows_processed,
                     "rows_inserted": rows_processed, "total_rows": total_rows},
        )
        conn.commit()

    return {
        "schema_name": schema,
        "table_name": physical_table,
        "mode": mode,
        "rows_inserted": len(df),
        "total_rows": total_rows,
        "columns": [str(c) for c in df.columns],
    }


def get_upload_history(limit: int = 50) -> list[dict]:
    with get_connection(readonly=True) as conn:
        return [dict(r) for r in conn.execute("""SELECT id,file_name,schema_name,table_name,rows_inserted,operation AS mode,
            status,'ACCOUNTADMIN' AS role_used,executed_at AS created_at FROM upload_history ORDER BY id DESC LIMIT ?""", (limit,))]
