import json
from typing import Any, Literal, Optional

from pydantic import BaseModel, Field, field_validator


Classification = Literal["Público", "Interno", "Confidencial", "Restringido"]


class DatasetMetadataUpdate(BaseModel):
    # None defaults mean "omitted". Explicit null clears nullable descriptive fields;
    # classification rejects null and additional_metadata null clears to an empty object.
    display_name: Optional[str] = Field(default=None, max_length=255)
    description: Optional[str] = Field(default=None, max_length=4000)
    purpose: Optional[str] = Field(default=None, max_length=4000)
    responsible_area: Optional[str] = Field(default=None, max_length=200)
    responsible_contact: Optional[str] = Field(default=None, max_length=255)
    classification: Optional[Classification] = None
    additional_metadata: Optional[dict[str, Any]] = None

    @field_validator("display_name")
    @classmethod
    def trim_display_name(cls, value: Optional[str]) -> Optional[str]:
        return value.strip() if value is not None else None

    @field_validator("classification", mode="before")
    @classmethod
    def classification_cannot_be_cleared(cls, value: Any) -> Any:
        if value is None:
            raise ValueError("La clasificación no puede ser null.")
        return value

    @field_validator("additional_metadata")
    @classmethod
    def validate_additional_json(cls, value: Optional[dict[str, Any]]) -> Optional[dict[str, Any]]:
        if value is None:
            return None
        try:
            json.dumps(value, ensure_ascii=False, allow_nan=False)
        except (TypeError, ValueError) as exc:
            raise ValueError("additional_metadata debe contener únicamente valores JSON válidos.") from exc
        return value


class DatasetMetadataResponse(BaseModel):
    schema_name: str
    name: str
    table_name: str
    display_name: str
    description: str
    purpose: str
    responsible_area: str
    responsible_contact: str
    classification: Classification
    additional_metadata: dict[str, Any]
    created_at: str
    updated_at: str
    source_file: Optional[str] = None
    file_size_bytes: Optional[int] = None
    loaded_at: Optional[str] = None
    provenance: dict[str, Any] = Field(default_factory=dict)


class DatasetColumnUpdate(BaseModel):
    description: Optional[str] = Field(default=None, max_length=4000)
    declared_type: Optional[str] = Field(default=None, min_length=1, max_length=64)
    detected_type: Optional[str] = Field(default=None, max_length=64)
    is_sensitive: Optional[bool] = None
    classification: Optional[Classification] = None

    @field_validator("declared_type", "classification", mode="before")
    @classmethod
    def non_nullable_fields_cannot_be_cleared(cls, value: Any, info):
        if value is None:
            raise ValueError(f"{info.field_name} no puede ser null.")
        return value

    @field_validator("description")
    @classmethod
    def trim_description(cls, value: Optional[str]) -> Optional[str]:
        return value.strip() if value is not None else None

    @field_validator("declared_type")
    @classmethod
    def trim_declared_type(cls, value: Optional[str]) -> Optional[str]:
        if value is None:
            return None
        cleaned = value.strip()
        if not cleaned:
            raise ValueError("El tipo declarado no puede estar vacío.")
        return cleaned

    @field_validator("detected_type")
    @classmethod
    def trim_detected_type(cls, value: Optional[str]) -> Optional[str]:
        if value is None:
            return None
        cleaned = value.strip()
        return cleaned or None


class DatasetColumnResponse(BaseModel):
    name: str
    description: str
    declared_type: str
    detected_type: Optional[str] = None
    is_sensitive: bool
    classification: Classification
    ordinal_position: int
    nullable: bool


class ClassificationUpdate(BaseModel):
    classification: Classification


class DatasetTagCreate(BaseModel):
    tag: str = Field(min_length=1, max_length=80)

    @field_validator("tag")
    @classmethod
    def trim_tag(cls, value: str) -> str:
        cleaned = value.strip()
        if not cleaned:
            raise ValueError("La etiqueta no puede estar vacía.")
        return cleaned


class DatasetTagListResponse(BaseModel):
    items: list[str]


class LineageCreate(BaseModel):
    source_schema: str = Field(min_length=1, max_length=30)
    source_table: str = Field(min_length=1, max_length=255)
    target_schema: str = Field(min_length=1, max_length=30)
    target_table: str = Field(min_length=1, max_length=255)
    relation_type: str = Field(min_length=1, max_length=100)
    description: str = Field(default="", max_length=4000)

    @field_validator("source_schema", "source_table", "target_schema", "target_table", "relation_type", "description")
    @classmethod
    def trim_lineage_text(cls, value: str) -> str:
        return value.strip()


class LineageDatasetRef(BaseModel):
    id: int
    schema_name: str
    table_name: str


class LineageRelationResponse(BaseModel):
    id: int
    source: LineageDatasetRef
    target: LineageDatasetRef
    relation_type: str
    description: str
    created_at: str


class AuditEventResponse(BaseModel):
    id: int
    event_type: str
    resource_type: str
    resource_id: Optional[str] = None
    resource_name: str
    dataset_id: Optional[int] = None
    related_dataset_id: Optional[int] = None
    actor: Optional[str] = None
    occurred_at: str
    description: str
    details: dict[str, Any] = Field(default_factory=dict)


class AuditPageResponse(BaseModel):
    items: list[AuditEventResponse]
    page: int
    page_size: int
    total: int
