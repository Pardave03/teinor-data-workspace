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

## 11. Governance: metadatos y clasificación

Estas rutas administran descripciones, clasificación y etiquetas de datasets existentes en el catálogo. La clasificación es información descriptiva: no autoriza ni bloquea consultas o accesos.

### `GET /api/governance/datasets/{schema_name}/{table_name}`
Devuelve metadatos descriptivos, fechas del catálogo y datos de procedencia/carga existentes.

### `PUT /api/governance/datasets/{schema_name}/{table_name}`
Actualiza únicamente los campos presentes en el JSON; los omitidos conservan su valor actual. Los campos descriptivos de texto aceptan `null` o `""` para limpiarlos. `classification` no acepta `null`. En `additional_metadata`, omitir conserva el objeto actual y enviar `null` o `{}` lo limpia. El endpoint mantiene el método `PUT` por compatibilidad, pero su semántica es de actualización parcial.

```json
{
  "display_name": "Ventas por canal",
  "description": "Ventas por tienda y día",
  "purpose": "Seguimiento comercial",
  "responsible_area": "Finanzas",
  "responsible_contact": "datos@example.com",
  "classification": "Confidencial",
  "additional_metadata": {"retention_days": 730, "region": "PE"}
}
```

La respuesta `200` incluye `schema_name`, `name` (nombre visible), `table_name` (identidad física), los campos descriptivos, clasificación, JSON adicional, `created_at`, `updated_at` y los datos existentes `source_file`, `file_size_bytes`, `loaded_at` y `provenance`. Si no hay nombre visible, `name` devuelve `table_name`.

### `PATCH /api/governance/datasets/{schema_name}/{table_name}/classification`
Actualiza solo la clasificación del dataset con `{ "classification": "Interno" }`.

### `GET /api/governance/datasets/{schema_name}/{table_name}/columns`
Lista los metadatos de columnas ordenados por posición. `declared_type` refleja el tipo descriptivo registrado; modificarlo no altera la tabla física SQLite.

Cada elemento devuelve `name`, `description`, `declared_type`, `detected_type`, `is_sensitive`, `classification`, `ordinal_position` y `nullable`.

### `PUT /api/governance/datasets/{schema_name}/{table_name}/columns/{column_name}`
Actualiza únicamente los campos presentes; los omitidos conservan su valor actual. `description` y `detected_type` aceptan `null` o texto vacío para limpiarse. `declared_type` y `classification` no aceptan `null`.

```json
{
  "description": "Correo de contacto del cliente",
  "declared_type": "TEXT",
  "detected_type": "email",
  "is_sensitive": true,
  "classification": "Restringido"
}
```

`PATCH /api/governance/datasets/{schema_name}/{table_name}/columns/{column_name}/classification` actualiza solo la clasificación de la columna.

### Etiquetas

- `GET /api/governance/datasets/{schema_name}/{table_name}/tags` devuelve `{ "items": ["clientes", "ventas"] }`.
- `POST /api/governance/datasets/{schema_name}/{table_name}/tags` recibe `{ "tag": "clientes" }` y responde `201`.
- `DELETE /api/governance/datasets/{schema_name}/{table_name}/tags/{tag}` elimina la etiqueta y responde `204`.

Las clasificaciones permitidas son `Público`, `Interno`, `Confidencial` y `Restringido`. Validación de payload o clasificación inválida: `422`; dataset o columna inexistente: `404`; identificador de esquema, tabla o columna inválido: `400`; etiqueta duplicada equivalente según NFKC + Unicode `casefold()`: `409`. La comparación normalizada se aplica en los endpoints de Governance; el esquema SQLite actual conserva su restricción `NOCASE` ASCII. Los tags se limitan a 80 caracteres y conservan la capitalización original de la primera etiqueta registrada.

## 12. Governance: Data Lineage y Audit Log

Las relaciones de lineage se registran explícitamente. El backend no las deduce por nombres, capas ni consultas. El origen disponible de una carga se arma desde `dataset_metadata` y `upload_history`; si esos registros no contienen evidencia, `origin.available` es `false`.

### Lineage

- `GET /api/governance/datasets/{schema_name}/{table_name}/lineage` devuelve `dataset`, `origin`, `dependencies`, `dependents`, `upload_history_available` y hasta 100 registros reales de `upload_history`.
- `GET /api/governance/datasets/{schema_name}/{table_name}/lineage/dependencies` devuelve las relaciones entrantes (datasets de los que depende el dataset consultado).
- `GET /api/governance/datasets/{schema_name}/{table_name}/lineage/dependents` devuelve las relaciones salientes (datasets que dependen del consultado).
- `POST /api/governance/lineage` registra una relación explícita y responde `201`.
- `DELETE /api/governance/lineage/{relation_id}` elimina una relación y responde `204`.

Ejemplo de creación:

```json
{
  "source_schema": "bronze",
  "source_table": "raw_sales",
  "target_schema": "silver",
  "target_table": "clean_sales",
  "relation_type": "transforms",
  "description": "Normalización de ventas para análisis"
}
```

La respuesta de `POST` contiene `id`, objetos `source` y `target` (`id`, `schema_name`, `table_name`), `relation_type`, `description` y `created_at`. Dataset inexistente: `404`; payload inválido o autorelación: `422`; duplicado o ciclo: `409`. No se impone orden entre capas; sí se previenen ciclos.

### Audit Log

- `GET /api/governance/audit` lista eventos globales.
- `GET /api/governance/datasets/{schema_name}/{table_name}/audit` lista eventos ligados al dataset como recurso principal o relacionado.

Ambos aceptan `event_type` (coincidencia exacta), `start_at` y `end_at` (fechas ISO 8601 inclusivas), `page` (desde 1) y `page_size` (1–200, predeterminado 50). Devuelven `{ "items": [...], "page": 1, "page_size": 50, "total": 0 }`. Cada evento incluye `id`, `event_type`, `resource_type`, `resource_id`, `resource_name`, `dataset_id`, `related_dataset_id`, `actor`, `occurred_at`, `description` y `details`. `actor` es `null` porque este alcance no implementa identidad de usuarios.

Los eventos actuales incluyen `dataset.created`, `dataset.upload.succeeded`, `dataset.upload.failed`, `governance.dataset.metadata.updated`, `governance.dataset.classification.updated`, `governance.column.metadata.updated`, `governance.column.classification.updated`, `governance.tag.created`, `governance.tag.deleted`, `lineage.relationship.created` y `lineage.relationship.deleted`. Los eventos de éxito de cargas y cambios se escriben dentro de la transacción principal; los fallos de carga se registran como fallidos junto con el registro de `upload_history` fallido. El historial de cargas sigue siendo la fuente detallada de cargas y el historial SQL sigue en `query_history`; no se duplican en el audit log.

El backend actual no tiene endpoint para eliminar datasets. La migración mantiene el lineage en cascada y conserva eventos si otra operación interna elimina un dataset, pero el evento `dataset.deleted` y una API de eliminación no están implementados en esta etapa.

## 13. Data Quality: perfilado y evaluaciones

Los endpoints consultan la tabla física del dataset después de validar su catálogo e identidad. `GET` devuelve estadísticas actuales sin persistir; `POST /evaluate` crea una instantánea histórica. Dataset inexistente: `404`; identificador inválido: `400`; más de 256 columnas: `422`.

- `GET /api/quality/datasets/{schema_name}/{table_name}/profile` devuelve estadísticas generales, estadísticas por columna, hallazgos y puntuación.
- `GET /api/quality/datasets/{schema_name}/{table_name}/columns` devuelve `dataset`, `generated_at` e `items` con perfil de cada columna.
- `GET /api/quality/datasets/{schema_name}/{table_name}/findings` devuelve hallazgos actuales recalculados.
- `GET /api/quality/datasets/{schema_name}/{table_name}/score` devuelve puntuación actual, estado y componentes.
- `POST /api/quality/datasets/{schema_name}/{table_name}/evaluate` devuelve el perfil con `evaluation_id` y guarda una instantánea; responde `201`.
- `GET /api/quality/datasets/{schema_name}/{table_name}/evaluations?page=1&page_size=50` lista evaluaciones guardadas.
- `GET /api/quality/datasets/{schema_name}/{table_name}/evaluations/{evaluation_id}` devuelve el perfil histórico completo.

Cada perfil informa filas, columnas, filas duplicadas adicionales, NULLs totales y porcentaje, columnas completamente vacías, además de tipo declarado y detectado, NULLs, valores distintos, valores que aparecen una sola vez, ocurrencias duplicadas, cadenas vacías, espacios, fallos de conversión, mínimo/máximo numérico o fecha y longitudes de texto. El conteo de valores duplicados por columna es descriptivo; no se considera un hallazgo de error por sí solo. Los NULL se reportan como informativos, no como error automático.

La tabla `quality_assessments` conserva JSON de cada evaluación para permitir consulta y comparación posterior; no almacena una tabla derivada de hallazgos.

## 14. Data Quality: reglas personalizadas

Las reglas se asocian a un dataset; excepto `unique_combination`, requieren una columna física existente. Los identificadores se resuelven contra el esquema real y se citan como identificadores SQL; los valores configurados se enlazan como parámetros. Si Replace elimina una columna, la regla permanece y su próxima ejecución registra un error.

### Tipos y parámetros

| `rule_type` | Parámetros | Columna |
| --- | --- | --- |
| `not_null` | `{}` | Requerida |
| `max_null_percentage` | `{ "max_percentage": 5 }` | Requerida, 0–100 |
| `no_empty_strings` | `{}` | Requerida |
| `no_whitespace_only` | `{}` | Requerida |
| `unique` | `{}` | Requerida; NULL se evalúa por separado |
| `unique_combination` | `{ "columns": ["country", "code"] }` | Se omite; 2–32 columnas |
| `allowed_values` | `{ "values": ["open", "closed"] }` | Requerida; 1–500 escalares |
| `prohibited_values` | `{ "values": ["unknown"] }` | Requerida; 1–500 escalares |
| `regex` | `{ "pattern": "^[A-Z]{2}[0-9]+$" }` | Requerida; coincidencia completa, hasta 256 caracteres |
| `range` | `{ "min": 0, "max": 100 }` | Requerida; mínimo/máximo inclusivos, uno o ambos |
| `text_length` | `{ "min": 1, "max": 80 }` | Requerida; uno o ambos |
| `expected_type` | `{ "expected_type": "integer" }` | Requerida; `integer`, `numeric`, `boolean`, `date`, `text` o `blob` |

Severidades permitidas: `low`, `medium`, `high`. Cada definición incluye `name`, `description`, `dataset_id`, `column_name`, tipo, parámetros, severidad, estado activo y fechas.

### Endpoints

- `POST /api/quality/datasets/{schema_name}/{table_name}/rules` crea una regla (`201`).
- `GET /api/quality/datasets/{schema_name}/{table_name}/rules?active=true|false` lista reglas.
- `GET /api/quality/datasets/{schema_name}/{table_name}/rules/{rule_id}` consulta una regla.
- `PATCH /api/quality/datasets/{schema_name}/{table_name}/rules/{rule_id}` actualiza solo campos presentes.
- `POST /api/quality/datasets/{schema_name}/{table_name}/rules/{rule_id}/activate` y `/deactivate` cambian su estado.
- `DELETE /api/quality/datasets/{schema_name}/{table_name}/rules/{rule_id}` elimina la definición (`204`); sus resultados anteriores permanecen.
- `POST /api/quality/datasets/{schema_name}/{table_name}/rules/evaluate` ejecuta reglas activas y persiste una corrida (`201`).
- `GET /api/quality/datasets/{schema_name}/{table_name}/rule-evaluations?page=1&page_size=50` pagina corridas.
- `GET /api/quality/datasets/{schema_name}/{table_name}/rule-evaluations/{execution_id}` obtiene el detalle.
- `GET /api/quality/datasets/{schema_name}/{table_name}/rule-evaluations/compare/{baseline_id}/{comparison_id}` compara corridas.
- `GET /api/quality/datasets/{schema_name}/{table_name}/rules/{rule_id}/history?page=1&page_size=50` consulta historial, incluso si se borró la regla.

Cada resultado contiene regla, columna, severidad, estado (`passed`, `failed`, `error`), contador de registros afectados, total evaluado, porcentaje, mensaje y hasta cinco referencias `sample_rowids` cuando SQLite las ofrece. Un error de regla no detiene las otras. Estados globales: `complete`, `partial`, `failed`, `no_rules`. Dataset inexistente: `404`; columna inexistente o ID fuera del dataset: `404`; parámetros, severidad, tipo o paginación inválidos: `422`. Las reglas de unicidad omiten NULL; usa además `not_null` si NULL no está permitido.

### Puntuación combinada

`profile_score` conserva sin cambios la fórmula automática de Parte 1. La puntuación por regla es `100 - failure_percentage × severity_weight / 3` (low=1, medium=2, high=3); una regla aprobada vale 100 y los errores no participan. `rules_score` toma la peor puntuación individual en vez de promediarlas, evitando acumular penalizaciones de reglas que se solapan. `combined_score` es `min(profile_score, rules_score)` cuando ambas existen; sin reglas evaluables mantiene el perfil automático. Cada corrida guarda `score_method` para identificar esta fórmula.

Las corridas personalizadas se persisten en tablas separadas de `quality_assessments`. La comparación clasifica reglas como `improved`, `worsened`, `unchanged`, `incomparable`, `definition_changed`, `new` o `removed` usando sus parámetros capturados y porcentaje de incumplimiento.
