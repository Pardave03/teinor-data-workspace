from fastapi import APIRouter, Path, Query, Response, status

from app.models.quality_rules import QualityRuleCreate, QualityRuleResponse, QualityRuleUpdate
from app.services import quality_rules_service


router = APIRouter(prefix="/api/quality/datasets", tags=["Data Quality Rules"])


@router.post("/{schema_name}/{table_name}/rules", response_model=QualityRuleResponse, status_code=status.HTTP_201_CREATED)
def create_quality_rule(schema_name: str, table_name: str, payload: QualityRuleCreate):
    return quality_rules_service.create_rule(schema_name, table_name, payload.model_dump())


@router.get("/{schema_name}/{table_name}/rules")
def list_quality_rules(schema_name: str, table_name: str, active: bool | None = None):
    return quality_rules_service.list_rules(schema_name, table_name, active=active)


@router.get("/{schema_name}/{table_name}/rules/{rule_id}", response_model=QualityRuleResponse)
def get_quality_rule(schema_name: str, table_name: str, rule_id: int = Path(ge=1)):
    return quality_rules_service.get_rule(schema_name, table_name, rule_id)


@router.patch("/{schema_name}/{table_name}/rules/{rule_id}", response_model=QualityRuleResponse)
def update_quality_rule(
    schema_name: str,
    table_name: str,
    rule_id: int = Path(ge=1),
    payload: QualityRuleUpdate = ...,
):
    return quality_rules_service.update_rule(
        schema_name, table_name, rule_id, payload.model_dump(exclude_unset=True)
    )


@router.post("/{schema_name}/{table_name}/rules/{rule_id}/activate", response_model=QualityRuleResponse)
def activate_quality_rule(schema_name: str, table_name: str, rule_id: int = Path(ge=1)):
    return quality_rules_service.set_rule_active(schema_name, table_name, rule_id, True)


@router.post("/{schema_name}/{table_name}/rules/{rule_id}/deactivate", response_model=QualityRuleResponse)
def deactivate_quality_rule(schema_name: str, table_name: str, rule_id: int = Path(ge=1)):
    return quality_rules_service.set_rule_active(schema_name, table_name, rule_id, False)


@router.delete("/{schema_name}/{table_name}/rules/{rule_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_quality_rule(schema_name: str, table_name: str, rule_id: int = Path(ge=1)):
    quality_rules_service.delete_rule(schema_name, table_name, rule_id)
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@router.post("/{schema_name}/{table_name}/rules/evaluate", status_code=status.HTTP_201_CREATED)
def run_quality_rules(schema_name: str, table_name: str):
    return quality_rules_service.run_rules(schema_name, table_name)


@router.get("/{schema_name}/{table_name}/rules/{rule_id}/history")
def quality_rule_history(
    schema_name: str,
    table_name: str,
    rule_id: int = Path(ge=1),
    page: int = Query(default=1, ge=1),
    page_size: int = Query(default=50, ge=1, le=200),
):
    return quality_rules_service.rule_history(schema_name, table_name, rule_id, page=page, page_size=page_size)


@router.get("/{schema_name}/{table_name}/rule-evaluations")
def quality_rule_executions(
    schema_name: str,
    table_name: str,
    page: int = Query(default=1, ge=1),
    page_size: int = Query(default=50, ge=1, le=200),
):
    return quality_rules_service.list_executions(schema_name, table_name, page=page, page_size=page_size)


@router.get("/{schema_name}/{table_name}/rule-evaluations/compare/{baseline_id}/{comparison_id}")
def compare_quality_rule_executions(
    schema_name: str,
    table_name: str,
    baseline_id: int = Path(ge=1),
    comparison_id: int = Path(ge=1),
):
    return quality_rules_service.compare_executions(schema_name, table_name, baseline_id, comparison_id)


@router.get("/{schema_name}/{table_name}/rule-evaluations/{execution_id}")
def quality_rule_execution_detail(schema_name: str, table_name: str, execution_id: int = Path(ge=1)):
    return quality_rules_service.get_execution(schema_name, table_name, execution_id)
