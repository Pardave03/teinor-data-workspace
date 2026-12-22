from typing import Literal, Optional
from fastapi import APIRouter, File, Form, UploadFile, HTTPException

from app.models.data import UploadCSVResponse
from app.database import get_connection
from app.services.upload_service import import_csv_to_sqlite, get_upload_history

router = APIRouter(prefix="/api/upload", tags=["Data Upload"])

@router.get("/history")
def upload_history(limit: int = 50):
    return get_upload_history(max(1, min(limit, 200)))


@router.post("/csv", response_model=UploadCSVResponse, status_code=201)
async def upload_csv(
    file: UploadFile = File(...),
    schema_name: Literal["bronze", "silver", "gold"] = Form("bronze"),
    table_name: Optional[str] = Form(None),
    mode: Literal["append", "replace"] = Form("replace"),
):
    """Importa un archivo CSV a SQLite y registra sus metadatos en el catálogo."""
    try:
        return await import_csv_to_sqlite(file=file, schema_name=schema_name, table_name=table_name, mode=mode)
    except HTTPException as exc:
        try:
            with get_connection() as conn:
                conn.execute("INSERT INTO upload_history(file_name,schema_name,table_name,operation,status,error_message) VALUES(?,?,?,?, 'Failed',?)",
                             (file.filename or "unknown", schema_name, table_name or "", mode, str(exc.detail)))
        except Exception:
            pass
        raise
