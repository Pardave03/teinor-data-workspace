from typing import Optional
from fastapi import APIRouter, Query

from app.models.dashboard import DashboardSummaryResponse
from app.services.dashboard_service import get_dashboard_summary

router = APIRouter(prefix="/api/dashboard", tags=["Dashboard"])


@router.get("/summary", response_model=DashboardSummaryResponse)
def dashboard_summary(
    table_name: Optional[str] = Query(
        None,
        description="Nombre de la tabla a analizar. Si se omite, usa la tabla más reciente.",
    )
):
    """Retorna indicadores generales y métricas dinámicas de negocio desde SQLite."""
    return get_dashboard_summary(table_name=table_name)
