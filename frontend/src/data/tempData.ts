import type {
  AgentDefinition,
  AiFunctionDefinition,
  AutomationRule,
  CatalogDescriptionsMap,
  ComputeSettings,
  CustomDashboard,
  FeatureItem,
  GeneralSettings,
  GovernanceRole,
  GovernanceUser,
  ImportHistoryRecord,
  McpToolDefinition,
  MlExperimentItem,
  MlFunctionItem,
  MlModelItem,
  PermissionMatrixItem,
  PipelineDefinition,
  SavedQueryLocal,
  WorkspaceAppItem,
} from "../types/api";

/**
 * NOTA IMPORTANTE:
 * Los datos de este archivo son TEMPORALES / de vista previa en frontend
 * para módulos que aún no cuentan con endpoints en el backend FastAPI.
 * Todos los módulos muestran un aviso claro cuando usan datos temporales.
 */

export const STORAGE_KEYS = {
  savedQueries: "teinor_fe_saved_queries_v1",
  importHistory: "teinor_fe_import_history_v1",
  dashboards: "teinor_fe_custom_dashboards_v1",
  catalogDescriptions: "teinor_fe_catalog_descriptions_v1",
  generalSettings: "teinor_fe_general_settings_v1",
  computeSettings: "teinor_fe_compute_settings_v1",
  agents: "teinor_fe_agents_v1",
  mcpTools: "teinor_fe_mcp_tools_v1",
  mlModels: "teinor_fe_ml_models_v1",
  workspaceApps: "teinor_fe_apps_v1",
  automations: "teinor_fe_automations_v1",
} as const;

export function loadLocal<T>(key: string, fallback: T): T {
  try {
    const raw = window.localStorage.getItem(key);
    if (!raw) return fallback;
    return JSON.parse(raw) as T;
  } catch {
    return fallback;
  }
}

export function saveLocal<T>(key: string, value: T): void {
  try {
    window.localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Ignorar errores de cuota o modo incógnito
  }
}

export function clearAllTempLocalData(): void {
  Object.values(STORAGE_KEYS).forEach((k) => {
    try {
      window.localStorage.removeItem(k);
    } catch {
      // noop
    }
  });
}

export const DEFAULT_SAVED_QUERIES: SavedQueryLocal[] = [
  {
    id: "sq-1",
    name: "ventas_resumen_producto.sql",
    folder: "Ventas",
    description: "Agrupa unidades vendidas e ingresos estimados por producto.",
    sql: "SELECT producto, SUM(cantidad) AS total_unidades\nFROM ventas\nGROUP BY producto\nORDER BY total_unidades DESC\nLIMIT 20;",
    updatedAt: "2026-12-18 09:15",
    owner: "Usuario local",
  },
  {
    id: "sq-2",
    name: "exploracion_general_tabla.sql",
    folder: "Exploración",
    description: "Consulta rápida para revisar las primeras 50 filas de una tabla.",
    sql: "SELECT *\nFROM ventas\nLIMIT 50;",
    updatedAt: "2026-12-17 16:40",
    owner: "Usuario local",
  },
  {
    id: "sq-3",
    name: "conteo_por_categoria.sql",
    folder: "KPIs",
    description: "Conteo de registros por categoría para alimentar gráficos de barras.",
    sql: "SELECT categoria, COUNT(*) AS registros\nFROM ventas\nGROUP BY categoria\nORDER BY registros DESC;",
    updatedAt: "2026-12-17 11:20",
    owner: "Usuario local",
  },
];

export const DEFAULT_IMPORT_HISTORY: ImportHistoryRecord[] = [
  {
    id: "imp-temp-1",
    fileName: "ventas_diciembre.csv",
    date: "2026-12-16 10:25",
    schema: "bronze",
    tableName: "ventas",
    rows: 120,
    operation: "replace",
    status: "Success",
    source: "temporal",
    notes: "Registro temporal de ejemplo (pendiente de endpoint /api/upload/history).",
  },
  {
    id: "imp-temp-2",
    fileName: "ventas_actualizacion.csv",
    date: "2026-12-17 14:10",
    schema: "bronze",
    tableName: "ventas",
    rows: 35,
    operation: "append",
    status: "Success",
    source: "temporal",
    notes: "Registro temporal de ejemplo.",
  },
  {
    id: "imp-temp-3",
    fileName: "clientes_base.csv",
    date: "2026-12-17 17:05",
    schema: "silver",
    tableName: "clientes",
    rows: 48,
    operation: "replace",
    status: "Success",
    source: "temporal",
    notes: "Registro temporal de ejemplo.",
  },
];

export const DEFAULT_DASHBOARDS: CustomDashboard[] = [
  {
    id: "dash-ops",
    name: "Resumen Operativo (Temporal)",
    description: "Tablero de ejemplo con tarjetas KPI, gráficos Recharts y tabla. Pendiente de persistencia en backend.",
    updatedAt: "2026-12-18 09:30",
    widgets: [
      {
        id: "w-1",
        title: "Ventas mensuales (Demo)",
        type: "bar",
        description: "Comparativa de ingresos referenciales.",
        chartData: [
          { label: "Sep", value: 4200 },
          { label: "Oct", value: 5850 },
          { label: "Nov", value: 6420 },
          { label: "Dic", value: 7910 },
        ],
        isTemporal: true,
      },
      {
        id: "w-2",
        title: "Tendencia semanal (Demo)",
        type: "line",
        description: "Evolución de registros procesados.",
        chartData: [
          { label: "Sem 1", value: 110 },
          { label: "Sem 2", value: 165 },
          { label: "Sem 3", value: 142 },
          { label: "Sem 4", value: 215 },
        ],
        isTemporal: true,
      },
      {
        id: "w-3",
        title: "Top categorías (Demo)",
        type: "table",
        tableColumns: ["Categoría", "Registros", "Participación"],
        tableRows: [
          ["Retail", 142, "44%"],
          ["Mayorista", 110, "34%"],
          ["Online", 71, "22%"],
        ],
        isTemporal: true,
      },
      {
        id: "w-4",
        title: "Meta de calidad (Demo)",
        type: "kpi",
        kpiValue: "96.4%",
        kpiSubtitle: "Filas sin valores nulos críticos",
        isTemporal: true,
      },
    ],
  },
];

export const DEFAULT_PIPELINES: PipelineDefinition[] = [
  {
    id: "pipe-1",
    name: "ingest_csv_to_bronze",
    stage: "bronze",
    source: "Archivo CSV (Upload Data)",
    target: "bronze.*",
    schedule: "Manual / On upload",
    lastRun: "2026-12-18 09:00",
    duration: "1.2 s",
    status: "Success",
    description: "Carga inicial de archivos CSV en la capa Bronze respetando el modo Append o Replace.",
  },
  {
    id: "pipe-2",
    name: "clean_bronze_to_silver",
    stage: "silver",
    source: "bronze.*",
    target: "silver.*",
    schedule: "Diario 06:00 (pendiente)",
    lastRun: "—",
    duration: "—",
    status: "Pending",
    description: "Limpieza, tipado de fechas/números y eliminación de duplicados (pendiente de backend).",
  },
  {
    id: "pipe-3",
    name: "aggregate_silver_to_gold",
    stage: "gold",
    source: "silver.*",
    target: "gold.*",
    schedule: "Después de Silver (pendiente)",
    lastRun: "—",
    duration: "—",
    status: "Pending",
    description: "Agregaciones analíticas listas para Dashboards y reportes de negocio (pendiente de backend).",
  },
];

export const DEFAULT_CATALOG_DESCRIPTIONS: CatalogDescriptionsMap = {};

export const DEFAULT_ROLES: GovernanceRole[] = [
  {
    id: "role-admin",
    name: "ACCOUNTADMIN",
    description: "Acceso completo a catálogos, configuración, usuarios y permisos.",
    usersCount: 1,
    level: "Admin",
  },
  {
    id: "role-de",
    name: "DATA_ENGINEER",
    description: "Carga CSV, administración de esquemas, pipelines y consultas SQL.",
    usersCount: 2,
    level: "Editor",
  },
  {
    id: "role-analyst",
    name: "BI_ANALYST",
    description: "Consultas SQL de solo lectura, Saved Queries y Dashboards.",
    usersCount: 2,
    level: "Editor",
  },
  {
    id: "role-viewer",
    name: "VIEWER",
    description: "Visualización de Dashboards y catálogo sin edición.",
    usersCount: 1,
    level: "Viewer",
  },
];

export const DEFAULT_USERS: GovernanceUser[] = [
  {
    id: "u-1",
    fullName: "Administrador Local",
    email: "admin@teinor.local",
    role: "ACCOUNTADMIN",
    status: "Activo",
    lastAccess: "2026-12-18 10:00",
  },
  {
    id: "u-2",
    fullName: "Luis (Frontend)",
    email: "luis@teinor.local",
    role: "DATA_ENGINEER",
    status: "Activo",
    lastAccess: "2026-12-18 09:45",
  },
  {
    id: "u-3",
    fullName: "Ricardo (Backend)",
    email: "ricardo@teinor.local",
    role: "DATA_ENGINEER",
    status: "Activo",
    lastAccess: "2026-12-18 09:30",
  },
  {
    id: "u-4",
    fullName: "Analista BI",
    email: "bi@teinor.local",
    role: "BI_ANALYST",
    status: "Activo",
    lastAccess: "2026-12-17 18:15",
  },
  {
    id: "u-5",
    fullName: "Invitado Lectura",
    email: "viewer@teinor.local",
    role: "VIEWER",
    status: "Inactivo",
    lastAccess: "2026-12-15 11:20",
  },
];

export const DEFAULT_PERMISSIONS: PermissionMatrixItem[] = [
  { module: "Home & Dashboards", category: "PROJECTS", admin: "Full", engineer: "Write", analyst: "Write", viewer: "Read" },
  { module: "Worksheets (SQL Read)", category: "PROJECTS", admin: "Full", engineer: "Write", analyst: "Read", viewer: "None" },
  { module: "Saved Queries", category: "PROJECTS", admin: "Full", engineer: "Full", analyst: "Write", viewer: "Read" },
  { module: "Upload Data (CSV)", category: "INGESTION", admin: "Full", engineer: "Write", analyst: "None", viewer: "None" },
  { module: "Pipelines (Bronze/Silver/Gold)", category: "TRANSFORMATION", admin: "Full", engineer: "Write", analyst: "Read", viewer: "None" },
  { module: "Query History & Monitoring", category: "MONITORING", admin: "Full", engineer: "Read", analyst: "Read", viewer: "None" },
  { module: "Horizon Catalog", category: "HORIZON CATALOG", admin: "Full", engineer: "Write", analyst: "Read", viewer: "Read" },
  { module: "Users, Roles & Permissions", category: "GOVERNANCE & SECURITY", admin: "Full", engineer: "Read", analyst: "None", viewer: "None" },
  { module: "Compute & General Settings", category: "MANAGE", admin: "Full", engineer: "Read", analyst: "None", viewer: "None" },
];

export const DEFAULT_GENERAL_SETTINGS: GeneralSettings = {
  workspaceName: "TEINOR DATA WORKSPACE",
  defaultSchema: "bronze",
  language: "es",
  numberLocale: "es-PE",
  showMockNotices: true,
  compactSidebar: false,
  theme: "light",
};

export const DEFAULT_COMPUTE_SETTINGS: ComputeSettings = {
  defaultQueryLimit: 500,
  defaultWarehouse: "COMPUTE_WH",
  defaultRole: "DATA_ENGINEER",
  autoRefreshSeconds: 0,
};

export const DEFAULT_AGENTS: AgentDefinition[] = [
  {
    id: "ag-ventas",
    name: "Analista de Ventas",
    description: "Responde preguntas de ventas, categorías y productos generando SQL de solo lectura.",
    model: "Gemini / Qwen (por conectar)",
    systemPrompt: "Eres un analista de datos de TEINOR. Usa las herramientas de catálogo y SQL de solo lectura para responder con cifras verificables.",
    tools: ["listar_tablas", "inspeccionar_esquema", "ejecutar_sql_lectura"],
    tables: ["bronze.ventas"],
    status: "Preview",
    updatedAt: "2026-12-18 10:30",
  },
  {
    id: "ag-calidad",
    name: "Auditor de Calidad de Datos",
    description: "Revisa nulos, duplicados y conteo de filas después de cada carga CSV.",
    model: "Gemini / Qwen (por conectar)",
    systemPrompt: "Analiza la calidad de las tablas recién importadas e informa anomalías o columnas incompletas.",
    tools: ["listar_tablas", "inspeccionar_esquema", "detectar_duplicados"],
    tables: ["bronze.ventas", "silver.clientes"],
    status: "Draft",
    updatedAt: "2026-12-18 09:10",
  },
];

export const DEFAULT_MCP_TOOLS: McpToolDefinition[] = [
  {
    id: "tool-list-tables",
    name: "listar_tablas",
    category: "Catalog",
    description: "Lista los esquemas (bronze, silver, gold) y tablas disponibles.",
    paramsSignature: "() -> { schemas: Record<string, string[]> }",
    enabled: true,
    requiresBackend: false,
  },
  {
    id: "tool-inspect-schema",
    name: "inspeccionar_esquema",
    category: "Catalog",
    description: "Obtiene columnas, tipos y muestra de una tabla específica.",
    paramsSignature: "(schema: string, table: string) -> TableDetail",
    enabled: true,
    requiresBackend: false,
  },
  {
    id: "tool-exec-sql",
    name: "ejecutar_sql_lectura",
    category: "SQL",
    description: "Ejecuta una consulta SELECT/WITH segura en modo solo lectura.",
    paramsSignature: "(sql: string, limit?: number) -> QueryResult",
    enabled: true,
    requiresBackend: false,
  },
  {
    id: "tool-invoke-ml",
    name: "invocar_modelo_ml",
    category: "ML",
    description: "Ejecuta inferencia contra un modelo registrado en Machine Learning → Models.",
    paramsSignature: "(model_name: string, input: Record<string, any>) -> Prediction",
    enabled: false,
    requiresBackend: true,
  },
  {
    id: "tool-dup-check",
    name: "detectar_duplicados",
    category: "SQL",
    description: "Escanea una tabla buscando filas duplicadas o claves repetidas.",
    paramsSignature: "(table: string, key_cols: string[]) -> QualityReport",
    enabled: false,
    requiresBackend: true,
  },
  {
    id: "tool-create-chart",
    name: "generar_grafico",
    category: "Visualization",
    description: "Construye una tarjeta Recharts a partir de un resultado tabular.",
    paramsSignature: "(title: string, type: 'bar'|'line', data: any[]) -> Widget",
    enabled: true,
    requiresBackend: false,
  },
];

export const DEFAULT_AI_FUNCTIONS: AiFunctionDefinition[] = [
  {
    name: "AI_SUMMARIZE",
    signature: "AI_SUMMARIZE(texto)",
    category: "Resumen",
    description: "Genera un resumen corto de observaciones, comentarios o notas de clientes.",
    exampleSql: "SELECT pedido_id, AI_SUMMARIZE(observacion) AS resumen\nFROM ventas\nLIMIT 10;",
  },
  {
    name: "AI_CLASSIFY",
    signature: "AI_CLASSIFY(texto, ['Categoria A', 'Categoria B'])",
    category: "Clasificación",
    description: "Clasifica automáticamente registros de texto en categorías de negocio.",
    exampleSql: "SELECT producto, AI_CLASSIFY(descripcion, ['Ferreteria', 'Pintura', 'Acero']) AS familia\nFROM ventas\nLIMIT 10;",
  },
  {
    name: "AI_SENTIMENT",
    signature: "AI_SENTIMENT(texto)",
    category: "Sentimiento",
    description: "Evalúa si un comentario o reclamo es positivo, neutral o negativo.",
    exampleSql: "SELECT cliente, AI_SENTIMENT(comentario) AS sentimiento\nFROM feedback\nLIMIT 10;",
  },
  {
    name: "AI_FORECAST",
    signature: "AI_FORECAST(tabla, columna_fecha, columna_valor, dias)",
    category: "Predicción",
    description: "Proyecta series temporales usando un modelo ML de pronóstico.",
    exampleSql: "SELECT * FROM AI_FORECAST('ventas', 'fecha', 'monto', 30);",
  },
];

export const DEFAULT_ML_MODELS: MlModelItem[] = [
  {
    id: "ml-qwen-local",
    name: "QWEN3-BASE (Referencia LLM)",
    type: "Base Model",
    framework: "Ollama / vLLM (Futuro)",
    task: "LLM",
    database: "TEINOR",
    schema: "MODELS",
    version: "v1.0",
    metricLabel: "Estado",
    metricValue: "No conectado",
    status: "Draft",
    createdAt: "2026-12-18",
    description: "Referencia de modelo de lenguaje local para impulsar Agent Studio en un servidor con GPU.",
  },
  {
    id: "ml-sales-forecast",
    name: "ventas_forecast_xgb",
    type: "User Model",
    framework: "XGBoost / scikit-learn",
    task: "Series de tiempo",
    database: "teinor.db",
    schema: "gold",
    version: "v0.1",
    metricLabel: "MAPE (demo)",
    metricValue: "8.4%",
    status: "Staging",
    createdAt: "2026-12-17",
    description: "Pronóstico mensual de ventas por categoría (metadatos temporales de ejemplo).",
  },
  {
    id: "ml-stock-anomaly",
    name: "stock_anomaly_iforest",
    type: "User Model",
    framework: "scikit-learn",
    task: "Anomalías",
    database: "teinor.db",
    schema: "silver",
    version: "v0.1",
    metricLabel: "F1 (demo)",
    metricValue: "0.91",
    status: "Registered",
    createdAt: "2026-12-16",
    description: "Detección de movimientos atípicos en cantidades o precios (pendiente de entrenamiento real).",
  },
];

export const DEFAULT_ML_FEATURES: FeatureItem[] = [
  {
    id: "feat-1",
    name: "ticket_promedio_30d",
    sourceTable: "gold.ventas",
    dataType: "REAL",
    entity: "cliente_id",
    description: "Promedio de compra por cliente en los últimos 30 días.",
    updatedAt: "2026-12-18",
  },
  {
    id: "feat-2",
    name: "frecuencia_compra_mensual",
    sourceTable: "gold.ventas",
    dataType: "INTEGER",
    entity: "cliente_id",
    description: "Cantidad de pedidos emitidos por cliente en el mes.",
    updatedAt: "2026-12-17",
  },
  {
    id: "feat-3",
    name: "variacion_precio_7d",
    sourceTable: "silver.ventas",
    dataType: "REAL",
    entity: "producto",
    description: "Diferencia porcentual de precio respecto a la semana previa.",
    updatedAt: "2026-12-16",
  },
];

export const DEFAULT_ML_EXPERIMENTS: MlExperimentItem[] = [
  {
    id: "exp-1",
    name: "run_xgb_baseline",
    modelName: "ventas_forecast_xgb",
    algorithm: "XGBoostRegressor",
    accuracyOrScore: 0.89,
    metricName: "R² (demo)",
    durationSec: 12.4,
    status: "Completed",
    runAt: "2026-12-17 15:20",
  },
  {
    id: "exp-2",
    name: "run_rf_tuning",
    modelName: "ventas_forecast_xgb",
    algorithm: "RandomForestRegressor",
    accuracyOrScore: 0.84,
    metricName: "R² (demo)",
    durationSec: 9.1,
    status: "Completed",
    runAt: "2026-12-17 14:40",
  },
  {
    id: "exp-3",
    name: "run_iforest_v1",
    modelName: "stock_anomaly_iforest",
    algorithm: "IsolationForest",
    accuracyOrScore: 0.91,
    metricName: "F1 (demo)",
    durationSec: 4.6,
    status: "Completed",
    runAt: "2026-12-16 18:05",
  },
];

export const DEFAULT_ML_FUNCTIONS: MlFunctionItem[] = [
  {
    name: "PREDICT_VENTAS",
    modelRef: "ventas_forecast_xgb@v0.1",
    inputSignature: "(categoria TEXT, mes INTEGER, precio_prom REAL)",
    outputType: "REAL",
    description: "Devuelve el ingreso estimado para la combinación indicada.",
  },
  {
    name: "IS_ANOMALY_STOCK",
    modelRef: "stock_anomaly_iforest@v0.1",
    inputSignature: "(material TEXT, cantidad REAL, monto REAL)",
    outputType: "BOOLEAN",
    description: "Marca movimientos fuera de rango histórico.",
  },
];

export const DEFAULT_WORKSPACE_APPS: WorkspaceAppItem[] = [
  {
    id: "app-1",
    name: "Monitor Ejecutivo de Ventas",
    type: "Dashboard App",
    description: "Aplicación interna para seguimiento de KPIs comerciales y carga semanal.",
    owner: "BI Team",
    status: "Preview",
    updatedAt: "2026-12-18",
  },
  {
    id: "app-2",
    name: "Validador de CSV SAP",
    type: "Data App",
    description: "Herramienta planeada para revisar encabezados y tipos antes de importar a Bronze.",
    owner: "Data Engineering",
    status: "Draft",
    updatedAt: "2026-12-17",
  },
];

export const AUTOMATION_TEMPLATES: Omit<AutomationRule, "id" | "enabled" | "lastRun">[] = [
  {
    name: "HTML Dashboard from Live Data",
    category: "Dashboard",
    schedule: "Todos los días · 08:00",
    description: "Genera un resumen visual con las últimas consultas ejecutadas en el workspace.",
  },
  {
    name: "Row Count Anomaly Detection",
    category: "Calidad",
    schedule: "Todos los días · 08:00",
    description: "Compara el conteo actual de filas contra el promedio histórico para alertar caídas o picos.",
  },
  {
    name: "Duplicate & Uniqueness Check",
    category: "Calidad",
    schedule: "Después de cada carga CSV",
    description: "Escanea tablas clave buscando filas duplicadas o violaciones de unicidad.",
  },
  {
    name: "Daily Query Performance Review",
    category: "Rendimiento",
    schedule: "Todos los días · 08:00",
    description: "Resume las consultas lentas y fallidas de las últimas 24 horas en Query History.",
  },
  {
    name: "Pipeline Failure Alert",
    category: "Alerta",
    schedule: "En tiempo real",
    description: "Notifica inmediatamente si algún paso Bronze → Silver → Gold falla.",
  },
  {
    name: "Morning Brief (TEINOR)",
    category: "Dashboard",
    schedule: "Todos los días · 08:00",
    description: "Resumen matutino de tablas nuevas, importaciones y estado de los modelos.",
  },
];

export const DEFAULT_AUTOMATIONS: AutomationRule[] = [
  {
    id: "auto-1",
    name: "Duplicate & Uniqueness Check",
    category: "Calidad",
    schedule: "Después de cada carga CSV",
    description: "Revisión referencial de duplicados en tablas recién cargadas a Bronze.",
    enabled: false,
    lastRun: "—",
  },
];
