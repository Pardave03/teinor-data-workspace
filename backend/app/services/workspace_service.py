import sqlite3
from typing import Optional

from fastapi import HTTPException

from app.database import get_connection

WORKSPACE_FIELDS = "id,name,description,created_at,updated_at"
FILE_FIELDS = "id,workspace_id,folder_id,name,content,created_at,updated_at"
FILE_SUMMARY_FIELDS = "id,workspace_id,folder_id,name,created_at,updated_at"
FOLDER_FIELDS = "id,workspace_id,parent_folder_id,name,created_at,updated_at"
NEXT_UPDATED_AT_SQL = """CASE
    WHEN strftime('%Y-%m-%d %H:%M:%f','now') > updated_at
    THEN strftime('%Y-%m-%d %H:%M:%f','now')
    ELSE strftime('%Y-%m-%d %H:%M:%f',julianday(updated_at) + 1.0/86400000.0)
END"""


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


def _folder_or_404(conn: sqlite3.Connection, workspace_id: int, folder_id: int) -> sqlite3.Row:
    row = conn.execute(
        f"SELECT {FOLDER_FIELDS} FROM workspace_folders WHERE workspace_id=? AND id=?",
        (workspace_id, folder_id),
    ).fetchone()
    if row is None:
        raise HTTPException(status_code=404, detail="Carpeta no encontrada en este Workspace.")
    return row


def _validate_parent_folder(
    conn: sqlite3.Connection, workspace_id: int, parent_folder_id: Optional[int]
) -> None:
    if parent_folder_id is not None:
        _folder_or_404(conn, workspace_id, parent_folder_id)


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


def create_workspace_file(
    workspace_id: int, name: str, content: str = "", folder_id: Optional[int] = None
) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _workspace_or_404(conn, workspace_id)
        _validate_parent_folder(conn, workspace_id, folder_id)
        try:
            cursor = conn.execute(
                "INSERT INTO workspace_files(workspace_id,folder_id,name,content) VALUES(?,?,?,?)",
                (workspace_id, folder_id, name, content),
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
                f"UPDATE workspace_files SET name=?,content=?,updated_at={NEXT_UPDATED_AT_SQL} WHERE workspace_id=? AND id=?",
                (name, content, workspace_id, file_id),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe un archivo con ese nombre en el Workspace.") from exc
            raise HTTPException(status_code=400, detail="Los datos del archivo no cumplen las restricciones.") from exc
        return dict(_file_or_404(conn, workspace_id, file_id))


def save_workspace_editor_file(
    workspace_id: int, file_id: int, content: str, expected_updated_at: str
) -> dict:
    """Save editor text only if the opened file has not changed since it was read."""
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        current = _file_or_404(conn, workspace_id, file_id)
        if current["updated_at"] != expected_updated_at:
            raise HTTPException(
                status_code=409,
                detail={
                    "message": "El archivo cambió desde que se abrió. Recárgalo antes de guardar.",
                    "current_updated_at": current["updated_at"],
                },
            )
        conn.execute(
            f"UPDATE workspace_files SET content=?,updated_at={NEXT_UPDATED_AT_SQL} "
            "WHERE workspace_id=? AND id=? AND updated_at=?",
            (content, workspace_id, file_id, expected_updated_at),
        )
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


def list_workspace_folders(workspace_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        _workspace_or_404(conn, workspace_id)
        rows = conn.execute(
            f"SELECT {FOLDER_FIELDS} FROM workspace_folders WHERE workspace_id=? "
            "ORDER BY parent_folder_id IS NOT NULL,ifnull(parent_folder_id,0),name COLLATE NOCASE,id",
            (workspace_id,),
        ).fetchall()
    return {"items": [dict(row) for row in rows]}


def create_workspace_folder(
    workspace_id: int, name: str, parent_folder_id: Optional[int] = None
) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _workspace_or_404(conn, workspace_id)
        _validate_parent_folder(conn, workspace_id, parent_folder_id)
        try:
            cursor = conn.execute(
                "INSERT INTO workspace_folders(workspace_id,parent_folder_id,name) VALUES(?,?,?)",
                (workspace_id, parent_folder_id, name),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe una carpeta con ese nombre en esta ubicación.") from exc
            raise HTTPException(status_code=400, detail="La carpeta no cumple las restricciones del Workspace.") from exc
        return dict(conn.execute(
            f"SELECT {FOLDER_FIELDS} FROM workspace_folders WHERE id=?", (cursor.lastrowid,)
        ).fetchone())


def get_workspace_folder(workspace_id: int, folder_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        return dict(_folder_or_404(conn, workspace_id, folder_id))


def rename_workspace_folder(workspace_id: int, folder_id: int, name: str) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _folder_or_404(conn, workspace_id, folder_id)
        try:
            conn.execute(
                f"UPDATE workspace_folders SET name=?,updated_at={NEXT_UPDATED_AT_SQL} "
                "WHERE workspace_id=? AND id=?",
                (name, workspace_id, folder_id),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe una carpeta con ese nombre en esta ubicación.") from exc
            raise HTTPException(status_code=400, detail="La carpeta no cumple las restricciones del Workspace.") from exc
        return dict(_folder_or_404(conn, workspace_id, folder_id))


def move_workspace_folder(
    workspace_id: int, folder_id: int, parent_folder_id: Optional[int]
) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        folder = _folder_or_404(conn, workspace_id, folder_id)
        _validate_parent_folder(conn, workspace_id, parent_folder_id)
        if parent_folder_id == folder_id:
            raise HTTPException(status_code=409, detail="Una carpeta no puede ser su propia carpeta padre.")
        if parent_folder_id is not None:
            contains_target = conn.execute(
                """WITH RECURSIVE descendants(id) AS (
                       SELECT id FROM workspace_folders WHERE workspace_id=? AND parent_folder_id=?
                       UNION
                       SELECT child.id FROM workspace_folders child
                       JOIN descendants parent ON child.parent_folder_id=parent.id
                       WHERE child.workspace_id=?
                   )
                   SELECT 1 FROM descendants WHERE id=? LIMIT 1""",
                (workspace_id, folder_id, workspace_id, parent_folder_id),
            ).fetchone()
            if contains_target:
                raise HTTPException(status_code=409, detail="No se puede mover una carpeta dentro de su descendencia.")
        try:
            conn.execute(
                f"UPDATE workspace_folders SET parent_folder_id=?,updated_at={NEXT_UPDATED_AT_SQL} "
                "WHERE workspace_id=? AND id=?",
                (parent_folder_id, workspace_id, folder_id),
            )
        except sqlite3.IntegrityError as exc:
            if "unique constraint failed" in str(exc).lower():
                raise HTTPException(status_code=409, detail="Ya existe una carpeta con ese nombre en esta ubicación.") from exc
            raise HTTPException(status_code=400, detail="La carpeta no cumple las restricciones del Workspace.") from exc
        return dict(_folder_or_404(conn, workspace_id, folder_id))


def delete_workspace_folder(workspace_id: int, folder_id: int) -> None:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _folder_or_404(conn, workspace_id, folder_id)
        has_files = conn.execute(
            "SELECT 1 FROM workspace_files WHERE workspace_id=? AND folder_id=? LIMIT 1",
            (workspace_id, folder_id),
        ).fetchone()
        has_children = conn.execute(
            "SELECT 1 FROM workspace_folders WHERE workspace_id=? AND parent_folder_id=? LIMIT 1",
            (workspace_id, folder_id),
        ).fetchone()
        if has_files or has_children:
            raise HTTPException(status_code=409, detail="Solo se pueden eliminar carpetas vacías.")
        conn.execute("DELETE FROM workspace_folders WHERE workspace_id=? AND id=?", (workspace_id, folder_id))


def list_folder_files(workspace_id: int, folder_id: int) -> dict:
    with get_connection(readonly=True) as conn:
        _folder_or_404(conn, workspace_id, folder_id)
        rows = conn.execute(
            f"SELECT {FILE_SUMMARY_FIELDS} FROM workspace_files WHERE workspace_id=? AND folder_id=? "
            "ORDER BY updated_at DESC,id DESC",
            (workspace_id, folder_id),
        ).fetchall()
    return {"items": [dict(row) for row in rows]}


def move_workspace_file(
    workspace_id: int, file_id: int, folder_id: Optional[int]
) -> dict:
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        _file_or_404(conn, workspace_id, file_id)
        _validate_parent_folder(conn, workspace_id, folder_id)
        conn.execute(
            "UPDATE workspace_files SET folder_id=? WHERE workspace_id=? AND id=?",
            (folder_id, workspace_id, file_id),
        )
        return dict(_file_or_404(conn, workspace_id, file_id))
