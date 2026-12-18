import {
  Activity,
  BarChart3,
  BookOpen,
  Bookmark,
  Clock,
  Cpu,
  Database,
  FileSearch,
  FolderTree,
  GitBranch,
  History,
  Home,
  KeyRound,
  Layers,
  Plus,
  Settings,
  Table2,
  Upload,
  Users,
  X,
} from "lucide-react";
import type { TabItem } from "../types/api";

interface TabBarProps {
  tabs: TabItem[];
  activeTabId: string;
  onSelect: (id: string) => void;
  onClose: (id: string) => void;
  onNewSql: () => void;
}

export function TabBar({ tabs, activeTabId, onSelect, onClose, onNewSql }: TabBarProps) {
  const iconFor = (tab: TabItem) => {
    switch (tab.type) {
      case "home":
        return <Home size={14} />;
      case "saved-queries":
        return <Bookmark size={14} />;
      case "dashboards":
        return <BarChart3 size={14} />;
      case "upload":
        return <Upload size={14} />;
      case "import-history":
        return <History size={14} />;
      case "pipelines":
        return <GitBranch size={14} />;
      case "stage-bronze":
      case "stage-silver":
      case "stage-gold":
        return <Layers size={14} />;
      case "history":
        return <Clock size={14} />;
      case "query-details":
        return <FileSearch size={14} />;
      case "activity":
        return <Activity size={14} />;
      case "databases":
        return <Database size={14} />;
      case "schemas":
        return <FolderTree size={14} />;
      case "tables":
      case "table":
        return <Table2 size={14} />;
      case "data-catalog":
        return <BookOpen size={14} />;
      case "users-roles":
        return <Users size={14} />;
      case "permissions":
        return <KeyRound size={14} />;
      case "compute-settings":
        return <Cpu size={14} />;
      case "general-settings":
        return <Settings size={14} />;
      case "sql":
        return (
          <span className="text-[9px] font-bold border border-current rounded px-1 leading-tight">
            SQL
          </span>
        );
    }
  };

  return (
    <div className="h-10 border-b border-slate-200 bg-white flex items-center overflow-x-auto shrink-0">
      {tabs.map((tab) => {
        const active = tab.id === activeTabId;
        return (
          <div
            key={tab.id}
            onClick={() => onSelect(tab.id)}
            className={`h-full px-3.5 border-r border-slate-200 flex items-center gap-2 text-xs cursor-pointer whitespace-nowrap select-none ${
              active
                ? "text-brand font-medium shadow-[inset_0_-2px_0_0_#1D6FDC]"
                : "text-slate-500 hover:bg-slate-50"
            }`}
          >
            {iconFor(tab)}
            <span>{tab.title}</span>
            {tab.id !== "home" && (
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onClose(tab.id);
                }}
                className="p-0.5 rounded hover:bg-slate-200/70 text-slate-400 hover:text-slate-700"
              >
                <X size={12} />
              </button>
            )}
          </div>
        );
      })}
      <button
        type="button"
        onClick={onNewSql}
        title="Nueva consulta SQL (Worksheet)"
        className="mx-1.5 p-1.5 rounded hover:bg-slate-100 text-slate-500"
      >
        <Plus size={15} />
      </button>
    </div>
  );
}
