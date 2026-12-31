
from contextlib import asynccontextmanager
from pathlib import Path

from dotenv import load_dotenv
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

# =====================================================
# CARGAR VARIABLES DE ENTORNO
# =====================================================

BASE_DIR = Path(__file__).resolve().parents[1]
ENV_FILE = BASE_DIR / ".env"

load_dotenv(ENV_FILE)

# =====================================================
# IMPORTACIÓN DE MÓDULOS
# =====================================================

from app.database import init_db
from app.routers import (
    dashboard,
    databases,
    health,
    query,
    upload,
    metadata,
    auth,
)


# =====================================================
# INICIALIZACIÓN DE LA BASE DE DATOS
# =====================================================

@asynccontextmanager
async def lifespan(app: FastAPI):
    init_db()
    yield


# =====================================================
# APLICACIÓN FASTAPI
# =====================================================

app = FastAPI(
    title="TEINOR DATA WORKSPACE API",
    description="API backend para TEINOR DATA WORKSPACE",
    version="0.1.0",
    lifespan=lifespan,
)


# =====================================================
# CONFIGURACIÓN CORS
# =====================================================

app.add_middleware(
    CORSMiddleware,
    allow_origins=[
        "http://localhost:5173",
        "http://127.0.0.1:5173",
        "http://localhost:5174",
        "http://127.0.0.1:5174",
        "http://127.0.0.1:8080",
        "http://localhost:8080",
        "http://localhost:3000",
        "http://127.0.0.1:3000",
    ],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)


# =====================================================
# REGISTRO DE RUTAS
# =====================================================

app.include_router(health.router)
app.include_router(upload.router)
app.include_router(databases.router)
app.include_router(query.router)
app.include_router(dashboard.router)
app.include_router(metadata.router)
app.include_router(auth.router)


# =====================================================
# RUTA PRINCIPAL
# =====================================================

@app.get("/")
async def root():
    return {
        "message": "TEINOR DATA WORKSPACE API",
        "status": "online",
        "version": "0.1.0",
        "database": "initialized",
        "modules": [
            "health",
            "upload",
            "databases",
            "query",
            "dashboard",
            "metadata",
        ],
    }
