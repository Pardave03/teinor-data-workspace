import { useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  Database,
  Folder,
  Plus,
  RefreshCw,
  Table2,
} from "lucide-react";
import type { DatabaseTreeResponse, SchemaName, TabItem } from "../types/api";

interface SidebarProps {
  panelTab: "ws" | "db";
  onChangePanelTab: (tab: "ws" | "db") => void;
  dbTree: DatabaseTreeResponse | null;
  dbLoading: boolean;
  onRefreshDb: () => void;
  onOpenTable: (schema: SchemaName, table: string) => void;
  sqlTabs: Extract<TabItem, { type: "sql" }>[];
  activeTabId: string;
  onSelectTab: (id: string) => void;
  onNewSql: () => void;
}

export function Sidebar({
  panelTab,
  onChangePanelTab,
  dbTree,
  dbLoading,
  onRefreshDb,
  onOpenTable,
  sqlTabs,
  activeTabId,
  onSelectTab,
  onNewSql,
}: SidebarProps) {
  const [openSchemas, setOpenSchemas] = useState<Record<string, boolean>>({
    bronze: true,
    silver: true,
    gold: true,
  });

  return (
    <aside className="w-[260px] border-r border-slate-200 bg-slate-50/70 flex flex-col shrink-0">
      <div className="h-10 border-b border-slate-200 px-2 flex items-center gap-1 bg-white">
        <button
          type="button"
          onClick={() => onChangePanelTab("ws")}
          className={`px-2.5 py-2 text-xs font-medium border-b-2 transition-colors ${
            panelTab === "ws"
              ? "border-brand text-brand"
              : "border-transparent text-slate-500 hover:text-slate-800"
          }`}
        >
          Workspaces
        </button>
        <button
          type="button"
          onClick={() => onChangePanelTab("db")}
          className={`px-2.5 py-2 text-xs font-medium border-b-2 transition-colors ${
            panelTab === "db"
              ? "border-brand text-brand"
              : "border-transparent text-slate-500 hover:text-slate-800"
          }`}
        >
          Databases
        </button>
        <div className="flex-1" />
        {panelTab === "ws" ? (
          <button
            type="button"
            title="Nuevo archivo SQL"
            onClick={onNewSql}
            className="p-1.5 rounded hover:bg-slate-100 text-slate-600"
          >
            <Plus size={15} />
          </button>
        ) : (
          <button
            type="button"
            title="Actualizar catálogo"
            onClick={onRefreshDb}
            className="p-1.5 rounded hover:bg-slate-100 text-slate-600"
          >
            <RefreshCw size={14} className={dbLoading ? "animate-spin" : ""} />
          </button>
        )}
      </div>

      <div className="flex-1 overflow-auto p-2 text-sm">
        {panelTab === "ws" ? (
          <div className="space-y-1">
            <div className="px-2 py-1 text-xs text-slate-500 flex items-center justify-between">
              <span>Sesión actual (sin persistencia)</span>
            </div>
            {sqlTabs.length === 0 ? (
              <div className="px-2 py-3 text-xs text-slate-400">
                No hay consultas abiertas. Crea una con +.
              </div>
            ) : (
              sqlTabs.map((t) => (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => onSelectTab(t.id)}
                  className={`w-full flex items-center gap-2 px-2 py-1.5 rounded-md text-left text-xs ${
                    activeTabId === t.id
                      ? "bg-brand-soft text-brand font-medium"
                      : "text-slate-700 hover:bg-slate-100"
                  }`}
                >
                  <span className="text-[9px] font-bold border border-current rounded px-1 leading-tight">
                    SQL
                  </span>
                  <span className="truncate">{t.title}</span>
                </button>
              ))
            )}
          </div>
        ) : (
          <div className="space-y-1">
            <div className="flex items-center gap-1.5 px-2 py-1 text-xs font-medium text-slate-700">
              <Database size={14} className="text-brand" />
              <span>teinor.db (SQLite)</span>
            </div>
            {(["bronze", "silver", "gold"] as SchemaName[]).map((schema) => {
              const tables = dbTree?.schemas?.[schema] ?? [];
              const isOpen = !!openSchemas[schema];
              return (
                <div key={schema}>
                  <button
                    type="button"
                    onClick={() =>
                      setOpenSchemas((prev) => ({ ...prev, [schema]: !prev[schema] }))
                    }
                    className="w-full flex items-center gap-1.5 px-3 py-1.5 rounded-md hover:bg-slate-100 text-xs text-slate-700"
                  >
                    {isOpen ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                    <Folder size={14} className="text-slate-500" />
                    <span className="font-medium">{schema}</span>
                    <span className="ml-auto text-[11px] text-slate-400">{tables.length}</span>
                  </button>
                  {isOpen && (
                    <div className="pl-7 space-y-0.5">
                      {tables.length === 0 ? (
                        <div className="px-2 py-1 text-[11px] text-slate-400">Sin tablas</div>
                      ) : (
                        tables.map((tbl) => (
                          <button
                            key={tbl}
                            type="button"
                            onClick={() => onOpenTable(schema, tbl)}
                            className="w-full flex items-center gap-1.5 px-2 py-1 rounded-md hover:bg-slate-100 text-xs text-slate-700 text-left"
                          >
                            <Table2 size={13} className="text-slate-500 shrink-0" />
                            <span className="truncate">{tbl}</span>
                          </button>
                        ))
                      )}
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
    </aside>
  );
}
