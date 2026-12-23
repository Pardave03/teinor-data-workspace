from fastapi import APIRouter, HTTPException
from pydantic import BaseModel, Field, field_validator
from app.database import get_connection

router = APIRouter(prefix="/api/saved-queries", tags=["Saved Queries"])

class SavedQueryIn(BaseModel):
    name: str = Field(min_length=1, max_length=200)
    folder: str = "General"
    description: str = ""
    sql: str = Field(min_length=1)

    @field_validator("name")
    @classmethod
    def validate_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre no puede estar vacío.")
        return value

    @field_validator("sql")
    @classmethod
    def validate_sql(cls, value: str) -> str:
        if not value.strip():
            raise ValueError("La consulta SQL no puede estar vacía.")
        return value

@router.get("")
def list_saved_queries():
    with get_connection(readonly=True) as conn:
        return [dict(r) for r in conn.execute("SELECT id,name,folder,description,sql,updated_at FROM saved_queries ORDER BY updated_at DESC,id DESC")]

@router.post("", status_code=201)
def create_saved_query(payload: SavedQueryIn):
    with get_connection() as conn:
        cur = conn.execute("INSERT INTO saved_queries(name,folder,description,sql) VALUES(?,?,?,?)", (payload.name.strip(),payload.folder,payload.description,payload.sql))
        row = conn.execute("SELECT id,name,folder,description,sql,updated_at FROM saved_queries WHERE id=?", (cur.lastrowid,)).fetchone()
        return dict(row)

@router.put("/{query_id}")
def update_saved_query(query_id: int, payload: SavedQueryIn):
    with get_connection() as conn:
        cur = conn.execute("UPDATE saved_queries SET name=?,folder=?,description=?,sql=?,updated_at=datetime('now') WHERE id=?", (payload.name.strip(),payload.folder,payload.description,payload.sql,query_id))
        if not cur.rowcount: raise HTTPException(404, "Consulta guardada no encontrada.")
        return dict(conn.execute("SELECT id,name,folder,description,sql,updated_at FROM saved_queries WHERE id=?", (query_id,)).fetchone())

@router.delete("/{query_id}", status_code=204)
def delete_saved_query(query_id: int):
    with get_connection() as conn:
        cur = conn.execute("DELETE FROM saved_queries WHERE id=?", (query_id,))
        if not cur.rowcount: raise HTTPException(404, "Consulta guardada no encontrada.")
