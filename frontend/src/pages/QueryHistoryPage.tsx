import { useCallback, useEffect, useState } from "react";
import { RefreshCw, RotateCcw } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import type { QueryHistoryItem } from "../types/api";

interface QueryHistoryPageProps {
  onReuseQuery: (sql: string, title?: string) => void;
  onViewDetails?: (id: number) => void;
}

export function QueryHistoryPage({ onReuseQuery, onViewDetails }: QueryHistoryPageProps) {
  const [items, setItems] = useState<QueryHistoryItem[]>([]);
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadHistory = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      const res = await workspaceApi.getQueryHistory({
        search: search || undefined,
        status: status || undefined,
        limit: 100,
      });
      setItems(res.items);
    } catch (err) {
      setError(getErrorMessage(err));
    } finally {
      setLoading(false);
    }
  }, [search, status]);

  useEffect(() => {
    loadHistory();
  }, [loadHistory]);

  return (
    <div className="p-7 max-w-6xl space-y-4">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-xl font-semibold text-slate-900">Query History</h2>
          <p className="text-xs text-slate-500 mt-0.5">
            Historial persistente de consultas ejecutadas en SQLite.
          </p>
        </div>
        <button
          type="button"
          onClick={loadHistory}
          className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
        >
          <RefreshCw size={14} className={loading ? "animate-spin" : ""} /> Actualizar
        </button>
      </div>

      <div className="flex flex-wrap gap-3">
        <input
          type="text"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Buscar en consulta SQL..."
          className="px-3 py-1.5 border border-slate-200 rounded-md text-sm w-64"
        />
        <select
          value={status}
          onChange={(e) => setStatus(e.target.value)}
          className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
        >
          <option value="">Todos los estados</option>
          <option value="Success">Success</option>
          <option value="Failed">Failed</option>
        </select>
      </div>

      {error && (
        <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
          {error}
        </div>
      )}

      <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
        <table className="w-full text-left border-collapse text-sm">
          <thead className="bg-slate-50 border-b border-slate-200">
            <tr>
              <th className="px-3.5 py-2 font-medium text-slate-600">ID</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Consulta SQL</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Estado</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Duración</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Filas</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Fecha</th>
              <th className="px-3.5 py-2 font-medium text-slate-600"></th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {items.length === 0 ? (
              <tr>
                <td colSpan={7} className="px-4 py-6 text-slate-500 text-center">
                  {loading ? "Cargando historial..." : "No hay consultas registradas."}
                </td>
              </tr>
            ) : (
              items.map((item) => (
                <tr key={item.id} className="hover:bg-slate-50">
                  <td className="px-3.5 py-2 text-slate-500">#{item.id}</td>
                  <td className="px-3.5 py-2 font-mono text-xs max-w-md truncate" title={item.query_text}>
                    {item.query_text}
                  </td>
                  <td className="px-3.5 py-2">
                    <span
                      className={`px-2 py-0.5 rounded-full text-xs ${
                        item.status === "Success"
                          ? "bg-green-100 text-green-800"
                          : "bg-red-100 text-red-800"
                      }`}
                    >
                      {item.status}
                    </span>
                  </td>
                  <td className="px-3.5 py-2 text-slate-600">{item.duration_ms} ms</td>
                  <td className="px-3.5 py-2 text-slate-600">{item.rows_returned}</td>
                  <td className="px-3.5 py-2 text-slate-500 text-xs whitespace-nowrap">
                    {item.executed_at}
                  </td>
                  <td className="px-3.5 py-2 text-right whitespace-nowrap space-x-1.5">
                    {onViewDetails && (
                      <button
                        type="button"
                        onClick={() => onViewDetails(item.id)}
                        className="px-2.5 py-1 rounded border border-slate-200 hover:bg-slate-100 text-xs inline-flex items-center gap-1"
                      >
                        Detalles
                      </button>
                    )}
                    <button
                      type="button"
                      onClick={() => onReuseQuery(item.query_text, `Query #${item.id}.sql`)}
                      className="px-2.5 py-1 rounded border border-slate-200 hover:bg-slate-100 text-xs inline-flex items-center gap-1"
                    >
                      <RotateCcw size={12} /> Reutilizar
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
