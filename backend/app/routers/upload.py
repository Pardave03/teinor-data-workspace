from typing import Literal, Optional
from fastapi import APIRouter, File, Form, Header, UploadFile

from app.models.data import UploadCSVResponse
from app.services.upload_service import import_csv_to_sqlite

router = APIRouter(prefix="/api/upload", tags=["Data Upload"])


@router.post("/csv", response_model=UploadCSVResponse, status_code=201)
async def upload_csv(
    file: UploadFile = File(...),
    schema_name: Literal["bronze", "silver", "gold"] = Form("bronze"),
    table_name: Optional[str] = Form(None),
    mode: Literal["append", "replace"] = Form("replace"),
    role: str = Header("ACCOUNTADMIN", alias="X-Teinor-Role"),
):
    """Importa un archivo CSV a SQLite y registra sus metadatos en el catálogo."""
    return await import_csv_to_sqlite(
        file=file,
        schema_name=schema_name,
        table_name=table_name,
        mode=mode,
        role=role,
    )
