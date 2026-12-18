import { ChevronRight, GitBranch, Layers, Table2 } from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import type { DatabaseTreeResponse, PipelineDefinition, SchemaName } from "../types/api";

interface PipelinesPageProps {
  mode: "all" | SchemaName;
  dbTree: DatabaseTreeResponse | null;
  pipelines: PipelineDefinition[];
  showMockNotices: boolean;
  onOpenTable: (schema: SchemaName, table: string) => void;
  onSelectStage: (stage: "all" | SchemaName) => void;
}

const STAGE_META: Record<
  SchemaName,
  { title: string; subtitle: string; badge: string }
> = {
  bronze: {
    title: "Bronze Layer",
    subtitle: "Datos crudos ingresados directamente desde archivos CSV (sin transformar).",
    badge: "bg-amber-100 text-amber-800",
  },
  silver: {
    title: "Silver Layer",
    subtitle: "Datos depurados, normalizados y validados (preparación para negocio).",
    badge: "bg-slate-200 text-slate-700",
  },
  gold: {
    title: "Gold Layer",
    subtitle: "Datos agregados y listos para Dashboards, reportes ejecutivos y KPIs.",
    badge: "bg-yellow-100 text-yellow-800",
  },
};

export function PipelinesPage({
  mode,
  dbTree,
  pipelines,
  showMockNotices,
  onOpenTable,
  onSelectStage,
}: PipelinesPageProps) {
  const visiblePipelines =
    mode === "all" ? pipelines : pipelines.filter((p) => p.stage === mode);

  const visibleStages: SchemaName[] =
    mode === "all" ? ["bronze", "silver", "gold"] : [mode];

  return (
    <div className="p-7 max-w-6xl space-y-6">
      <PageHeader
        title={mode === "all" ? "Pipelines" : STAGE_META[mode].title}
        description={
          mode === "all"
            ? "Visualiza el flujo de transformación Medallion (Bronze → Silver → Gold) y sus estados."
            : STAGE_META[mode].subtitle
        }
        badge="mixed"
        badgeLabel="Tablas reales (API) + estados de pipelines temporales"
        actions={
          <div className="inline-flex rounded-md border border-slate-200 bg-slate-50 p-0.5 text-xs">
            {(["all", "bronze", "silver", "gold"] as const).map((st) => (
              <button
                key={st}
                type="button"
                onClick={() => onSelectStage(st)}
                className={`px-2.5 py-1 rounded font-medium capitalize ${
                  mode === st ? "bg-white text-brand shadow-sm" : "text-slate-600"
                }`}
              >
                {st === "all" ? "Todas" : st}
              </button>
            ))}
          </div>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Las tablas listadas en cada capa provienen en vivo de SQLite (/api/databases/tree). Los procesos de transformación y sus estados son temporales porque el backend aún no tiene endpoints de Pipelines."
      />

      {/* Diagrama de etapas Medallion */}
      <div className="flex flex-col md:flex-row items-stretch gap-3">
        {visibleStages.map((stage, idx) => {
          const tables = dbTree?.schemas?.[stage] ?? [];
          return (
            <div key={stage} className="flex-1 flex items-center gap-3">
              <div className="flex-1 h-full border border-slate-200 rounded-lg bg-white overflow-hidden">
                <div className="px-4 py-2.5 border-b border-slate-200 bg-slate-50 flex items-center justify-between">
                  <span className="inline-flex items-center gap-2">
                    <Layers size={14} className="text-slate-500" />
                    <span
                      className={`px-2 py-0.5 rounded text-[10px] font-semibold uppercase ${STAGE_META[stage].badge}`}
                    >
                      {stage}
                    </span>
                  </span>
                  <span className="text-xs text-slate-500">{tables.length} tablas (API)</span>
                </div>
                <div className="p-2 space-y-1">
                  {tables.length === 0 ? (
                    <div className="px-3 py-4 text-xs text-slate-400 text-center">
                      No hay tablas registradas en {stage}.
                    </div>
                  ) : (
                    tables.map((t) => (
                      <button
                        key={t}
                        type="button"
                        onClick={() => onOpenTable(stage, t)}
                        className="w-full px-3 py-2 rounded-md hover:bg-slate-50 flex items-center justify-between text-xs text-left border border-transparent hover:border-slate-200"
                      >
                        <span className="inline-flex items-center gap-2 text-slate-800 font-medium">
                          <Table2 size={13} className="text-slate-400" />
                          {t}
                        </span>
                        <span className="text-brand text-[11px]">Explorar</span>
                      </button>
                    ))
                  )}
                </div>
              </div>
              {idx < visibleStages.length - 1 && (
                <ChevronRight size={18} className="text-slate-300 hidden md:block shrink-0" />
              )}
            </div>
          );
        })}
      </div>

      {/* Tabla de procesos de transformación */}
      <div className="space-y-2">
        <h3 className="text-sm font-semibold text-slate-800 inline-flex items-center gap-2">
          <GitBranch size={15} className="text-brand" /> Procesos de transformación (Temporal)
        </h3>
        <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
          <table className="w-full text-left border-collapse text-sm">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-3.5 py-2 font-medium text-slate-600">Pipeline</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Etapa</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Origen</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Destino</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Programación</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Última ejecución</th>
                <th className="px-3.5 py-2 font-medium text-slate-600">Estado</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {visiblePipelines.map((p) => (
                <tr key={p.id} className="hover:bg-slate-50">
                  <td className="px-3.5 py-2.5">
                    <div className="font-medium text-slate-800">{p.name}</div>
                    <div className="text-xs text-slate-500">{p.description}</div>
                  </td>
                  <td className="px-3.5 py-2.5">
                    <span
                      className={`px-2 py-0.5 rounded text-[10px] font-semibold uppercase ${STAGE_META[p.stage].badge}`}
                    >
                      {p.stage}
                    </span>
                  </td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-600 font-mono">{p.source}</td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-600 font-mono">{p.target}</td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-600">{p.schedule}</td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-500 whitespace-nowrap">
                    {p.lastRun}
                  </td>
                  <td className="px-3.5 py-2.5">
                    <span
                      className={`px-2 py-0.5 rounded-full text-xs font-medium ${
                        p.status === "Success"
                          ? "bg-green-100 text-green-800"
                          : p.status === "Running"
                            ? "bg-blue-100 text-blue-800"
                            : p.status === "Warning"
                              ? "bg-amber-100 text-amber-800"
                              : "bg-slate-100 text-slate-600"
                      }`}
                    >
                      {p.status}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
