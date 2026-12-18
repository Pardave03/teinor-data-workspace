import { useMemo, useState } from "react";
import {
  BarChart3,
  Bookmark,
  Bot,
  Cpu,
  LayoutGrid,
  Search,
  Table2,
} from "lucide-react";
import type {
  AgentDefinition,
  CustomDashboard,
  DatabaseTreeResponse,
  MlModelItem,
  SavedQueryLocal,
  SchemaName,
  WorkspaceAppItem,
} from "../types/api";

interface SearchPageProps {
  dbTree: DatabaseTreeResponse | null;
  savedQueries: SavedQueryLocal[];
  dashboards: CustomDashboard[];
  agents: AgentDefinition[];
  models: MlModelItem[];
  apps: WorkspaceAppItem[];
  onOpenTable: (schema: SchemaName, table: string) => void;
  onOpenSql: (sql: string, title: string) => void;
  onGo: (section: "dashboards" | "ai-agents" | "ml-models" | "apps") => void;
}

interface SearchResult {
  id: string;
  kind: "Tabla (API)" | "Saved Query" | "Dashboard" | "Agente IA" | "Modelo ML" | "App";
  title: string;
  subtitle: string;
  icon: React.ReactNode;
  onClick: () => void;
}

export function SearchPage({
  dbTree,
  savedQueries,
  dashboards,
  agents,
  models,
  apps,
  onOpenTable,
  onOpenSql,
  onGo,
}: SearchPageProps) {
  const [query, setQuery] = useState("");

  const allItems = useMemo<SearchResult[]>(() => {
    const list: SearchResult[] = [];
    (["bronze", "silver", "gold"] as SchemaName[]).forEach((schema) => {
      (dbTree?.schemas?.[schema] ?? []).forEach((tbl) => {
        list.push({
          id: `tbl-${schema}-${tbl}`,
          kind: "Tabla (API)",
          title: `${schema}.${tbl}`,
          subtitle: "Tabla real registrada en SQLite (Horizon Catalog)",
          icon: <Table2 size={15} className="text-emerald-600" />,
          onClick: () => onOpenTable(schema, tbl),
        });
      });
    });
    savedQueries.forEach((sq) => {
      list.push({
        id: `sq-${sq.id}`,
        kind: "Saved Query",
        title: sq.name,
        subtitle: `${sq.folder} · ${sq.description || sq.sql.slice(0, 60)}`,
        icon: <Bookmark size={15} className="text-brand" />,
        onClick: () => onOpenSql(sq.sql, sq.name),
      });
    });
    dashboards.forEach((d) => {
      list.push({
        id: `d-${d.id}`,
        kind: "Dashboard",
        title: d.name,
        subtitle: d.description,
        icon: <BarChart3 size={15} className="text-blue-600" />,
        onClick: () => onGo("dashboards"),
      });
    });
    agents.forEach((ag) => {
      list.push({
        id: `ag-${ag.id}`,
        kind: "Agente IA",
        title: ag.name,
        subtitle: ag.description,
        icon: <Bot size={15} className="text-violet-600" />,
        onClick: () => onGo("ai-agents"),
      });
    });
    models.forEach((m) => {
      list.push({
        id: `ml-${m.id}`,
        kind: "Modelo ML",
        title: m.name,
        subtitle: `${m.framework} · ${m.task} · ${m.database}.${m.schema}`,
        icon: <Cpu size={15} className="text-amber-600" />,
        onClick: () => onGo("ml-models"),
      });
    });
    apps.forEach((a) => {
      list.push({
        id: `app-${a.id}`,
        kind: "App",
        title: a.name,
        subtitle: a.description,
        icon: <LayoutGrid size={15} className="text-slate-600" />,
        onClick: () => onGo("apps"),
      });
    });
    return list;
  }, [dbTree, savedQueries, dashboards, agents, models, apps, onOpenTable, onOpenSql, onGo]);

  const term = query.trim().toLowerCase();
  const matches = term
    ? allItems.filter(
        (it) =>
          it.title.toLowerCase().includes(term) ||
          it.subtitle.toLowerCase().includes(term) ||
          it.kind.toLowerCase().includes(term)
      )
    : [];

  return (
    <div className="p-8 max-w-4xl mx-auto space-y-6">
      <div className="space-y-1">
        <div className="text-xs font-medium text-brand">Horizon Catalog</div>
        <h2 className="text-2xl font-semibold text-slate-900">Universal Search</h2>
      </div>

      <div className="relative">
        <Search size={18} className="absolute left-3.5 top-3 text-slate-400" />
        <input
          type="text"
          autoFocus
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Buscar tablas, Saved Queries, dashboards, agentes IA, modelos ML o apps..."
          className="w-full pl-11 pr-4 py-2.5 border border-brand/70 rounded-lg text-sm bg-white shadow-sm focus:outline-none focus:ring-2 focus:ring-brand/30"
        />
      </div>

      {!term ? (
        <div className="py-16 text-center space-y-3">
          <div className="w-12 h-12 rounded-full bg-slate-100 text-slate-400 grid place-items-center mx-auto">
            <Search size={22} />
          </div>
          <div className="text-base font-medium text-slate-700">
            Welcome to Universal Search
          </div>
          <p className="text-xs text-slate-500 max-w-md mx-auto">
            Encuentra al instante {allItems.length} elementos entre tablas reales (SQLite), Saved Queries, Dashboards, Agentes IA, Modelos ML y Apps.
          </p>
        </div>
      ) : matches.length === 0 ? (
        <div className="border border-slate-200 rounded-lg bg-white p-8 text-center text-sm text-slate-500">
          No se encontraron resultados para <strong>“{query}”</strong>.
        </div>
      ) : (
        <div className="border border-slate-200 rounded-lg bg-white divide-y divide-slate-100">
          {matches.map((item) => (
            <button
              key={item.id}
              type="button"
              onClick={item.onClick}
              className="w-full px-4 py-3 flex items-center justify-between gap-4 hover:bg-slate-50 text-left"
            >
              <div className="flex items-center gap-3 min-w-0">
                <span className="shrink-0">{item.icon}</span>
                <div className="min-w-0">
                  <div className="text-sm font-medium text-slate-800 truncate">{item.title}</div>
                  <div className="text-xs text-slate-500 truncate">{item.subtitle}</div>
                </div>
              </div>
              <span className="px-2 py-0.5 rounded-full bg-slate-100 text-[10px] font-medium text-slate-600 shrink-0">
                {item.kind}
              </span>
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
