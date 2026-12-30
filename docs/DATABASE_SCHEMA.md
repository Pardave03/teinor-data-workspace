# Esquema SQLite

## Identidad de datasets
`datasets_catalog` registra la pareja `(schema_name, table_name)` con unicidad compuesta, conteo y fechas. SQLite sigue almacenando las tablas físicamente en un espacio global; por eso la aplicación conserva nombres físicos únicos incluso cuando el catálogo puede representar identidades compuestas.

En la implementación actual, `table_name` también es el nombre físico SQLite; no existe un segundo campo de nombre físico ni un namespace real por capa. Cada nombre físico solo puede vincularse a una fila del catálogo y, por tanto, a una capa lógica. No se permiten dos tablas llamadas igual en Bronze, Silver y Gold. `CREATE TABLE` y Upload rechazan nombres que ya estén ocupados por una tabla/vista física sin catálogo o por un dataset de otra capa. Las comparaciones son insensibles a mayúsculas para reflejar la semántica de identificadores SQLite.

Append puede crear un dataset únicamente si no hay ni tabla física ni entrada de catálogo con ese nombre; si el dataset ya está catalogado, requiere que exista su tabla física. Replace puede reemplazar un dataset catalogado existente o recrear su tabla física ausente. Nunca adopta ni reemplaza una tabla/vista física no registrada. Explorer, árbol/catálogo y dashboard comprueban el vínculo y devuelven conflicto si el catálogo está ambiguo o apunta a una tabla ausente. El SQL Editor consulta nombres SQLite globales (por ejemplo, `SELECT * FROM ventas`); su selector de capa es contexto de interfaz y no añade aislamiento físico ni sintaxis `bronze.ventas`.

Con estas reglas se evita la colisión en servicios sin migrar ni renombrar los datasets. Permitir el mismo nombre lógico en varias capas requeriría una identidad física distinta (por ejemplo, nombres físicos derivados o un mapa explícito); eso cambiaría el esquema y necesitaría una migración con impacto en SQL guardado y consumidores, por lo que no forma parte de esta solución.

`dataset_columns` almacena tipo declarado (`data_type`), tipo detectado, descripción, posición, nulabilidad, indicador sensible y clasificación. `dataset_metadata` almacena nombre visible, descripción, propósito, área/contacto responsable, clasificación, JSON descriptivo adicional, archivo, bytes, fechas de carga/actualización y procedencia. Ambas tablas refieren al catálogo con borrado en cascada. `table_name` permanece como identidad física; `display_name` es el nombre editable para mostrar.

La migración v5 agrega esos campos descriptivos con valores compatibles (`Interno`, texto vacío, no sensible) y crea `dataset_tags`, con FK a `datasets_catalog`, borrado en cascada y restricción SQLite `NOCASE` (ASCII). Los endpoints de Governance refuerzan la unicidad de etiquetas comparando una clave temporal NFKC + `casefold()` de Python bajo transacción; conservan el primer texto original. La base todavía no impide que una escritura SQL directa cree etiquetas Unicode equivalentes, porque no se agregó una collation o clave Unicode persistida. El campo `data_type`/`declared_type` es metadato; editarlo no altera el DDL ni convierte valores de la tabla física.

`dataset_lineage` registra pares explícitos origen-destino, tipo, descripción y fecha; las claves foráneas impiden referencias inexistentes y evitan relaciones repetidas. `audit_log` conserva tipo de evento, recurso, fecha, actor opcional (nulo en las operaciones locales actuales), descripción y detalles JSON. Sus referencias a datasets son opcionales con `ON DELETE SET NULL`, para que el historial sobreviva a una eliminación.

`quality_assessments` conserva cada evaluación como una instantánea JSON, con identidad del dataset, fecha, estado y puntuación nullable (una tabla sin filas no se puntúa). Tiene índices por identidad y fecha para recuperar evaluaciones anteriores; no contiene ni altera datos de las tablas perfiladas.

`quality_rules` guarda definiciones y parámetros JSON por dataset, con columna textual opcional y severidad/estado validados. No tiene FK a `dataset_columns` porque las cargas Replace reconstruyen esa tabla; si desaparece una columna, la regla permanece y su ejecución registra un error. `quality_rule_executions` guarda totales y puntuaciones; `quality_rule_results` guarda resultados por regla. Las instantáneas conservan nombre/tipo/parámetros y el identificador histórico de regla aun si la regla se elimina.

Las clasificaciones permitidas son `Público`, `Interno`, `Confidencial` y `Restringido`. Son etiquetas descriptivas de Governance, no permisos ni controles de acceso.

`upload_history` conserva cada operación y refiere al dataset con `ON DELETE SET NULL` para preservar auditoría. `query_history` conserva las ejecuciones existentes. `saved_queries` guarda título, carpeta, descripción, SQL y fechas.

## Seguridad y mantenimiento
Las conexiones activan `foreign_keys`; solo las conexiones de escritura crean el directorio de datos. Índices cubren catálogo por capa, columnas por dataset/posición e historiales por orden temporal.
