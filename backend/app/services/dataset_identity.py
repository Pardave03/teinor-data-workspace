"""Rules binding logical Bronze/Silver/Gold entries to SQLite objects."""

import sqlite3

from fastapi import HTTPException


def ensure_dataset_binding(
    conn: sqlite3.Connection,
    schema_name: str,
    table_name: str,
    *,
    operation: str = "read",
) -> str:
    """Validate a dataset's logical mapping and return its physical table name.

    SQLite has one global namespace for tables and views. A physical object may
    therefore be bound to at most one catalog layer. A Replace can recreate a
    missing physical table only when that exact logical catalog entry exists.
    """
    bindings = conn.execute(
        "SELECT schema_name,table_name FROM datasets_catalog WHERE table_name=? COLLATE NOCASE",
        (table_name,),
    ).fetchall()
    physical = conn.execute(
        "SELECT type,name FROM sqlite_master WHERE name=? COLLATE NOCASE AND type IN ('table','view')",
        (table_name,),
    ).fetchone()

    if len(bindings) > 1:
        raise HTTPException(
            status_code=409,
            detail=f"Identidad ambigua: '{table_name}' aparece en más de una capa lógica.",
        )

    if bindings:
        binding = bindings[0]
        if binding["schema_name"] != schema_name or binding["table_name"].casefold() != table_name.casefold():
            raise HTTPException(
                status_code=409,
                detail=f"La tabla física '{table_name}' ya está vinculada a '{binding['schema_name']}.{binding['table_name']}'.",
            )
        if physical is None:
            if operation == "replace":
                return binding["table_name"]
            raise HTTPException(
                status_code=409,
                detail=f"El catálogo registra '{schema_name}.{binding['table_name']}', pero la tabla física no existe.",
            )
        if physical["type"] != "table" or physical["name"].casefold() != binding["table_name"].casefold():
            raise HTTPException(
                status_code=409,
                detail=f"El objeto SQLite '{physical['name']}' no coincide con la tabla física registrada.",
            )
        return physical["name"]

    if physical is not None:
        raise HTTPException(
            status_code=409,
            detail=f"El objeto físico '{physical['name']}' ya existe en SQLite, pero no está registrado en el catálogo.",
        )
    return table_name


def ensure_new_dataset_name(conn: sqlite3.Connection, table_name: str) -> None:
    """Reject a physical name already present in either catalog or SQLite."""
    bindings = conn.execute(
        "SELECT schema_name,table_name FROM datasets_catalog WHERE table_name=? COLLATE NOCASE",
        (table_name,),
    ).fetchall()
    physical = conn.execute(
        "SELECT type,name FROM sqlite_master WHERE name=? COLLATE NOCASE AND type IN ('table','view')",
        (table_name,),
    ).fetchone()
    if bindings or physical:
        raise HTTPException(
            status_code=409,
            detail=f"El nombre físico '{table_name}' ya está ocupado en SQLite o en el catálogo.",
        )
