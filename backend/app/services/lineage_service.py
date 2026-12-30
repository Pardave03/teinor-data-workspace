"""Explicit, validated dataset lineage operations and provenance views."""

import sqlite3
from typing import Any

from fastapi import HTTPException

from app.database import get_connection
from app.services.audit_service import record_event
from app.services.dataset_identity import ensure_dataset_binding
from app.services.metadata_utils import decode_provenance
from app.services.upload_service import validate_identifier, validate_schema


def _dataset(conn: sqlite3.Connection, schema_name: str, table_name: str) -> sqlite3.Row:
    schema = validate_schema(schema_name)
    table = validate_identifier(table_name, "tabla")
    row = conn.execute(
        "SELECT id,schema_name,table_name FROM datasets_catalog "
        "WHERE schema_name=? AND table_name=? COLLATE NOCASE",
        (schema, table),
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail=f"Dataset '{schema}.{table}' no encontrado.")
    ensure_dataset_binding(conn, row["schema_name"], row["table_name"])
    return row


def _dataset_ref(row: sqlite3.Row) -> dict[str, Any]:
    return {"id": row["id"], "schema_name": row["schema_name"], "table_name": row["table_name"]}


def _relation(row: sqlite3.Row) -> dict[str, Any]:
    return {
        "id": row["id"],
        "source": {"id": row["source_dataset_id"], "schema_name": row["source_schema"], "table_name": row["source_table"]},
        "target": {"id": row["target_dataset_id"], "schema_name": row["target_schema"], "table_name": row["target_table"]},
        "relation_type": row["relation_type"],
        "description": row["description"],
        "created_at": row["created_at"],
    }


def _relation_query(where_sql: str) -> str:
    return """SELECT l.id,l.source_dataset_id,l.target_dataset_id,l.relation_type,l.description,l.created_at,
                     s.schema_name AS source_schema,s.table_name AS source_table,
                     t.schema_name AS target_schema,t.table_name AS target_table
              FROM dataset_lineage l
              JOIN datasets_catalog s ON s.id=l.source_dataset_id
              JOIN datasets_catalog t ON t.id=l.target_dataset_id """ + where_sql + " ORDER BY l.id"


def get_dataset_lineage(schema_name: str, table_name: str) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        metadata = conn.execute(
            "SELECT source_file,loaded_at,provenance FROM dataset_metadata WHERE dataset_id=?", (dataset["id"],)
        ).fetchone()
        uploads = conn.execute(
            "SELECT id,file_name,operation,executed_at,status,rows_processed,rows_inserted,error_message "
            "FROM upload_history WHERE dataset_id=? ORDER BY id DESC LIMIT 100",
            (dataset["id"],),
        ).fetchall()
        dependencies = conn.execute(_relation_query("WHERE l.target_dataset_id=?"), (dataset["id"],)).fetchall()
        dependents = conn.execute(_relation_query("WHERE l.source_dataset_id=?"), (dataset["id"],)).fetchall()
    latest_upload = dict(uploads[0]) if uploads else None
    provenance = decode_provenance(metadata["provenance"] if metadata else None)
    has_origin = bool(
        (metadata and (metadata["source_file"] or metadata["loaded_at"])) or uploads or provenance
    )
    return {
        "dataset": _dataset_ref(dataset),
        "origin": {
            "available": has_origin,
            "file_name": (metadata["source_file"] if metadata else None) or (latest_upload["file_name"] if latest_upload else None),
            "operation": latest_upload["operation"] if latest_upload else provenance.get("operation"),
            "incorporated_at": (latest_upload["executed_at"] if latest_upload else None) or (metadata["loaded_at"] if metadata else None),
            "destination": _dataset_ref(dataset),
            "layer": dataset["schema_name"],
            "upload_id": latest_upload["id"] if latest_upload else None,
            "provenance": provenance,
        },
        "dependencies": [_relation(row) for row in dependencies],
        "dependents": [_relation(row) for row in dependents],
        "upload_history_available": bool(uploads),
        "upload_history": [dict(row) for row in uploads],
    }


def list_dependencies(schema_name: str, table_name: str, *, direction: str) -> dict[str, Any]:
    if direction not in {"dependencies", "dependents"}:
        raise ValueError("Unsupported lineage direction")
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        column = "target_dataset_id" if direction == "dependencies" else "source_dataset_id"
        rows = conn.execute(_relation_query(f"WHERE l.{column}=?"), (dataset["id"],)).fetchall()
    return {"dataset": _dataset_ref(dataset), "items": [_relation(row) for row in rows]}


def create_lineage_relation(
    *,
    source_schema: str,
    source_table: str,
    target_schema: str,
    target_table: str,
    relation_type: str,
    description: str = "",
) -> dict[str, Any]:
    relation_type = relation_type.strip()
    description = description.strip()
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        source = _dataset(conn, source_schema, source_table)
        target = _dataset(conn, target_schema, target_table)
        if source["id"] == target["id"]:
            raise HTTPException(status_code=422, detail="Un dataset no puede depender de sí mismo.")
        cycle = conn.execute(
            """WITH RECURSIVE reachable(id) AS (
                   SELECT ? UNION
                   SELECT l.target_dataset_id FROM dataset_lineage l JOIN reachable r ON l.source_dataset_id=r.id
               ) SELECT 1 FROM reachable WHERE id=? LIMIT 1""",
            (target["id"], source["id"]),
        ).fetchone()
        if cycle:
            raise HTTPException(status_code=409, detail="La relación crearía un ciclo de lineage.")
        try:
            cursor = conn.execute(
                "INSERT INTO dataset_lineage(source_dataset_id,target_dataset_id,relation_type,description) VALUES(?,?,?,?)",
                (source["id"], target["id"], relation_type, description),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="La relación de lineage ya existe.") from exc
            raise HTTPException(status_code=422, detail="La relación no cumple las restricciones de integridad.") from exc
        relation_id = int(cursor.lastrowid)
        record_event(
            conn,
            event_type="lineage.relationship.created",
            resource_type="dataset_lineage",
            resource_id=relation_id,
            resource_name=f"{source['schema_name']}.{source['table_name']} -> {target['schema_name']}.{target['table_name']}",
            dataset_id=source["id"],
            related_dataset_id=target["id"],
            description="Se registró una relación explícita de lineage.",
            details={"source_dataset_id": source["id"], "target_dataset_id": target["id"],
                     "relation_type": relation_type, "description": description},
        )
        row = conn.execute(_relation_query("WHERE l.id=?"), (relation_id,)).fetchone()
        return _relation(row)


def delete_lineage_relation(relation_id: int) -> None:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        row = conn.execute(
            """SELECT l.id,l.source_dataset_id,l.target_dataset_id,l.relation_type,
                      s.schema_name AS source_schema,s.table_name AS source_table,
                      t.schema_name AS target_schema,t.table_name AS target_table
               FROM dataset_lineage l JOIN datasets_catalog s ON s.id=l.source_dataset_id
               JOIN datasets_catalog t ON t.id=l.target_dataset_id WHERE l.id=?""",
            (relation_id,),
        ).fetchone()
        if row is None:
            raise HTTPException(status_code=404, detail="Relación de lineage no encontrada.")
        conn.execute("DELETE FROM dataset_lineage WHERE id=?", (relation_id,))
        record_event(
            conn,
            event_type="lineage.relationship.deleted",
            resource_type="dataset_lineage",
            resource_id=relation_id,
            resource_name=f"{row['source_schema']}.{row['source_table']} -> {row['target_schema']}.{row['target_table']}",
            dataset_id=row["source_dataset_id"],
            related_dataset_id=row["target_dataset_id"],
            description="Se eliminó una relación explícita de lineage.",
            details={"source_dataset_id": row["source_dataset_id"], "target_dataset_id": row["target_dataset_id"],
                     "relation_type": row["relation_type"]},
        )
