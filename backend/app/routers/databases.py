from fastapi import APIRouter

from app.models.data import DatabaseTreeResponse, TableDetailResponse
from app.services.database_service import get_database_tree, get_table_details

router = APIRouter(prefix="/api/databases", tags=["Databases"])


@router.get("/tree", response_model=DatabaseTreeResponse)
def database_tree():
    """Lista los esquemas y las tablas registradas."""
    return get_database_tree()


@router.get("/tables/{schema}/{table}", response_model=TableDetailResponse)
def table_details(schema: str, table: str):
    """Retorna columnas, tipos, conteo de filas y vista previa (hasta 100 registros)."""
    return get_table_details(schema_name=schema, table_name=table)
