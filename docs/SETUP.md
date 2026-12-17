# Guía de Instalación y Ejecución (Ubuntu Linux)

## Requisitos previos
- Python 3.10+ (`python3 --version`)
- `python3-venv` y `pip`
- Node.js 18+ y npm (para el frontend)

## 1. Backend (FastAPI + SQLite)

```bash
cd backend
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
```

- API disponible en: `http://localhost:8000`
- Documentación interactiva (Swagger): `http://localhost:8000/docs`
- Health check: `http://localhost:8000/api/health`
- La base de datos `backend/data/teinor.db` se crea automáticamente al iniciar.

## 2. Frontend (React + Vite)

```bash
cd frontend
npm install
npm run dev
```

- Aplicación disponible en: `http://localhost:5173`
