import type {
  CatalogDescriptionsMap,
  ComputeSettings,
  CustomDashboard,
  GeneralSettings,
  GovernanceRole,
  GovernanceUser,
  ImportHistoryRecord,
  PermissionMatrixItem,
  PipelineDefinition,
  SavedQueryLocal,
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
};

export const DEFAULT_COMPUTE_SETTINGS: ComputeSettings = {
  defaultQueryLimit: 500,
  defaultWarehouse: "COMPUTE_WH",
  defaultRole: "DATA_ENGINEER",
  autoRefreshSeconds: 0,
};
