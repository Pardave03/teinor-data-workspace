from typing import Any, Literal, Optional

from pydantic import BaseModel, Field, field_validator


RuleType = Literal[
    "not_null", "max_null_percentage", "no_empty_strings", "no_whitespace_only", "unique",
    "unique_combination", "allowed_values", "prohibited_values", "regex", "range", "text_length",
    "expected_type",
]
RuleSeverity = Literal["low", "medium", "high"]


def _validate_json_object(value: dict[str, Any]) -> dict[str, Any]:
    import json

    try:
        json.dumps(value, ensure_ascii=False, allow_nan=False)
    except (TypeError, ValueError) as exc:
        raise ValueError("parameters debe contener solo valores JSON válidos.") from exc
    return value


class QualityRuleCreate(BaseModel):
    name: str = Field(min_length=1, max_length=255)
    description: str = Field(default="", max_length=4000)
    column_name: Optional[str] = Field(default=None, max_length=255)
    rule_type: RuleType
    parameters: dict[str, Any] = Field(default_factory=dict)
    severity: RuleSeverity = "medium"
    is_active: bool = True

    @field_validator("name", "description")
    @classmethod
    def trim_text(cls, value: str, info) -> str:
        value = value.strip()
        if info.field_name == "name" and not value:
            raise ValueError("El nombre de regla no puede estar vacío.")
        return value

    @field_validator("column_name")
    @classmethod
    def trim_column(cls, value: Optional[str]) -> Optional[str]:
        return value.strip() if value is not None else None

    @field_validator("parameters")
    @classmethod
    def validate_parameters_json(cls, value: dict[str, Any]) -> dict[str, Any]:
        return _validate_json_object(value)


class QualityRuleUpdate(BaseModel):
    name: Optional[str] = Field(default=None, max_length=255)
    description: Optional[str] = Field(default=None, max_length=4000)
    column_name: Optional[str] = Field(default=None, max_length=255)
    rule_type: Optional[RuleType] = None
    parameters: Optional[dict[str, Any]] = None
    severity: Optional[RuleSeverity] = None
    is_active: Optional[bool] = None

    @field_validator("name", "rule_type", "parameters", "severity", "is_active", mode="before")
    @classmethod
    def reject_null_for_required_patch_fields(cls, value: Any, info):
        if value is None:
            raise ValueError(f"{info.field_name} no puede ser null.")
        return value

    @field_validator("name", "description")
    @classmethod
    def trim_patch_text(cls, value: Optional[str], info) -> Optional[str]:
        if value is None:
            return None
        value = value.strip()
        if info.field_name == "name" and not value:
            raise ValueError("El nombre de regla no puede estar vacío.")
        return value

    @field_validator("column_name")
    @classmethod
    def trim_patch_column(cls, value: Optional[str]) -> Optional[str]:
        return value.strip() if value is not None else None

    @field_validator("parameters")
    @classmethod
    def validate_patch_parameters_json(cls, value: Optional[dict[str, Any]]) -> Optional[dict[str, Any]]:
        return _validate_json_object(value) if value is not None else None


class QualityRuleResponse(BaseModel):
    id: int
    dataset_id: int
    column_name: Optional[str] = None
    name: str
    description: str
    rule_type: RuleType
    parameters: dict[str, Any]
    severity: RuleSeverity
    is_active: bool
    created_at: str
    updated_at: str
