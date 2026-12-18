import { useState } from "react";
import {
  Activity,
  BarChart3,
  BookOpen,
  Bookmark,
  Bot,
  CalendarClock,
  ChevronDown,
  ChevronRight,
  Clock,
  Cpu,
  Database,
  FileCode2,
  FileSearch,
  FlaskConical,
  FolderTree,
  GitBranch,
  History,
  Home,
  KeyRound,
  Layers,
  LayoutGrid,
  MessageSquareText,
  Plus,
  RefreshCw,
  Search,
  Settings,
  Sparkles,
  Table2,
  Upload,
  Users,
  Wand2,
  Wrench,
} from "lucide-react";
import type { DatabaseTreeResponse, SchemaName } from "../types/api";
import type { NavSectionKey } from "./Rail";

interface NavItem {
  key: NavSectionKey;
  label: string;
  icon: React.ReactNode;
  badge?: string;
  preview?: boolean;
}

interface NavCategory {
  id: string;
  label: string;
  items: NavItem[];
  defaultCollapsed?: boolean;
}

interface SidebarProps {
  activeNav: string;
  compact: boolean;
  workspaceName: string;
  dbTree: DatabaseTreeResponse | null;
  dbLoading: boolean;
  onRefreshDb: () => void;
  onNavigate: (key: NavSectionKey) => void;
  onNewSql: () => void;
  onOpenTable: (schema: SchemaName, table: string) => void;
}

export function Sidebar({
  activeNav,
  compact,
  workspaceName,
  dbTree,
  dbLoading,
  onRefreshDb,
  onNavigate,
  onNewSql,
  onOpenTable,
}: SidebarProps) {
  const [createOpen, setCreateOpen] = useState(false);
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  const [showQuickTables, setShowQuickTables] = useState(false);

  const bronzeCount = dbTree?.schemas?.bronze?.length ?? 0;
  const silverCount = dbTree?.schemas?.silver?.length ?? 0;
  const goldCount = dbTree?.schemas?.gold?.length ?? 0;
  const totalTables = bronzeCount + silverCount + goldCount;

  const categories: NavCategory[] = [
    {
      id: "projects",
      label: "PROJECTS",
      items: [
        { key: "home", label: "Home", icon: <Home size={14} /> },
        { key: "worksheets", label: "Worksheets", icon: <FileCode2 size={14} /> },
        { key: "saved-queries", label: "Saved Queries", icon: <Bookmark size={14} /> },
        { key: "dashboards", label: "Dashboards", icon: <BarChart3 size={14} /> },
        { key: "automations", label: "Automations", icon: <CalendarClock size={14} />, preview: true },
      ],
    },
    {
      id: "ingestion",
      label: "INGESTION",
      items: [
        { key: "upload", label: "Upload Data", icon: <Upload size={14} /> },
        { key: "import-history", label: "Import History", icon: <History size={14} /> },
      ],
    },
    {
      id: "transformation",
      label: "TRANSFORMATION",
      items: [
        { key: "pipelines", label: "Pipelines", icon: <GitBranch size={14} /> },
        {
          key: "stage-bronze",
          label: "Bronze",
          icon: <Layers size={14} className="text-amber-600" />,
          badge: String(bronzeCount),
        },
        {
          key: "stage-silver",
          label: "Silver",
          icon: <Layers size={14} className="text-slate-500" />,
          badge: String(silverCount),
        },
        {
          key: "stage-gold",
          label: "Gold",
          icon: <Layers size={14} className="text-yellow-600" />,
          badge: String(goldCount),
        },
      ],
    },
    {
      id: "ai",
      label: "AI",
      items: [
        { key: "ai-agents", label: "Agent Studio", icon: <Bot size={14} />, preview: true },
        { key: "ai-analyst", label: "Analyst", icon: <MessageSquareText size={14} />, preview: true },
        { key: "ai-mcp", label: "MCP & tools", icon: <Wrench size={14} />, preview: true },
        { key: "ai-functions", label: "AI Functions", icon: <Sparkles size={14} />, preview: true },
      ],
    },
    {
      id: "ml",
      label: "MACHINE LEARNING",
      items: [
        { key: "ml-models", label: "Models", icon: <Cpu size={14} />, preview: true },
        { key: "ml-features", label: "Features", icon: <Wand2 size={14} />, preview: true },
        { key: "ml-experiments", label: "Experiments", icon: <FlaskConical size={14} />, preview: true },
        { key: "ml-functions", label: "Functions", icon: <FileCode2 size={14} />, preview: true },
      ],
    },
    {
      id: "apps",
      label: "APPS",
      items: [
        { key: "apps", label: "App gallery", icon: <LayoutGrid size={14} />, preview: true },
      ],
    },
    {
      id: "monitoring",
      label: "MONITORING",
      items: [
        { key: "history", label: "Query History", icon: <Clock size={14} /> },
        { key: "query-details", label: "Query Details", icon: <FileSearch size={14} /> },
        { key: "activity", label: "Activity", icon: <Activity size={14} /> },
      ],
    },
    {
      id: "catalog",
      label: "HORIZON CATALOG",
      items: [
        { key: "databases", label: "Databases", icon: <Database size={14} /> },
        { key: "schemas", label: "Schemas", icon: <FolderTree size={14} /> },
        {
          key: "tables",
          label: "Tables",
          icon: <Table2 size={14} />,
          badge: String(totalTables),
        },
        { key: "data-catalog", label: "Data Catalog", icon: <BookOpen size={14} /> },
      ],
    },
    {
      id: "governance",
      label: "GOVERNANCE & SECURITY",
      items: [
        { key: "users-roles", label: "Users & Roles", icon: <Users size={14} /> },
        { key: "permissions", label: "Permissions", icon: <KeyRound size={14} /> },
      ],
    },
    {
      id: "manage",
      label: "MANAGE",
      items: [
        { key: "compute-settings", label: "Compute Settings", icon: <Cpu size={14} /> },
        { key: "general-settings", label: "General Settings", icon: <Settings size={14} /> },
      ],
    },
  ];

  const createActions: { label: string; icon: React.ReactNode; onClick: () => void; tag?: string }[] = [
    { label: "SQL file (Worksheet)", icon: <FileCode2 size={14} />, onClick: onNewSql },
    { label: "Dashboard", icon: <BarChart3 size={14} />, onClick: () => onNavigate("dashboards") },
    { label: "Add data (CSV)", icon: <Upload size={14} />, onClick: () => onNavigate("upload") },
    { label: "AI Agent", icon: <Bot size={14} />, onClick: () => onNavigate("ai-agents"), tag: "PREVIEW" },
    { label: "ML Model", icon: <Cpu size={14} />, onClick: () => onNavigate("ml-models"), tag: "PREVIEW" },
    { label: "App", icon: <LayoutGrid size={14} />, onClick: () => onNavigate("apps"), tag: "PREVIEW" },
    { label: "Automation", icon: <CalendarClock size={14} />, onClick: () => onNavigate("automations"), tag: "PREVIEW" },
  ];

  return (
    <aside
      onClick={() => setCreateOpen(false)}
      className={`${
        compact ? "w-[224px]" : "w-[258px]"
      } border-r border-slate-200 bg-slate-50/70 flex flex-col shrink-0 transition-all`}
    >
      <div className="h-10 border-b border-slate-200 px-3 flex items-center justify-between bg-white shrink-0">
        <span className="text-xs font-semibold text-slate-800 truncate">{workspaceName}</span>
        <button
          type="button"
          title="Actualizar tablas desde SQLite"
          onClick={onRefreshDb}
          className="p-1 rounded hover:bg-slate-100 text-slate-500"
        >
          <RefreshCw size={13} className={dbLoading ? "animate-spin" : ""} />
        </button>
      </div>

      {/* Controles rápidos estilo Snowflake: + Create & Search */}
      <div className="p-2 border-b border-slate-200 bg-white space-y-1.5 shrink-0">
        <div className="relative" onClick={(e) => e.stopPropagation()}>
          <button
            type="button"
            onClick={() => setCreateOpen((v) => !v)}
            className="w-full px-2.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium flex items-center justify-center gap-1.5"
          >
            <Plus size={14} /> Create
          </button>
          {createOpen && (
            <div className="absolute left-0 right-0 mt-1.5 bg-white border border-slate-200 rounded-lg shadow-xl z-40 p-1 space-y-0.5">
              {createActions.map((act) => (
                <button
                  key={act.label}
                  type="button"
                  onClick={() => {
                    setCreateOpen(false);
                    act.onClick();
                  }}
                  className="w-full px-2.5 py-1.5 rounded-md hover:bg-slate-100 text-xs text-slate-700 flex items-center justify-between gap-2 text-left"
                >
                  <span className="inline-flex items-center gap-2">
                    <span className="text-slate-500">{act.icon}</span>
                    {act.label}
                  </span>
                  {act.tag && (
                    <span className="text-[9px] px-1.5 py-0.5 rounded bg-slate-100 text-slate-500 font-semibold">
                      {act.tag}
                    </span>
                  )}
                </button>
              ))}
            </div>
          )}
        </div>

        <button
          type="button"
          onClick={() => onNavigate("search")}
          className={`w-full px-2.5 py-1.5 rounded-md border text-xs flex items-center gap-2 ${
            activeNav === "search"
              ? "border-brand bg-brand-soft text-brand font-medium"
              : "border-slate-200 bg-slate-50 text-slate-500 hover:bg-slate-100"
          }`}
        >
          <Search size={13} />
          <span className="truncate">Search workspace...</span>
        </button>
      </div>

      <nav className="flex-1 overflow-y-auto py-2 px-2 space-y-2.5">
        {categories.map((cat) => {
          const isClosed = collapsed[cat.id] ?? cat.defaultCollapsed ?? false;
          return (
            <div key={cat.id}>
              <button
                type="button"
                onClick={() => setCollapsed((p) => ({ ...p, [cat.id]: !isClosed }))}
                className="w-full px-2 py-1 flex items-center gap-1 text-[10px] font-semibold tracking-wider text-slate-400 hover:text-slate-600 uppercase"
              >
                {isClosed ? <ChevronRight size={12} /> : <ChevronDown size={12} />}
                <span className="truncate">{cat.label}</span>
              </button>

              {!isClosed && (
                <div className="mt-0.5 space-y-0.5">
                  {cat.items.map((item) => {
                    const active = activeNav === item.key;
                    return (
                      <button
                        key={item.key}
                        type="button"
                        onClick={() => onNavigate(item.key)}
                        className={`w-full flex items-center gap-2 px-2.5 ${
                          compact ? "py-1" : "py-1.5"
                        } rounded-md text-xs text-left transition-colors ${
                          active
                            ? "bg-brand-soft text-brand font-medium"
                            : "text-slate-700 hover:bg-slate-100"
                        }`}
                      >
                        <span className={active ? "text-brand" : "text-slate-500"}>
                          {item.icon}
                        </span>
                        <span className="truncate flex-1">{item.label}</span>
                        {item.preview && (
                          <span className="text-[8.5px] px-1 py-0.5 rounded bg-slate-200/70 text-slate-500 font-semibold">
                            NEW
                          </span>
                        )}
                        {item.badge !== undefined && (
                          <span
                            className={`text-[10px] px-1.5 rounded-full ${
                              active
                                ? "bg-brand/15 text-brand"
                                : "bg-slate-200/70 text-slate-500"
                            }`}
                          >
                            {item.badge}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          );
        })}

        <div className="pt-2 border-t border-slate-200">
          <button
            type="button"
            onClick={() => setShowQuickTables((v) => !v)}
            className="w-full px-2 py-1 flex items-center gap-1 text-[10px] font-semibold tracking-wider text-slate-400 hover:text-slate-600 uppercase"
          >
            {showQuickTables ? <ChevronDown size={12} /> : <ChevronRight size={12} />}
            <span>Acceso rápido a tablas ({totalTables})</span>
          </button>

          {showQuickTables && (
            <div className="mt-1 space-y-0.5 px-1">
              {totalTables === 0 ? (
                <div className="px-2 py-1 text-[11px] text-slate-400">
                  Sin tablas cargadas (o backend apagado).
                </div>
              ) : (
                (["bronze", "silver", "gold"] as SchemaName[]).flatMap((schema) =>
                  (dbTree?.schemas?.[schema] ?? []).map((tbl) => (
                    <button
                      key={`${schema}.${tbl}`}
                      type="button"
                      onClick={() => onOpenTable(schema, tbl)}
                      className="w-full flex items-center gap-2 px-2 py-1 rounded text-[11px] text-slate-600 hover:bg-slate-100 text-left"
                    >
                      <Table2 size={12} className="shrink-0 text-slate-400" />
                      <span className="truncate flex-1">{tbl}</span>
                      <span className="text-[9px] uppercase text-slate-400">{schema}</span>
                    </button>
                  ))
                )
              )}
            </div>
          )}
        </div>
      </nav>
    </aside>
  );
}
