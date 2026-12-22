# Migraciones

`schema_migrations` registra las versiones aplicadas. La versión 1 usa una transacción inmediata para copiar el catálogo existente a su nueva tabla, conservando IDs, nombres, conteos y fecha de creación; luego agrega metadata, columnas, historial de cargas, consultas guardadas e índices. Si falla, SQLite revierte la transacción y mantiene el catálogo anterior.

El arranque es idempotente. La base existente nunca se reemplaza. Para despliegues, montar un volumen persistente en `/data` y definir `TEINOR_DB_PATH=/data/teinor.db`.
