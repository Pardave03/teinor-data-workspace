from typing import Optional

from pydantic import BaseModel, Field, field_validator


class WorkspaceCreate(BaseModel):
    name: str = Field(min_length=1, max_length=200)
    description: str = Field(default="", max_length=2000)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre del Workspace no puede estar vacío.")
        return value


class WorkspaceResponse(BaseModel):
    id: int
    name: str
    description: str
    created_at: str
    updated_at: str


class WorkspaceListResponse(BaseModel):
    items: list[WorkspaceResponse]


class WorkspaceFileCreate(BaseModel):
    name: str = Field(min_length=1, max_length=255)
    content: str = Field(default="", max_length=2_000_000)
    folder_id: Optional[int] = Field(default=None, ge=1)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre del archivo no puede estar vacío.")
        return value


class WorkspaceFileUpdate(BaseModel):
    name: str = Field(min_length=1, max_length=255)
    content: str = Field(default="", max_length=2_000_000)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre del archivo no puede estar vacío.")
        return value


class WorkspaceEditorSave(BaseModel):
    content: str = Field(max_length=2_000_000)
    expected_updated_at: str = Field(min_length=1, max_length=40)

    @field_validator("expected_updated_at")
    @classmethod
    def validate_expected_updated_at(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("expected_updated_at no puede estar vacío.")
        return value


class WorkspaceFileResponse(BaseModel):
    id: int
    workspace_id: int
    folder_id: Optional[int] = None
    name: str
    content: str
    created_at: str
    updated_at: str


class WorkspaceFileSummary(BaseModel):
    id: int
    workspace_id: int
    folder_id: Optional[int] = None
    name: str
    created_at: str
    updated_at: str


class WorkspaceFileListResponse(BaseModel):
    items: list[WorkspaceFileSummary]


class WorkspaceFolderCreate(BaseModel):
    name: str = Field(min_length=1, max_length=255)
    parent_folder_id: Optional[int] = Field(default=None, ge=1)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre de la carpeta no puede estar vacío.")
        return value


class WorkspaceFolderRename(BaseModel):
    name: str = Field(min_length=1, max_length=255)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: str) -> str:
        value = value.strip()
        if not value:
            raise ValueError("El nombre de la carpeta no puede estar vacío.")
        return value


class WorkspaceFolderMove(BaseModel):
    parent_folder_id: Optional[int] = Field(default=None, ge=1)


class WorkspaceFileMove(BaseModel):
    folder_id: Optional[int] = Field(default=None, ge=1)


class WorkspaceFolderResponse(BaseModel):
    id: int
    workspace_id: int
    parent_folder_id: Optional[int]
    name: str
    created_at: str
    updated_at: str


class WorkspaceFolderListResponse(BaseModel):
    items: list[WorkspaceFolderResponse]


class WorkspaceFileDuplicate(BaseModel):
    name: Optional[str] = Field(default=None, min_length=1, max_length=255)

    @field_validator("name")
    @classmethod
    def clean_name(cls, value: Optional[str]) -> Optional[str]:
        if value is None:
            return value
        value = value.strip()
        if not value:
            raise ValueError("El nombre del archivo no puede estar vacío.")
        return value
