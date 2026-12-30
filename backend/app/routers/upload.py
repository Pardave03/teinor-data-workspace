from typing import Literal, Optional
from fastapi import APIRouter, File, Form, UploadFile, HTTPException

from app.models.data import UploadCSVResponse
from app.database import get_connection
from app.services.upload_service import import_csv_to_sqlite, get_upload_history
from app.services.audit_service import record_event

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
    except Exception as exc:
        error_detail = str(exc.detail) if isinstance(exc, HTTPException) else str(exc)
        try:
            with get_connection() as conn:
                conn.execute("INSERT INTO upload_history(file_name,schema_name,table_name,operation,status,error_message) VALUES(?,?,?,?, 'Failed',?)",
                             (file.filename or "unknown", schema_name, table_name or "", mode, error_detail))
                dataset = conn.execute(
                    "SELECT id,table_name FROM datasets_catalog WHERE schema_name=? AND table_name=? COLLATE NOCASE",
                    (schema_name, table_name or ""),
                ).fetchone()
                record_event(
                    conn,
                    event_type="dataset.upload.failed",
                    resource_type="dataset",
                    resource_id=dataset["id"] if dataset else None,
                    resource_name=f"{schema_name}.{dataset['table_name'] if dataset else (table_name or '')}",
                    dataset_id=dataset["id"] if dataset else None,
                    description="La operación de carga CSV falló.",
                    details={"file_name": file.filename or "unknown", "operation": mode,
                             "error": error_detail},
                )
        except Exception:
            pass
        raise
