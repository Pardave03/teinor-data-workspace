import { useEffect, useState } from "react";
import { Play } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { DataTable } from "../components/DataTable";
import type { TableDetailResponse } from "../types/api";

interface TableExplorerPageProps {
  schema: string;
  table: string;
  onOpenInSql: (sql: string, title: string) => void;
}

export function TableExplorerPage({ schema, table, onOpenInSql }: TableExplorerPageProps) {
  const [data, setData] = useState<TableDetailResponse | null>(null);
  const [tab, setTab] = useState<"columns" | "preview">("columns");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        setLoading(true);
        setError(null);
        const res = await workspaceApi.getTableDetails(schema, table);
        if (active) setData(res);
      } catch (err) {
        if (active) setError(getErrorMessage(err));
      } finally {
        if (active) setLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, [schema, table]);

  if (loading) return <div className="p-6 text-sm text-slate-500">Cargando tabla...</div>;
  if (error) return <div className="p-6 text-sm text-red-600">{error}</div>;
  if (!data) return null;

  return (
    <div className="p-7 max-w-6xl space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-slate-900">{data.table_name}</h2>
          <p className="text-xs text-slate-500 mt-0.5">
            Esquema: <span className="font-medium">{data.schema_name}</span> ·{" "}
            {data.row_count.toLocaleString("es-PE")} registros
          </p>
        </div>
        <button
          type="button"
          onClick={() =>
            onOpenInSql(
              `SELECT *\nFROM ${data.table_name}\nLIMIT 100;`,
              `${data.table_name}.sql`
            )
          }
          className="px-3.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
        >
          <Play size={14} /> Abrir en SQL Editor
        </button>
      </div>

      <div className="border-b border-slate-200 flex gap-4">
        <button
          type="button"
          onClick={() => setTab("columns")}
          className={`pb-2 text-sm border-b-2 ${
            tab === "columns"
              ? "border-brand text-brand font-medium"
              : "border-transparent text-slate-500"
          }`}
        >
          Columnas ({data.columns.length})
        </button>
        <button
          type="button"
          onClick={() => setTab("preview")}
          className={`pb-2 text-sm border-b-2 ${
            tab === "preview"
              ? "border-brand text-brand font-medium"
              : "border-transparent text-slate-500"
          }`}
        >
          Vista previa (máx. 100)
        </button>
      </div>

      {tab === "columns" ? (
        <DataTable
          columns={["Columna", "Tipo"]}
          rows={data.columns.map((c) => [c.name, c.type])}
        />
      ) : (
        <DataTable
          columns={data.columns.map((c) => c.name)}
          rows={data.preview}
        />
      )}
    </div>
  );
}
