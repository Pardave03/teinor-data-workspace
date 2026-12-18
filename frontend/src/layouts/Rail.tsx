import {
  BarChart3,
  BookOpen,
  Bot,
  Clock,
  Cpu,
  FileCode2,
  GitBranch,
  Home,
  LayoutGrid,
  Moon,
  PanelLeft,
  Search,
  Settings,
  Sparkles,
  Sun,
  Upload,
} from "lucide-react";

export type NavSectionKey =
  | "home"
  | "search"
  | "automations"
  | "worksheets"
  | "saved-queries"
  | "dashboards"
  | "upload"
  | "import-history"
  | "pipelines"
  | "stage-bronze"
  | "stage-silver"
  | "stage-gold"
  | "ai-agents"
  | "ai-analyst"
  | "ai-mcp"
  | "ai-functions"
  | "ml-models"
  | "ml-features"
  | "ml-experiments"
  | "ml-functions"
  | "apps"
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
  theme: "light" | "dark";
  onToggleSidebar: () => void;
  onToggleTheme: () => void;
  onNavigate: (key: NavSectionKey) => void;
}

export function Rail({
  activeNav,
  sidebarOpen,
  theme,
  onToggleSidebar,
  onToggleTheme,
  onNavigate,
}: RailProps) {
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
    <aside className="w-[52px] border-r border-slate-200 bg-white flex flex-col items-center py-2.5 gap-1 shrink-0">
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
      {btn(activeNav === "search", "Universal Search", () => onNavigate("search"), <Search size={17} />)}
      {btn(activeNav === "worksheets", "Worksheets (SQL Editor)", () => onNavigate("worksheets"), <FileCode2 size={17} />)}
      {btn(activeNav === "upload", "Add data / Upload", () => onNavigate("upload"), <Upload size={17} />)}
      {btn(activeNav === "pipelines", "Pipelines", () => onNavigate("pipelines"), <GitBranch size={17} />)}
      {btn(activeNav === "ai-agents", "Agent Studio (AI)", () => onNavigate("ai-agents"), <Bot size={17} />)}
      {btn(activeNav === "ml-models", "Models (Machine Learning)", () => onNavigate("ml-models"), <Cpu size={17} />)}
      {btn(activeNav === "dashboards", "Dashboards", () => onNavigate("dashboards"), <BarChart3 size={17} />)}
      {btn(activeNav === "apps", "Apps Gallery", () => onNavigate("apps"), <LayoutGrid size={17} />)}
      {btn(activeNav === "history", "Query History", () => onNavigate("history"), <Clock size={17} />)}
      {btn(activeNav === "data-catalog", "Data Catalog", () => onNavigate("data-catalog"), <BookOpen size={17} />)}

      <div className="flex-1" />

      {btn(activeNav === "automations", "Automations", () => onNavigate("automations"), <Sparkles size={16} />)}
      {btn(
        false,
        theme === "dark" ? "Cambiar a modo claro" : "Cambiar a modo oscuro",
        onToggleTheme,
        theme === "dark" ? <Sun size={16} /> : <Moon size={16} />
      )}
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
