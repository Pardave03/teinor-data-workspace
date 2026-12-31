import re
import sqlite3
import time
from fastapi import HTTPException
from app.database import get_connection
from app.services.upload_service import validate_identifier, validate_schema


def log_activity(actor: str, action: str, resource: str = "", details: str = "") -> None:
    with get_connection() as conn:
        conn.execute("INSERT INTO activity_log(actor, action, resource, details) VALUES (?, ?, ?, ?)",
                     (actor or "ACCOUNTADMIN", action, resource, details))
        conn.commit()


def list_import_history(limit: int = 100):
    with get_connection(readonly=True) as conn:
        rows = conn.execute("SELECT * FROM import_history ORDER BY id DESC LIMIT ?", (limit,)).fetchall()
    return [dict(r) for r in rows]


def list_saved_queries():
    with get_connection(readonly=True) as conn:
        rows = conn.execute("SELECT * FROM saved_queries ORDER BY updated_at DESC, id DESC").fetchall()
    return [dict(r) for r in rows]


def create_saved_query(payload: dict):
    name = (payload.get("name") or "").strip()
    sql = (payload.get("sql") or "").strip()
    if not name or not sql:
        raise HTTPException(400, "El nombre y el SQL son obligatorios.")
    with get_connection() as conn:
        cur = conn.execute("INSERT INTO saved_queries(name, folder, description, sql) VALUES (?, ?, ?, ?)",
                           (name, (payload.get("folder") or "Personal").strip(),
                            (payload.get("description") or "").strip(), sql))
        row = conn.execute("SELECT * FROM saved_queries WHERE id=?", (cur.lastrowid,)).fetchone()
        conn.commit()
    log_activity("ACCOUNTADMIN", "Saved query created", name, "Consulta guardada")
    return dict(row)


def delete_saved_query(query_id: int):
    with get_connection() as conn:
        cur = conn.execute("DELETE FROM saved_queries WHERE id=?", (query_id,))
        conn.commit()
    if not cur.rowcount:
        raise HTTPException(404, "Consulta guardada no encontrada.")
    log_activity("ACCOUNTADMIN", "Saved query deleted", str(query_id))


def list_catalog():
    with get_connection(readonly=True) as conn:
        rows = conn.execute("""SELECT d.schema_name, d.table_name, d.row_count, d.created_at,
            COALESCE(m.description, '') AS description, COALESCE(m.owner, 'ACCOUNTADMIN') AS owner
            FROM datasets_catalog d LEFT JOIN catalog_metadata m ON m.table_name=d.table_name
            ORDER BY d.schema_name, d.table_name""").fetchall()
    return [dict(r) for r in rows]


def update_catalog(table: str, payload: dict):
    table = validate_identifier(table, "tabla")
    with get_connection() as conn:
        exists = conn.execute("SELECT 1 FROM datasets_catalog WHERE table_name=?", (table,)).fetchone()
        if not exists:
            raise HTTPException(404, "Tabla no encontrada en el catálogo.")
        conn.execute("""INSERT INTO catalog_metadata(table_name, description, owner) VALUES (?, ?, ?)
            ON CONFLICT(table_name) DO UPDATE SET description=excluded.description, owner=excluded.owner""",
            (table, (payload.get("description") or "").strip(), (payload.get("owner") or "ACCOUNTADMIN").strip()))
        conn.commit()
    return next(x for x in list_catalog() if x["table_name"] == table)


def list_pipelines():
    with get_connection(readonly=True) as conn:
        rows = conn.execute("SELECT * FROM pipelines ORDER BY id DESC").fetchall()
    return [dict(r) for r in rows]


def create_pipeline(payload: dict):
    name = (payload.get("name") or "").strip()
    if not name:
        raise HTTPException(400, "El nombre del pipeline es obligatorio.")
    ss, st = validate_schema(payload.get("source_schema", "")), validate_identifier(payload.get("source_table", ""), "tabla origen")
    ts, tt = validate_schema(payload.get("target_schema", "")), validate_identifier(payload.get("target_table", ""), "tabla destino")
    sql = (payload.get("sql_query") or "").strip()
    if not re.match(r"^(SELECT|WITH)\b", sql, re.I):
        raise HTTPException(400, "El pipeline solo admite consultas SELECT o WITH.")
    with get_connection() as conn:
        if not conn.execute("SELECT 1 FROM datasets_catalog WHERE schema_name=? AND table_name=?", (ss, st)).fetchone():
            raise HTTPException(404, f"No existe la tabla origen {ss}.{st}.")
        try:
            cur = conn.execute("""INSERT INTO pipelines(name, source_schema, source_table, target_schema, target_table, sql_query, target_lag)
                VALUES (?, ?, ?, ?, ?, ?, ?)""", (name, ss, st, ts, tt, sql, payload.get("target_lag", "TARGET_LAG 15m")))
        except sqlite3.IntegrityError as exc:
            raise HTTPException(409, "Ya existe un pipeline con ese nombre.") from exc
        row = conn.execute("SELECT * FROM pipelines WHERE id=?", (cur.lastrowid,)).fetchone()
        conn.commit()
    log_activity("ACCOUNTADMIN", "Pipeline created", name, f"{ss}.{st} -> {ts}.{tt}")
    return dict(row)


def run_pipeline(pipeline_id: int):
    from app.services.upload_service import validate_identifier
    start = time.perf_counter()
    with get_connection(readonly=True) as conn:
        pipeline = conn.execute("SELECT * FROM pipelines WHERE id=?", (pipeline_id,)).fetchone()
    if not pipeline:
        raise HTTPException(404, "Pipeline no encontrado.")
    sql = pipeline["sql_query"].strip().rstrip(";")
    if not re.match(r"^(SELECT|WITH)\b", sql, re.I) or ";" in sql:
        raise HTTPException(400, "Consulta de pipeline no válida; use un único SELECT o WITH.")
    try:
        with get_connection(readonly=True) as conn:
            conn.set_authorizer(lambda action, a1, a2, db, trigger: sqlite3.SQLITE_OK if action in
                {sqlite3.SQLITE_SELECT, sqlite3.SQLITE_READ, sqlite3.SQLITE_FUNCTION} else sqlite3.SQLITE_DENY)
            cursor = conn.execute(sql)
            columns = [d[0] for d in cursor.description or []]
            rows = cursor.fetchall()
        if not columns:
            raise ValueError("La consulta no devolvió columnas.")
        target = validate_identifier(pipeline["target_table"], "tabla destino")
        with get_connection() as conn:
            conn.execute(f'DROP TABLE IF EXISTS "{target}"')
            col_defs = ", ".join('"' + str(c).replace('"', '""') + '"' for c in columns)
            conn.execute(f'CREATE TABLE "{target}" ({col_defs})')
            if rows:
                marks = ",".join("?" for _ in columns)
                conn.executemany(f'INSERT INTO "{target}" VALUES ({marks})', [tuple(r) for r in rows])
            count = len(rows)
            conn.execute("""INSERT INTO datasets_catalog(schema_name, table_name, row_count) VALUES (?, ?, ?)
                ON CONFLICT(table_name) DO UPDATE SET schema_name=excluded.schema_name, row_count=excluded.row_count""",
                (pipeline["target_schema"], target, count))
            duration = round((time.perf_counter() - start) * 1000, 2)
            cur = conn.execute("INSERT INTO pipeline_runs(pipeline_id, rows_produced, duration_ms, status) VALUES (?, ?, ?, 'Success')",
                               (pipeline_id, count, duration))
            conn.execute("UPDATE pipelines SET status='Success', last_run_at=datetime('now'), last_row_count=? WHERE id=?", (count, pipeline_id))
            run_id = cur.lastrowid
            conn.commit()
        log_activity("ACCOUNTADMIN", "Pipeline executed", pipeline["name"], f"{count} filas hacia {pipeline['target_schema']}.{target}")
        return {"run_id": run_id, "pipeline_id": pipeline_id, "pipeline_name": pipeline["name"],
                "target_schema": pipeline["target_schema"], "target_table": target, "rows_produced": count,
                "duration_ms": duration, "status": "Success", "executed_at": __import__('datetime').datetime.now().isoformat(sep=' ', timespec='seconds')}
    except Exception as exc:
        duration = round((time.perf_counter() - start) * 1000, 2)
        with get_connection() as conn:
            conn.execute("INSERT INTO pipeline_runs(pipeline_id, duration_ms, status, error_message) VALUES (?, ?, 'Failed', ?)",
                         (pipeline_id, duration, str(exc)))
            conn.execute("UPDATE pipelines SET status='Failed' WHERE id=?", (pipeline_id,))
            conn.commit()
        raise HTTPException(400, f"Falló la ejecución del pipeline: {exc}") from exc


def get_lineage():
    with get_connection(readonly=True) as conn:
        rows = conn.execute("""SELECT id AS pipeline_id, name AS pipeline_name,
            source_schema || '.' || source_table AS source,
            target_schema || '.' || target_table AS target, status, last_row_count
            FROM pipelines ORDER BY id DESC""").fetchall()
    return [dict(r) for r in rows]


def get_activity(limit: int = 100):
    with get_connection(readonly=True) as conn:
        rows = conn.execute("SELECT * FROM activity_log ORDER BY id DESC LIMIT ?", (limit,)).fetchall()
    return [dict(r) for r in rows]


def get_settings():
    defaults = {"workspace_name": "TEINOR DATA WORKSPACE", "default_schema": "bronze", "query_row_limit": "500", "timezone": "America/Lima"}
    with get_connection(readonly=True) as conn:
        rows = conn.execute("SELECT setting_key, setting_value FROM workspace_settings").fetchall()
    defaults.update({r["setting_key"]: r["setting_value"] for r in rows})
    return defaults


def save_settings(values: dict):
    allowed = {"workspace_name", "default_schema", "query_row_limit", "timezone"}
    with get_connection() as conn:
        for key, value in values.items():
            if key not in allowed:
                continue
            if key == "default_schema":
                value = validate_schema(str(value))
            conn.execute("INSERT INTO workspace_settings(setting_key, setting_value) VALUES (?, ?) ON CONFLICT(setting_key) DO UPDATE SET setting_value=excluded.setting_value", (key, str(value)))
        conn.commit()
    log_activity("ACCOUNTADMIN", "Workspace settings updated", "Settings")
    return get_settings()


def get_roles():
    return [
        {"name":"ACCOUNTADMIN", "description":"Administración completa del workspace.", "can_upload":True, "can_run_pipelines":True, "can_execute_sql":True, "can_manage_governance":True, "mask_sensitive":False},
        {"name":"DATA_ENGINEER", "description":"Carga datos, administra pipelines y ejecuta consultas SQL.", "can_upload":True, "can_run_pipelines":True, "can_execute_sql":True, "can_manage_governance":False, "mask_sensitive":False},
        {"name":"DATA_ANALYST", "description":"Consulta datos y analiza resultados mediante SQL.", "can_upload":False, "can_run_pipelines":False, "can_execute_sql":True, "can_manage_governance":False, "mask_sensitive":True},
        {"name":"VIEWER", "description":"Acceso de solo lectura a vistas y dashboards.", "can_upload":False, "can_run_pipelines":False, "can_execute_sql":False, "can_manage_governance":False, "mask_sensitive":True},
    ]
