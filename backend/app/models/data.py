from typing import Any, Dict, List, Literal
from pydantic import BaseModel


class UploadCSVResponse(BaseModel):
    schema_name: Literal["bronze", "silver", "gold"]
    table_name: str
    mode: Literal["append", "replace"]
    rows_inserted: int
    total_rows: int
    columns: List[str]


class DatabaseTreeResponse(BaseModel):
    schemas: Dict[str, List[str]]


class ColumnInfo(BaseModel):
    name: str
    type: str


class TableDetailResponse(BaseModel):
    schema_name: str
    table_name: str
    row_count: int
    columns: List[ColumnInfo]
    preview: List[List[Any]]
