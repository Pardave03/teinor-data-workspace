import { useCallback, useEffect, useState } from "react";
import { Plus, RefreshCw, Trash2, X } from "lucide-react";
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
import { DataTable } from "../components/DataTable";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import { DataStatusBadge } from "../components/DataStatusBadge";
import type {
  CustomDashboard,
  DashboardSummaryResponse,
  DashboardWidget,
  WidgetType,
} from "../types/api";

interface DashboardsPageProps {
  customDashboards: CustomDashboard[];
  showMockNotices: boolean;
  onCreateDashboard: (name: string, description: string) => void;
  onDeleteDashboard: (id: string) => void;
  onAddWidget: (dashboardId: string, widget: Omit<DashboardWidget, "id">) => void;
  onDeleteWidget: (dashboardId: string, widgetId: string) => void;
}

export function DashboardsPage({
  customDashboards,
  showMockNotices,
  onCreateDashboard,
  onDeleteDashboard,
  onAddWidget,
  onDeleteWidget,
}: DashboardsPageProps) {
  const [tab, setTab] = useState<"api" | "custom">("api");
  const [data, setData] = useState<DashboardSummaryResponse | null>(null);
  const [tables, setTables] = useState<string[]>([]);
  const [selectedTable, setSelectedTable] = useState<string>("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const [selectedDashId, setSelectedDashId] = useState<string>(
    customDashboards[0]?.id ?? ""
  );
  const [newDashModal, setNewDashModal] = useState(false);
  const [dashName, setDashName] = useState("");
  const [dashDesc, setDashDesc] = useState("");

  const [newWidgetModal, setNewWidgetModal] = useState(false);
  const [widgetTitle, setWidgetTitle] = useState("");
  const [widgetType, setWidgetType] = useState<WidgetType>("bar");
  const [widgetKpiVal, setWidgetKpiVal] = useState("1,240");
  const [widgetSource, setWidgetSource] = useState<"temporal" | "date" | "category" | "products">("temporal");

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
    void loadData();
  }, [loadData]);

  const activeDash =
    customDashboards.find((d) => d.id === selectedDashId) ?? customDashboards[0] ?? null;

  const handleCreateDash = (e: React.FormEvent) => {
    e.preventDefault();
    if (!dashName.trim()) return;
    onCreateDashboard(dashName.trim(), dashDesc.trim());
    setDashName("");
    setDashDesc("");
    setNewDashModal(false);
  };

  const handleAddWidget = (e: React.FormEvent) => {
    e.preventDefault();
    if (!activeDash || !widgetTitle.trim()) return;

    if (widgetType === "kpi") {
      onAddWidget(activeDash.id, {
        title: widgetTitle.trim(),
        type: "kpi",
        kpiValue: widgetKpiVal || "0",
        kpiSubtitle: "Indicador manual temporal",
        isTemporal: true,
      });
    } else if (widgetType === "table") {
      const sourceRows =
        widgetSource === "category" && data?.sales_by_category?.length
          ? data.sales_by_category.map((i) => [i.label, i.value])
          : widgetSource === "products" && data?.top_products?.length
            ? data.top_products.map((i) => [i.label, i.value])
            : [
                ["Categoría A", 120],
                ["Categoría B", 85],
                ["Categoría C", 54],
              ];
      onAddWidget(activeDash.id, {
        title: widgetTitle.trim(),
        type: "table",
        tableColumns: ["Etiqueta", "Valor"],
        tableRows: sourceRows,
        isTemporal: widgetSource === "temporal" || !data?.analyzed_table,
      });
    } else {
      const realSeries =
        widgetSource === "date"
          ? data?.sales_by_date
          : widgetSource === "category"
            ? data?.sales_by_category
            : widgetSource === "products"
              ? data?.top_products
              : undefined;

      const chartData =
        realSeries && realSeries.length > 0
          ? realSeries
          : [
              { label: "Ene", value: 180 },
              { label: "Feb", value: 260 },
              { label: "Mar", value: 215 },
              { label: "Abr", value: 340 },
            ];

      onAddWidget(activeDash.id, {
        title: widgetTitle.trim(),
        type: widgetType,
        chartData,
        isTemporal: !(realSeries && realSeries.length > 0),
      });
    }

    setWidgetTitle("");
    setNewWidgetModal(false);
  };

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Dashboards"
        description="Indicadores y gráficos reales desde SQLite (/api/dashboard/summary) + constructor de tableros personalizados con Recharts."
        badge={tab === "api" ? "api" : "local"}
        badgeLabel={
          tab === "api"
            ? "Conectado a /api/dashboard/summary"
            : "Tarjetas temporales · LocalStorage"
        }
        actions={
          <div className="inline-flex rounded-md border border-slate-200 bg-slate-50 p-0.5">
            <button
              type="button"
              onClick={() => setTab("api")}
              className={`px-3 py-1 rounded text-xs font-medium ${
                tab === "api" ? "bg-white text-brand shadow-sm" : "text-slate-600"
              }`}
            >
              Resumen SQLite (API)
            </button>
            <button
              type="button"
              onClick={() => setTab("custom")}
              className={`px-3 py-1 rounded text-xs font-medium ${
                tab === "custom" ? "bg-white text-brand shadow-sm" : "text-slate-600"
              }`}
            >
              Mis Dashboards ({customDashboards.length})
            </button>
          </div>
        }
      />

      {tab === "api" ? (
        <div className="space-y-5">
          <div className="flex items-center justify-end gap-2">
            <select
              value={selectedTable}
              onChange={(e) => {
                setSelectedTable(e.target.value);
                void loadData(e.target.value);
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
              onClick={() => void loadData(selectedTable)}
              className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
            >
              <RefreshCw size={14} className={loading ? "animate-spin" : ""} /> Actualizar
            </button>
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
                    {data.total_sales !== null ? data.total_sales.toLocaleString("es-PE") : "N/A"}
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
      ) : (
        <div className="space-y-4">
          <MockDataBanner
            visible={showMockNotices}
            message="Constructor de dashboards temporal en frontend (localStorage). Las tarjetas marcadas como 'Demo' usan datos temporales hasta contar con endpoints de persistencia en backend."
          />

          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <select
                value={activeDash?.id ?? ""}
                onChange={(e) => setSelectedDashId(e.target.value)}
                className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
              >
                {customDashboards.map((d) => (
                  <option key={d.id} value={d.id}>
                    {d.name}
                  </option>
                ))}
              </select>
              {activeDash && customDashboards.length > 1 && (
                <button
                  type="button"
                  onClick={() => onDeleteDashboard(activeDash.id)}
                  title="Eliminar dashboard"
                  className="p-1.5 rounded-md border border-slate-200 hover:bg-red-50 hover:text-red-600 text-slate-500"
                >
                  <Trash2 size={14} />
                </button>
              )}
            </div>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => setNewDashModal(true)}
                className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs font-medium inline-flex items-center gap-1"
              >
                <Plus size={14} /> Nuevo dashboard
              </button>
              {activeDash && (
                <button
                  type="button"
                  onClick={() => setNewWidgetModal(true)}
                  className="px-3 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1"
                >
                  <Plus size={14} /> Agregar tarjeta
                </button>
              )}
            </div>
          </div>

          {activeDash && (
            <>
              <div className="text-xs text-slate-500">{activeDash.description}</div>
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
                {activeDash.widgets.map((w) => (
                  <div
                    key={w.id}
                    className="border border-slate-200 rounded-lg bg-white overflow-hidden"
                  >
                    <div className="px-4 py-2.5 border-b border-slate-100 flex items-center justify-between gap-2">
                      <div className="flex items-center gap-2 min-w-0">
                        <span className="text-sm font-medium text-slate-800 truncate">{w.title}</span>
                        <DataStatusBadge
                          kind={w.isTemporal ? "temporal" : "api"}
                          label={w.isTemporal ? "Demo" : "API"}
                        />
                      </div>
                      <button
                        type="button"
                        onClick={() => onDeleteWidget(activeDash.id, w.id)}
                        className="p-1 rounded hover:bg-slate-100 text-slate-400 hover:text-red-600"
                        title="Quitar tarjeta"
                      >
                        <X size={14} />
                      </button>
                    </div>
                    <div className="p-4">
                      {w.type === "kpi" && (
                        <div className="py-5">
                          <div className="text-3xl font-semibold text-slate-900">{w.kpiValue}</div>
                          <div className="text-xs text-slate-500 mt-1">{w.kpiSubtitle}</div>
                        </div>
                      )}
                      {w.type === "table" && (
                        <DataTable
                          columns={w.tableColumns ?? []}
                          rows={w.tableRows ?? []}
                        />
                      )}
                      {w.type === "bar" && (
                        <div className="h-56">
                          <ResponsiveContainer width="100%" height="100%">
                            <BarChart data={w.chartData ?? []}>
                              <CartesianGrid strokeDasharray="3 3" stroke="#E2E8F0" />
                              <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                              <YAxis tick={{ fontSize: 11 }} />
                              <Tooltip />
                              <Bar dataKey="value" fill="#1D6FDC" radius={[4, 4, 0, 0]} />
                            </BarChart>
                          </ResponsiveContainer>
                        </div>
                      )}
                      {w.type === "line" && (
                        <div className="h-56">
                          <ResponsiveContainer width="100%" height="100%">
                            <LineChart data={w.chartData ?? []}>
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
                  </div>
                ))}
              </div>
            </>
          )}
        </div>
      )}

      {newDashModal && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setNewDashModal(false)}
        >
          <form
            onSubmit={handleCreateDash}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[420px] max-w-[92vw] p-5 space-y-4"
          >
            <h3 className="text-base font-semibold text-slate-900">Nuevo Dashboard</h3>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Nombre</label>
              <input
                type="text"
                required
                value={dashName}
                onChange={(e) => setDashName(e.target.value)}
                placeholder="Ej. Seguimiento Comercial"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Descripción</label>
              <input
                type="text"
                value={dashDesc}
                onChange={(e) => setDashDesc(e.target.value)}
                placeholder="Objetivo del tablero"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setNewDashModal(false)}
                className="px-3 py-1.5 rounded-md border border-slate-200 text-xs"
              >
                Cancelar
              </button>
              <button
                type="submit"
                className="px-3.5 py-1.5 rounded-md bg-brand text-white text-xs font-medium"
              >
                Crear
              </button>
            </div>
          </form>
        </div>
      )}

      {newWidgetModal && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setNewWidgetModal(false)}
        >
          <form
            onSubmit={handleAddWidget}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[440px] max-w-[92vw] p-5 space-y-4"
          >
            <h3 className="text-base font-semibold text-slate-900">Agregar tarjeta al Dashboard</h3>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Título</label>
              <input
                type="text"
                required
                value={widgetTitle}
                onChange={(e) => setWidgetTitle(e.target.value)}
                placeholder="Ej. Ingresos por categoría"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Tipo</label>
                <select
                  value={widgetType}
                  onChange={(e) => setWidgetType(e.target.value as WidgetType)}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="bar">Barras (Recharts)</option>
                  <option value="line">Líneas (Recharts)</option>
                  <option value="kpi">Indicador KPI</option>
                  <option value="table">Tabla</option>
                </select>
              </div>
              {widgetType === "kpi" ? (
                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">Valor KPI</label>
                  <input
                    type="text"
                    value={widgetKpiVal}
                    onChange={(e) => setWidgetKpiVal(e.target.value)}
                    className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
                  />
                </div>
              ) : (
                <div>
                  <label className="block text-xs font-medium text-slate-700 mb-1">Fuente</label>
                  <select
                    value={widgetSource}
                    onChange={(e) =>
                      setWidgetSource(e.target.value as "temporal" | "date" | "category" | "products")
                    }
                    className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                  >
                    <option value="temporal">Datos temporales (Demo)</option>
                    <option value="date">API: ventas_by_date</option>
                    <option value="category">API: sales_by_category</option>
                    <option value="products">API: top_products</option>
                  </select>
                </div>
              )}
            </div>
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setNewWidgetModal(false)}
                className="px-3 py-1.5 rounded-md border border-slate-200 text-xs"
              >
                Cancelar
              </button>
              <button
                type="submit"
                className="px-3.5 py-1.5 rounded-md bg-brand text-white text-xs font-medium"
              >
                Agregar tarjeta
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
