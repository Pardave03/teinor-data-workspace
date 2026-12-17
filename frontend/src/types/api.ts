export type SchemaName = "bronze" | "silver" | "gold";
export type UploadMode = "append" | "replace";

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

export type TabItem =
  | { id: "home"; type: "home"; title: string }
  | { id: "history"; type: "history"; title: string }
  | { id: "upload"; type: "upload"; title: string }
  | { id: "dashboards"; type: "dashboards"; title: string }
  | { id: string; type: "sql"; title: string; sql: string }
  | { id: string; type: "table"; title: string; schema: string; table: string };
