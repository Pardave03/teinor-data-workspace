# Guía de instalación y ejecución en Windows

## Requisitos
- Python 3.10 o superior.
- Rust y Cargo.
- Target `wasm32-unknown-unknown`.
- Trunk.

## Backend (terminal 1)
```powershell
cd backend
py -m venv .venv
.\.venv\Scripts\Activate.ps1
pip install -r requirements.txt
uvicorn app.main:app --reload --host 127.0.0.1 --port 8000
```

API: `http://127.0.0.1:8000` · Swagger: `http://127.0.0.1:8000/docs`.

## Frontend (terminal 2)
Instalación inicial:
```powershell
rustup target add wasm32-unknown-unknown
cargo install trunk
```
Ejecución:
```powershell
cd frontend
trunk serve
```
Frontend: `http://127.0.0.1:5173`.

La base de datos SQLite se crea automáticamente en `backend/data/teinor.db`.
