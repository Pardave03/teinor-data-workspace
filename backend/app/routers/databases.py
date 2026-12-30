from fastapi import APIRouter, HTTPException
from pydantic import BaseModel, Field, field_validator

from app.models.data import DatabaseTreeResponse, TableDetailResponse
from app.database import get_connection
from app.services.database_service import get_database_tree, get_table_details, get_catalog, update_catalog
from app.services.dataset_identity import ensure_dataset_binding, ensure_new_dataset_name
from app.services.audit_service import record_event
from app.services.upload_service import validate_identifier, validate_schema

router = APIRouter(prefix="/api/databases", tags=["Databases"])
catalog_router = APIRouter(prefix="/api/catalog", tags=["Catalog"])

class ColumnDefinition(BaseModel):
    name: str = Field(min_length=1, max_length=255)
    type: str = Field(default="TEXT", min_length=1, max_length=20)

class CreateTableRequest(BaseModel):
    schema_name: str
    table_name: str
    description: str = ""
    columns: list[ColumnDefinition] = Field(min_length=1)

@router.post("/tables", status_code=201)
def create_table(payload: CreateTableRequest):
    schema = validate_schema(payload.schema_name)
    table = validate_identifier(payload.table_name, "tabla")
    allowed_types = {"TEXT", "INTEGER", "REAL", "NUMERIC", "BLOB"}
    columns = []
    seen = set()
    for col in payload.columns:
        name = validate_identifier(col.name, "columna")
        typ = col.type.upper().strip()
        if typ not in allowed_types: raise HTTPException(400, "Tipo de dato no permitido.")
        if name in seen: raise HTTPException(400, "Nombres de columna duplicados.")
        seen.add(name); columns.append((name,typ))
    with get_connection() as conn:
        conn.execute("BEGIN IMMEDIATE")
        ensure_new_dataset_name(conn, table)
        ddl = ", ".join(f'"{name}" {typ}' for name,typ in columns)
        conn.execute(f'CREATE TABLE "{table}" ({ddl})')
        cur = conn.execute("INSERT INTO datasets_catalog(schema_name,table_name,row_count) VALUES(?,?,0)", (schema,table))
        dataset_id = cur.lastrowid
        conn.executemany("INSERT INTO dataset_columns(dataset_id,column_name,data_type,ordinal_position,nullable) VALUES(?,?,?,?,1)", [(dataset_id,n,t,i) for i,(n,t) in enumerate(columns)])
        conn.execute("INSERT INTO dataset_metadata(dataset_id,description) VALUES(?,?)", (dataset_id,payload.description))
        ensure_dataset_binding(conn, schema, table)
        record_event(
            conn, event_type="dataset.created", resource_type="dataset", resource_id=dataset_id,
            resource_name=f"{schema}.{table}", dataset_id=dataset_id,
            description="El dataset se creó mediante el endpoint de tablas.",
            details={"schema_name": schema, "table_name": table, "columns": [name for name, _ in columns]},
        )
        return {"schema_name":schema,"table_name":table,"columns":[{"name":n,"type":t} for n,t in columns]}

class CatalogUpdate(BaseModel):
    description: str = ""
    owner: str = Field(default="ACCOUNTADMIN", min_length=1, max_length=200)

    @field_validator("owner")
    @classmethod
    def validate_owner(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El owner debe ser un texto no vacío.")
        return value

@catalog_router.get("")
def catalog():
    return get_catalog()

@catalog_router.put("/{table}")
def catalog_update(table: str, payload: CatalogUpdate):
    return update_catalog(table,payload.description,payload.owner)


@router.get("/tree", response_model=DatabaseTreeResponse)
def database_tree():
    """Lista los esquemas y las tablas registradas."""
    return get_database_tree()


@router.get("/tables/{schema}/{table}", response_model=TableDetailResponse)
def table_details(schema: str, table: str):
    """Retorna columnas, tipos, conteo de filas y vista previa (hasta 100 registros)."""
    return get_table_details(schema_name=schema, table_name=table)
