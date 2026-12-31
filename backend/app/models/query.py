from typing import Any, List, Optional
from pydantic import BaseModel, Field


class QueryExecuteRequest(BaseModel):
    sql: str = Field(..., min_length=1, description="Consulta SQL de lectura (SELECT o WITH).")
    limit: int = Field(500, ge=1, le=5000, description="Límite máximo de filas devueltas.")


class QueryExecuteResponse(BaseModel):
    id: int
    query_text: str
    columns: List[str]
    rows: List[List[Any]]
    row_count: int
    duration_ms: float
    status: str


class QueryHistoryItem(BaseModel):
    id: int
    query_text: str
    status: str
    duration_ms: float
    rows_returned: int
    error_message: Optional[str] = None
    executed_at: str


class QueryHistoryResponse(BaseModel):
    items: List[QueryHistoryItem]
