import sqlite3
from typing import Optional

from fastapi import HTTPException

from app.database import get_connection

WORKSPACE_FIELDS = "id,name,description,created_at,updated_at"
FILE_FIELDS = "id,workspace_id,name,content,created_at,updated_at"
FILE_SUMMARY_FIELDS = "id,workspace_id,name,created_at,updated_at"


def _workspace_or_404(conn: sqlite3.Connection, workspace_id: int) -> sqlite3.Row:
    if workspace_id < 1:
        raise HTTPException(status_code=404, detail="Workspace no encontrado.")
    row = conn.execute(
        f"SELECT {WORKSPACE_FIELDS} FROM workspaces WHERE id=?", (workspace_id,)
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Workspace no encontrado.")
    return row


def _file_or_404(conn: sqlite3.Connection, workspace_id: int, file_id: int) -> sqlite3.Row:
    row = conn.execute(
        f"SELECT {FILE_FIELDS} FROM workspace_files WHERE workspace_id=? AND id=?",
        (workspace_id, file_id),
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Archivo SQL no encontrado en este Workspace.")
    return row


def list_workspaces() -> dict:
    with get_connection(readonly=True) as conn:
        rows = conn.execute(f"SELECT {WORKSPACE_FIELDS} FROM workspaces ORDER BY id").fetchall()
    return {"items": [dict(row) for row in rows]}


def get_workspace(workspace_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        return dict(_workspace_or_404(conn, workspace_id))


def create_workspace(name: str, description: str = "") -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        try:
            cursor = conn.execute(
                "INSERT INTO workspaces(name,description) VALUES(?,?)", (name, description)
            )
        except sqlite3.IntegrityError as exc:
            if "workspaces.name" in str(exc).lower() or "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe un Workspace con ese nombre.") from exc
            raise HTTPException(status_code=400, detail="Los datos del Workspace no cumplen las restricciones.") from exc
        row = conn.execute(
            f"SELECT {WORKSPACE_FIELDS} FROM workspaces WHERE id=?", (cursor.lastrowid,)
        ).fetchone()
        return dict(row)


def list_workspace_files(workspace_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        _workspace_or_404(conn, workspace_id)
        rows = conn.execute(
            f"SELECT {FILE_SUMMARY_FIELDS} FROM workspace_files WHERE workspace_id=? ORDER BY updated_at DESC,id DESC",
            (workspace_id,),
        ).fetchall()
    return {"items": [dict(row) for row in rows]}


def create_workspace_file(workspace_id: int, name: str, content: str = "") -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _workspace_or_404(conn, workspace_id)
        try:
            cursor = conn.execute(
                "INSERT INTO workspace_files(workspace_id,name,content) VALUES(?,?,?)",
                (workspace_id, name, content),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe un archivo con ese nombre en el Workspace.") from exc
            raise HTTPException(status_code=400, detail="Los datos del archivo no cumplen las restricciones.") from exc
        return dict(conn.execute(
            f"SELECT {FILE_FIELDS} FROM workspace_files WHERE id=?", (cursor.lastrowid,)
        ).fetchone())


def get_workspace_file(workspace_id: int, file_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        return dict(_file_or_404(conn, workspace_id, file_id))


def update_workspace_file(workspace_id: int, file_id: int, name: str, content: str) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _file_or_404(conn, workspace_id, file_id)
        try:
            conn.execute(
                "UPDATE workspace_files SET name=?,content=?,updated_at=strftime('%Y-%m-%d %H:%M:%f','now') WHERE workspace_id=? AND id=?",
                (name, content, workspace_id, file_id),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe un archivo con ese nombre en el Workspace.") from exc
            raise HTTPException(status_code=400, detail="Los datos del archivo no cumplen las restricciones.") from exc
        return dict(_file_or_404(conn, workspace_id, file_id))


def delete_workspace_file(workspace_id: int, file_id: int) -> None:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _file_or_404(conn, workspace_id, file_id)
        conn.execute("DELETE FROM workspace_files WHERE workspace_id=? AND id=?", (workspace_id, file_id))


def _available_duplicate_name(conn: sqlite3.Connection, workspace_id: int, source_name: str) -> str:
    stem = source_name[:-4] if source_name.lower().endswith(".sql") else source_name
    counter = 1
    while True:
        suffix = " (copy).sql" if counter == 1 else f" (copy {counter}).sql"
        candidate = f"{stem[:255 - len(suffix)]}{suffix}"
        if not conn.execute(
            "SELECT 1 FROM workspace_files WHERE workspace_id=? AND name=? COLLATE NOCASE",
            (workspace_id, candidate),
        ).fetchone():
            return candidate
        counter += 1


def duplicate_workspace_file(
    workspace_id: int, file_id: int, name: Optional[str] = None
) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        source = _file_or_404(conn, workspace_id, file_id)
        duplicate_name = name or _available_duplicate_name(conn, workspace_id, source["name"])
        try:
            cursor = conn.execute(
                "INSERT INTO workspace_files(workspace_id,name,content) VALUES(?,?,?)",
                (workspace_id, duplicate_name, source["content"]),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe un archivo con ese nombre en el Workspace.") from exc
            raise HTTPException(status_code=400, detail="Los datos del archivo no cumplen las restricciones.") from exc
        return dict(conn.execute(
            f"SELECT {FILE_FIELDS} FROM workspace_files WHERE id=?", (cursor.lastrowid,)
        ).fetchone())
