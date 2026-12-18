export type SchemaName = "bronze" | "silver" | "gold";
export type UploadMode = "append" | "replace";

// --- Interfaces reales del Backend (docs/API_CONTRACT.md) ---

export interface HealthResponse {
  status: string;
  service: string;
  database: string;
  db_connected: boolean;
  db_path: string;
}

export interface UploadCSVResponse {
  schema_name: SchemaName;
  table_name: string;
  mode: UploadMode;
  rows_inserted: number;
  total_rows: number;
  columns: string[];
}

export interface DatabaseTreeResponse {
  schemas: Record<SchemaName, string[]>;
}

export interface ColumnInfo {
  name: string;
  type: string;
}

export interface TableDetailResponse {
  schema_name: string;
  table_name: string;
  row_count: number;
  columns: ColumnInfo[];
  preview: unknown[][];
}

export interface QueryExecuteResponse {
  id: number;
  query_text: string;
  columns: string[];
  rows: unknown[][];
  row_count: number;
  duration_ms: number;
  status: string;
}

export interface QueryHistoryItem {
  id: number;
  query_text: string;
  status: "Success" | "Failed";
  duration_ms: number;
  rows_returned: number;
  error_message: string | null;
  executed_at: string;
}

export interface QueryHistoryResponse {
  items: QueryHistoryItem[];
}

export interface LabelValueItem {
  label: string;
  value: number;
}

export interface DashboardSummaryResponse {
  total_tables: number;
  total_records: number;
  analyzed_table: string | null;
  total_sales: number | null;
  total_revenue: number | null;
  sales_by_date: LabelValueItem[];
  sales_by_category: LabelValueItem[];
  top_products: LabelValueItem[];
}

// --- Modelos temporales / LocalStorage (pendientes de API en backend) ---

export interface SavedQueryLocal {
  id: string;
  name: string;
  folder: string;
  description: string;
  sql: string;
  updatedAt: string;
  owner: string;
}

export interface ImportHistoryRecord {
  id: string;
  fileName: string;
  date: string;
  schema: SchemaName;
  tableName: string;
  rows: number;
  operation: UploadMode;
  status: "Success" | "Failed";
  source: "api" | "temporal";
  notes?: string;
}

export type WidgetType = "kpi" | "bar" | "line" | "table";

export interface DashboardWidget {
  id: string;
  title: string;
  type: WidgetType;
  description?: string;
  kpiValue?: string;
  kpiSubtitle?: string;
  chartData?: LabelValueItem[];
  tableColumns?: string[];
  tableRows?: unknown[][];
  isTemporal: boolean;
}

export interface CustomDashboard {
  id: string;
  name: string;
  description: string;
  updatedAt: string;
  widgets: DashboardWidget[];
}

export type PipelineStatus = "Success" | "Running" | "Pending" | "Warning";

export interface PipelineDefinition {
  id: string;
  name: string;
  stage: SchemaName;
  source: string;
  target: string;
  schedule: string;
  lastRun: string;
  duration: string;
  status: PipelineStatus;
  description: string;
}

export interface TableCatalogMeta {
  description: string;
  owner: string;
  columns: Record<string, string>;
}

export type CatalogDescriptionsMap = Record<string, TableCatalogMeta>;

export interface GovernanceRole {
  id: string;
  name: string;
  description: string;
  usersCount: number;
  level: "Admin" | "Editor" | "Viewer";
}

export interface GovernanceUser {
  id: string;
  fullName: string;
  email: string;
  role: string;
  status: "Activo" | "Inactivo";
  lastAccess: string;
}

export interface PermissionMatrixItem {
  module: string;
  category: string;
  admin: "Full" | "Read" | "Write" | "None";
  engineer: "Full" | "Read" | "Write" | "None";
  analyst: "Full" | "Read" | "Write" | "None";
  viewer: "Full" | "Read" | "Write" | "None";
}

export interface GeneralSettings {
  workspaceName: string;
  defaultSchema: SchemaName;
  language: "es" | "en";
  numberLocale: "es-PE" | "en-US";
  showMockNotices: boolean;
  compactSidebar: boolean;
  theme: "light" | "dark";
}

export interface ComputeSettings {
  defaultQueryLimit: number;
  defaultWarehouse: string;
  defaultRole: string;
  autoRefreshSeconds: number;
}

// --- Modelos temporales para AI / Agent Studio, ML, Apps y Automations (Preview) ---

export interface AgentDefinition {
  id: string;
  name: string;
  description: string;
  model: string;
  systemPrompt: string;
  tools: string[];
  tables: string[];
  status: "Preview" | "Draft";
  updatedAt: string;
}

export interface McpToolDefinition {
  id: string;
  name: string;
  category: "SQL" | "Catalog" | "ML" | "Visualization";
  description: string;
  paramsSignature: string;
  enabled: boolean;
  requiresBackend: boolean;
}

export interface AiFunctionDefinition {
  name: string;
  signature: string;
  category: string;
  description: string;
  exampleSql: string;
}

export interface MlModelItem {
  id: string;
  name: string;
  type: "User Model" | "Base Model";
  framework: string;
  task: "Regresión" | "Clasificación" | "Series de tiempo" | "Anomalías" | "LLM";
  database: string;
  schema: string;
  version: string;
  metricLabel: string;
  metricValue: string;
  status: "Registered" | "Staging" | "Draft";
  createdAt: string;
  description: string;
}

export interface FeatureItem {
  id: string;
  name: string;
  sourceTable: string;
  dataType: string;
  entity: string;
  description: string;
  updatedAt: string;
}

export interface MlExperimentItem {
  id: string;
  name: string;
  modelName: string;
  algorithm: string;
  accuracyOrScore: number;
  metricName: string;
  durationSec: number;
  status: "Completed" | "Running" | "Draft";
  runAt: string;
}

export interface MlFunctionItem {
  name: string;
  modelRef: string;
  inputSignature: string;
  outputType: string;
  description: string;
}

export interface WorkspaceAppItem {
  id: string;
  name: string;
  type: "Dashboard App" | "Data App" | "Report";
  description: string;
  owner: string;
  status: "Preview" | "Draft";
  updatedAt: string;
}

export interface AutomationRule {
  id: string;
  name: string;
  category: "Dashboard" | "Calidad" | "Rendimiento" | "Alerta";
  schedule: string;
  description: string;
  enabled: boolean;
  lastRun: string;
}

// --- Pestañas de navegación (las categorías del menú lateral) ---

export type TabItem =
  | { id: "home"; type: "home"; title: string }
  | { id: "search"; type: "search"; title: string }
  | { id: "automations"; type: "automations"; title: string }
  | { id: "saved-queries"; type: "saved-queries"; title: string }
  | { id: "dashboards"; type: "dashboards"; title: string }
  | { id: "upload"; type: "upload"; title: string }
  | { id: "import-history"; type: "import-history"; title: string }
  | { id: "pipelines"; type: "pipelines"; title: string }
  | { id: "stage-bronze"; type: "stage-bronze"; title: string }
  | { id: "stage-silver"; type: "stage-silver"; title: string }
  | { id: "stage-gold"; type: "stage-gold"; title: string }
  | { id: "ai-agents"; type: "ai-agents"; title: string }
  | { id: "ai-analyst"; type: "ai-analyst"; title: string }
  | { id: "ai-mcp"; type: "ai-mcp"; title: string }
  | { id: "ai-functions"; type: "ai-functions"; title: string }
  | { id: "ml-models"; type: "ml-models"; title: string }
  | { id: "ml-features"; type: "ml-features"; title: string }
  | { id: "ml-experiments"; type: "ml-experiments"; title: string }
  | { id: "ml-functions"; type: "ml-functions"; title: string }
  | { id: "apps"; type: "apps"; title: string }
  | { id: "history"; type: "history"; title: string }
  | { id: "query-details"; type: "query-details"; title: string; queryId?: number }
  | { id: "activity"; type: "activity"; title: string }
  | { id: "databases"; type: "databases"; title: string }
  | { id: "schemas"; type: "schemas"; title: string }
  | { id: "tables"; type: "tables"; title: string }
  | { id: "data-catalog"; type: "data-catalog"; title: string }
  | { id: "users-roles"; type: "users-roles"; title: string }
  | { id: "permissions"; type: "permissions"; title: string }
  | { id: "compute-settings"; type: "compute-settings"; title: string }
  | { id: "general-settings"; type: "general-settings"; title: string }
  | { id: string; type: "sql"; title: string; sql: string }
  | { id: string; type: "table"; title: string; schema: string; table: string };
