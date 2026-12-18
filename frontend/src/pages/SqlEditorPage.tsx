import { useRef, useState } from "react";
import { ChevronDown, Play, Save, User } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { DataTable } from "../components/DataTable";
import type { QueryExecuteResponse } from "../types/api";

interface SqlEditorPageProps {
  title: string;
  sql: string;
  onChangeSql: (sql: string) => void;
  onSaveToLibrary?: (sql: string, title: string) => void;
}

const ROLES = [
  "ACCOUNTADMIN",
  "DATA_ENGINEER",
  "ORGADMIN",
  "PUBLIC",
  "SECURITYADMIN",
  "SYSADMIN",
  "USERADMIN",
];

const WAREHOUSES = ["COMPUTE_WH", "ANALYTICS_WH", "TEINOR_LEARNING_WH"];

const SQL_KEYWORDS = new Set([
  "SELECT",
  "FROM",
  "WHERE",
  "GROUP",
  "BY",
  "ORDER",
  "LIMIT",
  "JOIN",
  "LEFT",
  "RIGHT",
  "INNER",
  "OUTER",
  "ON",
  "AS",
  "AND",
  "OR",
  "NOT",
  "NULL",
  "IS",
  "IN",
  "DESC",
  "ASC",
  "DATE",
  "HAVING",
  "WITH",
  "DISTINCT",
  "CASE",
  "WHEN",
  "THEN",
  "ELSE",
  "END",
  "UNION",
  "ALL",
]);

function highlightSql(code: string): string {
  const escaped = code.replace(/&/g, "&amp;").replace(/</g, "&lt;");
  return (
    escaped.replace(
      /(--.*$)|('[^']*')|\b(\d+(?:\.\d+)?)\b|\b([A-Za-z_][A-Za-z0-9_]*)\b(?=\s*\()|\b([A-Za-z_][A-Za-z0-9_]*)\b/gm,
      (match, comment, str, num, fn, word) => {
        if (comment) return `<span class="text-slate-400">${comment}</span>`;
        if (str) return `<span class="text-amber-700">${str}</span>`;
        if (num) return `<span class="text-emerald-700">${num}</span>`;
        if (fn) {
          const cls = SQL_KEYWORDS.has(fn.toUpperCase())
            ? "text-brand font-medium"
            : "text-violet-600";
          return `<span class="${cls}">${fn}</span>`;
        }
        if (word && SQL_KEYWORDS.has(word.toUpperCase())) {
          return `<span class="text-brand font-medium">${word}</span>`;
        }
        return match;
      }
    ) + "\n"
  );
}

export function SqlEditorPage({ title, sql, onChangeSql, onSaveToLibrary }: SqlEditorPageProps) {
  const [limit, setLimit] = useState(500);
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<QueryExecuteResponse | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [resultTab, setResultTab] = useState<"results" | "chart" | "details">("results");

  const [role, setRole] = useState("DATA_ENGINEER");
  const [warehouse, setWarehouse] = useState("COMPUTE_WH");
  const [ctxOpen, setCtxOpen] = useState(false);

  const preRef = useRef<HTMLPreElement>(null);
  const gutRef = useRef<HTMLDivElement>(null);

  const handleRun = async () => {
    if (!sql.trim()) {
      setError("Escribe una consulta SQL antes de ejecutar.");
      return;
    }
    try {
      setLoading(true);
      setError(null);
      const res = await workspaceApi.executeQuery(sql, limit);
      setResult(res);
      setResultTab("results");
    } catch (err) {
      setResult(null);
      setError(getErrorMessage(err));
    } finally {
      setLoading(false);
    }
  };

  const syncScroll = (ta: HTMLTextAreaElement) => {
    if (preRef.current) {
      preRef.current.scrollTop = ta.scrollTop;
      preRef.current.scrollLeft = ta.scrollLeft;
    }
    if (gutRef.current) {
      gutRef.current.scrollTop = ta.scrollTop;
    }
  };

  const lineCount = Math.max(1, sql.split("\n").length);

  const canChart =
    result &&
    result.rows.length > 0 &&
    typeof result.rows[0][result.columns.length - 1] === "number";

  const chartItems = canChart
    ? result!.rows.slice(0, 15).map((r) => {
        const lastIdx = result!.columns.length - 1;
        const label = r.slice(0, lastIdx).join(" · ") || "Item";
        const value = Number(r[lastIdx]) || 0;
        return { label, value };
      })
    : [];

  const maxChartVal = chartItems.length
    ? Math.max(...chartItems.map((i) => i.value), 1)
    : 1;

  return (
    <div className="flex flex-col h-full">
      <div className="px-5 py-2 border-b border-slate-200 bg-white flex flex-wrap items-center gap-2.5">
        <span className="text-xs text-slate-500">
          My Workspace › <strong className="text-slate-800 font-medium">{title}</strong>
        </span>

        <div className="flex-1" />

        <div className="relative">
          <button
            type="button"
            onClick={() => setCtxOpen((o) => !o)}
            className="px-2.5 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs flex items-center gap-1.5 text-slate-700"
          >
            <User size={13} className="text-slate-500" />
            <span className="font-medium">{role}</span>
            <span className="w-2 h-2 rounded-full bg-emerald-500 inline-block" />
            <span>{warehouse}</span>
            <span className="text-slate-400">(X-Small)</span>
            <ChevronDown size={13} className="text-slate-400" />
          </button>

          {ctxOpen && (
            <div className="absolute right-0 mt-1.5 w-[440px] bg-white border border-slate-200 rounded-lg shadow-lg z-30 grid grid-cols-2 divide-x divide-slate-200 p-2">
              <div className="pr-2 space-y-0.5 max-h-60 overflow-auto">
                <div className="px-2 py-1 text-[11px] font-semibold text-slate-400 uppercase">
                  Role
                </div>
                {ROLES.map((r) => (
                  <button
                    key={r}
                    type="button"
                    onClick={() => {
                      setRole(r);
                      setCtxOpen(false);
                    }}
                    className={`w-full text-left px-2 py-1.5 rounded text-xs flex items-center justify-between ${
                      role === r ? "bg-brand-soft text-brand font-medium" : "hover:bg-slate-100"
                    }`}
                  >
                    <span>{r}</span>
                    {role === r && <span>✓</span>}
                  </button>
                ))}
              </div>
              <div className="pl-2 space-y-0.5 max-h-60 overflow-auto">
                <div className="px-2 py-1 text-[11px] font-semibold text-slate-400 uppercase">
                  Warehouse
                </div>
                {WAREHOUSES.map((w) => (
                  <button
                    key={w}
                    type="button"
                    onClick={() => {
                      setWarehouse(w);
                      setCtxOpen(false);
                    }}
                    className={`w-full text-left px-2 py-1.5 rounded text-xs flex items-center justify-between ${
                      warehouse === w
                        ? "bg-brand-soft text-brand font-medium"
                        : "hover:bg-slate-100"
                    }`}
                  >
                    <span>{w}</span>
                    <span className="text-slate-400 text-[11px]">X-Small</span>
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>

        <label className="text-xs text-slate-600 flex items-center gap-1.5">
          Límite:
          <select
            value={limit}
            onChange={(e) => setLimit(Number(e.target.value))}
            className="border border-slate-200 rounded px-2 py-1 text-xs bg-white"
          >
            <option value={50}>50</option>
            <option value={100}>100</option>
            <option value={500}>500</option>
            <option value={1000}>1000</option>
          </select>
        </label>

        {onSaveToLibrary && (
          <button
            type="button"
            disabled={!sql.trim()}
            onClick={() => onSaveToLibrary(sql, title)}
            className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 disabled:opacity-50 text-xs font-medium inline-flex items-center gap-1.5 text-slate-700"
          >
            <Save size={13} /> Guardar en Saved Queries
          </button>
        )}

        <button
          type="button"
          disabled={loading}
          onClick={handleRun}
          className="px-3.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover disabled:opacity-60 text-white text-xs font-medium inline-flex items-center gap-1.5"
        >
          <Play size={14} /> {loading ? "Ejecutando..." : "Ejecutar"}
        </button>
      </div>

      <div className="h-52 border-b border-slate-200 flex bg-white overflow-hidden">
        <div
          ref={gutRef}
          className="w-12 py-3 pr-3 text-right font-mono text-[13px] leading-5 text-slate-400 bg-slate-50/70 border-r border-slate-200 select-none overflow-hidden"
        >
          {Array.from({ length: lineCount }, (_, i) => (
            <div key={i}>{i + 1}</div>
          ))}
        </div>
        <div className="relative flex-1 overflow-hidden">
          <pre
            ref={preRef}
            aria-hidden="true"
            className="m-0 p-3 font-mono text-[13px] leading-5 whitespace-pre pointer-events-none overflow-hidden absolute inset-0 text-slate-800"
            dangerouslySetInnerHTML={{ __html: highlightSql(sql) }}
          />
          <textarea
            value={sql}
            onChange={(e) => onChangeSql(e.target.value)}
            onScroll={(e) => syncScroll(e.currentTarget)}
            onKeyDown={(e) => {
              if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
                e.preventDefault();
                handleRun();
              }
            }}
            spellCheck={false}
            placeholder="SELECT * FROM ventas LIMIT 10;"
            className="m-0 p-3 font-mono text-[13px] leading-5 whitespace-pre bg-transparent text-transparent caret-slate-900 resize-none outline-none overflow-auto absolute inset-0 w-full h-full"
          />
        </div>
      </div>

      <div className="flex-1 flex flex-col min-h-0 bg-white">
        <div className="px-4 border-b border-slate-200 flex items-center gap-4">
          {(["results", "chart", "details"] as const).map((t) => (
            <button
              key={t}
              type="button"
              onClick={() => setResultTab(t)}
              className={`py-2 text-xs font-medium border-b-2 capitalize ${
                resultTab === t
                  ? "border-brand text-brand"
                  : "border-transparent text-slate-500 hover:text-slate-800"
              }`}
            >
              {t === "results" ? "Results" : t === "chart" ? "Chart" : "Query details"}
            </button>
          ))}
          <div className="flex-1" />
          {result && (
            <div className="flex items-center gap-2 text-xs text-slate-500">
              <span className="px-2 py-0.5 rounded-full bg-green-100 text-green-800 font-medium">
                {result.status}
              </span>
              <span>{result.row_count} filas</span>
              <span>· {result.duration_ms} ms</span>
            </div>
          )}
        </div>

        <div className="flex-1 overflow-auto p-4">
          {error && (
            <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-sm text-red-700">
              {error}
            </div>
          )}

          {!error && !result && (
            <div className="text-sm text-slate-400">
              Ejecuta una consulta (Ctrl + Enter) para ver los resultados.
            </div>
          )}

          {!error && result && resultTab === "results" && (
            <DataTable columns={result.columns} rows={result.rows} />
          )}

          {!error && result && resultTab === "chart" && (
            canChart ? (
              <div className="space-y-2.5 max-w-3xl">
                {chartItems.map((item, idx) => (
                  <div key={idx} className="flex items-center gap-3 text-xs">
                    <span className="w-48 truncate text-slate-700" title={item.label}>
                      {item.label}
                    </span>
                    <div className="flex-1 bg-slate-100 rounded h-4 overflow-hidden">
                      <div
                        className="bg-brand h-full rounded"
                        style={{ width: `${(item.value / maxChartVal) * 100}%` }}
                      />
                    </div>
                    <span className="w-24 text-right tabular-nums text-slate-600">
                      {item.value.toLocaleString("es-PE")}
                    </span>
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-sm text-slate-400">
                Para graficar, la última columna del resultado debe ser numérica.
              </div>
            )
          )}

          {!error && result && resultTab === "details" && (
            <div className="text-xs text-slate-600 space-y-1.5">
              <div>
                <strong>Query ID:</strong> #{result.id}
              </div>
              <div>
                <strong>Role:</strong> {role} · <strong>Warehouse:</strong> {warehouse} (X-Small)
              </div>
              <div>
                <strong>Estado:</strong> {result.status} · <strong>Duración:</strong>{" "}
                {result.duration_ms} ms
              </div>
              <div>
                <strong>Filas devueltas:</strong> {result.row_count}
              </div>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
