import { useEffect, useMemo, useState } from "react";
import { Database, FolderTree, Play, RefreshCw, Save, Search, Table2 } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import type {
  CatalogDescriptionsMap,
  DatabaseTreeResponse,
  SchemaName,
  TableDetailResponse,
} from "../types/api";

interface DataCatalogPageProps {
  mode: "databases" | "schemas" | "tables" | "data-catalog";
  dbTree: DatabaseTreeResponse | null;
  dbLoading: boolean;
  descriptions: CatalogDescriptionsMap;
  showMockNotices: boolean;
  onRefreshDb: () => void;
  onSaveDescription: (
    fullKey: string,
    patch: { description?: string; owner?: string; columnName?: string; columnDescription?: string }
  ) => void;
  onOpenTableExplorer: (schema: SchemaName, table: string) => void;
  onOpenInWorksheet: (sql: string, title: string) => void;
}

export function DataCatalogPage({
  mode,
  dbTree,
  dbLoading,
  descriptions,
  showMockNotices,
  onRefreshDb,
  onSaveDescription,
  onOpenTableExplorer,
  onOpenInWorksheet,
}: DataCatalogPageProps) {
  const [search, setSearch] = useState("");
  const [schemaFilter, setSchemaFilter] = useState<"" | SchemaName>("");
  const [selected, setSelected] = useState<{ schema: SchemaName; table: string } | null>(null);
  const [detail, setDetail] = useState<TableDetailResponse | null>(null);
  const [detailLoading, setDetailLoading] = useState(false);
  const [detailError, setDetailError] = useState<string | null>(null);

  const [tableDescDraft, setTableDescDraft] = useState("");
  const [ownerDraft, setOwnerDraft] = useState("");
  const [colDrafts, setColDrafts] = useState<Record<string, string>>({});

  const allTables = useMemo(() => {
    const rows: { schema: SchemaName; table: string }[] = [];
    (["bronze", "silver", "gold"] as SchemaName[]).forEach((schema) => {
      (dbTree?.schemas?.[schema] ?? []).forEach((table) => {
        rows.push({ schema, table });
      });
    });
    return rows;
  }, [dbTree]);

  const filteredTables = useMemo(() => {
    const q = search.trim().toLowerCase();
    return allTables.filter((item) => {
      if (schemaFilter && item.schema !== schemaFilter) return false;
      if (!q) return true;
      return (
        item.table.toLowerCase().includes(q) ||
        item.schema.toLowerCase().includes(q)
      );
    });
  }, [allTables, search, schemaFilter]);

  useEffect(() => {
    if (!selected && allTables.length > 0 && mode === "data-catalog") {
      setSelected(allTables[0]);
    }
  }, [allTables, selected, mode]);

  useEffect(() => {
    if (!selected) {
      setDetail(null);
      return;
    }
    let active = true;
    (async () => {
      try {
        setDetailLoading(true);
        setDetailError(null);
        const res = await workspaceApi.getTableDetails(selected.schema, selected.table);
        if (!active) return;
        setDetail(res);
        const fullKey = `${selected.schema}.${selected.table}`;
        const savedMeta = descriptions[fullKey];
        setTableDescDraft(savedMeta?.description ?? "");
        setOwnerDraft(savedMeta?.owner ?? "");
        const nextCols: Record<string, string> = {};
        res.columns.forEach((c) => {
          nextCols[c.name] = savedMeta?.columns?.[c.name] ?? "";
        });
        setColDrafts(nextCols);
      } catch (err) {
        if (active) setDetailError(getErrorMessage(err));
      } finally {
        if (active) setDetailLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, [selected, descriptions]);

  const titles: Record<DataCatalogPageProps["mode"], { title: string; desc: string }> = {
    databases: {
      title: "Databases",
      desc: "Bases de datos registradas en Horizon Catalog (SQLite backend actual).",
    },
    schemas: {
      title: "Schemas",
      desc: "Esquemas Bronze, Silver y Gold con el conteo real de tablas.",
    },
    tables: {
      title: "Tables",
      desc: "Listado completo de tablas registradas en todos los esquemas.",
    },
    "data-catalog": {
      title: "Data Catalog",
      desc: "Explora esquemas, tablas, columnas y tipos de datos reales. Incluye espacio para documentar descripciones de tablas y columnas.",
    },
  };

  const fullKey = selected ? `${selected.schema}.${selected.table}` : "";

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title={titles[mode].title}
        description={titles[mode].desc}
        badge={mode === "data-catalog" ? "mixed" : "api"}
        badgeLabel={
          mode === "data-catalog"
            ? "Esquemas/columnas API + descripciones locales"
            : "Conectado a /api/databases/tree"
        }
        actions={
          <button
            type="button"
            onClick={onRefreshDb}
            className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
          >
            <RefreshCw size={14} className={dbLoading ? "animate-spin" : ""} /> Actualizar
          </button>
        }
      />

      {mode === "data-catalog" && (
        <MockDataBanner
          visible={showMockNotices}
          message="Las tablas, columnas y tipos vienen en vivo de SQLite (/api/databases/tables/{schema}/{table}). Las descripciones editables y el propietario se guardan temporalmente en localStorage (pendiente de endpoint de catálogo)."
        />
      )}

      {mode === "databases" && (
        <div className="border border-slate-200 rounded-lg bg-white overflow-hidden">
          <table className="w-full text-left text-sm border-collapse">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-4 py-2.5 font-medium text-slate-600">Base de datos</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Motor</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Esquemas</th>
                <th className="px-4 py-2.5 font-medium text-slate-600 text-right">Tablas</th>
              </tr>
            </thead>
            <tbody>
              <tr className="hover:bg-slate-50">
                <td className="px-4 py-3 font-medium text-slate-800 inline-flex items-center gap-2">
                  <Database size={15} className="text-brand" /> teinor.db
                </td>
                <td className="px-4 py-3 text-slate-600 text-xs">SQLite (backend/data/teinor.db)</td>
                <td className="px-4 py-3 text-slate-600 text-xs">bronze, silver, gold</td>
                <td className="px-4 py-3 text-right font-semibold">{allTables.length}</td>
              </tr>
            </tbody>
          </table>
        </div>
      )}

      {mode === "schemas" && (
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
          {(["bronze", "silver", "gold"] as SchemaName[]).map((schema) => {
            const list = dbTree?.schemas?.[schema] ?? [];
            return (
              <div key={schema} className="border border-slate-200 rounded-lg bg-white p-4 space-y-3">
                <div className="flex items-center justify-between">
                  <span className="inline-flex items-center gap-2 font-semibold text-slate-800 capitalize">
                    <FolderTree size={16} className="text-brand" /> {schema}
                  </span>
                  <span className="px-2 py-0.5 rounded-full bg-slate-100 text-xs text-slate-600">
                    {list.length} tablas
                  </span>
                </div>
                {list.length === 0 ? (
                  <p className="text-xs text-slate-400">Sin tablas registradas todavía.</p>
                ) : (
                  <div className="space-y-1">
                    {list.map((tbl) => (
                      <button
                        key={tbl}
                        type="button"
                        onClick={() => onOpenTableExplorer(schema, tbl)}
                        className="w-full px-2.5 py-1.5 rounded hover:bg-slate-50 text-left text-xs text-slate-700 flex items-center justify-between"
                      >
                        <span className="inline-flex items-center gap-1.5">
                          <Table2 size={12} className="text-slate-400" /> {tbl}
                        </span>
                        <span className="text-brand">Ver</span>
                      </button>
                    ))}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}

      {(mode === "tables" || mode === "data-catalog") && (
        <div className="flex flex-wrap gap-3">
          <div className="relative">
            <Search size={14} className="absolute left-3 top-2.5 text-slate-400" />
            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Buscar tabla o esquema..."
              className="pl-8 pr-3 py-1.5 border border-slate-200 rounded-md text-sm w-64 bg-white"
            />
          </div>
          <select
            value={schemaFilter}
            onChange={(e) => setSchemaFilter(e.target.value as "" | SchemaName)}
            className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
          >
            <option value="">Todos los esquemas ({allTables.length})</option>
            <option value="bronze">bronze</option>
            <option value="silver">silver</option>
            <option value="gold">gold</option>
          </select>
        </div>
      )}

      {mode === "tables" && (
        <div className="border border-slate-200 rounded-lg bg-white overflow-auto">
          <table className="w-full text-left text-sm border-collapse">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-4 py-2 font-medium text-slate-600">Tabla</th>
                <th className="px-4 py-2 font-medium text-slate-600">Esquema</th>
                <th className="px-4 py-2 font-medium text-slate-600">Descripción (local)</th>
                <th className="px-4 py-2 font-medium text-slate-600 text-right">Acciones</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {filteredTables.length === 0 ? (
                <tr>
                  <td colSpan={4} className="px-4 py-8 text-center text-slate-500">
                    No se encontraron tablas. Carga un CSV desde Upload Data.
                  </td>
                </tr>
              ) : (
                filteredTables.map(({ schema, table }) => (
                  <tr key={`${schema}.${table}`} className="hover:bg-slate-50">
                    <td className="px-4 py-2.5 font-medium text-slate-800">{table}</td>
                    <td className="px-4 py-2.5 text-xs uppercase text-slate-500">{schema}</td>
                    <td className="px-4 py-2.5 text-xs text-slate-500">
                      {descriptions[`${schema}.${table}`]?.description || "Sin descripción"}
                    </td>
                    <td className="px-4 py-2.5 text-right whitespace-nowrap space-x-1.5">
                      <button
                        type="button"
                        onClick={() => onOpenTableExplorer(schema, table)}
                        className="px-2.5 py-1 rounded border border-slate-200 hover:bg-slate-100 text-xs"
                      >
                        Explorar
                      </button>
                      <button
                        type="button"
                        onClick={() =>
                          onOpenInWorksheet(`SELECT *\nFROM ${table}\nLIMIT 100;`, `${table}.sql`)
                        }
                        className="px-2.5 py-1 rounded bg-brand hover:bg-brand-hover text-white text-xs inline-flex items-center gap-1"
                      >
                        <Play size={11} /> SQL
                      </button>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      )}

      {mode === "data-catalog" && (
        <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
          <div className="border border-slate-200 rounded-lg bg-white overflow-hidden">
            <div className="px-3.5 py-2.5 bg-slate-50 border-b border-slate-200 text-xs font-semibold text-slate-600">
              Tablas ({filteredTables.length})
            </div>
            <div className="max-h-[480px] overflow-auto divide-y divide-slate-100">
              {filteredTables.length === 0 ? (
                <div className="p-4 text-xs text-slate-500">
                  No hay tablas registradas aún. Sube un CSV en Upload Data.
                </div>
              ) : (
                filteredTables.map(({ schema, table }) => {
                  const isSel = selected?.schema === schema && selected?.table === table;
                  return (
                    <button
                      key={`${schema}.${table}`}
                      type="button"
                      onClick={() => setSelected({ schema, table })}
                      className={`w-full px-3.5 py-2.5 text-left hover:bg-slate-50 ${
                        isSel ? "bg-brand-soft/60" : ""
                      }`}
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-semibold text-slate-800 truncate">
                          {table}
                        </span>
                        <span className="text-[10px] uppercase text-slate-400">{schema}</span>
                      </div>
                      <div className="text-[11px] text-slate-400 truncate mt-0.5">
                        {descriptions[`${schema}.${table}`]?.description || "Sin descripción"}
                      </div>
                    </button>
                  );
                })
              )}
            </div>
          </div>

          <div className="lg:col-span-2 border border-slate-200 rounded-lg bg-white p-5 space-y-4">
            {detailLoading && <div className="text-sm text-slate-500">Cargando metadatos...</div>}
            {detailError && <div className="text-sm text-red-600">{detailError}</div>}
            {!detailLoading && !detail && (
              <div className="py-12 text-center text-sm text-slate-400">
                Selecciona una tabla de la lista para ver sus columnas y editar su documentación.
              </div>
            )}
            {!detailLoading && detail && selected && (
              <>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div>
                    <h3 className="text-base font-semibold text-slate-900">
                      {selected.schema}.{detail.table_name}
                    </h3>
                    <p className="text-xs text-slate-500">
                      {detail.row_count.toLocaleString("es-PE")} registros · {detail.columns.length} columnas
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      type="button"
                      onClick={() => onOpenTableExplorer(selected.schema, selected.table)}
                      className="px-2.5 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs"
                    >
                      Ver preview
                    </button>
                    <button
                      type="button"
                      onClick={() =>
                        onOpenInWorksheet(
                          `SELECT *\nFROM ${detail.table_name}\nLIMIT 100;`,
                          `${detail.table_name}.sql`
                        )
                      }
                      className="px-3 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1"
                    >
                      <Play size={12} /> Abrir SQL
                    </button>
                  </div>
                </div>

                {/* Descripción de la tabla */}
                <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 p-3.5 rounded-lg bg-slate-50 border border-slate-200">
                  <div className="sm:col-span-2">
                    <label className="block text-[11px] font-medium text-slate-600 mb-1">
                      Descripción de la tabla (local)
                    </label>
                    <input
                      type="text"
                      value={tableDescDraft}
                      onChange={(e) => setTableDescDraft(e.target.value)}
                      placeholder="Ej. Registro consolidado de ventas diarias"
                      className="w-full px-2.5 py-1.5 border border-slate-200 rounded bg-white text-xs"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] font-medium text-slate-600 mb-1">
                      Propietario / Equipo
                    </label>
                    <div className="flex gap-1.5">
                      <input
                        type="text"
                        value={ownerDraft}
                        onChange={(e) => setOwnerDraft(e.target.value)}
                        placeholder="Ej. BI / Finanzas"
                        className="flex-1 px-2.5 py-1.5 border border-slate-200 rounded bg-white text-xs"
                      />
                      <button
                        type="button"
                        onClick={() =>
                          onSaveDescription(fullKey, {
                            description: tableDescDraft,
                            owner: ownerDraft,
                          })
                        }
                        className="px-2.5 py-1.5 rounded bg-brand text-white text-xs inline-flex items-center gap-1"
                        title="Guardar descripción local"
                      >
                        <Save size={12} />
                      </button>
                    </div>
                  </div>
                </div>

                {/* Columnas con descripción editable */}
                <div className="border border-slate-200 rounded-lg overflow-auto">
                  <table className="w-full text-left text-xs border-collapse">
                    <thead className="bg-slate-50 border-b border-slate-200">
                      <tr>
                        <th className="px-3 py-2 font-medium text-slate-600">Columna</th>
                        <th className="px-3 py-2 font-medium text-slate-600">Tipo (API)</th>
                        <th className="px-3 py-2 font-medium text-slate-600">Descripción (local)</th>
                        <th className="px-3 py-2 font-medium text-slate-600"></th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-100">
                      {detail.columns.map((c) => (
                        <tr key={c.name}>
                          <td className="px-3 py-2 font-mono font-medium text-slate-800">{c.name}</td>
                          <td className="px-3 py-2 text-slate-500">{c.type}</td>
                          <td className="px-3 py-2">
                            <input
                              type="text"
                              value={colDrafts[c.name] ?? ""}
                              onChange={(e) =>
                                setColDrafts((prev) => ({ ...prev, [c.name]: e.target.value }))
                              }
                              placeholder="Añadir descripción de columna..."
                              className="w-full px-2 py-1 border border-slate-200 rounded text-xs"
                            />
                          </td>
                          <td className="px-3 py-2 text-right">
                            <button
                              type="button"
                              onClick={() =>
                                onSaveDescription(fullKey, {
                                  columnName: c.name,
                                  columnDescription: colDrafts[c.name] ?? "",
                                })
                              }
                              className="px-2 py-1 rounded border border-slate-200 hover:bg-slate-100 text-slate-600"
                              title="Guardar descripción"
                            >
                              Guardar
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
