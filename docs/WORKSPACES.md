# Workspaces — archivos SQL

Workspaces persiste carpetas y archivos SQL en la base SQLite actual. No crea una base separada, no ejecuta el contenido y no modifica los datasets. Los archivos se ejecutan únicamente desde el endpoint existente de consultas de solo lectura.

## Esquema

La migración 3 crea:

- `workspaces`: identidad, nombre único sin distinción de mayúsculas, descripción y fechas.
- `workspace_files`: ID, `workspace_id` con `ON DELETE CASCADE`, nombre único por Workspace, texto SQL y fechas.
- Índice `idx_workspace_files_updated` para listar archivos recientes por Workspace.

Las inserciones y cambios usan transacciones a través de `get_connection()`. Los nombres se validan con Pydantic y las sentencias SQL usan parámetros. Antes de cambiar, obtener, duplicar o borrar un archivo, el servicio filtra por `workspace_id` e `id`, así que el ID de un archivo no permite cruzar Workspaces.

La migración versionada 4 crea `workspace_folders` con `workspace_id`, `parent_folder_id`, nombre y fechas; añade `workspace_files.folder_id` nullable; y crea índices para jerarquía y listados. Las filas existentes de `workspace_files` conservan `folder_id = NULL`, por lo que siguen en la raíz sin reconstruir ni copiar la tabla. Una clave foránea compuesta valida que una carpeta padre pertenezca al mismo Workspace. Triggers SQLite protegen también las inserciones/actualizaciones directas de archivos contra una carpeta de otro Workspace. Un índice único por `(workspace_id, parent_folder_id, name)` (raíz normalizada) evita duplicados de carpeta en una ubicación.

La API devuelve carpetas como lista plana: `parent_folder_id` permite construir el árbol en el consumidor. Para mover una carpeta se usa `PATCH /api/workspaces/{workspace_id}/folders/{folder_id}/move`; el servicio rechaza ciclos al comprobar la descendencia antes de guardar. `DELETE` solo permite carpetas sin archivos ni subcarpetas. Los movimientos de archivos modifican únicamente `folder_id`, de modo que nombre, contenido y fechas quedan intactos. Por compatibilidad con la restricción existente de la primera etapa, los nombres de archivo siguen siendo únicos en todo el Workspace, no solo por carpeta.

## Integración con SQL Editor

El editor abre un archivo con el endpoint ya existente `GET /api/workspaces/{workspace_id}/files/{file_id}`; la respuesta incluye identidad, SQL, Workspace, carpeta y fechas. La pestaña mantiene localmente `workspace_id`, `file_id` y el último `updated_at`. Una consulta nueva no tiene `file_id` hasta que se guarde como archivo.

Para guardar sobre el original, se usa `PUT /api/workspaces/{workspace_id}/files/{file_id}/editor-save` con `{ "content": "...", "expected_updated_at": "..." }`. Una fecha distinta produce `409 Conflict` y devuelve el `current_updated_at`; esto evita sobrescribir silenciosamente un guardado de otra sesión y la respuesta conserva el mismo ID. No hace falta migración para concurrencia: `updated_at` funciona como revisión.

“Guardar como” reutiliza `POST /api/workspaces/{workspace_id}/files` con `name`, `content` y `folder_id` opcional. No se ejecuta SQL al abrir ni guardar. Cuando el usuario ejecuta, el frontend debe enviar el texto a `POST /api/query/execute`, que continúa usando el servicio de solo lectura y el historial existente.

## Rutas

Ver [API_CONTRACT.md](API_CONTRACT.md), sección 8. El endpoint de duplicado permite omitir el body; genera `nombre (copy).sql` y agrega un número cuando ya existe. Un body opcional `{"name":"copia.sql"}` permite elegir el nombre. Las rutas de carpetas listan, crean, consultan, renombran, reorganizan y eliminan carpetas vacías. `GET .../folders/{folder_id}/files` devuelve metadatos de los archivos contenidos.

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

curl -X PUT http://localhost:8000/api/workspaces/1/files/1/editor-save \
  -H 'Content-Type: application/json' \
  -d '{"content":"SELECT COUNT(*) FROM ventas;","expected_updated_at":"2026-12-28 10:15:00"}'

curl http://localhost:8000/api/workspaces/1/files

curl -X POST http://localhost:8000/api/workspaces/1/folders \
  -H 'Content-Type: application/json' \
  -d '{"name":"reportes"}'

curl -X PATCH http://localhost:8000/api/workspaces/1/files/1/move \
  -H 'Content-Type: application/json' \
  -d '{"folder_id":1}'
```
