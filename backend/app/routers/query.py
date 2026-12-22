from typing import Literal, Optional
from fastapi import APIRouter, Query

from app.models.query import (
    QueryExecuteRequest,
    QueryExecuteResponse,
    QueryHistoryItem,
    QueryHistoryResponse,
)
from app.services.query_service import (
    execute_readonly_query,
    get_query_history,
    get_query_history_by_id,
    explain_readonly_query,
)

router = APIRouter(prefix="/api/query", tags=["SQL Editor & History"])

@router.post("/explain")
def explain_query(payload: QueryExecuteRequest):
    return explain_readonly_query(payload.sql)


@router.post("/execute", response_model=QueryExecuteResponse)
def execute_query(payload: QueryExecuteRequest):
    """Ejecuta una consulta SQL de solo lectura (SELECT o WITH) y la registra en el historial."""
    return execute_readonly_query(sql=payload.sql, limit=payload.limit)


@router.get("/history", response_model=QueryHistoryResponse)
def list_history(
    search: Optional[str] = Query(None, description="Filtrar por texto en la consulta."),
    status: Optional[Literal["Success", "Failed"]] = Query(None, description="Filtrar por estado."),
    limit: int = Query(50, ge=1, le=200, description="Máximo de registros a devolver."),
):
    """Lista el historial de consultas ejecutadas."""
    return get_query_history(search=search, status=status, limit=limit)


@router.get("/history/{history_id}", response_model=QueryHistoryItem)
def get_history_item(history_id: int):
    """Recupera una consulta del historial por ID para reutilizarla en el editor."""
    return get_query_history_by_id(history_id=history_id)
