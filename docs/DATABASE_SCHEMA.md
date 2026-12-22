# Esquema SQLite

## Identidad de datasets
`datasets_catalog` registra la pareja `(schema_name, table_name)` con unicidad compuesta, conteo y fechas. SQLite sigue almacenando las tablas físicamente en un espacio global; por eso la aplicación conserva nombres físicos únicos incluso cuando el catálogo puede representar identidades compuestas.

`dataset_columns` almacena tipo, posición, nulabilidad y extensión JSON por columna. `dataset_metadata` almacena descripción, archivo, bytes, fecha de carga y procedencia. Ambas tablas refieren al catálogo con borrado en cascada.

`upload_history` conserva cada operación y refiere al dataset con `ON DELETE SET NULL` para preservar auditoría. `query_history` conserva las ejecuciones existentes. `saved_queries` guarda título, carpeta, descripción, SQL y fechas.

## Seguridad y mantenimiento
Las conexiones activan `foreign_keys`; solo las conexiones de escritura crean el directorio de datos. Índices cubren catálogo por capa, columnas por dataset/posición e historiales por orden temporal.
