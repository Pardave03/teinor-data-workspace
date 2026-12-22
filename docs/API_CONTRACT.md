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

## 8. Catálogo editable

`GET /api/catalog` lista schema, tabla, filas, descripción, owner y fecha. `PUT /api/catalog/{table}` acepta `{ "description": "...", "owner": "..." }`.

## 9. Consultas guardadas

`GET /api/saved-queries`, `POST /api/saved-queries`, `PUT /api/saved-queries/{id}` y `DELETE /api/saved-queries/{id}` permiten persistir y administrar `{name, folder, description, sql}`.

## 10. Contrato SQL y límites

El backend solo ejecuta sentencias SQL de lectura en conexión SQLite `mode=ro`, con authorizer y límite de tiempo. `schema_context` enviado por algunas versiones del frontend se ignora para compatibilidad; capas son lógicas y no namespaces SQLite. El cliente Yew tiene otras llamadas (pipelines, snapshots, ML, automatizaciones y RBAC) que no están implementadas en este backend y responden 404; no se simulan.

`POST /api/query/explain` recibe `{ "sql": "SELECT ..." }` y devuelve `{query_text, steps}` a partir de `EXPLAIN QUERY PLAN`, también en conexión de solo lectura.
