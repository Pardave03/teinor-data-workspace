"""Shared audit-log writer and read-only, paginated audit queries."""

import json
import sqlite3
from datetime import datetime, timezone
from typing import Any

from fastapi import HTTPException

from app.database import get_connection
from app.services.dataset_identity import ensure_dataset_binding


def record_event(
    conn: sqlite3.Connection,
    *,
    event_type: str,
    resource_type: str,
    resource_id: str | int | None = None,
    resource_name: str = "",
    dataset_id: int | None = None,
    related_dataset_id: int | None = None,
    description: str = "",
    details: dict[str, Any] | None = None,
    actor: str | None = None,
) -> int:
    """Write an event using the caller's transaction, so failed work rolls it back."""
    encoded = json.dumps(details or {}, ensure_ascii=False, allow_nan=False, separators=(",", ":"))
    cursor = conn.execute(
        """INSERT INTO audit_log(
               event_type,resource_type,resource_id,resource_name,dataset_id,related_dataset_id,
               actor,description,details_json)
           VALUES(?,?,?,?,?,?,?,?,?)""",
        (event_type, resource_type, None if resource_id is None else str(resource_id), resource_name,
         dataset_id, related_dataset_id, actor, description, encoded),
    )
    return int(cursor.lastrowid)


def _date_filter(value: datetime | None) -> str | None:
    if value is None:
        return None
    if value.tzinfo is None:
        value = value.replace(tzinfo=timezone.utc)
    return value.astimezone(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def _event(row: sqlite3.Row) -> dict[str, Any]:
    item = dict(row)
    raw_details = item.pop("details_json", "")
    try:
        details = json.loads(raw_details)
        item["details"] = details if isinstance(details, dict) else {"_legacy_value": details}
    except (TypeError, ValueError):
        item["details"] = {"_legacy_raw": raw_details}
    return item


def list_audit_events(
    *,
    event_type: str | None = None,
    start_at: datetime | None = None,
    end_at: datetime | None = None,
    dataset_id: int | None = None,
    page: int = 1,
    page_size: int = 50,
) -> dict[str, Any]:
    if page < 1 or not 1 <= page_size <= 200:
        raise HTTPException(status_code=422, detail="page debe ser >= 1 y page_size debe estar entre 1 y 200.")
    start_text, end_text = _date_filter(start_at), _date_filter(end_at)
    if start_text and end_text and start_text > end_text:
        raise HTTPException(status_code=422, detail="start_at debe ser anterior o igual a end_at.")

    clauses: list[str] = []
    params: list[Any] = []
    if event_type:
        event_type = event_type.strip()
        if not event_type or len(event_type) > 120:
            raise HTTPException(status_code=422, detail="event_type debe contener entre 1 y 120 caracteres.")
        clauses.append("event_type=?")
        params.append(event_type)
    if start_text:
        clauses.append("occurred_at>=?")
        params.append(start_text)
    if end_text:
        clauses.append("occurred_at<=?")
        params.append(end_text)
    if dataset_id is not None:
        clauses.append("(dataset_id=? OR related_dataset_id=?)")
        params.extend((dataset_id, dataset_id))
    where = " WHERE " + " AND ".join(clauses) if clauses else ""
    offset = (page - 1) * page_size
    with get_connection(readonly=True) as conn:
        total = conn.execute("SELECT COUNT(*) FROM audit_log" + where, params).fetchone()[0]
        rows = conn.execute(
            "SELECT id,event_type,resource_type,resource_id,resource_name,dataset_id,related_dataset_id,"
            "actor,occurred_at,description,details_json FROM audit_log" + where +
            " ORDER BY occurred_at DESC,id DESC LIMIT ? OFFSET ?",
            (*params, page_size, offset),
        ).fetchall()
    return {"items": [_event(row) for row in rows], "page": page, "page_size": page_size, "total": total}


def list_dataset_audit(
    schema_name: str,
    table_name: str,
    *,
    event_type: str | None = None,
    start_at: datetime | None = None,
    end_at: datetime | None = None,
    page: int = 1,
    page_size: int = 50,
) -> dict[str, Any]:
    from app.services.upload_service import validate_identifier, validate_schema

    schema = validate_schema(schema_name)
    table = validate_identifier(table_name, "tabla")
    with get_connection(readonly=True) as conn:
        row = conn.execute(
            "SELECT id,schema_name,table_name FROM datasets_catalog WHERE schema_name=? AND table_name=? COLLATE NOCASE",
            (schema, table),
        ).fetchone()
        if row is None:
            raise HTTPException(status_code=404, detail=f"Dataset '{schema}.{table}' no encontrado.")
        ensure_dataset_binding(conn, row["schema_name"], row["table_name"])
        dataset_id = row["id"]
    return list_audit_events(
        event_type=event_type, start_at=start_at, end_at=end_at, dataset_id=dataset_id,
        page=page, page_size=page_size,
    )
