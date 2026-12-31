from typing import Any, Dict, List
from fastapi import APIRouter, Body, Header, Query, Response
from app.authz import require_capability
from app.services import metadata_service as service

router = APIRouter(tags=["Ingestion, Catalog, Pipelines & Governance"])

@router.get("/api/upload/history")
def import_history(limit: int = Query(100, ge=1, le=500)):
    return service.list_import_history(limit)

@router.get("/api/saved-queries")
def saved_queries():
    return service.list_saved_queries()

@router.post("/api/saved-queries", status_code=201)
def create_saved_query(payload: Dict[str, Any] = Body(...)):
    return service.create_saved_query(payload)

@router.delete("/api/saved-queries/{query_id}", status_code=204)
def delete_saved_query(query_id: int):
    service.delete_saved_query(query_id)
    return Response(status_code=204)

@router.get("/api/catalog")
def catalog():
    return service.list_catalog()

@router.put("/api/catalog/{table}")
def update_catalog(table: str, payload: Dict[str, Any] = Body(...), role: str = Header("ACCOUNTADMIN", alias="X-Teinor-Role")):
    require_capability(role, "governance")
    payload["owner"] = payload.get("owner") or role
    return service.update_catalog(table, payload)

@router.get("/api/pipelines")
def pipelines():
    return service.list_pipelines()

@router.post("/api/pipelines", status_code=201)
def create_pipeline(payload: Dict[str, Any] = Body(...), role: str = Header("ACCOUNTADMIN", alias="X-Teinor-Role")):
    require_capability(role, "pipelines")
    return service.create_pipeline(payload)

@router.post("/api/pipelines/{pipeline_id}/run")
def execute_pipeline(pipeline_id: int, role: str = Header("ACCOUNTADMIN", alias="X-Teinor-Role")):
    require_capability(role, "pipelines")
    return service.run_pipeline(pipeline_id)

@router.get("/api/lineage")
def lineage():
    return service.get_lineage()

@router.get("/api/activity")
def activity(limit: int = Query(100, ge=1, le=500)):
    return service.get_activity(limit)

@router.get("/api/governance/roles")
def roles():
    return service.get_roles()

@router.get("/api/settings")
def settings():
    return service.get_settings()

@router.put("/api/settings")
def update_settings(payload: Dict[str, Any] = Body(...), role: str = Header("ACCOUNTADMIN", alias="X-Teinor-Role")):
    require_capability(role, "settings")
    return service.save_settings(payload)
