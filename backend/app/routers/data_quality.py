from fastapi import APIRouter, Path, Query

from app.services.data_quality_service import (
    evaluate_dataset_quality,
    get_dataset_evaluation,
    get_dataset_profile,
    list_dataset_evaluations,
)


router = APIRouter(prefix="/api/quality/datasets", tags=["Data Quality"])


@router.get("/{schema_name}/{table_name}/profile")
def dataset_profile(schema_name: str, table_name: str):
    return get_dataset_profile(schema_name, table_name)


@router.get("/{schema_name}/{table_name}/columns")
def column_profiles(schema_name: str, table_name: str):
    profile = get_dataset_profile(schema_name, table_name)
    return {"dataset": profile["dataset"], "generated_at": profile["generated_at"], "items": profile["columns"]}


@router.get("/{schema_name}/{table_name}/findings")
def quality_findings(schema_name: str, table_name: str):
    profile = get_dataset_profile(schema_name, table_name)
    return {"dataset": profile["dataset"], "generated_at": profile["generated_at"], "items": profile["findings"]}


@router.get("/{schema_name}/{table_name}/score")
def quality_score(schema_name: str, table_name: str):
    profile = get_dataset_profile(schema_name, table_name)
    return {"dataset": profile["dataset"], "generated_at": profile["generated_at"], **profile["quality"]}


@router.post("/{schema_name}/{table_name}/evaluate", status_code=201)
def run_quality_evaluation(schema_name: str, table_name: str):
    return evaluate_dataset_quality(schema_name, table_name)


@router.get("/{schema_name}/{table_name}/evaluations")
def evaluation_history(
    schema_name: str,
    table_name: str,
    page: int = Query(default=1, ge=1),
    page_size: int = Query(default=50, ge=1, le=200),
):
    return list_dataset_evaluations(schema_name, table_name, page=page, page_size=page_size)


@router.get("/{schema_name}/{table_name}/evaluations/{evaluation_id}")
def evaluation_detail(schema_name: str, table_name: str, evaluation_id: int = Path(ge=1)):
    return get_dataset_evaluation(schema_name, table_name, evaluation_id)
