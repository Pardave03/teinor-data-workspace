from fastapi import HTTPException

from app.database import get_connection
from app.services.upload_service import ALLOWED_SCHEMAS, validate_identifier, validate_schema
from app.services.metadata_utils import decode_provenance, encode_provenance
from app.services.dataset_identity import ensure_dataset_binding
from app.services.audit_service import record_event


def get_database_tree() -> dict:
    schemas = {s: [] for s in sorted(ALLOWED_SCHEMAS)}
    with get_connection(readonly=True) as conn:
        rows = conn.execute(
            "SELECT schema_name, table_name FROM datasets_catalog ORDER BY schema_name, table_name"
        ).fetchall()
        for r in rows:
            if r["schema_name"] in schemas:
                ensure_dataset_binding(conn, r["schema_name"], r["table_name"])
                schemas[r["schema_name"]].append(r["table_name"])
    return {"schemas": schemas}


def get_table_details(schema_name: str, table_name: str) -> dict:
    schema = validate_schema(schema_name)
    table = validate_identifier(table_name, "tabla")

    with get_connection(readonly=True) as conn:
        meta = conn.execute(
            "SELECT schema_name,table_name,row_count FROM datasets_catalog WHERE schema_name = ? AND table_name = ? COLLATE NOCASE",
            (schema, table),
        ).fetchone()
        if not meta:
            raise HTTPException(status_code=404, detail=f"Tabla '{schema}.{table}' no encontrada.")

        physical_table = ensure_dataset_binding(conn, schema, meta["table_name"])
        pragma_rows = conn.execute(f'PRAGMA table_info("{physical_table}")').fetchall()
        columns = [{"name": r["name"], "type": r["type"] or "TEXT"} for r in pragma_rows]

        preview_rows = conn.execute(f'SELECT * FROM "{physical_table}" LIMIT 100').fetchall()
        preview = [list(r) for r in preview_rows]

    return {
        "schema_name": schema,
        "table_name": meta["table_name"],
        "row_count": meta["row_count"],
        "columns": columns,
        "preview": preview,
    }


def get_catalog() -> list[dict]:
    with get_connection(readonly=True) as conn:
        rows = conn.execute("""SELECT d.schema_name,d.table_name,d.row_count,COALESCE(m.description,'') AS description,
            m.provenance,d.created_at
            FROM datasets_catalog d LEFT JOIN dataset_metadata m ON m.dataset_id=d.id ORDER BY d.schema_name,d.table_name""").fetchall()
        result = []
        for row in rows:
            ensure_dataset_binding(conn, row["schema_name"], row["table_name"])
            item = dict(row)
            provenance = decode_provenance(item.pop("provenance"))
            owner = provenance.get("owner")
            item["owner"] = owner if isinstance(owner, str) and owner.strip() else "ACCOUNTADMIN"
            result.append(item)
        return result


def update_catalog(table: str, description: str, owner: str) -> dict:
    clean_table = validate_identifier(table, "tabla")
    if not isinstance(owner, str) or not owner.strip():
        raise HTTPException(400, "El owner debe ser un texto no vacío.")
    clean_owner = owner.strip()
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        row = conn.execute("""SELECT d.id,d.schema_name,d.table_name,d.row_count,d.created_at,
            m.provenance FROM datasets_catalog d LEFT JOIN dataset_metadata m ON m.dataset_id=d.id
            WHERE d.table_name=? COLLATE NOCASE""", (clean_table,)).fetchone()
        if not row:
            raise HTTPException(404, "Tabla no encontrada.")
        ensure_dataset_binding(conn, row["schema_name"], row["table_name"])
        provenance = decode_provenance(row["provenance"])
        provenance["owner"] = clean_owner
        conn.execute("""INSERT INTO dataset_metadata(dataset_id,description,provenance) VALUES(?,?,?)
            ON CONFLICT(dataset_id) DO UPDATE SET description=excluded.description,provenance=excluded.provenance""",
            (row["id"], description, encode_provenance(provenance)))
        record_event(
            conn, event_type="governance.dataset.metadata.updated", resource_type="dataset",
            resource_id=row["id"], resource_name=f"{row['schema_name']}.{row['table_name']}",
            dataset_id=row["id"], description="Se actualizaron descripción y procedencia del catálogo.",
            details={"changed_fields": ["description", "owner"]},
        )
        return {"schema_name":row["schema_name"],"table_name":row["table_name"],"row_count":row["row_count"],"description":description,"owner":clean_owner,"created_at":row["created_at"]}
