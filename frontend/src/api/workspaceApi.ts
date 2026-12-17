import { api } from "./client";
import type {
  DashboardSummaryResponse,
  DatabaseTreeResponse,
  HealthResponse,
  QueryExecuteResponse,
  QueryHistoryItem,
  QueryHistoryResponse,
  SchemaName,
  TableDetailResponse,
  UploadCSVResponse,
  UploadMode,
} from "../types/api";

export const workspaceApi = {
  getHealth: async (): Promise<HealthResponse> => {
    const { data } = await api.get<HealthResponse>("/health");
    return data;
  },

  uploadCsv: async (
    file: File,
    schemaName: SchemaName,
    tableName: string,
    mode: UploadMode
  ): Promise<UploadCSVResponse> => {
    const form = new FormData();
    form.append("file", file);
    form.append("schema_name", schemaName);
    if (tableName.trim()) form.append("table_name", tableName.trim());
    form.append("mode", mode);
    const { data } = await api.post<UploadCSVResponse>("/upload/csv", form);
    return data;
  },

  getDatabaseTree: async (): Promise<DatabaseTreeResponse> => {
    const { data } = await api.get<DatabaseTreeResponse>("/databases/tree");
    return data;
  },

  getTableDetails: async (schema: string, table: string): Promise<TableDetailResponse> => {
    const { data } = await api.get<TableDetailResponse>(
      `/databases/tables/${encodeURIComponent(schema)}/${encodeURIComponent(table)}`
    );
    return data;
  },

  executeQuery: async (sql: string, limit = 500): Promise<QueryExecuteResponse> => {
    const { data } = await api.post<QueryExecuteResponse>("/query/execute", { sql, limit });
    return data;
  },

  getQueryHistory: async (params?: {
    search?: string;
    status?: string;
    limit?: number;
  }): Promise<QueryHistoryResponse> => {
    const { data } = await api.get<QueryHistoryResponse>("/query/history", { params });
    return data;
  },

  getQueryHistoryById: async (id: number): Promise<QueryHistoryItem> => {
    const { data } = await api.get<QueryHistoryItem>(`/query/history/${id}`);
    return data;
  },

  getDashboardSummary: async (tableName?: string): Promise<DashboardSummaryResponse> => {
    const { data } = await api.get<DashboardSummaryResponse>("/dashboard/summary", {
      params: tableName ? { table_name: tableName } : undefined,
    });
    return data;
  },
};
