import {
  BarChart3,
  Clock,
  Database,
  FileCode2,
  Home,
  PanelLeft,
  Upload,
} from "lucide-react";

interface RailProps {
  activeTabId: string;
  panelOpen: boolean;
  panelTab: "ws" | "db";
  onOpenHome: () => void;
  onOpenHistory: () => void;
  onOpenUpload: () => void;
  onOpenDashboards: () => void;
  onTogglePanel: (tab: "ws" | "db") => void;
  onNewSql: () => void;
}

export function Rail({
  activeTabId,
  panelOpen,
  panelTab,
  onOpenHome,
  onOpenHistory,
  onOpenUpload,
  onOpenDashboards,
  onTogglePanel,
  onNewSql,
}: RailProps) {
  const btn = (active: boolean, title: string, onClick: () => void, icon: React.ReactNode) => (
    <button
      type="button"
      title={title}
      onClick={onClick}
      className={`w-9 h-9 rounded-lg flex items-center justify-center transition-colors ${
        active
          ? "bg-brand-soft text-brand"
          : "text-slate-600 hover:bg-slate-100"
      }`}
    >
      {icon}
    </button>
  );

  return (
    <aside className="w-[52px] border-r border-slate-200 bg-white flex flex-col items-center py-2.5 gap-1.5 shrink-0">
      <button
        type="button"
        onClick={onOpenHome}
        title="TEINOR DATA WORKSPACE"
        className="w-7 h-7 rounded-md bg-brand text-white font-bold text-sm grid place-items-center mb-2"
      >
        T
      </button>

      {btn(activeTabId === "home", "Home", onOpenHome, <Home size={17} />)}
      {btn(activeTabId === "history", "Query History", onOpenHistory, <Clock size={17} />)}
      {btn(
        panelOpen && panelTab === "ws",
        "Workspaces",
        () => onTogglePanel("ws"),
        <PanelLeft size={17} />
      )}
      {btn(
        panelOpen && panelTab === "db",
        "Databases",
        () => onTogglePanel("db"),
        <Database size={17} />
      )}
      {btn(false, "Nuevo archivo SQL", onNewSql, <FileCode2 size={17} />)}
      {btn(activeTabId === "upload", "Data Upload", onOpenUpload, <Upload size={17} />)}
      {btn(activeTabId === "dashboards", "Dashboards", onOpenDashboards, <BarChart3 size={17} />)}

      <div className="flex-1" />
      <div
        title="Usuario local"
        className="w-7 h-7 rounded-full bg-slate-200 text-slate-700 text-xs font-semibold grid place-items-center"
      >
        TD
      </div>
    </aside>
  );
}
