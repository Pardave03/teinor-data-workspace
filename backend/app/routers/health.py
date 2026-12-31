from fastapi import APIRouter
from app.database import DB_PATH, get_connection

router = APIRouter(prefix="/api", tags=["Health"])


@router.get("/health")
def health_check():
    """Verifica que el backend y la base de datos SQLite estén operativos."""
    db_ok = False
    try:
        with get_connection(readonly=True) as conn:
            conn.execute("SELECT 1").fetchone()
            db_ok = True
    except Exception:
        db_ok = False

    return {
        "status": "ok" if db_ok else "degraded",
        "service": "TEINOR DATA WORKSPACE API",
        "database": "sqlite",
        "db_connected": db_ok,
        "db_path": str(DB_PATH.name),
    }
