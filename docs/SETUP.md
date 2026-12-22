# Ejecución y despliegue

## Local

Backend (Python 3.10+):

```bash
cd backend
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --reload --host 0.0.0.0 --port 8000
```

Variables: `TEINOR_DB_PATH` (opcional; default `backend/data/teinor.db`), `TEINOR_CORS_ORIGINS` (lista separada por comas; default local). La API queda en `http://localhost:8000`, docs en `/docs`.

Frontend Rust/Yew:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cd frontend
TEINOR_API_BASE=http://127.0.0.1:8000/api trunk serve
```

## Despliegue de demo

Construir backend como imagen desde la raíz del repo: `docker build -f backend/Dockerfile -t teinor-api backend`. Ejecutar con `docker run -p 8000:8000 -e TEINOR_CORS_ORIGINS=https://<sitio-frontend> -v teinor-data:/data teinor-api`. El volumen conserva SQLite entre reinicios.

El frontend se publica como sitio estático con `frontend/netlify.toml`; instalar Rust, el target WASM y Trunk en el builder, y definir `TEINOR_API_BASE` con la URL pública que termina en `/api`. Para una presentación local, use los comandos anteriores. No despliegue SQLite en filesystem efímero.
