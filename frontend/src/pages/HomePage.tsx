import { useEffect, useState } from "react";
import { BarChart3, Clock, Database, Plus, Upload } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import type { DashboardSummaryResponse, QueryHistoryItem } from "../types/api";

interface HomePageProps {
  onNewSql: () => void;
  onOpenUpload: () => void;
  onOpenDatabases: () => void;
  onOpenDashboards: () => void;
  onReuseQuery: (sql: string, title?: string) => void;
}

export function HomePage({
  onNewSql,
  onOpenUpload,
  onOpenDatabases,
  onOpenDashboards,
  onReuseQuery,
}: HomePageProps) {
  const [summary, setSummary] = useState<DashboardSummaryResponse | null>(null);
  const [recent, setRecent] = useState<QueryHistoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        setLoading(true);
        const [sum, hist] = await Promise.all([
          workspaceApi.getDashboardSummary(),
          workspaceApi.getQueryHistory({ limit: 5 }),
        ]);
        if (!active) return;
        setSummary(sum);
        setRecent(hist.items);
      } catch (err) {
        if (active) setError(getErrorMessage(err));
      } finally {
        if (active) setLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, []);

  return (
    <div className="p-7 max-w-5xl space-y-6">
      <div>
        <h1 className="text-xl font-semibold text-slate-900">TEINOR DATA WORKSPACE</h1>
        <p className="text-sm text-slate-500 mt-1">
          Entorno analítico conectado a FastAPI y SQLite. Carga datos, explora tablas y ejecuta SQL.
        </p>
      </div>

      {error && (
        <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
          {error}
        </div>
      )}

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <div className="border border-slate-200 rounded-lg p-4 bg-white">
          <div className="text-xs text-slate-500">Tablas registradas</div>
          <div className="text-2xl font-semibold mt-1">
            {loading ? "..." : summary?.total_tables ?? 0}
          </div>
        </div>
        <div className="border border-slate-200 rounded-lg p-4 bg-white">
          <div className="text-xs text-slate-500">Registros totales</div>
          <div className="text-2xl font-semibold mt-1">
            {loading ? "..." : (summary?.total_records ?? 0).toLocaleString("es-PE")}
          </div>
        </div>
        <div className="border border-slate-200 rounded-lg p-4 bg-white">
          <div className="text-xs text-slate-500">Tabla analizada</div>
          <div className="text-base font-medium mt-2 truncate text-slate-800">
            {loading ? "..." : summary?.analyzed_table ?? "Sin tablas"}
          </div>
        </div>
        <div className="border border-slate-200 rounded-lg p-4 bg-white">
          <div className="text-xs text-slate-500">Consultas recientes</div>
          <div className="text-2xl font-semibold mt-1">{loading ? "..." : recent.length}</div>
        </div>
      </div>

      <div className="flex flex-wrap gap-2.5">
        <button
          type="button"
          onClick={onNewSql}
          className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-sm font-medium inline-flex items-center gap-2"
        >
          <Plus size={16} /> Nueva consulta SQL
        </button>
        <button
          type="button"
          onClick={onOpenUpload}
          className="px-3.5 py-2 rounded-md border border-slate-200 hover:bg-slate-50 text-sm inline-flex items-center gap-2"
        >
          <Upload size={16} /> Cargar CSV
        </button>
        <button
          type="button"
          onClick={onOpenDatabases}
          className="px-3.5 py-2 rounded-md border border-slate-200 hover:bg-slate-50 text-sm inline-flex items-center gap-2"
        >
          <Database size={16} /> Explorar Databases
        </button>
        <button
          type="button"
          onClick={onOpenDashboards}
          className="px-3.5 py-2 rounded-md border border-slate-200 hover:bg-slate-50 text-sm inline-flex items-center gap-2"
        >
          <BarChart3 size={16} /> Ver Dashboards
        </button>
      </div>

      <div className="border border-slate-200 rounded-lg overflow-hidden bg-white">
        <div className="px-4 py-2.5 border-b border-slate-200 bg-slate-50 flex items-center gap-2 text-sm font-medium text-slate-700">
          <Clock size={15} /> Actividad reciente (Query History)
        </div>
        {recent.length === 0 ? (
          <div className="p-4 text-sm text-slate-500">
            Aún no hay consultas ejecutadas.
          </div>
        ) : (
          <div className="divide-y divide-slate-100">
            {recent.map((item) => (
              <button
                key={item.id}
                type="button"
                onClick={() => onReuseQuery(item.query_text, `Query #${item.id}.sql`)}
                className="w-full px-4 py-2.5 flex items-center justify-between gap-4 hover:bg-slate-50 text-left text-sm"
              >
                <span className="font-mono text-xs text-slate-700 truncate">
                  {item.query_text}
                </span>
                <span className="flex items-center gap-3 shrink-0 text-xs">
                  <span
                    className={`px-2 py-0.5 rounded-full ${
                      item.status === "Success"
                        ? "bg-green-100 text-green-800"
                        : "bg-red-100 text-red-800"
                    }`}
                  >
                    {item.status}
                  </span>
                  <span className="text-slate-400">{item.executed_at}</span>
                </span>
              </button>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
