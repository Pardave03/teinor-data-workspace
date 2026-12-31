# Flujo individual: ingestión, módulos complementarios y monitoreo

```mermaid
flowchart TD
    A[Seleccionar archivo CSV] --> B[Validar extensión, cabeceras y contenido]
    B -->|Válido| C[Elegir esquema Bronze / Silver / Gold]
    B -->|Inválido| X[Mostrar error y solicitar corrección]
    C --> D[Importar CSV a SQLite]
    D --> E[Registrar Import History]
    D --> F[Actualizar Data Catalog]
    F --> G[Tabla disponible en Databases]
    G --> H[Consultar desde SQL Editor]
    H --> I[Guardar consulta en Saved Queries]
    H --> J[Registrar Query History y Activity]
    G --> K[Crear y ejecutar Pipeline]
    K --> L[Transformar Bronze → Silver → Gold]
    L --> M[Actualizar Lineage y catálogo]
    M --> N[Usar datos en Dashboards]
```

## Qué ocurre en cada etapa
1. **Upload Data:** el frontend lee el CSV para mostrar una vista previa; el backend valida el archivo y lo importa.
2. **Import History:** se registra el archivo, esquema, tabla, filas insertadas, modo, estado, rol y fecha.
3. **Data Catalog:** la tabla importada aparece en el catálogo; se pueden guardar descripción y propietario.
4. **SQL Editor / Saved Queries:** las tablas pueden consultarse y las consultas útiles pueden guardarse para reutilizarlas.
5. **Pipelines:** un pipeline ejecuta una consulta `SELECT` o `WITH` y materializa el resultado en su tabla destino.
6. **Monitoring:** Query History conserva ejecuciones SQL; Activity registra operaciones del workspace; cada consulta tiene vista de detalles.
7. **Dashboards:** los datos registrados en las tablas se utilizan para generar indicadores y gráficos.

> Nota: las capas Bronze, Silver y Gold se representan como esquemas lógicos dentro de SQLite; no son bases de datos Snowflake reales.
