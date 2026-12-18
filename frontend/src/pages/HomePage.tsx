import { useEffect, useState } from "react";
import {
  BarChart3,
  BookOpen,
  Bookmark,
  Clock,
  Database,
  FileCode2,
  GitBranch,
  History,
  Layers,
  Plus,
  Server,
  Upload,
} from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { KpiCard } from "../components/KpiCard";
import { PageHeader } from "../components/PageHeader";
import { DataStatusBadge } from "../components/DataStatusBadge";
import type {
  DashboardSummaryResponse,
  DatabaseTreeResponse,
  HealthResponse,
  QueryHistoryItem,
  SchemaName,
} from "../types/api";
import type { NavSectionKey } from "../layouts/Rail";

interface HomePageProps {
  dbTree: DatabaseTreeResponse | null;
  savedQueriesCount: number;
  dashboardsCount: number;
  importsCount: number;
  pipelinesCount: number;
  onNavigate: (key: NavSectionKey) => void;
  onNewSql: () => void;
  onReuseQuery: (sql: string, title?: string) => void;
  onViewQueryDetails: (id: number) => void;
}

export function HomePage({
  dbTree,
  savedQueriesCount,
  dashboardsCount,
  importsCount,
  pipelinesCount,
  onNavigate,
  onNewSql,
  onReuseQuery,
  onViewQueryDetails,
}: HomePageProps) {
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [summary, setSummary] = useState<DashboardSummaryResponse | null>(null);
  const [recent, setRecent] = useState<QueryHistoryItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    (async () => {
      try {
        setLoading(true);
        setError(null);
        const [h, sum, hist] = await Promise.all([
          workspaceApi.getHealth(),
          workspaceApi.getDashboardSummary(),
          workspaceApi.getQueryHistory({ limit: 5 }),
        ]);
        if (!active) return;
        setHealth(h);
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

  const schemaCounts: Record<SchemaName, number> = {
    bronze: dbTree?.schemas?.bronze?.length ?? 0,
    silver: dbTree?.schemas?.silver?.length ?? 0,
    gold: dbTree?.schemas?.gold?.length ?? 0,
  };

  const quickModules: {
    key: NavSectionKey;
    label: string;
    desc: string;
    icon: React.ReactNode;
    status: "api" | "local" | "temporal";
  }[] = [
    {
      key: "worksheets",
      label: "Worksheets (SQL)",
      desc: "Editor SQL existente con resultados y gráficos.",
      icon: <FileCode2 size={16} />,
      status: "api",
    },
    {
      key: "saved-queries",
      label: "Saved Queries",
      desc: "Guarda, edita y organiza consultas SQL.",
      icon: <Bookmark size={16} />,
      status: "local",
    },
    {
      key: "upload",
      label: "Upload Data",
      desc: "Sube CSV a SQLite en modo Append o Replace.",
      icon: <Upload size={16} />,
      status: "api",
    },
    {
      key: "import-history",
      label: "Import History",
      desc: "Revisa cargas CSV, filas y operación.",
      icon: <History size={16} />,
      status: "local",
    },
    {
      key: "pipelines",
      label: "Pipelines",
      desc: "Flujo Bronze → Silver → Gold.",
      icon: <GitBranch size={16} />,
      status: "temporal",
    },
    {
      key: "data-catalog",
      label: "Data Catalog",
      desc: "Explora tablas, columnas y descripciones.",
      icon: <BookOpen size={16} />,
      status: "api",
    },
  ];

  return (
    <div className="p-7 max-w-6xl space-y-6">
      <PageHeader
        title="TEINOR DATA WORKSPACE"
        description="Panel principal del espacio de trabajo: resumen del sistema, indicadores reales de SQLite, actividad reciente y accesos rápidos."
        badge={health?.db_connected ? "api" : "temporal"}
        badgeLabel={
          health?.db_connected
            ? `Backend activo · ${health.database.toUpperCase()} (${health.db_path})`
            : "Sin conexión con backend (puerto 8000)"
        }
        actions={
          <button
            type="button"
            onClick={onNewSql}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={15} /> Nueva consulta SQL
          </button>
        }
      />

      {error && (
        <div className="p-3 rounded-lg bg-amber-50 border border-amber-200 text-xs text-amber-900">
          No se pudo conectar al backend FastAPI ({error}). Los módulos locales/temporales siguen disponibles para revisar el diseño.
        </div>
      )}

      {/* Indicadores principales (API real) */}
      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
        <KpiCard
          label="Tablas registradas (API)"
          value={loading ? "..." : summary?.total_tables ?? schemaCounts.bronze + schemaCounts.silver + schemaCounts.gold}
          hint="Bronze + Silver + Gold en SQLite"
          icon={<Database size={16} />}
        />
        <KpiCard
          label="Registros totales (API)"
          value={loading ? "..." : (summary?.total_records ?? 0).toLocaleString("es-PE")}
          hint={summary?.analyzed_table ? `Última analizada: ${summary.analyzed_table}` : "Sin tablas aún"}
          icon={<Server size={16} />}
        />
        <KpiCard
          label="Consultas ejecutadas recientes"
          value={loading ? "..." : recent.length}
          hint="Últimas 5 en Query History"
          icon={<Clock size={16} />}
        />
        <KpiCard
          label="Estado del sistema"
          value={loading ? "..." : health?.db_connected ? "Operativo" : "Offline"}
          hint={health ? health.service : "Verifica http://localhost:8000"}
          icon={<BarChart3 size={16} />}
        />
      </div>

      {/* Estadísticas del workspace (local / temporal) */}
      <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        <KpiCard label="Saved Queries (Local)" value={savedQueriesCount} hint="Pendiente de endpoint" />
        <KpiCard label="Dashboards personalizados" value={dashboardsCount} hint="LocalStorage temporal" />
        <KpiCard label="Registros Import History" value={importsCount} hint="Sesión + temporales" />
        <KpiCard label="Pipelines configurados" value={pipelinesCount} hint="Vista temporal" />
      </div>

      {/* Distribución por capas Medallion */}
      <div className="border border-slate-200 rounded-lg overflow-hidden bg-white">
        <div className="px-4 py-2.5 border-b border-slate-200 bg-slate-50 flex items-center justify-between">
          <span className="text-sm font-medium text-slate-700 inline-flex items-center gap-2">
            <Layers size={15} /> Capas de datos (Bronze / Silver / Gold)
          </span>
          <DataStatusBadge kind="api" label="Conteo real desde /api/databases/tree" />
        </div>
        <div className="grid grid-cols-1 md:grid-cols-3 divide-y md:divide-y-0 md:divide-x divide-slate-100">
          {(
            [
              ["bronze", "Datos crudos cargados desde CSV", "stage-bronze", "bg-amber-100 text-amber-800"],
              ["silver", "Datos depurados y validados", "stage-silver", "bg-slate-200 text-slate-700"],
              ["gold", "Datos listos para reportes y BI", "stage-gold", "bg-yellow-100 text-yellow-800"],
            ] as const
          ).map(([schema, desc, navKey, pill]) => (
            <button
              key={schema}
              type="button"
              onClick={() => onNavigate(navKey)}
              className="p-4 text-left hover:bg-slate-50 transition-colors"
            >
              <div className="flex items-center justify-between">
                <span className={`px-2 py-0.5 rounded text-[10px] font-semibold uppercase ${pill}`}>
                  {schema}
                </span>
                <span className="text-lg font-semibold text-slate-900">
                  {schemaCounts[schema]}
                </span>
              </div>
              <div className="text-xs text-slate-500 mt-2">{desc}</div>
            </button>
          ))}
        </div>
      </div>

      {/* Accesos rápidos */}
      <div className="space-y-2.5">
        <h3 className="text-sm font-semibold text-slate-800">Accesos rápidos a módulos</h3>
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {quickModules.map((mod) => (
            <button
              key={mod.key}
              type="button"
              onClick={() => onNavigate(mod.key)}
              className="text-left border border-slate-200 hover:border-brand/50 rounded-lg p-4 bg-white transition-colors space-y-2"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="inline-flex items-center gap-2 text-sm font-medium text-slate-800">
                  <span className="text-brand">{mod.icon}</span>
                  {mod.label}
                </span>
                <DataStatusBadge
                  kind={mod.status}
                  label={mod.status === "api" ? "API" : mod.status === "local" ? "Local" : "Demo"}
                />
              </div>
              <p className="text-xs text-slate-500">{mod.desc}</p>
            </button>
          ))}
        </div>
      </div>

      {/* Actividad reciente (API real) */}
      <div className="border border-slate-200 rounded-lg overflow-hidden bg-white">
        <div className="px-4 py-2.5 border-b border-slate-200 bg-slate-50 flex items-center justify-between">
          <span className="text-sm font-medium text-slate-700 inline-flex items-center gap-2">
            <Clock size={15} /> Actividad reciente (Query History)
          </span>
          <button
            type="button"
            onClick={() => onNavigate("history")}
            className="text-xs text-brand hover:underline"
          >
            Ver todo
          </button>
        </div>
        {recent.length === 0 ? (
          <div className="p-4 text-sm text-slate-500">
            {loading ? "Cargando actividad..." : "Aún no hay consultas registradas en el historial."}
          </div>
        ) : (
          <div className="divide-y divide-slate-100">
            {recent.map((item) => (
              <div
                key={item.id}
                className="px-4 py-2.5 flex items-center justify-between gap-4 hover:bg-slate-50 text-sm"
              >
                <button
                  type="button"
                  onClick={() => onViewQueryDetails(item.id)}
                  className="font-mono text-xs text-slate-700 truncate text-left flex-1 hover:text-brand"
                  title="Ver detalles de la consulta"
                >
                  #{item.id} · {item.query_text}
                </button>
                <div className="flex items-center gap-2.5 shrink-0 text-xs">
                  <span
                    className={`px-2 py-0.5 rounded-full ${
                      item.status === "Success"
                        ? "bg-green-100 text-green-800"
                        : "bg-red-100 text-red-800"
                    }`}
                  >
                    {item.status}
                  </span>
                  <span className="text-slate-400">{item.duration_ms} ms</span>
                  <button
                    type="button"
                    onClick={() => onReuseQuery(item.query_text, `Query_${item.id}.sql`)}
                    className="px-2 py-0.5 rounded border border-slate-200 hover:bg-slate-100 text-slate-600"
                  >
                    Abrir SQL
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
