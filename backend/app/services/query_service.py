import sqlite3
import time
from typing import Optional

from fastapi import HTTPException

from app.database import get_connection

MAX_EXECUTION_SECONDS = 5.0

# Solo se permiten operaciones de lectura en el authorizer de SQLite
ALLOWED_ACTIONS = {
    sqlite3.SQLITE_SELECT,
    sqlite3.SQLITE_READ,
    sqlite3.SQLITE_FUNCTION,
}


def _readonly_authorizer(action: int, arg1, arg2, db_name, trigger_name) -> int:
    if action in ALLOWED_ACTIONS:
        return sqlite3.SQLITE_OK
    return sqlite3.SQLITE_DENY


def _save_history(
    query_text: str,
    status: str,
    duration_ms: float,
    rows_returned: int = 0,
    error_message: Optional[str] = None,
) -> int:
    with get_connection(readonly=False) as conn:
        cur = conn.execute(
            """
            INSERT INTO query_history (query_text, status, duration_ms, rows_returned, error_message)
            VALUES (?, ?, ?, ?, ?)
            """,
            (query_text, status, round(duration_ms, 2), rows_returned, error_message),
        )
        conn.commit()
        return cur.lastrowid


def _reject_multiple_statements(sql: str) -> str:
    cleaned = sql.strip()
    if cleaned.endswith(";"):
        cleaned = cleaned[:-1].strip()
    if not cleaned:
        raise HTTPException(status_code=400, detail="La consulta SQL está vacía.")
    if not sqlite3.complete_statement(cleaned + ";"):
        raise HTTPException(status_code=400, detail="Sintaxis SQL incompleta o inválida.")
    # Verificar si hay otro ';' fuera de literales de texto simples
    in_single = False
    for ch in cleaned:
        if ch == "'":
            in_single = not in_single
        elif ch == ";" and not in_single:
            raise HTTPException(
                status_code=400,
                detail="No se permiten múltiples instrucciones SQL en una misma solicitud.",
            )
    return cleaned


def execute_readonly_query(sql: str, limit: int = 500) -> dict:
    start = time.perf_counter()
    try:
        clean_sql = _reject_multiple_statements(sql)
    except HTTPException as exc:
        duration_ms = (time.perf_counter() - start) * 1000
        _save_history(sql, "Failed", duration_ms, 0, str(exc.detail))
        raise

    try:
        with get_connection(readonly=True) as conn:
            conn.set_authorizer(_readonly_authorizer)

            deadline = time.perf_counter() + MAX_EXECUTION_SECONDS
            conn.set_progress_handler(
                lambda: 1 if time.perf_counter() > deadline else 0,
                10000,
            )

            cursor = conn.execute(clean_sql)
            columns = [desc[0] for desc in cursor.description] if cursor.description else []
            fetched = cursor.fetchmany(limit)
            rows = [list(r) for r in fetched]

        duration_ms = round((time.perf_counter() - start) * 1000, 2)
        history_id = _save_history(clean_sql, "Success", duration_ms, len(rows), None)
        return {
            "id": history_id,
            "query_text": clean_sql,
            "columns": columns,
            "rows": rows,
            "row_count": len(rows),
            "duration_ms": duration_ms,
            "status": "Success",
        }
    except sqlite3.DatabaseError as exc:
        duration_ms = round((time.perf_counter() - start) * 1000, 2)
        msg = str(exc)
        if "not authorized" in msg.lower():
            detail = "Operación no permitida: solo se admiten consultas SELECT/WITH de solo lectura."
        elif "interrupted" in msg.lower():
            detail = f"La consulta excedió el tiempo máximo de {MAX_EXECUTION_SECONDS}s."
        else:
            detail = f"Error SQL: {msg}"
        _save_history(clean_sql, "Failed", duration_ms, 0, detail)
        raise HTTPException(status_code=400, detail=detail) from exc


def get_query_history(
    search: Optional[str] = None,
    status: Optional[str] = None,
    limit: int = 50,
) -> dict:
    clauses = []
    params = []

    if search and search.strip():
        clauses.append("query_text LIKE ?")
        params.append(f"%{search.strip()}%")
    if status and status.strip():
        clauses.append("status = ?")
        params.append(status.strip())

    where_sql = f"WHERE {' AND '.join(clauses)}" if clauses else ""
    params.append(limit)

    with get_connection(readonly=True) as conn:
        rows = conn.execute(
            f"""
            SELECT id, query_text, status, duration_ms, rows_returned, error_message, executed_at
            FROM query_history
            {where_sql}
            ORDER BY id DESC
            LIMIT ?
            """,
            params,
        ).fetchall()

    return {"items": [dict(r) for r in rows]}


def get_query_history_by_id(history_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        row = conn.execute(
            """
            SELECT id, query_text, status, duration_ms, rows_returned, error_message, executed_at
            FROM query_history
            WHERE id = ?
            """,
            (history_id,),
        ).fetchone()
    if not row:
        raise HTTPException(status_code=404, detail="Registro de historial no encontrado.")
    return dict(row)


def explain_readonly_query(sql: str) -> dict:
    clean_sql = _reject_multiple_statements(sql)
    with get_connection(readonly=True) as conn:
        conn.set_authorizer(_readonly_authorizer)
        try:
            rows = conn.execute("EXPLAIN QUERY PLAN " + clean_sql).fetchall()
        except sqlite3.DatabaseError as exc:
            raise HTTPException(status_code=400, detail=f"Error SQL: {exc}") from exc
    return {"query_text": clean_sql, "steps": [{"id": r[0], "parent": r[1], "detail": r[3]} for r in rows]}
