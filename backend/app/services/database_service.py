from fastapi import HTTPException

from app.database import get_connection
from app.services.upload_service import ALLOWED_SCHEMAS, validate_identifier, validate_schema


def get_database_tree() -> dict:
    schemas = {s: [] for s in sorted(ALLOWED_SCHEMAS)}
    with get_connection(readonly=True) as conn:
        rows = conn.execute(
            "SELECT schema_name, table_name FROM datasets_catalog ORDER BY schema_name, table_name"
        ).fetchall()
        for r in rows:
            if r["schema_name"] in schemas:
                schemas[r["schema_name"]].append(r["table_name"])
    return {"schemas": schemas}


def get_table_details(schema_name: str, table_name: str) -> dict:
    schema = validate_schema(schema_name)
    table = validate_identifier(table_name, "tabla")

    with get_connection(readonly=True) as conn:
        meta = conn.execute(
            "SELECT row_count FROM datasets_catalog WHERE schema_name = ? AND table_name = ?",
            (schema, table),
        ).fetchone()
        if not meta:
            raise HTTPException(status_code=404, detail=f"Tabla '{schema}.{table}' no encontrada.")

        pragma_rows = conn.execute(f'PRAGMA table_info("{table}")').fetchall()
        columns = [{"name": r["name"], "type": r["type"] or "TEXT"} for r in pragma_rows]

        preview_rows = conn.execute(f'SELECT * FROM "{table}" LIMIT 100').fetchall()
        preview = [list(r) for r in preview_rows]

    return {
        "schema_name": schema,
        "table_name": table,
        "row_count": meta["row_count"],
        "columns": columns,
        "preview": preview,
    }
