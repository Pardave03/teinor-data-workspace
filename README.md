# TEINOR DATA WORKSPACE

Aplicación web de análisis y gestión de datos inspirada en la interfaz de Snowflake Snowsight. Permite cargar archivos CSV, explorar esquemas y tablas, ejecutar consultas SQL de solo lectura, revisar el historial de ejecuciones y visualizar indicadores en dashboards.

## Tecnologías utilizadas
- **Frontend:** React, Vite, TypeScript, Tailwind CSS, Axios, Recharts, Lucide React.
- **Backend:** Python 3.10+, FastAPI, Uvicorn, Pandas, SQLite (`sqlite3`).

## Estructura del proyecto
```text
teinor-data-workspace/
├── backend/
│   ├── app/
│   │   ├── models/        # Esquemas Pydantic
│   │   ├── routers/       # Endpoints REST (health, upload, databases, query, dashboard)
│   │   ├── services/      # Lógica de negocio y validación SQL/CSV
│   │   ├── database.py    # Conexión SQLite e inicialización
│   │   └── main.py        # FastAPI + CORS
│   ├── tests/             # Pruebas automatizadas (unittest)
│   └── requirements.txt
├── frontend/
│   ├── src/
│   │   ├── api/           # Cliente Axios y llamadas a la API
│   │   ├── components/    # Componentes reutilizables
│   │   ├── layouts/       # Rail, Sidebar y TabBar estilo Snowsight
│   │   ├── pages/         # Home, DataUpload, TableExplorer, SqlEditor, QueryHistory, Dashboards
│   │   └── types/         # Interfaces TypeScript
│   └── package.json
└── docs/
    ├── API_CONTRACT.md
    ├── INTEGRACION_COMPANERO.md
    └── SETUP.md
```

## Instalación y ejecución (Ubuntu Linux)

### 1. Backend
```bash
cd backend
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
```
- API: `http://localhost:8000`
- Swagger UI: `http://localhost:8000/docs`
- La base de datos `backend/data/teinor.db` se crea automáticamente al iniciar.

### 2. Frontend
```bash
cd frontend
npm install
npm run dev
```
- Aplicación web: `http://localhost:5173`

## Variables de entorno
Actualmente el proyecto no requiere archivos `.env` ni credenciales externas para ejecutarse en desarrollo local:
- El backend escucha en `http://localhost:8000` con CORS habilitado para `http://localhost:5173` y `http://localhost:3000`.
- El frontend apunta a `http://localhost:8000/api` en `frontend/src/api/client.ts`.

## Documentación adicional
- [Contrato de API](docs/API_CONTRACT.md)
- [Guía de integración Frontend](docs/INTEGRACION_COMPANERO.md)
- [Guía de instalación](docs/SETUP.md)
