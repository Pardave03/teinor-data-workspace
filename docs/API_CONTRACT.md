# Contrato de API — TEINOR DATA WORKSPACE

Base URL en desarrollo: `http://localhost:8000`

---

## 1. Health Check (Disponible)

### `GET /api/health`
Verifica que el backend y SQLite estén activos.

* **Respuesta `200 OK`:**
```json
{
  "status": "ok",
  "service": "TEINOR DATA WORKSPACE API",
  "database": "sqlite",
  "db_connected": true,
  "db_path": "teinor.db"
}
```

---

## 2. Data Upload

### `POST /api/upload/csv`
Sube un archivo `.csv`, lo valida con Pandas y crea/actualiza una tabla en SQLite.

* **Content-Type:** `multipart/form-data`
* **Parámetros:**
  * `file`: Archivo `.csv` (requerido).
  * `schema_name`: `bronze` | `silver` | `gold` (default: `bronze`).
  * `table_name`: Nombre de la tabla (opcional, por defecto nombre del archivo).
  * `mode`: `append` | `replace` (default: `replace`).
* **Respuesta `201 Created`:**
```json
{
  "schema_name": "bronze",
  "table_name": "ventas_enero",
  "mode": "replace",
  "rows_inserted": 120,
  "total_rows": 120,
  "columns": ["pedido_id", "cliente", "monto", "fecha"]
}
```
* **Error `400 Bad Request`:**
```json
{ "detail": "El archivo debe tener extensión .csv." }
```
*(También retorna `400` si el archivo está vacío, tiene columnas duplicadas, esquema inválido o nombre de tabla inválido).*

---

## 3. Databases & Data Explorer (Etapa 1 - Próximo)

### `GET /api/databases/tree`
Lista los esquemas y tablas registradas.

* **Respuesta `200 OK`:**
```json
{
  "schemas": {
    "bronze": ["ventas_enero"],
    "silver": [],
    "gold": []
  }
}
```

### `GET /api/databases/tables/{schema_name}/{table_name}`
Retorna columnas, tipos, conteo de filas y preview (máx. 100 filas).

* **Respuesta `200 OK`:**
```json
{
  "schema_name": "bronze",
  "table_name": "ventas_enero",
  "row_count": 120,
  "columns": [
    { "name": "pedido_id", "type": "INTEGER" },
    { "name": "cliente", "type": "TEXT" }
  ],
  "preview": [[1001, "Bodega El Sol"]]
}
```
* **Error `404 Not Found`:**
```json
{ "detail": "Tabla no encontrada." }
```

---

## 4. SQL Editor (Disponible)

### `POST /api/query/execute`
Ejecuta una consulta `SELECT` o CTE (`WITH`) única en modo solo lectura (`readonly=True` + `set_authorizer`).

* **Body JSON:**
```json
{
  "sql": "SELECT producto, cantidad, precio_unitario FROM ventas LIMIT 10;",
  "limit": 500
}
```
* **Respuesta `200 OK`:**
```json
{
  "id": 1,
  "query_text": "SELECT producto, cantidad, precio_unitario FROM ventas LIMIT 10",
  "columns": ["producto", "cantidad", "precio_unitario"],
  "rows": [["Laptop", 2, 1200.0]],
  "row_count": 1,
  "duration_ms": 2.45,
  "status": "Success"
}
```
* **Error `400 Bad Request` (SQL prohibido, múltiple o inválido):**
```json
{ "detail": "Operación no permitida: solo se admiten consultas SELECT/WITH de solo lectura." }
```

---

## 5. Query History (Disponible)

### `GET /api/query/history`
Lista el historial de consultas ejecutadas (persistente en SQLite).

* **Query Params (opcionales):** `status` (`Success` | `Failed`), `search` (texto), `limit` (1-200, default 50).
* **Respuesta `200 OK`:**
```json
{
  "items": [
    {
      "id": 1,
      "query_text": "SELECT producto, cantidad, precio_unitario FROM ventas LIMIT 10",
      "status": "Success",
      "duration_ms": 2.45,
      "rows_returned": 1,
      "error_message": null,
      "executed_at": "2026-12-16 11:30:00"
    }
  ]
}
```

### `GET /api/query/history/{id}`
Recupera una consulta del historial por su `id` para reutilizarla en el SQL Editor.

* **Respuesta `200 OK`:** Objeto `QueryHistoryItem`.
* **Error `404 Not Found`:** `{ "detail": "Registro de historial no encontrado." }`

---

## 6. Dashboard (Disponible)

### `GET /api/dashboard/summary`
Retorna métricas globales (`total_tables`, `total_records`) y métricas dinámicas según las columnas disponibles en la tabla analizada.

* **Query Params (opcionales):** `table_name` (si se omite, analiza la tabla más reciente).
* **Respuesta `200 OK`:**
```json
{
  "total_tables": 2,
  "total_records": 150,
  "analyzed_table": "ventas",
  "total_sales": 320.0,
  "total_revenue": 15400.5,
  "sales_by_date": [{ "label": "2026-12-01", "value": 4200.0 }],
  "sales_by_category": [{ "label": "Electrónica", "value": 9800.0 }],
  "top_products": [{ "label": "Laptop", "value": 45.0 }]
}
```
* **Nota:** Si la tabla no tiene columnas compatibles (ej. `fecha`, `categoria`, `producto`), esos campos devuelven `null` o `[]` sin generar error.

## 7. Historial de cargas

`GET /api/upload/history?limit=50` retorna cargas recientes (`id`, `file_name`, `schema_name`, `table_name`, `rows_inserted`, `mode`, `status`, `role_used`, `created_at`). El historial actual registra operaciones exitosas; los rechazos de validación no se guardan.

## 8. Workspaces (archivos SQL y carpetas)

Los Workspaces se guardan en la misma base SQLite mediante las migraciones versionadas 3 y 4. Esta API no implementa autenticación ni ejecución de SQL. Guardar y duplicar un archivo solo persiste texto; para ejecutar consultas se debe usar `POST /api/query/execute`, que mantiene sus controles de solo lectura.

### `GET /api/workspaces`
Lista Workspaces con `{ "items": [...] }`. Cada objeto incluye `id`, `name`, `description`, `created_at` y `updated_at`.

### `POST /api/workspaces`
Crea un Workspace.

```json
{"name":"My Workspace","description":"Consultas personales"}
```

Respuesta `201 Created`: objeto Workspace. Nombres repetidos (sin distinguir mayúsculas) responden `409 Conflict`.

### `GET /api/workspaces/{workspace_id}`
Obtiene un Workspace por su ID (`200`) o devuelve `404` si no existe.

### `GET /api/workspaces/{workspace_id}/files`
Lista metadatos de archivos SQL (sin cargar sus contenidos) en orden de modificación descendente con `{ "items": [...] }`. Para leer el contenido se usa la ruta de detalle por `file_id`.

### `POST /api/workspaces/{workspace_id}/files`
Crea un archivo en la raíz del Workspace y devuelve `201 Created` con su ID, Workspace, ubicación (`folder_id: null`), nombre, contenido y fechas.

```json
{"name":"ventas.sql","content":"SELECT * FROM ventas LIMIT 20;"}
```

### `GET /api/workspaces/{workspace_id}/files/{file_id}`
Obtiene el archivo completo, incluyendo `id`, nombre, contenido, Workspace, `folder_id`, `created_at` y `updated_at`. El SQL Editor puede usar esta respuesta para abrir el archivo y conservar `id` + `updated_at` como referencia de pestaña/revisión. Si no existe o pertenece a otro Workspace responde `404`.

### `PUT /api/workspaces/{workspace_id}/files/{file_id}`
Reemplaza el nombre y el contenido, preserva `created_at` y actualiza `updated_at`.

```json
{"name":"ventas_resumen.sql","content":"SELECT COUNT(*) FROM ventas;"}
```

### `PUT /api/workspaces/{workspace_id}/files/{file_id}/editor-save`
Guarda el contenido de una pestaña que se abrió desde Workspace. El editor debe enviar el `updated_at` recibido al abrir. La operación conserva el ID, nombre, Workspace y carpeta; actualiza el contenido y la fecha de modificación.

```json
{"content":"SELECT COUNT(*) FROM ventas;","expected_updated_at":"2026-12-28 10:15:00"}
```

Devuelve el archivo actualizado con el mismo `id`. Si otra sesión lo guardó primero, responde `409 Conflict` con la fecha vigente; el cliente debe ofrecer recargar o resolver el conflicto antes de guardar otra vez. Una referencia cruzada o un ID inexistente responde `404`.

### Guardar como nuevo archivo
No requiere un endpoint adicional. `POST /api/workspaces/{workspace_id}/files` acepta `folder_id` opcional además de nombre y contenido. Omitirlo o enviarlo como `null` guarda en la raíz; un ID de carpeta guarda en esa carpeta. Devuelve `201 Created` con la identidad y ubicación del archivo. Nombres repetidos en el Workspace responden `409`.

```json
{"name":"ventas_copia.sql","content":"SELECT * FROM ventas;","folder_id":12}
```

En una consulta nueva, el frontend mantiene la pestaña sin `file_id`; al abrir un archivo, mantiene el `id` y el último `updated_at`. Guardar el contenido o usar “Guardar como” no ejecuta SQL. La ejecución explícita continúa en `POST /api/query/execute`; sus resultados y errores se registran en `query_history`.

### `DELETE /api/workspaces/{workspace_id}/files/{file_id}`
Elimina el archivo y responde `204 No Content`. El borrado en cascada elimina los archivos si se elimina directamente un Workspace.

### `POST /api/workspaces/{workspace_id}/files/{file_id}/duplicate`
Duplica el nombre y contenido. Sin body genera un nombre como `ventas (copy).sql`; también acepta `{"name":"ventas_backup.sql"}`. Responde `201 Created`.

### `GET /api/workspaces/{workspace_id}/folders`
Lista todas las carpetas del Workspace como una lista plana con `id`, `workspace_id`, `parent_folder_id`, `name` y fechas. Las raíces tienen `parent_folder_id: null`; las subcarpetas apuntan a su padre.

### `POST /api/workspaces/{workspace_id}/folders`
Crea una carpeta raíz o subcarpeta. `parent_folder_id` se puede omitir o enviar como `null` para la raíz.

```json
{"name":"reportes","parent_folder_id":null}
```

Para crear una subcarpeta se envía el ID del padre:

```json
{"name":"mensuales","parent_folder_id":12}
```

Devuelve `201 Created` con el objeto carpeta.

### `GET /api/workspaces/{workspace_id}/folders/{folder_id}`
Devuelve detalles de una carpeta. Si no existe o pertenece a otro Workspace, devuelve `404`.

### `PUT /api/workspaces/{workspace_id}/folders/{folder_id}`
Renombra la carpeta sin cambiar su ubicación.

```json
{"name":"reportes_financieros"}
```

Devuelve la carpeta actualizada. Un nombre duplicado entre carpetas hermanas devuelve `409`.

### `PATCH /api/workspaces/{workspace_id}/folders/{folder_id}/move`
Mueve o reorganiza una carpeta. Enviar un padre existente del mismo Workspace para hacerla subcarpeta; enviar `null` la devuelve a la raíz.

```json
{"parent_folder_id":12}
```

Moverla a sí misma o a una descendiente devuelve `409`; una carpeta padre ajena o inexistente devuelve `404`.

### `DELETE /api/workspaces/{workspace_id}/folders/{folder_id}`
Elimina una carpeta únicamente si no contiene archivos ni subcarpetas. Devuelve `204 No Content`; si no está vacía, `409 Conflict`.

### `GET /api/workspaces/{workspace_id}/folders/{folder_id}/files`
Lista los metadatos de archivos de esa carpeta (sin contenido). El contenido se recupera con el endpoint de detalle de archivo.

### `PATCH /api/workspaces/{workspace_id}/files/{file_id}/move`
Mueve un archivo a una carpeta del mismo Workspace o a la raíz. El movimiento solo cambia `folder_id`; el contenido, nombre y fechas del archivo se conservan.

```json
{"folder_id":12}
```

Para moverlo a la raíz:

```json
{"folder_id":null}
```

La carpeta inexistente o perteneciente a otro Workspace devuelve `404`. Los archivos conservan la restricción previa de nombres únicos por Workspace, incluso si están en carpetas diferentes.

Los nombres de Workspace (1–200 caracteres) y archivo (1–255) no pueden estar vacíos; los nombres de archivos son únicos dentro de cada Workspace, ignorando mayúsculas. El contenido admite hasta 2,000,000 caracteres. Errores de validación Pydantic responden `422`, IDs u objetos ausentes `404`, y nombres duplicados `409`.

Ejemplo de respuesta de archivo:

```json
{
  "id": 7,
  "workspace_id": 1,
  "name": "ventas.sql",
  "content": "SELECT * FROM ventas LIMIT 20;",
  "created_at": "2026-12-28 10:15:00",
  "updated_at": "2026-12-28 10:15:00"
}
```

## 9. Catálogo editable

`GET /api/catalog` lista schema, tabla, filas, descripción, owner y fecha. `PUT /api/catalog/{table}` acepta `{ "description": "...", "owner": "..." }`.

## 9. Consultas guardadas

`GET /api/saved-queries`, `POST /api/saved-queries`, `PUT /api/saved-queries/{id}` y `DELETE /api/saved-queries/{id}` permiten persistir y administrar `{name, folder, description, sql}`.

## 10. Contrato SQL y límites

El backend solo ejecuta sentencias SQL de lectura en conexión SQLite `mode=ro`, con authorizer y límite de tiempo. `schema_context` enviado por algunas versiones del frontend se ignora para compatibilidad; capas son lógicas y no namespaces SQLite. El cliente Yew tiene otras llamadas (pipelines, snapshots, ML, automatizaciones y RBAC) que no están implementadas en este backend y responden 404; no se simulan.

`POST /api/query/explain` recibe `{ "sql": "SELECT ..." }` y devuelve `{query_text, steps}` a partir de `EXPLAIN QUERY PLAN`, también en conexión de solo lectura.
