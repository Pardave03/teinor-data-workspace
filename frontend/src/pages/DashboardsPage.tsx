import { useCallback, useEffect, useState } from "react";
import { RefreshCw } from "lucide-react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  Line,
  LineChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import type { DashboardSummaryResponse } from "../types/api";

export function DashboardsPage() {
  const [data, setData] = useState<DashboardSummaryResponse | null>(null);
  const [tables, setTables] = useState<string[]>([]);
  const [selectedTable, setSelectedTable] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const loadData = useCallback(async (table?: string) => {
    try {
      setLoading(true);
      setError(null);
      const [summary, tree] = await Promise.all([
        workspaceApi.getDashboardSummary(table || undefined),
        workspaceApi.getDatabaseTree(),
      ]);
      const allTables = Object.values(tree.schemas).flat();
      setTables(allTables);
      setData(summary);
      if (!table && summary.analyzed_table) {
        setSelectedTable(summary.analyzed_table);
      }
    } catch (err) {
      setError(getErrorMessage(err));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadData();
  }, [loadData]);

  return (
    <div className="p-7 max-w-6xl space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-slate-900">Dashboards</h2>
          <p className="text-xs text-slate-500 mt-0.5">
            Indicadores y gráficos generados desde los datos reales en SQLite.
          </p>
        </div>
        <div className="flex items-center gap-2">
          <select
            value={selectedTable}
            onChange={(e) => {
              setSelectedTable(e.target.value);
              loadData(e.target.value);
            }}
            className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
          >
            {tables.length === 0 ? (
              <option value="">Sin tablas</option>
            ) : (
              tables.map((t) => (
                <option key={t} value={t}>
                  Tabla: {t}
                </option>
              ))
            )}
          </select>
          <button
            type="button"
            onClick={() => loadData(selectedTable)}
            className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} /> Actualizar
          </button>
        </div>
      </div>

      {error && (
        <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
          {error}
        </div>
      )}

      {data && (
        <>
          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <div className="text-xs text-slate-500">Total de tablas</div>
              <div className="text-2xl font-semibold mt-1">{data.total_tables}</div>
            </div>
            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <div className="text-xs text-slate-500">Total de registros</div>
              <div className="text-2xl font-semibold mt-1">
                {data.total_records.toLocaleString("es-PE")}
              </div>
            </div>
            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <div className="text-xs text-slate-500">Total de ventas (unidades)</div>
              <div className="text-2xl font-semibold mt-1">
                {data.total_sales !== null
                  ? data.total_sales.toLocaleString("es-PE")
                  : "N/A"}
              </div>
            </div>
            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <div className="text-xs text-slate-500">Ingresos totales</div>
              <div className="text-2xl font-semibold mt-1">
                {data.total_revenue !== null
                  ? data.total_revenue.toLocaleString("es-PE", {
                      minimumFractionDigits: 2,
                      maximumFractionDigits: 2,
                    })
                  : "N/A"}
              </div>
            </div>
          </div>

          <div className="grid grid-cols-1 lg:grid-cols-2 gap-5">
            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <h3 className="text-sm font-medium text-slate-800 mb-3">Ventas por fecha</h3>
              {data.sales_by_date.length === 0 ? (
                <div className="h-56 flex items-center justify-center text-sm text-slate-400">
                  Sin datos de fecha compatibles en esta tabla.
                </div>
              ) : (
                <div className="h-60">
                  <ResponsiveContainer width="100%" height="100%">
                    <LineChart data={data.sales_by_date}>
                      <CartesianGrid strokeDasharray="3 3" stroke="#E2E8F0" />
                      <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                      <YAxis tick={{ fontSize: 11 }} />
                      <Tooltip />
                      <Line type="monotone" dataKey="value" stroke="#1D6FDC" strokeWidth={2} />
                    </LineChart>
                  </ResponsiveContainer>
                </div>
              )}
            </div>

            <div className="border border-slate-200 rounded-lg p-4 bg-white">
              <h3 className="text-sm font-medium text-slate-800 mb-3">Ventas por categoría</h3>
              {data.sales_by_category.length === 0 ? (
                <div className="h-56 flex items-center justify-center text-sm text-slate-400">
                  Sin datos de categoría compatibles en esta tabla.
                </div>
              ) : (
                <div className="h-60">
                  <ResponsiveContainer width="100%" height="100%">
                    <BarChart data={data.sales_by_category}>
                      <CartesianGrid strokeDasharray="3 3" stroke="#E2E8F0" />
                      <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                      <YAxis tick={{ fontSize: 11 }} />
                      <Tooltip />
                      <Bar dataKey="value" fill="#1D6FDC" radius={[4, 4, 0, 0]} />
                    </BarChart>
                  </ResponsiveContainer>
                </div>
              )}
            </div>

            <div className="border border-slate-200 rounded-lg p-4 bg-white lg:col-span-2">
              <h3 className="text-sm font-medium text-slate-800 mb-3">Productos más vendidos</h3>
              {data.top_products.length === 0 ? (
                <div className="h-52 flex items-center justify-center text-sm text-slate-400">
                  Sin datos de productos compatibles en esta tabla.
                </div>
              ) : (
                <div className="h-60">
                  <ResponsiveContainer width="100%" height="100%">
                    <BarChart data={data.top_products}>
                      <CartesianGrid strokeDasharray="3 3" stroke="#E2E8F0" />
                      <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                      <YAxis tick={{ fontSize: 11 }} />
                      <Tooltip />
                      <Bar dataKey="value" fill="#2563EB" radius={[4, 4, 0, 0]} />
                    </BarChart>
                  </ResponsiveContainer>
                </div>
              )}
            </div>
          </div>
        </>
      )}
    </div>
  );
}
