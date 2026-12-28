from fastapi import APIRouter, Response, status

from app.models.workspace import (
    WorkspaceCreate,
    WorkspaceFileCreate,
    WorkspaceFileDuplicate,
    WorkspaceFileListResponse,
    WorkspaceFileMove,
    WorkspaceFileResponse,
    WorkspaceFileUpdate,
    WorkspaceEditorSave,
    WorkspaceFolderCreate,
    WorkspaceFolderListResponse,
    WorkspaceFolderMove,
    WorkspaceFolderRename,
    WorkspaceFolderResponse,
    WorkspaceListResponse,
    WorkspaceResponse,
)
from app.services import workspace_service

router = APIRouter(prefix="/api/workspaces", tags=["Workspaces"])


@router.get("", response_model=WorkspaceListResponse)
def list_workspaces():
    return workspace_service.list_workspaces()


@router.post("", response_model=WorkspaceResponse, status_code=status.HTTP_201_CREATED)
def create_workspace(payload: WorkspaceCreate):
    return workspace_service.create_workspace(payload.name, payload.description)


@router.get("/{workspace_id}", response_model=WorkspaceResponse)
def get_workspace(workspace_id: int):
    return workspace_service.get_workspace(workspace_id)


@router.get("/{workspace_id}/files", response_model=WorkspaceFileListResponse)
def list_workspace_files(workspace_id: int):
    return workspace_service.list_workspace_files(workspace_id)


@router.post("/{workspace_id}/files", response_model=WorkspaceFileResponse, status_code=status.HTTP_201_CREATED)
def create_workspace_file(workspace_id: int, payload: WorkspaceFileCreate):
    return workspace_service.create_workspace_file(
        workspace_id, payload.name, payload.content, payload.folder_id
    )


@router.get("/{workspace_id}/files/{file_id}", response_model=WorkspaceFileResponse)
def get_workspace_file(workspace_id: int, file_id: int):
    return workspace_service.get_workspace_file(workspace_id, file_id)


@router.put("/{workspace_id}/files/{file_id}", response_model=WorkspaceFileResponse)
def update_workspace_file(workspace_id: int, file_id: int, payload: WorkspaceFileUpdate):
    return workspace_service.update_workspace_file(
        workspace_id, file_id, payload.name, payload.content
    )


@router.put(
    "/{workspace_id}/files/{file_id}/editor-save",
    response_model=WorkspaceFileResponse,
)
def save_workspace_editor_file(workspace_id: int, file_id: int, payload: WorkspaceEditorSave):
    return workspace_service.save_workspace_editor_file(
        workspace_id, file_id, payload.content, payload.expected_updated_at
    )


@router.delete("/{workspace_id}/files/{file_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_workspace_file(workspace_id: int, file_id: int):
    workspace_service.delete_workspace_file(workspace_id, file_id)
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@router.post(
    "/{workspace_id}/files/{file_id}/duplicate",
    response_model=WorkspaceFileResponse,
    status_code=status.HTTP_201_CREATED,
)
def duplicate_workspace_file(
    workspace_id: int,
    file_id: int,
    payload: WorkspaceFileDuplicate | None = None,
):
    return workspace_service.duplicate_workspace_file(
        workspace_id, file_id, payload.name if payload else None
    )


@router.get("/{workspace_id}/folders", response_model=WorkspaceFolderListResponse)
def list_workspace_folders(workspace_id: int):
    return workspace_service.list_workspace_folders(workspace_id)


@router.post("/{workspace_id}/folders", response_model=WorkspaceFolderResponse, status_code=status.HTTP_201_CREATED)
def create_workspace_folder(workspace_id: int, payload: WorkspaceFolderCreate):
    return workspace_service.create_workspace_folder(
        workspace_id, payload.name, payload.parent_folder_id
    )


@router.get("/{workspace_id}/folders/{folder_id}", response_model=WorkspaceFolderResponse)
def get_workspace_folder(workspace_id: int, folder_id: int):
    return workspace_service.get_workspace_folder(workspace_id, folder_id)


@router.put("/{workspace_id}/folders/{folder_id}", response_model=WorkspaceFolderResponse)
def rename_workspace_folder(workspace_id: int, folder_id: int, payload: WorkspaceFolderRename):
    return workspace_service.rename_workspace_folder(workspace_id, folder_id, payload.name)


@router.patch("/{workspace_id}/folders/{folder_id}/move", response_model=WorkspaceFolderResponse)
def move_workspace_folder(workspace_id: int, folder_id: int, payload: WorkspaceFolderMove):
    return workspace_service.move_workspace_folder(
        workspace_id, folder_id, payload.parent_folder_id
    )


@router.delete("/{workspace_id}/folders/{folder_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_workspace_folder(workspace_id: int, folder_id: int):
    workspace_service.delete_workspace_folder(workspace_id, folder_id)
    return Response(status_code=status.HTTP_204_NO_CONTENT)


@router.get("/{workspace_id}/folders/{folder_id}/files", response_model=WorkspaceFileListResponse)
def list_folder_files(workspace_id: int, folder_id: int):
    return workspace_service.list_folder_files(workspace_id, folder_id)


@router.patch("/{workspace_id}/files/{file_id}/move", response_model=WorkspaceFileResponse)
def move_workspace_file(workspace_id: int, file_id: int, payload: WorkspaceFileMove):
    return workspace_service.move_workspace_file(workspace_id, file_id, payload.folder_id)
