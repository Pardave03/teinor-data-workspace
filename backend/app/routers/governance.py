from datetime import datetime

from fastapi import APIRouter, Path, Query, Response, status

from app.models.governance import (
    ClassificationUpdate,
    DatasetColumnResponse,
    DatasetColumnUpdate,
    DatasetMetadataResponse,
    DatasetMetadataUpdate,
    DatasetTagCreate,
    DatasetTagListResponse,
    AuditPageResponse,
    LineageCreate,
    LineageRelationResponse,
)
from app.services import governance_service
from app.services.audit_service import list_audit_events, list_dataset_audit
from app.services.lineage_service import (
    create_lineage_relation,
    delete_lineage_relation,
    get_dataset_lineage,
    list_dependencies,
)


router = APIRouter(prefix="/api/governance/datasets", tags=["Governance"])
audit_router = APIRouter(prefix="/api/governance", tags=["Governance Audit and Lineage"])


@router.get("/{schema_name}/{table_name}", response_model=DatasetMetadataResponse)
def get_dataset_metadata(schema_name: str, table_name: str):
    return governance_service.get_dataset_metadata(schema_name, table_name)


@router.put("/{schema_name}/{table_name}", response_model=DatasetMetadataResponse)
def update_dataset_metadata(schema_name: str, table_name: str, payload: DatasetMetadataUpdate):
    return governance_service.update_dataset_metadata(
        schema_name,
        table_name,
        updates=payload.model_dump(exclude_unset=True),
    )


@router.patch("/{schema_name}/{table_name}/classification", response_model=DatasetMetadataResponse)
def classify_dataset(schema_name: str, table_name: str, payload: ClassificationUpdate):
    return governance_service.set_dataset_classification(
        schema_name, table_name, payload.classification
    )


@router.get("/{schema_name}/{table_name}/columns")
def list_dataset_columns(schema_name: str, table_name: str):
    return governance_service.list_dataset_columns(schema_name, table_name)


@router.put(
    "/{schema_name}/{table_name}/columns/{column_name}",
    response_model=DatasetColumnResponse,
)
def update_dataset_column(
    schema_name: str,
    table_name: str,
    column_name: str,
    payload: DatasetColumnUpdate,
):
    return governance_service.update_dataset_column(
        schema_name,
        table_name,
        column_name,
        updates=payload.model_dump(exclude_unset=True),
    )


@router.patch(
    "/{schema_name}/{table_name}/columns/{column_name}/classification",
    response_model=DatasetColumnResponse,
)
def classify_dataset_column(
    schema_name: str,
    table_name: str,
    column_name: str,
    payload: ClassificationUpdate,
):
    return governance_service.set_column_classification(
        schema_name, table_name, column_name, payload.classification
    )


@router.get("/{schema_name}/{table_name}/tags", response_model=DatasetTagListResponse)
def list_dataset_tags(schema_name: str, table_name: str):
    return governance_service.list_dataset_tags(schema_name, table_name)


@router.post("/{schema_name}/{table_name}/tags", status_code=status.HTTP_201_CREATED)
def add_dataset_tag(schema_name: str, table_name: str, payload: DatasetTagCreate):
    return governance_service.add_dataset_tag(schema_name, table_name, payload.tag)


@router.delete("/{schema_name}/{table_name}/tags/{tag}", status_code=status.HTTP_204_NO_CONTENT)
def delete_dataset_tag(schema_name: str, table_name: str, tag: str):
    governance_service.delete_dataset_tag(schema_name, table_name, tag)
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@router.get("/{schema_name}/{table_name}/lineage")
def dataset_lineage(schema_name: str, table_name: str):
    return get_dataset_lineage(schema_name, table_name)


@router.get("/{schema_name}/{table_name}/lineage/dependencies")
def dataset_dependencies(schema_name: str, table_name: str):
    return list_dependencies(schema_name, table_name, direction="dependencies")


@router.get("/{schema_name}/{table_name}/lineage/dependents")
def dataset_dependents(schema_name: str, table_name: str):
    return list_dependencies(schema_name, table_name, direction="dependents")


@router.get("/{schema_name}/{table_name}/audit", response_model=AuditPageResponse)
def dataset_audit(
    schema_name: str,
    table_name: str,
    event_type: str | None = None,
    start_at: datetime | None = None,
    end_at: datetime | None = None,
    page: int = Query(default=1, ge=1),
    page_size: int = Query(default=50, ge=1, le=200),
):
    return list_dataset_audit(
        schema_name, table_name, event_type=event_type, start_at=start_at, end_at=end_at,
        page=page, page_size=page_size,
    )


@audit_router.post("/lineage", response_model=LineageRelationResponse, status_code=status.HTTP_201_CREATED)
def create_lineage(payload: LineageCreate):
    return create_lineage_relation(**payload.model_dump())


@audit_router.delete("/lineage/{relation_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_lineage(relation_id: int = Path(ge=1)):
    delete_lineage_relation(relation_id)
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@audit_router.get("/audit", response_model=AuditPageResponse)
def audit_events(
    event_type: str | None = None,
    start_at: datetime | None = None,
    end_at: datetime | None = None,
    page: int = Query(default=1, ge=1),
    page_size: int = Query(default=50, ge=1, le=200),
):
    return list_audit_events(
        event_type=event_type, start_at=start_at, end_at=end_at, page=page, page_size=page_size
    )
