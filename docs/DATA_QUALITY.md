# Data Quality — perfilado y evaluación

Esta primera etapa calcula perfil y hallazgos sobre valores reales de la tabla SQLite. No crea reglas personalizadas, no cambia los datos ni trata los hallazgos como controles de acceso.

## Métricas

### Dataset

- `row_count`, `column_count`.
- `duplicate_row_count`: filas repetidas adicionales; para cada combinación idéntica se cuenta `cantidad - 1`.
- `null_value_count`, `cell_count` y `null_percentage`.
- `fully_empty_column_count`: columnas sin valores no NULL cuando el dataset contiene filas. Un dataset de cero filas reporta cero columnas vacías observadas.
- `quality.score`, `quality.status` y componentes aplicados.

### Columna

- Tipo declarado desde `dataset_columns.data_type` (con fallback al DDL físico) y tipo detectado desde `typeof()` de SQLite.
- Cantidad de filas, no NULLs, NULLs y porcentaje de NULLs.
- `distinct_value_count`: cantidad de valores no NULL distintos.
- `unique_value_count`: valores no NULL que aparecen exactamente una vez.
- `duplicate_value_count`: ocurrencias no NULL por encima de la primera aparición (`non_null_count - distinct_value_count`). Repeticiones no son hallazgos de error automáticamente.
- Cadenas vacías y valores compuestos solo por espacios se cuentan por separado.
- Fallos de conversión para tipos declarados reconocidos (integer, numeric, boolean, date/time, text y blob).
- Mínimo y máximo numérico para tipos numéricos; mínimo y máximo ISO para tipos fecha/hora; longitudes mínima/máxima para valores SQLite tipo texto.

Los tipos detectados usan las clases de almacenamiento SQLite. Para una columna sin valores no NULL se devuelve `empty`; una combinación de clases incompatibles se devuelve `mixed`.

## Hallazgos

- `null_values`: informativo, porque NULL puede ser válido según el dataset.
- `empty_column`: todos los valores de una columna con filas son NULL.
- `duplicate_rows`: filas extra idénticas en todas las columnas físicas.
- `constant_column`: todos los valores no NULL son iguales; se informa, pero no reduce la puntuación por sí solo.
- `declared_detected_type_mismatch`: la clase de almacenamiento no coincide con el tipo declarado.
- `type_conversion_failures`: valores no vacíos no convertibles al tipo declarado reconocido.
- `empty_strings` y `whitespace_only_values`: cadenas de longitud cero y cadenas que contienen solo espacios, respectivamente.

## Puntuación

Para datasets con filas, la puntuación es el promedio ponderado de las métricas aplicables, con pesos normalizados para que sumen 1:

| Componente | Peso base | Métrica |
| --- | ---: | --- |
| Integridad/completitud | 0.50 | `1 - NULLs / celdas` |
| Unicidad de filas | 0.20 | `1 - filas duplicadas extra / filas` |
| Texto no vacío | 0.10 | `1 - cadenas vacías o espacios / valores de texto` |
| Compatibilidad declarada | 0.20 | `1 - conversiones fallidas / valores tipados elegibles` |

Un componente sin denominador o sin tipo declarado reconocido no participa; los pesos restantes se renormalizan. NULLs reducen solo completitud. Los valores vacíos se excluyen del denominador de conversión para no penalizar dos veces la misma celda. Las repeticiones dentro de una columna y las columnas constantes no reducen la puntuación. Un dataset sin filas devuelve `score: null` y estado `not_evaluable`, no una nota ficticia.

Cada columna tiene puntuación propia con pesos base de 0.60 completitud, 0.15 texto no vacío y 0.25 compatibilidad de tipo, renormalizados entre componentes aplicables. La puntuación no es una probabilidad ni una certificación; es un indicador determinista de las métricas anteriores.

## Persistencia y API

Los GET perfilan el estado actual y no guardan resultados. `POST .../evaluate` guarda en `quality_assessments` el JSON completo, la identidad lógica, estado, puntuación y fecha. `GET .../evaluations` pagina metadatos de evaluaciones y `GET .../evaluations/{evaluation_id}` recupera la instantánea. El dataset físico no se modifica.

Endpoints:

- `GET /api/quality/datasets/{schema}/{table}/profile`
- `GET /api/quality/datasets/{schema}/{table}/columns`
- `GET /api/quality/datasets/{schema}/{table}/findings`
- `GET /api/quality/datasets/{schema}/{table}/score`
- `POST /api/quality/datasets/{schema}/{table}/evaluate`
- `GET /api/quality/datasets/{schema}/{table}/evaluations?page=1&page_size=50`
- `GET /api/quality/datasets/{schema}/{table}/evaluations/{evaluation_id}`

## Reglas personalizadas y corridas

Las definiciones residen en `quality_rules`; cada ejecución y sus resultados inmutables se guardan en `quality_rule_executions` y `quality_rule_results`. El identificador histórico `rule_id_snapshot` conserva la consulta del historial después de eliminar una definición. Las reglas siguen asociadas al dataset aunque Replace quite su columna; esa regla queda en estado `error` al ejecutarse, no se borra.

### Tipos

- `not_null`: parámetros `{}`.
- `max_null_percentage`: `{ "max_percentage": 0..100 }`.
- `no_empty_strings` y `no_whitespace_only`: parámetros `{}` y hallazgos distintos.
- `unique`: duplicados de una columna; NULL se deja a `not_null`.
- `unique_combination`: `{ "columns": ["col_a", "col_b"] }`, entre 2 y 32 columnas; ignora combinaciones con NULL.
- `allowed_values` y `prohibited_values`: `{ "values": [...] }`, hasta 500 valores escalares.
- `regex`: `{ "pattern": "..." }`, full match, máximo 256 caracteres y se rechazan construcciones potencialmente costosas.
- `range`: `{ "min": número, "max": número }`; se requiere al menos uno y ambos límites son inclusivos.
- `text_length`: `{ "min": entero, "max": entero }`; se requiere al menos uno.
- `expected_type`: `{ "expected_type": "integer|numeric|boolean|date|text|blob" }`.

Todas las reglas aceptan severidad `low`, `medium` o `high`, nombre, descripción, columna opcional según el tipo y `is_active`. Los parámetros se validan antes de persistirse; columnas se resuelven contra el DDL real. Valores se parametrizan, identificadores se citan y las muestras devuelven como máximo cinco referencias rowid (sin devolver los valores de celdas).

### Endpoints de reglas

- `POST /api/quality/datasets/{schema}/{table}/rules`
- `GET /api/quality/datasets/{schema}/{table}/rules?active=true|false`
- `GET` y `PATCH /api/quality/datasets/{schema}/{table}/rules/{rule_id}`
- `POST /api/quality/datasets/{schema}/{table}/rules/{rule_id}/activate`
- `POST /api/quality/datasets/{schema}/{table}/rules/{rule_id}/deactivate`
- `DELETE /api/quality/datasets/{schema}/{table}/rules/{rule_id}`
- `POST /api/quality/datasets/{schema}/{table}/rules/evaluate`
- `GET /api/quality/datasets/{schema}/{table}/rule-evaluations?page=1&page_size=50`
- `GET /api/quality/datasets/{schema}/{table}/rule-evaluations/{execution_id}`
- `GET /api/quality/datasets/{schema}/{table}/rule-evaluations/compare/{baseline_id}/{comparison_id}`
- `GET /api/quality/datasets/{schema}/{table}/rules/{rule_id}/history?page=1&page_size=50`

Una corrida devuelve conteos de reglas totales, aprobadas, fallidas y con error; estado general; resultados por regla con contador, porcentaje, severidad, mensaje y muestras limitadas; y puntuaciones.

### Integración de puntuación

La fórmula automática de Parte 1 sigue siendo `profile_score` y no cambió. La puntuación individual de una regla fallida es `100 - failure_percentage × severity_weight / 3` (low=1, medium=2, high=3); aprobada=100; error=exenta. `rules_score` es el mínimo de las puntuaciones evaluables (peor regla), no un promedio, para evitar que checks duplicados multipliquen la misma penalización. `combined_score` toma el mínimo entre `profile_score` y `rules_score`; si no hay reglas evaluables, devuelve el perfil automático. Esta composición no suma deducciones entre métricas potencialmente solapadas. `score_method` se guarda en cada corrida. La comparación entre corridas diferencia reglas nuevas, retiradas, cambiadas, mejoradas, empeoradas, iguales o no comparables.

## Limitaciones

- Se recorren las filas completas; el perfilado no es aproximado. Detectar duplicados completos puede requerir ordenamiento temporal de SQLite.
- Se limita cada evaluación a 256 columnas.
- Los tipos se infieren desde el almacenamiento SQLite y el tipo descriptivo declarado; no se infiere semántica de negocio.
- Los valores repetidos en una columna pueden ser categorías válidas.
- La evaluación es una instantánea; no se mantiene actualizada automáticamente luego de una carga.
- Las reglas de unicidad de columna y combinación ignoran NULL; define una regla de completitud adicional cuando sea necesario prohibirlos.
- Las regex se ejecutan sobre el dataset completo con procesamiento por lotes; se limita su longitud y se rechazan algunos patrones de riesgo, pero sigue siendo una operación más costosa que una agregación SQL.
