# Migraciones

`schema_migrations` registra las versiones aplicadas. La versión 1 usa una transacción inmediata para copiar el catálogo existente a su nueva tabla, conservando IDs, nombres, conteos y fecha de creación; luego agrega metadata, columnas, historial de cargas, consultas guardadas e índices. Si falla, SQLite revierte la transacción y mantiene el catálogo anterior.

La versión 5 amplía `dataset_metadata` y `dataset_columns` con metadatos descriptivos y clasificación, y crea `dataset_tags` con relación al catálogo y restricción de unicidad SQLite `NOCASE` (ASCII). La comparación Unicode completa de etiquetas se aplica en los endpoints de Governance.

La versión 6 crea `dataset_lineage` para relaciones explícitas entre datasets y `audit_log` para eventos transaccionales. Las relaciones se eliminan en cascada al borrar un dataset; los eventos conservan su instantánea y sus referencias a datasets se convierten en `NULL`. La migración es aditiva e idempotente y no elimina datos existentes.

La versión 7 agrega `quality_assessments`, una tabla de instantáneas JSON con puntuación, estado, identidad lógica del dataset y fecha. Usa `ON DELETE SET NULL` y conserva la identidad capturada para mantener el historial si el catálogo cambia. La migración no modifica las tablas físicas ni los registros existentes.

La versión 8 agrega `quality_rules`, `quality_rule_executions` y `quality_rule_results`. Las reglas se eliminan con su dataset; las ejecuciones mantienen la identidad capturada y los resultados históricos conservan `rule_id_snapshot` aunque se elimine una regla. La migración es aditiva e idempotente; no cambia `quality_assessments` ni los datos físicos.

El arranque es idempotente. La base existente nunca se reemplaza. Para despliegues, montar un volumen persistente en `/data` y definir `TEINOR_DB_PATH=/data/teinor.db`.
