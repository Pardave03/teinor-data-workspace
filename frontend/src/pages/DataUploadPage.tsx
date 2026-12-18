import { useState } from "react";
import { Cloud, Database, FileSpreadsheet, Globe, Link2, Server, Upload } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { DataTable } from "../components/DataTable";
import type { SchemaName, UploadCSVResponse, UploadMode } from "../types/api";

interface DataUploadPageProps {
  onUploadSuccess: (schema: SchemaName, table: string) => void;
  onImportRecorded?: (entry: {
    fileName: string;
    schema: SchemaName;
    tableName: string;
    rows: number;
    operation: UploadMode;
  }) => void;
}

export function DataUploadPage({ onUploadSuccess, onImportRecorded }: DataUploadPageProps) {
  const [showConnectors, setShowConnectors] = useState(true);
  const [file, setFile] = useState<File | null>(null);
  const [previewCols, setPreviewCols] = useState<string[]>([]);
  const [previewRows, setPreviewRows] = useState<string[][]>([]);
  const [schemaName, setSchemaName] = useState<SchemaName>("bronze");
  const [tableName, setTableName] = useState("");
  const [mode, setMode] = useState<UploadMode>("replace");
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<UploadCSVResponse | null>(null);
  const [error, setError] = useState<string | null>(null);

  const handleFileChange = (selected: File | null) => {
    setFile(selected);
    setResult(null);
    setError(null);
    if (!selected) {
      setPreviewCols([]);
      setPreviewRows([]);
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      const lines = String(reader.result)
        .split(/\r?\n/)
        .filter((l) => l.trim().length > 0);
      if (lines.length === 0) return;
      const parseLine = (l: string) =>
        l.split(",").map((c) => c.trim().replace(/^"|"$/g, ""));
      setPreviewCols(parseLine(lines[0]));
      setPreviewRows(lines.slice(1, 6).map(parseLine));
    };
    reader.readAsText(selected);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!file) {
      setError("Selecciona un archivo CSV primero.");
      return;
    }
    try {
      setLoading(true);
      setError(null);
      const res = await workspaceApi.uploadCsv(file, schemaName, tableName, mode);
      setResult(res);
      onImportRecorded?.({
        fileName: file.name,
        schema: res.schema_name,
        tableName: res.table_name,
        rows: res.rows_inserted,
        operation: res.mode,
      });
      onUploadSuccess(res.schema_name, res.table_name);
    } catch (err) {
      setError(getErrorMessage(err));
    } finally {
      setLoading(false);
    }
  };

  const connectors = [
    {
      title: "Load CSV into a Table",
      desc: "Sube un archivo .csv local hacia SQLite (Append / Replace).",
      icon: <FileSpreadsheet size={18} className="text-brand" />,
      active: true,
    },
    {
      title: "AWS S3",
      desc: "Importación futura desde buckets S3 / Parquet / Delta.",
      icon: <Cloud size={18} className="text-amber-500" />,
      active: false,
    },
    {
      title: "SAP Connector",
      desc: "Extracción programada de movimientos SAP (MSEG / Inventario).",
      icon: <Server size={18} className="text-violet-500" />,
      active: false,
    },
    {
      title: "Meta Ads API",
      desc: "Sincronización de campañas, gasto y conversiones.",
      icon: <Globe size={18} className="text-blue-500" />,
      active: false,
    },
    {
      title: "PostgreSQL / MySQL",
      desc: "Conexión futura a bases de datos relacionales externas.",
      icon: <Database size={18} className="text-emerald-600" />,
      active: false,
    },
    {
      title: "Import from URL / API",
      desc: "Ingesta directa desde endpoints REST o archivos remotos.",
      icon: <Link2 size={18} className="text-slate-500" />,
      active: false,
    },
  ];

  return (
    <div className="p-7 max-w-5xl space-y-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold text-slate-900">Add data</h2>
          <p className="text-sm text-slate-500 mt-1">
            Bring your data into TEINOR DATA WORKSPACE. Hoy está activo el conector CSV real hacia SQLite.
          </p>
        </div>
        <button
          type="button"
          onClick={() => setShowConnectors((v) => !v)}
          className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs text-slate-600"
        >
          {showConnectors ? "Ocultar conectores" : "Ver conectores"}
        </button>
      </div>

      {showConnectors && (
        <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
          {connectors.map((c) => (
            <div
              key={c.title}
              className={`border rounded-lg p-4 bg-white flex flex-col gap-2 ${
                c.active
                  ? "border-brand ring-1 ring-brand/20"
                  : "border-slate-200 opacity-75"
              }`}
            >
              <div className="flex items-center justify-between gap-2">
                <span className="inline-flex items-center gap-2 text-sm font-medium text-slate-800">
                  {c.icon}
                  {c.title}
                </span>
                <span
                  className={`px-2 py-0.5 rounded-full text-[10px] font-medium ${
                    c.active
                      ? "bg-emerald-50 text-emerald-700"
                      : "bg-slate-100 text-slate-500"
                  }`}
                >
                  {c.active ? "Activo (API)" : "Próximamente"}
                </span>
              </div>
              <p className="text-xs text-slate-500">{c.desc}</p>
            </div>
          ))}
        </div>
      )}

      <form
        onSubmit={handleSubmit}
        className="border border-slate-200 rounded-lg p-5 bg-white space-y-4 max-w-3xl"
      >
        <div>
          <label className="block text-sm font-medium text-slate-700 mb-1.5">
            Archivo CSV
          </label>
          <input
            type="file"
            accept=".csv"
            onChange={(e) => handleFileChange(e.target.files?.[0] ?? null)}
            className="text-sm"
          />
        </div>

        {previewCols.length > 0 && (
          <div className="space-y-1.5">
            <div className="text-xs font-medium text-slate-500">
              Vista previa local (primeras 5 filas)
            </div>
            <DataTable columns={previewCols} rows={previewRows} />
          </div>
        )}

        <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label className="block text-sm font-medium text-slate-700 mb-1">
              Esquema
            </label>
            <select
              value={schemaName}
              onChange={(e) => setSchemaName(e.target.value as SchemaName)}
              className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
            >
              <option value="bronze">bronze</option>
              <option value="silver">silver</option>
              <option value="gold">gold</option>
            </select>
          </div>
          <div>
            <label className="block text-sm font-medium text-slate-700 mb-1">
              Modo de escritura
            </label>
            <select
              value={mode}
              onChange={(e) => setMode(e.target.value as UploadMode)}
              className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
            >
              <option value="replace">replace (reemplazar)</option>
              <option value="append">append (agregar)</option>
            </select>
          </div>
        </div>

        <div>
          <label className="block text-sm font-medium text-slate-700 mb-1">
            Nombre de tabla (opcional)
          </label>
          <input
            type="text"
            value={tableName}
            onChange={(e) => setTableName(e.target.value)}
            placeholder="Por defecto usa el nombre del archivo"
            className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm"
          />
        </div>

        {error && (
          <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
            {error}
          </div>
        )}

        {result && (
          <div className="p-3 rounded-lg bg-green-50 border border-green-200 text-sm text-green-800">
            Tabla <strong>{result.schema_name}.{result.table_name}</strong> actualizada (
            {result.rows_inserted} filas insertadas, {result.total_rows} en total).
          </div>
        )}

        <button
          type="submit"
          disabled={loading}
          className="px-4 py-2 rounded-md bg-brand hover:bg-brand-hover disabled:opacity-60 text-white text-sm font-medium inline-flex items-center gap-2"
        >
          <Upload size={16} /> {loading ? "Importando..." : "Importar CSV"}
        </button>
      </form>
    </div>
  );
}
