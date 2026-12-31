# TEINOR DATA WORKSPACE

Workspace web de análisis y gestión de datos inspirado en Snowflake Snowsight. Esta versión mantiene el frontend existente en Rust/Yew y amplía el backend FastAPI/SQLite para cubrir ingestión, consultas guardadas, catálogo, pipelines, monitoreo y gobierno.

## Tecnologías
- **Frontend:** Rust, Yew, WebAssembly, Trunk, HTML/CSS.
- **Backend:** Python 3.10+, FastAPI, Uvicorn, Pandas.
- **Persistencia:** SQLite.

## Estructura
```text
teinor-data-workspace-feat-database-completion/
├── backend/
│   ├── app/
│   │   ├── models/
│   │   ├── routers/       # API REST
│   │   ├── services/      # Ingestión, consultas, pipelines y metadatos
│   │   ├── database.py
│   │   └── main.py
│   ├── tests/
│   └── requirements.txt
├── frontend/
│   ├── src/
│   │   ├── components/
│   │   ├── pages/         # Yew pages
│   │   ├── api.rs
│   │   ├── models.rs
│   │   └── main.rs
│   ├── Cargo.toml
│   └── Trunk.toml
└── docs/
```

## Ejecutar en Windows (PowerShell)

### 1. Backend
```powershell
cd backend
py -m venv .venv
.\.venv\Scripts\Activate.ps1
pip install -r requirements.txt
uvicorn app.main:app --reload --host 127.0.0.1 --port 8000
```
API: `http://127.0.0.1:8000` · Swagger: `http://127.0.0.1:8000/docs`.

### 2. Frontend (otra terminal)
Instala Rust, el target WebAssembly y Trunk una sola vez:
```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
```
Luego:
```powershell
cd frontend
trunk serve
```
Aplicación: `http://127.0.0.1:5173`.

## Funcionalidades incluidas en este alcance
- Upload Data: validación e importación CSV a Bronze/Silver/Gold.
- Import History: registro persistente de archivo, tabla, esquema, filas, modo, estado y rol.
- Saved Queries: listar, guardar y eliminar consultas SQL.
- Dashboards: indicadores basados en las tablas importadas.
- Pipelines: creación y ejecución de transformaciones SELECT/WITH entre capas, con registro de ejecuciones.
- Data Catalog: metadatos, propietario y descripción de tablas.
- Query History y detalles de ejecución.
- Activity: auditoría de operaciones relevantes.
- Users & Roles / Permissions: matriz de roles y capacidades disponibles en el workspace.
- Settings: preferencias generales del workspace persistidas mediante API.

## Endpoints añadidos
- `GET /api/upload/history`
- `GET|POST /api/saved-queries`, `DELETE /api/saved-queries/{id}`
- `GET /api/catalog`, `PUT /api/catalog/{table}`
- `GET|POST /api/pipelines`, `POST /api/pipelines/{id}/run`, `GET /api/lineage`
- `GET /api/activity`
- `GET /api/governance/roles`
- `GET|PUT /api/settings`

La base `backend/data/teinor.db` y sus tablas se inicializan al arrancar el backend. No se requiere crearla manualmente.


## Rediseño visual TEINOR NOVA
Esta versión incorpora una identidad visual nueva para todo el workspace:
- Navegación lateral azul noche con estados activos violeta/cobalto.
- Área de trabajo clara tipo Arctic, con tarjetas, tablas y formularios renovados.
- Modo oscuro alternativo en tonos azul pizarra y acento lavanda.
- Botones, campos, pestañas, modales, alertas y componentes con radios, sombras y estados coherentes.
- Ajustes responsive para pantallas pequeñas.
- El tema claro queda como presentación inicial; el selector de tema permite cambiar al modo oscuro.

El rediseño está aplicado desde `frontend/styles.css`; no cambia los contratos de API ni la lógica de las páginas.
