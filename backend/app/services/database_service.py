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


def get_catalog() -> list[dict]:
    with get_connection(readonly=True) as conn:
        rows = conn.execute("""SELECT d.schema_name,d.table_name,d.row_count,COALESCE(m.description,'') AS description,
            COALESCE(json_extract(m.provenance,'$.owner'),'ACCOUNTADMIN') AS owner,d.created_at
            FROM datasets_catalog d LEFT JOIN dataset_metadata m ON m.dataset_id=d.id ORDER BY d.schema_name,d.table_name""").fetchall()
        return [dict(r) for r in rows]


def update_catalog(table: str, description: str, owner: str) -> dict:
    with get_connection() as conn:
        row = conn.execute("SELECT id,schema_name,table_name,row_count,created_at FROM datasets_catalog WHERE table_name=?", (validate_identifier(table,"tabla"),)).fetchone()
        if not row:
            raise HTTPException(404, "Tabla no encontrada.")
        conn.execute("INSERT INTO dataset_metadata(dataset_id,description,provenance) VALUES(?,?,?) ON CONFLICT(dataset_id) DO UPDATE SET description=excluded.description,provenance=excluded.provenance", (row['id'],description,'{"owner":"'+owner.replace('"','')+'"}'))
        return {"schema_name":row['schema_name'],"table_name":row['table_name'],"row_count":row['row_count'],"description":description,"owner":owner,"created_at":row['created_at']}
