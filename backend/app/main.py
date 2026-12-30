from contextlib import asynccontextmanager
import os
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware

from app.database import init_db
from app.routers import dashboard, databases, data_quality, governance, health, query, quality_rules, upload, saved_queries, workspaces


@asynccontextmanager
async def lifespan(app: FastAPI):
    init_db()
    yield


app = FastAPI(
    title="TEINOR DATA WORKSPACE API",
    version="0.1.0",
    lifespan=lifespan,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=[origin.strip() for origin in os.getenv("TEINOR_CORS_ORIGINS", "http://localhost:5173,http://127.0.0.1:5173,http://localhost:3000").split(",") if origin.strip()],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

app.include_router(health.router)
app.include_router(upload.router)
app.include_router(databases.router)
app.include_router(databases.catalog_router)
app.include_router(query.router)
app.include_router(dashboard.router)
app.include_router(saved_queries.router)
app.include_router(workspaces.router)
app.include_router(governance.router)
app.include_router(governance.audit_router)
app.include_router(data_quality.router)
app.include_router(quality_rules.router)
