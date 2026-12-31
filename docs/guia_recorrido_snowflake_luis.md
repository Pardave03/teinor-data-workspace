# Guía Rápida de Recorrido en Snowflake + Entrega de Diagrama (Harold)

Esta guía cubre exactamente lo que pide el documento del equipo en las secciones **8, 9 y 10** para tu entrega individual.

---

## Parte 1: Completar el recorrido real en tu cuenta de práctica de Snowflake

> En la captura anterior solo se abrió `ventas_diciembre.csv` como texto en Workspaces. Para completar la evidencia, haz estos 6 pasos en **Snowsight** (`app.snowflake.com`):

1. **Crear Database y Schema (si no existen):**
   - Menú izquierdo → **Catalog → Databases** → clic en **`+ Database`** → crea `TEINOR_DB`.
   - Dentro de `TEINOR_DB`, crea el esquema `BRONZE` (y opcionalmente `SILVER` y `GOLD`).
2. **Cargar el CSV a una tabla real (*Load data into a Table*):**
   - Menú izquierdo → **Ingestion → Add Data → Load data into a Table**.
   - Selecciona tu archivo `ventas_diciembre.csv`.
   - Elige destino: Database `TEINOR_DB` → Schema `BRONZE` → **Create new table** → nombre `VENTAS_DICIEMBRE`.
   - Clic en **Next** → verifica tipos de columnas y encabezados (`Skip first line = 1`) → clic en **Load**.
   - *(Toma 1 captura del mensaje de carga exitosa con cantidad de filas cargadas).*
3. **Verificar la tabla en el explorador (*Catalog → Explorer*):**
   - Abre `TEINOR_DB → BRONZE → Tables → VENTAS_DICIEMBRE`.
   - Revisa las pestañas **Columns** y **Data Preview**.
   - *(Toma 1 captura de la tabla con sus columnas y preview).*
4. **Abrir un archivo SQL en Workspaces:**
   - Menú izquierdo → **Workspaces** → **`+ Create` → `SQL file`** (o `+ Add new`).
5. **Seleccionar el contexto arriba del editor SQL:**
   - Selecciona **Role:** `ACCOUNTADMIN`, **Warehouse:** `COMPUTE_WH`, **Database:** `TEINOR_DB`, **Schema:** `BRONZE`.
6. **Ejecutar la consulta y revisar resultados:**
   ```sql
   SELECT * FROM VENTAS_DICIEMBRE LIMIT 20;
   ```
   - Verifica la tabla de resultados abajo y revisa **Monitoring → Query History** para confirmar que quedó registrada.
   - *(Toma 1 captura del editor SQL con el contexto seleccionado y la tabla de resultados abajo).*

---

## Parte 2: Cómo abrir y exportar tu diagrama `.drawio`

Ya tienes listo tu diagrama editable en:
`c:\Users\thelu\OneDrive\Escritorio\Desboard teinor\diagrama_flujo_harold_teinor.drawio`

1. Abre [https://app.diagrams.net/](https://app.diagrams.net/) (o draw.io Desktop).
2. Haz clic en **Archivo → Abrir desde → Dispositivo** y selecciona `diagrama_flujo_harold_teinor.drawio`.
3. Revisa que todo esté a tu gusto (puedes mover cajas o editar textos libremente).
4. Exporta la versión final para entregar al equipo:
   - **Archivo → Exportar como → PNG** (o **PDF**).
5. Entrega ambos archivos: el **`.drawio` editable** y el **`.png` / `.pdf`**.
