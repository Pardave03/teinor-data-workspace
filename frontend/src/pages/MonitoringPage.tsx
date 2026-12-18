import { useCallback, useEffect, useState } from "react";
import { Activity, FileSearch, Play, RefreshCw, Upload } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { PageHeader } from "../components/PageHeader";
import { DataStatusBadge } from "../components/DataStatusBadge";
import type { ImportHistoryRecord, QueryHistoryItem } from "../types/api";

interface MonitoringPageProps {
  view: "query-details" | "activity";
  selectedQueryId?: number;
  importRecords: ImportHistoryRecord[];
  onOpenInWorksheet: (sql: string, title?: string) => void;
}

export function MonitoringPage({
  view,
  selectedQueryId,
  importRecords,
  onOpenInWorksheet,
}: MonitoringPageProps) {
  const [items, setItems] = useState<QueryHistoryItem[]>([]);
  const [activeQuery, setActiveQuery] = useState<QueryHistoryItem | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      const res = await workspaceApi.getQueryHistory({ limit: 50 });
      setItems(res.items);

      if (selectedQueryId) {
        const single = await workspaceApi.getQueryHistoryById(selectedQueryId);
        setActiveQuery(single);
      } else {
        setActiveQuery(res.items[0] ?? null);
      }
    } catch (err) {
      setError(getErrorMessage(err));
    } finally {
      setLoading(false);
    }
  }, [selectedQueryId]);

  useEffect(() => {
    void load();
  }, [load]);

  if (view === "activity") {
    const timeline = [
      ...items.map((q) => ({
        id: `q-${q.id}`,
        kind: "query" as const,
        title: `Consulta SQL #${q.id} (${q.status})`,
        detail: q.query_text,
        timestamp: q.executed_at,
        source: "api" as const,
        meta: `${q.duration_ms} ms · ${q.rows_returned} filas`,
      })),
      ...importRecords.map((imp) => ({
        id: `imp-${imp.id}`,
        kind: "upload" as const,
        title: `Importación ${imp.operation.toUpperCase()}: ${imp.fileName}`,
        detail: `Destino: ${imp.schema}.${imp.tableName} (${imp.rows} filas)`,
        timestamp: imp.date,
        source: imp.source,
        meta: imp.status,
      })),
    ].sort((a, b) => b.timestamp.localeCompare(a.timestamp));

    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="Activity"
          description="Línea de tiempo unificada de ejecuciones SQL (API real) e importaciones CSV."
          badge="mixed"
          badgeLabel="Query History real + Import History de sesión/temporal"
          actions={
            <button
              type="button"
              onClick={() => void load()}
              className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
            >
              <RefreshCw size={14} className={loading ? "animate-spin" : ""} /> Actualizar
            </button>
          }
        />

        {error && (
          <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
            {error}
          </div>
        )}

        <div className="border border-slate-200 rounded-lg bg-white divide-y divide-slate-100">
          {timeline.length === 0 ? (
            <div className="p-8 text-center text-sm text-slate-500">
              No hay actividad registrada todavía.
            </div>
          ) : (
            timeline.slice(0, 40).map((ev) => (
              <div key={ev.id} className="p-4 flex items-start justify-between gap-4 hover:bg-slate-50">
                <div className="flex items-start gap-3 min-w-0">
                  <div className="w-8 h-8 rounded-full bg-slate-100 grid place-items-center text-slate-600 shrink-0">
                    {ev.kind === "query" ? <Activity size={14} /> : <Upload size={14} />}
                  </div>
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-medium text-slate-800">{ev.title}</span>
                      <DataStatusBadge
                        kind={ev.source === "api" ? "api" : "temporal"}
                        label={ev.source === "api" ? "API" : "Temporal"}
                      />
                    </div>
                    <div className="font-mono text-xs text-slate-500 mt-1 truncate max-w-2xl">
                      {ev.detail}
                    </div>
                  </div>
                </div>
                <div className="text-right shrink-0">
                  <div className="text-xs text-slate-500">{ev.timestamp}</div>
                  <div className="text-[11px] text-slate-400 mt-0.5">{ev.meta}</div>
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    );
  }

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Query Details"
        description="Inspección detallada de ejecuciones SQL registradas en /api/query/history."
        badge="api"
        actions={
          <button
            type="button"
            onClick={() => void load()}
            className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
          >
            <RefreshCw size={14} className={loading ? "animate-spin" : ""} /> Actualizar
          </button>
        }
      />

      {error && (
        <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
          {error}
        </div>
      )}

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        <div className="border border-slate-200 rounded-lg bg-white overflow-hidden">
          <div className="px-3.5 py-2.5 bg-slate-50 border-b border-slate-200 text-xs font-semibold text-slate-600">
            Consultas recientes ({items.length})
          </div>
          <div className="max-h-[460px] overflow-auto divide-y divide-slate-100">
            {items.length === 0 ? (
              <div className="p-4 text-xs text-slate-500">
                {loading ? "Cargando..." : "Sin consultas registradas."}
              </div>
            ) : (
              items.map((item) => (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => setActiveQuery(item)}
                  className={`w-full px-3.5 py-2.5 text-left hover:bg-slate-50 ${
                    activeQuery?.id === item.id ? "bg-brand-soft/60" : ""
                  }`}
                >
                  <div className="flex items-center justify-between text-xs">
                    <span className="font-semibold text-slate-800">Query #{item.id}</span>
                    <span
                      className={`px-1.5 py-0.5 rounded-full text-[10px] ${
                        item.status === "Success"
                          ? "bg-green-100 text-green-800"
                          : "bg-red-100 text-red-800"
                      }`}
                    >
                      {item.status}
                    </span>
                  </div>
                  <div className="font-mono text-[11px] text-slate-500 truncate mt-1">
                    {item.query_text}
                  </div>
                  <div className="text-[10px] text-slate-400 mt-1">
                    {item.executed_at} · {item.duration_ms} ms
                  </div>
                </button>
              ))
            )}
          </div>
        </div>

        <div className="lg:col-span-2 border border-slate-200 rounded-lg bg-white p-5 space-y-4">
          {!activeQuery ? (
            <div className="py-12 text-center text-sm text-slate-400 flex flex-col items-center gap-2">
              <FileSearch size={28} />
              <span>Selecciona una consulta para inspeccionar su ejecución.</span>
            </div>
          ) : (
            <>
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h3 className="text-base font-semibold text-slate-900">
                    Consulta #{activeQuery.id}
                  </h3>
                  <p className="text-xs text-slate-500">{activeQuery.executed_at}</p>
                </div>
                <button
                  type="button"
                  onClick={() =>
                    onOpenInWorksheet(activeQuery.query_text, `Query_${activeQuery.id}.sql`)
                  }
                  className="px-3 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
                >
                  <Play size={13} /> Abrir en Worksheets
                </button>
              </div>

              <div className="grid grid-cols-2 sm:grid-cols-4 gap-3 text-xs">
                <div className="p-3 rounded-lg bg-slate-50 border border-slate-200">
                  <div className="text-slate-500">Estado</div>
                  <div className="font-semibold text-slate-900 mt-0.5">{activeQuery.status}</div>
                </div>
                <div className="p-3 rounded-lg bg-slate-50 border border-slate-200">
                  <div className="text-slate-500">Duración</div>
                  <div className="font-semibold text-slate-900 mt-0.5">
                    {activeQuery.duration_ms} ms
                  </div>
                </div>
                <div className="p-3 rounded-lg bg-slate-50 border border-slate-200">
                  <div className="text-slate-500">Filas devueltas</div>
                  <div className="font-semibold text-slate-900 mt-0.5">
                    {activeQuery.rows_returned}
                  </div>
                </div>
                <div className="p-3 rounded-lg bg-slate-50 border border-slate-200">
                  <div className="text-slate-500">Motor</div>
                  <div className="font-semibold text-slate-900 mt-0.5">SQLite (RO)</div>
                </div>
              </div>

              <div>
                <div className="text-xs font-medium text-slate-600 mb-1.5">Texto SQL ejecutado</div>
                <pre className="p-3.5 rounded-lg bg-slate-900 text-slate-100 font-mono text-xs overflow-auto whitespace-pre-wrap">
                  {activeQuery.query_text}
                </pre>
              </div>

              {activeQuery.error_message && (
                <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-xs text-red-700">
                  <strong>Mensaje de error:</strong> {activeQuery.error_message}
                </div>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
