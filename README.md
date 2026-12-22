# TEINOR DATA WORKSPACE

Workspace de datos con frontend Rust/Yew compilado a WebAssembly y API Python/FastAPI sobre SQLite. Soporta carga CSV con Append/Replace, capas lógicas Bronze/Silver/Gold, catálogo, exploración, consultas SQL de solo lectura, historial, consultas guardadas y dashboard básico.

## Inicio rápido

```bash
# Terminal 1: API
cd backend
python3 -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000

# Terminal 2: frontend (requiere Rust, wasm32-unknown-unknown y Trunk)
cd frontend
TEINOR_API_BASE=http://127.0.0.1:8000/api trunk serve
```

Documentación completa de despliegue: [docs/SETUP.md](docs/SETUP.md). API: `http://localhost:8000/docs`.
