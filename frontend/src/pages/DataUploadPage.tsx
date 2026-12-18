import { useState } from "react";
import { Upload } from "lucide-react";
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

  return (
    <div className="p-7 max-w-3xl space-y-5">
      <div>
        <h2 className="text-xl font-semibold text-slate-900">Data Upload</h2>
        <p className="text-sm text-slate-500 mt-1">
          Importa un archivo CSV a SQLite y regístralo en el catálogo.
        </p>
      </div>

      <form
        onSubmit={handleSubmit}
        className="border border-slate-200 rounded-lg p-5 bg-white space-y-4"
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
