import { useMemo, useState } from "react";
import { Search, Upload } from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import { DataStatusBadge } from "../components/DataStatusBadge";
import type { ImportHistoryRecord, SchemaName } from "../types/api";

interface ImportHistoryPageProps {
  records: ImportHistoryRecord[];
  showMockNotices: boolean;
  onGoUpload: () => void;
  onOpenTable: (schema: SchemaName, table: string) => void;
}

export function ImportHistoryPage({
  records,
  showMockNotices,
  onGoUpload,
  onOpenTable,
}: ImportHistoryPageProps) {
  const [search, setSearch] = useState("");
  const [schemaFilter, setSchemaFilter] = useState("");
  const [opFilter, setOpFilter] = useState("");

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase();
    return records.filter((r) => {
      if (schemaFilter && r.schema !== schemaFilter) return false;
      if (opFilter && r.operation !== opFilter) return false;
      if (!q) return true;
      return (
        r.fileName.toLowerCase().includes(q) ||
        r.tableName.toLowerCase().includes(q)
      );
    });
  }, [records, search, schemaFilter, opFilter]);

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Import History"
        description="Historial de archivos CSV importados: nombre, fecha, esquema, registros, estado y operación realizada (Append o Replace)."
        badge="mixed"
        badgeLabel="Cargas reales de sesión + registros temporales"
        actions={
          <button
            type="button"
            onClick={onGoUpload}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Upload size={14} /> Subir nuevo CSV
          </button>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Pendiente de endpoint en backend (ej. GET /api/upload/history). Las cargas CSV que hagas desde Upload Data se registran en vivo en esta sesión (marcadas 'API'), junto a registros temporales de referencia."
      />

      <div className="flex flex-wrap gap-3">
        <div className="relative">
          <Search size={14} className="absolute left-3 top-2.5 text-slate-400" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Buscar archivo o tabla..."
            className="pl-8 pr-3 py-1.5 border border-slate-200 rounded-md text-sm w-64 bg-white"
          />
        </div>
        <select
          value={schemaFilter}
          onChange={(e) => setSchemaFilter(e.target.value)}
          className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
        >
          <option value="">Todos los esquemas</option>
          <option value="bronze">bronze</option>
          <option value="silver">silver</option>
          <option value="gold">gold</option>
        </select>
        <select
          value={opFilter}
          onChange={(e) => setOpFilter(e.target.value)}
          className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
        >
          <option value="">Todas las operaciones</option>
          <option value="replace">Replace</option>
          <option value="append">Append</option>
        </select>
      </div>

      <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
        <table className="w-full text-left border-collapse text-sm">
          <thead className="bg-slate-50 border-b border-slate-200">
            <tr>
              <th className="px-3.5 py-2 font-medium text-slate-600">Archivo</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Fecha</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Esquema / Tabla</th>
              <th className="px-3.5 py-2 font-medium text-slate-600 text-right">Registros</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Operación</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Estado</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Origen</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {filtered.length === 0 ? (
              <tr>
                <td colSpan={7} className="px-4 py-8 text-center text-slate-500">
                  No hay importaciones que coincidan con los filtros.
                </td>
              </tr>
            ) : (
              filtered.map((rec) => (
                <tr key={rec.id} className="hover:bg-slate-50">
                  <td className="px-3.5 py-2.5 font-medium text-slate-800">{rec.fileName}</td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-500 whitespace-nowrap">
                    {rec.date}
                  </td>
                  <td className="px-3.5 py-2.5 text-xs">
                    <button
                      type="button"
                      onClick={() => onOpenTable(rec.schema, rec.tableName)}
                      className="text-brand hover:underline font-medium"
                    >
                      {rec.schema}.{rec.tableName}
                    </button>
                  </td>
                  <td className="px-3.5 py-2.5 text-right tabular-nums text-slate-700">
                    {rec.rows.toLocaleString("es-PE")}
                  </td>
                  <td className="px-3.5 py-2.5">
                    <span
                      className={`px-2 py-0.5 rounded text-[11px] font-medium uppercase ${
                        rec.operation === "append"
                          ? "bg-blue-50 text-blue-700"
                          : "bg-slate-100 text-slate-700"
                      }`}
                    >
                      {rec.operation}
                    </span>
                  </td>
                  <td className="px-3.5 py-2.5">
                    <span
                      className={`px-2 py-0.5 rounded-full text-xs ${
                        rec.status === "Success"
                          ? "bg-green-100 text-green-800"
                          : "bg-red-100 text-red-800"
                      }`}
                    >
                      {rec.status}
                    </span>
                  </td>
                  <td className="px-3.5 py-2.5">
                    <DataStatusBadge
                      kind={rec.source === "api" ? "api" : "temporal"}
                      label={rec.source === "api" ? "API (sesión)" : "Temporal"}
                    />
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
