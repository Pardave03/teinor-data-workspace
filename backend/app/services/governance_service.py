import sqlite3
import unicodedata
from typing import Any

from fastapi import HTTPException

from app.database import get_connection
from app.services.dataset_identity import ensure_dataset_binding
from app.services.metadata_utils import decode_provenance, encode_provenance
from app.services.audit_service import record_event
from app.services.upload_service import validate_identifier, validate_schema


_UNSET = object()


def normalize_tag(tag: str) -> str:
    """Canonical identity for a tag while keeping its display spelling separately."""
    return unicodedata.normalize("NFKC", tag.strip()).casefold()


def _dataset(conn: sqlite3.Connection, schema_name: str, table_name: str) -> sqlite3.Row:
    schema = validate_schema(schema_name)
    table = validate_identifier(table_name, "tabla")
    row = conn.execute(
        """SELECT d.id,d.schema_name,d.table_name,d.created_at,d.updated_at,
                  m.display_name,m.description,m.purpose,m.responsible_area,m.responsible_contact,
                  m.classification,m.additional_metadata_json,m.source_file,
                  m.file_size_bytes,m.loaded_at,m.provenance,m.updated_at AS metadata_updated_at
           FROM datasets_catalog d LEFT JOIN dataset_metadata m ON m.dataset_id=d.id
           WHERE d.schema_name=? AND d.table_name=? COLLATE NOCASE""",
        (schema, table),
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail=f"Dataset '{schema}.{table}' no encontrado.")
    ensure_dataset_binding(conn, row["schema_name"], row["table_name"])
    return row


def _column(conn: sqlite3.Connection, dataset_id: int, name: str) -> sqlite3.Row:
    clean_name = validate_identifier(name, "columna")
    row = conn.execute(
        """SELECT column_name,data_type,description,detected_type,is_sensitive,
                  classification,ordinal_position,nullable
           FROM dataset_columns WHERE dataset_id=? AND column_name=? COLLATE NOCASE""",
        (dataset_id, clean_name),
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail=f"Columna '{clean_name}' no encontrada en el dataset.")
    return row


def _decode_additional(raw: str | None) -> dict[str, Any]:
    # Reuse the tolerant legacy JSON decoder so historical malformed values remain visible.
    return decode_provenance(raw)


def _touch(conn: sqlite3.Connection, dataset_id: int) -> None:
    now = "strftime('%Y-%m-%d %H:%M:%f','now')"
    conn.execute(f"UPDATE dataset_metadata SET updated_at={now} WHERE dataset_id=?", (dataset_id,))
    conn.execute(f"UPDATE datasets_catalog SET updated_at={now} WHERE id=?", (dataset_id,))


def _metadata_response(row: sqlite3.Row) -> dict[str, Any]:
    return {
        "schema_name": row["schema_name"],
        "name": row["display_name"] or row["table_name"],
        "table_name": row["table_name"],
        "display_name": row["display_name"] or "",
        "description": row["description"] or "",
        "purpose": row["purpose"] or "",
        "responsible_area": row["responsible_area"] or "",
        "responsible_contact": row["responsible_contact"] or "",
        "classification": row["classification"] or "Interno",
        "additional_metadata": _decode_additional(row["additional_metadata_json"]),
        "created_at": row["created_at"],
        "updated_at": row["metadata_updated_at"] or row["updated_at"],
        "source_file": row["source_file"],
        "file_size_bytes": row["file_size_bytes"],
        "loaded_at": row["loaded_at"],
        "provenance": decode_provenance(row["provenance"]),
    }


def get_dataset_metadata(schema_name: str, table_name: str) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        return _metadata_response(_dataset(conn, schema_name, table_name))


def update_dataset_metadata(
    schema_name: str,
    table_name: str,
    *,
    display_name: Any = _UNSET,
    description: Any = _UNSET,
    purpose: Any = _UNSET,
    responsible_area: Any = _UNSET,
    responsible_contact: Any = _UNSET,
    classification: Any = _UNSET,
    additional_metadata: Any = _UNSET,
    updates: dict[str, Any] | None = None,
) -> dict[str, Any]:
    changes = dict(updates or {})
    for key, value in {
        "display_name": display_name,
        "description": description,
        "purpose": purpose,
        "responsible_area": responsible_area,
        "responsible_contact": responsible_contact,
        "classification": classification,
        "additional_metadata": additional_metadata,
    }.items():
        if value is not _UNSET:
            changes[key] = value
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        row = _dataset(conn, schema_name, table_name)
        conn.execute("INSERT OR IGNORE INTO dataset_metadata(dataset_id) VALUES(?)", (row["id"],))
        assignments: dict[str, Any] = {}
        for key in ("display_name", "description", "purpose", "responsible_area", "responsible_contact"):
            if key in changes:
                assignments[key] = changes[key] or ""
        if "classification" in changes:
            if changes["classification"] is None:
                raise HTTPException(status_code=422, detail="La clasificación no puede ser null.")
            assignments["classification"] = changes["classification"]
        if "additional_metadata" in changes:
            assignments["additional_metadata_json"] = encode_provenance(changes["additional_metadata"] or {})
        if assignments:
            columns = ",".join(f"{name}=?" for name in assignments)
            conn.execute(
                f"UPDATE dataset_metadata SET {columns} WHERE dataset_id=?",
                (*assignments.values(), row["id"]),
            )
        _touch(conn, row["id"])
        record_event(
            conn,
            event_type="governance.dataset.metadata.updated",
            resource_type="dataset",
            resource_id=row["id"],
            resource_name=f"{row['schema_name']}.{row['table_name']}",
            dataset_id=row["id"],
            description="Se actualizaron metadatos descriptivos del dataset.",
            details={"changed_fields": sorted(changes.keys()),
                     "classification_before": row["classification"],
                     "classification_after": assignments.get("classification", row["classification"])},
        )
        return _metadata_response(_dataset(conn, schema_name, table_name))


def set_dataset_classification(schema_name: str, table_name: str, classification: str) -> dict[str, Any]:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        row = _dataset(conn, schema_name, table_name)
        conn.execute("UPDATE dataset_metadata SET classification=? WHERE dataset_id=?", (classification, row["id"]))
        _touch(conn, row["id"])
        record_event(
            conn, event_type="governance.dataset.classification.updated", resource_type="dataset",
            resource_id=row["id"], resource_name=f"{row['schema_name']}.{row['table_name']}", dataset_id=row["id"],
            description="Se actualizó la clasificación descriptiva del dataset.",
            details={"previous": row["classification"], "current": classification},
        )
        return _metadata_response(_dataset(conn, schema_name, table_name))


def list_dataset_columns(schema_name: str, table_name: str) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        rows = conn.execute(
            """SELECT column_name,description,data_type,detected_type,is_sensitive,
                      classification,ordinal_position,nullable
               FROM dataset_columns WHERE dataset_id=? ORDER BY ordinal_position""",
            (dataset["id"],),
        ).fetchall()
    return {
        "schema_name": dataset["schema_name"],
        "table_name": dataset["table_name"],
        "items": [
            {
                "name": row["column_name"],
                "description": row["description"] or "",
                "declared_type": row["data_type"] or "TEXT",
                "detected_type": row["detected_type"],
                "is_sensitive": bool(row["is_sensitive"]),
                "classification": row["classification"] or "Interno",
                "ordinal_position": row["ordinal_position"],
                "nullable": bool(row["nullable"]),
            }
            for row in rows
        ],
    }


def update_dataset_column(
    schema_name: str,
    table_name: str,
    column_name: str,
    *,
    description: Any = _UNSET,
    declared_type: Any = _UNSET,
    detected_type: Any = _UNSET,
    is_sensitive: Any = _UNSET,
    classification: Any = _UNSET,
    updates: dict[str, Any] | None = None,
) -> dict[str, Any]:
    changes = dict(updates or {})
    for key, value in {
        "description": description,
        "declared_type": declared_type,
        "detected_type": detected_type,
        "is_sensitive": is_sensitive,
        "classification": classification,
    }.items():
        if value is not _UNSET:
            changes[key] = value
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        column = _column(conn, dataset["id"], column_name)
        assignments: dict[str, Any] = {}
        mapping = {"description": "description", "declared_type": "data_type", "detected_type": "detected_type",
                   "is_sensitive": "is_sensitive", "classification": "classification"}
        for key, db_column in mapping.items():
            if key in changes:
                value = changes[key]
                if key == "description":
                    value = value or ""
                elif key == "detected_type":
                    value = value.strip() if isinstance(value, str) else None
                elif key == "is_sensitive":
                    value = int(value)
                elif key in ("declared_type", "classification") and value is None:
                    raise HTTPException(status_code=422, detail=f"{key} no puede ser null.")
                assignments[db_column] = value
        if assignments:
            columns = ",".join(f"{name}=?" for name in assignments)
            conn.execute(
                f"UPDATE dataset_columns SET {columns} WHERE dataset_id=? AND column_name=?",
                (*assignments.values(), dataset["id"], column["column_name"]),
            )
        _touch(conn, dataset["id"])
        updated = _column(conn, dataset["id"], column["column_name"])
        record_event(
            conn, event_type="governance.column.metadata.updated", resource_type="dataset_column",
            resource_id=f"{dataset['id']}:{column['column_name']}",
            resource_name=f"{dataset['schema_name']}.{dataset['table_name']}.{column['column_name']}",
            dataset_id=dataset["id"], description="Se actualizaron metadatos descriptivos de una columna.",
            details={"column_name": column["column_name"], "changed_fields": sorted(changes.keys()),
                     "classification_before": column["classification"],
                     "classification_after": assignments.get("classification", column["classification"])},
        )
        return {
            "name": updated["column_name"],
            "description": updated["description"] or "",
            "declared_type": updated["data_type"] or "TEXT",
            "detected_type": updated["detected_type"],
            "is_sensitive": bool(updated["is_sensitive"]),
            "classification": updated["classification"],
            "ordinal_position": updated["ordinal_position"],
            "nullable": bool(updated["nullable"]),
        }


def set_column_classification(schema_name: str, table_name: str, column_name: str, classification: str) -> dict[str, Any]:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        column = _column(conn, dataset["id"], column_name)
        conn.execute(
            "UPDATE dataset_columns SET classification=? WHERE dataset_id=? AND column_name=?",
            (classification, dataset["id"], column["column_name"]),
        )
        _touch(conn, dataset["id"])
        updated = _column(conn, dataset["id"], column["column_name"])
        record_event(
            conn, event_type="governance.column.classification.updated", resource_type="dataset_column",
            resource_id=f"{dataset['id']}:{column['column_name']}",
            resource_name=f"{dataset['schema_name']}.{dataset['table_name']}.{column['column_name']}",
            dataset_id=dataset["id"], description="Se actualizó la clasificación descriptiva de una columna.",
            details={"column_name": column["column_name"], "previous": column["classification"], "current": classification},
        )
        return {
            "name": updated["column_name"],
            "description": updated["description"] or "",
            "declared_type": updated["data_type"] or "TEXT",
            "detected_type": updated["detected_type"],
            "is_sensitive": bool(updated["is_sensitive"]),
            "classification": updated["classification"],
            "ordinal_position": updated["ordinal_position"],
            "nullable": bool(updated["nullable"]),
        }


def list_dataset_tags(schema_name: str, table_name: str) -> dict[str, Any]:
    with get_connection(readonly=True) as conn:
        dataset = _dataset(conn, schema_name, table_name)
        rows = conn.execute(
            "SELECT tag FROM dataset_tags WHERE dataset_id=? ORDER BY tag COLLATE NOCASE, id",
            (dataset["id"],),
        ).fetchall()
    return {"items": [row["tag"] for row in rows]}


def add_dataset_tag(schema_name: str, table_name: str, tag: str) -> dict[str, Any]:
    display_tag = tag.strip()
    tag_key = normalize_tag(display_tag)
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        try:
            existing = conn.execute("SELECT id,tag FROM dataset_tags WHERE dataset_id=?", (dataset["id"],)).fetchall()
            if any(normalize_tag(row["tag"]) == tag_key for row in existing):
                raise HTTPException(status_code=409, detail="La etiqueta ya existe para este dataset.")
            conn.execute("INSERT INTO dataset_tags(dataset_id,tag) VALUES(?,?)", (dataset["id"], display_tag))
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="La etiqueta ya existe para este dataset.") from exc
            raise HTTPException(status_code=400, detail="La etiqueta no cumple las restricciones.") from exc
        _touch(conn, dataset["id"])
        record_event(
            conn, event_type="governance.tag.created", resource_type="dataset_tag",
            resource_name=f"{dataset['schema_name']}.{dataset['table_name']}:{display_tag}",
            dataset_id=dataset["id"], description="Se agregó una etiqueta al dataset.", details={"tag": display_tag},
        )
        return {"dataset_id": dataset["id"], "tag": display_tag}


def delete_dataset_tag(schema_name: str, table_name: str, tag: str) -> None:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        dataset = _dataset(conn, schema_name, table_name)
        rows = conn.execute("SELECT id,tag FROM dataset_tags WHERE dataset_id=?", (dataset["id"],)).fetchall()
        matches = [row["id"] for row in rows if normalize_tag(row["tag"]) == normalize_tag(tag)]
        if not matches:
            raise HTTPException(status_code=404, detail="Etiqueta no encontrada en este dataset.")
        conn.executemany("DELETE FROM dataset_tags WHERE id=?", [(tag_id,) for tag_id in matches])
        _touch(conn, dataset["id"])
        record_event(
            conn, event_type="governance.tag.deleted", resource_type="dataset_tag",
            resource_name=f"{dataset['schema_name']}.{dataset['table_name']}:{tag}",
            dataset_id=dataset["id"], description="Se eliminó una etiqueta del dataset.", details={"tag": tag},
        )
