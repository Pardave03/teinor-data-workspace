from fastapi import HTTPException

ROLE_CAPABILITIES = {
    "ACCOUNTADMIN": {"upload", "pipelines", "sql", "governance", "settings"},
    "DATA_ENGINEER": {"upload", "pipelines", "sql"},
    "DATA_ANALYST": {"sql"},
    "VIEWER": set(),
}


def require_capability(role: str, capability: str) -> str:
    normalized = (role or "ACCOUNTADMIN").strip().upper()
    if capability not in ROLE_CAPABILITIES.get(normalized, set()):
        raise HTTPException(status_code=403, detail=f"El rol {normalized} no tiene permiso para esta operación.")
    return normalized
