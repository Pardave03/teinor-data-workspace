# Workspaces — archivos SQL

La primera etapa de Workspaces persiste archivos SQL en la base SQLite actual. No crea una base separada, no ejecuta el contenido y no modifica los datasets. Los archivos se ejecutan únicamente desde el endpoint existente de consultas de solo lectura.

## Esquema

La migración 3 crea:

- `workspaces`: identidad, nombre único sin distinción de mayúsculas, descripción y fechas.
- `workspace_files`: ID, `workspace_id` con `ON DELETE CASCADE`, nombre único por Workspace, texto SQL y fechas.
- Índice `idx_workspace_files_updated` para listar archivos recientes por Workspace.

Las inserciones y cambios usan transacciones a través de `get_connection()`. Los nombres se validan con Pydantic y las sentencias SQL usan parámetros. Antes de cambiar, obtener, duplicar o borrar un archivo, el servicio filtra por `workspace_id` e `id`, así que el ID de un archivo no permite cruzar Workspaces.

## Rutas

Ver [API_CONTRACT.md](API_CONTRACT.md), sección 8. El endpoint de duplicado permite omitir el body; genera `nombre (copy).sql` y agrega un número cuando ya existe. Un body opcional `{"name":"copia.sql"}` permite elegir el nombre.

## Prueba local

Desde `backend/`, apunta `TEINOR_DB_PATH` a la base existente que usa el entorno. Así el worktree aislado usa la base configurada y no crea una base independiente junto al código:

```bash
export TEINOR_DB_PATH="/ruta/absoluta/a/teinor.db"
uvicorn app.main:app --reload
```

El lifespan aplica la migración al iniciar esa base. Una secuencia de ejemplo:

```bash
curl -X POST http://localhost:8000/api/workspaces \
  -H 'Content-Type: application/json' \
  -d '{"name":"My Workspace","description":"Consultas personales"}'

curl -X POST http://localhost:8000/api/workspaces/1/files \
  -H 'Content-Type: application/json' \
  -d '{"name":"ventas.sql","content":"SELECT * FROM ventas LIMIT 20;"}'

curl http://localhost:8000/api/workspaces/1/files
```
