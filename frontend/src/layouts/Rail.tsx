import {
  BarChart3,
  BookOpen,
  Bookmark,
  Clock,
  FileCode2,
  GitBranch,
  Home,
  PanelLeft,
  Settings,
  Shield,
  Upload,
} from "lucide-react";

export type NavSectionKey =
  | "home"
  | "worksheets"
  | "saved-queries"
  | "dashboards"
  | "upload"
  | "import-history"
  | "pipelines"
  | "stage-bronze"
  | "stage-silver"
  | "stage-gold"
  | "history"
  | "query-details"
  | "activity"
  | "databases"
  | "schemas"
  | "tables"
  | "data-catalog"
  | "users-roles"
  | "permissions"
  | "compute-settings"
  | "general-settings";

interface RailProps {
  activeNav: string;
  sidebarOpen: boolean;
  onToggleSidebar: () => void;
  onNavigate: (key: NavSectionKey) => void;
}

export function Rail({ activeNav, sidebarOpen, onToggleSidebar, onNavigate }: RailProps) {
  const btn = (active: boolean, title: string, onClick: () => void, icon: React.ReactNode) => (
    <button
      type="button"
      title={title}
      onClick={onClick}
      className={`w-9 h-9 rounded-lg flex items-center justify-center transition-colors ${
        active ? "bg-brand-soft text-brand" : "text-slate-600 hover:bg-slate-100"
      }`}
    >
      {icon}
    </button>
  );

  return (
    <aside className="w-[52px] border-r border-slate-200 bg-white flex flex-col items-center py-2.5 gap-1.5 shrink-0">
      <button
        type="button"
        onClick={() => onNavigate("home")}
        title="TEINOR DATA WORKSPACE"
        className="w-7 h-7 rounded-md bg-brand text-white font-bold text-sm grid place-items-center mb-1.5"
      >
        T
      </button>

      {btn(sidebarOpen, "Mostrar/ocultar menú lateral", onToggleSidebar, <PanelLeft size={17} />)}
      {btn(activeNav === "home", "Home", () => onNavigate("home"), <Home size={17} />)}
      {btn(activeNav === "worksheets", "Worksheets (SQL Editor)", () => onNavigate("worksheets"), <FileCode2 size={17} />)}
      {btn(activeNav === "saved-queries", "Saved Queries", () => onNavigate("saved-queries"), <Bookmark size={17} />)}
      {btn(activeNav === "dashboards", "Dashboards", () => onNavigate("dashboards"), <BarChart3 size={17} />)}
      {btn(activeNav === "upload", "Upload Data", () => onNavigate("upload"), <Upload size={17} />)}
      {btn(activeNav === "pipelines", "Pipelines", () => onNavigate("pipelines"), <GitBranch size={17} />)}
      {btn(activeNav === "history", "Query History", () => onNavigate("history"), <Clock size={17} />)}
      {btn(activeNav === "data-catalog", "Data Catalog", () => onNavigate("data-catalog"), <BookOpen size={17} />)}
      {btn(activeNav === "users-roles", "Users & Roles", () => onNavigate("users-roles"), <Shield size={17} />)}

      <div className="flex-1" />

      {btn(activeNav === "general-settings", "General Settings", () => onNavigate("general-settings"), <Settings size={17} />)}
      <div
        title="Usuario local"
        className="w-7 h-7 rounded-full bg-slate-200 text-slate-700 text-xs font-semibold grid place-items-center mt-1"
      >
        TD
      </div>
    </aside>
  );
}
