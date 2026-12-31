# Guía de Integración para Frontend — TEINOR DATA WORKSPACE

## 1. Arquitectura y Tecnologías
- **Frontend:** React + Vite + TypeScript + Tailwind CSS + Recharts + Axios.
- **Backend:** Python + FastAPI + Pandas + SQLite (sin Docker, sin microservicios).
- **Comunicación:** API REST JSON sobre `http://localhost:8000`. CORS ya está habilitado para `http://localhost:5173`.

## 2. Estructura de Carpetas
- `backend/`: Código de la API (routers, services, models, database).
- `frontend/`: Tu espacio de trabajo principal.
- `docs/API_CONTRACT.md`: Contrato exacto de endpoints, payloads y errores.

## 3. Cómo ejecutar el Backend localmente
Sigue los pasos de [docs/SETUP.md](SETUP.md) para levantar `uvicorn` en el puerto `8000`.

## 4. Cómo conectar React con FastAPI
Crea una instancia centralizada de Axios en `frontend/src/api/client.ts`:

```ts
import axios from "axios";

export const api = axios.create({
  baseURL: "http://localhost:8000/api",
  timeout: 15000,
});
```

Prueba la conexión llamando a `api.get("/health")`.

## 5. Funcionalidades a implementar en Frontend (Etapa 1)
Basado en el prototipo `TEINOR_DATA_WORKSPACE_8(1).html`:
1. **Layout base:** Rail lateral, panel izquierdo (`Workspaces` / `Databases`) y pestañas múltiples.
2. **Data Upload:** Formulario CSV (`multipart/form-data`) conectado a `POST /api/upload/csv`.
3. **Databases / Data Explorer:** Árbol de esquemas/tablas (`GET /api/databases/tree`) y vista de columnas/preview (`GET /api/databases/tables/{schema}/{table}`).
4. **SQL Editor + Query History:**
   - Ejecutar SQL: `api.post("/query/execute", { sql, limit: 500 })` (soporta `SELECT` y `WITH`; errores devuelven `400` con `detail`).
   - Listar historial: `api.get("/query/history", { params: { search, status, limit } })`.
   - Reutilizar consulta en el editor: al hacer clic en una fila del historial, llamar `api.get(\`/query/history/${id}\`)` (o usar `item.query_text`) y cargarlo en el textarea del editor.
5. **Dashboard (Recharts):**
   - Llamar `api.get("/dashboard/summary", { params: { table_name } })`.
   - Mostrar tarjetas KPI (`total_tables`, `total_records`, `total_sales`, `total_revenue`) manejando `null` cuando no aplique.
   - Renderizar gráficos Recharts (`BarChart` / `LineChart`) con `sales_by_date`, `sales_by_category` y `top_products` usando `label` y `value`.

*Nota:* Mientras un endpoint no esté listo en el backend, usa datos mock siguiendo exactamente los JSON de `docs/API_CONTRACT.md`.

## 6. Convenciones para evitar conflictos en GitHub
- **Nunca** trabajes directo sobre `main`. Crea ramas por funcionalidad: `feat/frontend-layout`, `feat/frontend-sql-editor`, etc.
- **No** modifiques archivos dentro de `backend/`.
- **No** subas `node_modules/`, `.env` ni archivos `.db`.
- Haz Pull Requests pequeños y avisa antes de cambiar interfaces compartidas.
