# Esquema SQLite

## Identidad de datasets
`datasets_catalog` registra la pareja `(schema_name, table_name)` con unicidad compuesta, conteo y fechas. SQLite sigue almacenando las tablas físicamente en un espacio global; por eso la aplicación conserva nombres físicos únicos incluso cuando el catálogo puede representar identidades compuestas.

En la implementación actual, `table_name` también es el nombre físico SQLite; no existe un segundo campo de nombre físico ni un namespace real por capa. Cada nombre físico solo puede vincularse a una fila del catálogo y, por tanto, a una capa lógica. No se permiten dos tablas llamadas igual en Bronze, Silver y Gold. `CREATE TABLE` y Upload rechazan nombres que ya estén ocupados por una tabla/vista física sin catálogo o por un dataset de otra capa. Las comparaciones son insensibles a mayúsculas para reflejar la semántica de identificadores SQLite.

Append puede crear un dataset únicamente si no hay ni tabla física ni entrada de catálogo con ese nombre; si el dataset ya está catalogado, requiere que exista su tabla física. Replace puede reemplazar un dataset catalogado existente o recrear su tabla física ausente. Nunca adopta ni reemplaza una tabla/vista física no registrada. Explorer, árbol/catálogo y dashboard comprueban el vínculo y devuelven conflicto si el catálogo está ambiguo o apunta a una tabla ausente. El SQL Editor consulta nombres SQLite globales (por ejemplo, `SELECT * FROM ventas`); su selector de capa es contexto de interfaz y no añade aislamiento físico ni sintaxis `bronze.ventas`.

Con estas reglas se evita la colisión en servicios sin migrar ni renombrar los datasets. Permitir el mismo nombre lógico en varias capas requeriría una identidad física distinta (por ejemplo, nombres físicos derivados o un mapa explícito); eso cambiaría el esquema y necesitaría una migración con impacto en SQL guardado y consumidores, por lo que no forma parte de esta solución.

`dataset_columns` almacena tipo, posición, nulabilidad y extensión JSON por columna. `dataset_metadata` almacena descripción, archivo, bytes, fecha de carga y procedencia. Ambas tablas refieren al catálogo con borrado en cascada.

`upload_history` conserva cada operación y refiere al dataset con `ON DELETE SET NULL` para preservar auditoría. `query_history` conserva las ejecuciones existentes. `saved_queries` guarda título, carpeta, descripción, SQL y fechas.

## Seguridad y mantenimiento
Las conexiones activan `foreign_keys`; solo las conexiones de escritura crean el directorio de datos. Índices cubren catálogo por capa, columnas por dataset/posición e historiales por orden temporal.
