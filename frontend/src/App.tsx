import { useCallback, useEffect, useRef, useState } from "react";
import { workspaceApi } from "./api/workspaceApi";
import { Rail, type NavSectionKey } from "./layouts/Rail";
import { Sidebar } from "./layouts/Sidebar";
import { TabBar } from "./layouts/TabBar";
import { AiStudioPage } from "./pages/AiStudioPage";
import { AppsPage } from "./pages/AppsPage";
import { AutomationsPage } from "./pages/AutomationsPage";
import { DashboardsPage } from "./pages/DashboardsPage";
import { DataCatalogPage } from "./pages/DataCatalogPage";
import { DataUploadPage } from "./pages/DataUploadPage";
import { GovernancePage } from "./pages/GovernancePage";
import { HomePage } from "./pages/HomePage";
import { ImportHistoryPage } from "./pages/ImportHistoryPage";
import { MachineLearningPage } from "./pages/MachineLearningPage";
import { MonitoringPage } from "./pages/MonitoringPage";
import { PipelinesPage } from "./pages/PipelinesPage";
import { QueryHistoryPage } from "./pages/QueryHistoryPage";
import { SavedQueriesPage } from "./pages/SavedQueriesPage";
import { SearchPage } from "./pages/SearchPage";
import { SettingsPage } from "./pages/SettingsPage";
import { SqlEditorPage } from "./pages/SqlEditorPage";
import { TableExplorerPage } from "./pages/TableExplorerPage";
import {
  clearAllTempLocalData,
  DEFAULT_AGENTS,
  DEFAULT_AUTOMATIONS,
  DEFAULT_CATALOG_DESCRIPTIONS,
  DEFAULT_COMPUTE_SETTINGS,
  DEFAULT_DASHBOARDS,
  DEFAULT_GENERAL_SETTINGS,
  DEFAULT_IMPORT_HISTORY,
  DEFAULT_MCP_TOOLS,
  DEFAULT_ML_MODELS,
  DEFAULT_PIPELINES,
  DEFAULT_SAVED_QUERIES,
  DEFAULT_WORKSPACE_APPS,
  loadLocal,
  saveLocal,
  STORAGE_KEYS,
} from "./data/tempData";
import type {
  AgentDefinition,
  AutomationRule,
  CatalogDescriptionsMap,
  ComputeSettings,
  CustomDashboard,
  DashboardWidget,
  DatabaseTreeResponse,
  GeneralSettings,
  ImportHistoryRecord,
  McpToolDefinition,
  MlModelItem,
  SavedQueryLocal,
  SchemaName,
  TabItem,
  UploadMode,
  WorkspaceAppItem,
} from "./types/api";

function nowFormatted(): string {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

export default function App() {
  const [tabs, setTabs] = useState<TabItem[]>([
    { id: "home", type: "home", title: "Home" },
  ]);
  const [activeTabId, setActiveTabId] = useState<string>("home");
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [focusMode, setFocusMode] = useState(false);
  const [dbTree, setDbTree] = useState<DatabaseTreeResponse | null>(null);
  const [dbLoading, setDbLoading] = useState(false);
  const [sqlCounter, setSqlCounter] = useState(1);

  // Estado temporal / localStorage (claramente identificado en cada módulo)
  const [savedQueries, setSavedQueries] = useState<SavedQueryLocal[]>(() =>
    loadLocal(STORAGE_KEYS.savedQueries, DEFAULT_SAVED_QUERIES)
  );
  const [importHistory, setImportHistory] = useState<ImportHistoryRecord[]>(() =>
    loadLocal(STORAGE_KEYS.importHistory, DEFAULT_IMPORT_HISTORY)
  );
  const [customDashboards, setCustomDashboards] = useState<CustomDashboard[]>(() =>
    loadLocal(STORAGE_KEYS.dashboards, DEFAULT_DASHBOARDS)
  );
  const [catalogDescriptions, setCatalogDescriptions] = useState<CatalogDescriptionsMap>(() =>
    loadLocal(STORAGE_KEYS.catalogDescriptions, DEFAULT_CATALOG_DESCRIPTIONS)
  );
  const [generalSettings, setGeneralSettings] = useState<GeneralSettings>(() => ({
    ...DEFAULT_GENERAL_SETTINGS,
    ...loadLocal<Partial<GeneralSettings>>(STORAGE_KEYS.generalSettings, {}),
  }));
  const [computeSettings, setComputeSettings] = useState<ComputeSettings>(() =>
    loadLocal(STORAGE_KEYS.computeSettings, DEFAULT_COMPUTE_SETTINGS)
  );
  const [agents, setAgents] = useState<AgentDefinition[]>(() =>
    loadLocal(STORAGE_KEYS.agents, DEFAULT_AGENTS)
  );
  const [mcpTools, setMcpTools] = useState<McpToolDefinition[]>(() =>
    loadLocal(STORAGE_KEYS.mcpTools, DEFAULT_MCP_TOOLS)
  );
  const [mlModels, setMlModels] = useState<MlModelItem[]>(() =>
    loadLocal(STORAGE_KEYS.mlModels, DEFAULT_ML_MODELS)
  );
  const [workspaceApps, setWorkspaceApps] = useState<WorkspaceAppItem[]>(() =>
    loadLocal(STORAGE_KEYS.workspaceApps, DEFAULT_WORKSPACE_APPS)
  );
  const [automations, setAutomations] = useState<AutomationRule[]>(() =>
    loadLocal(STORAGE_KEYS.automations, DEFAULT_AUTOMATIONS)
  );

  const [toastMsg, setToastMsg] = useState<string | null>(null);
  const toastTimer = useRef<number | null>(null);

  const showToast = useCallback((msg: string) => {
    setToastMsg(msg);
    if (toastTimer.current) window.clearTimeout(toastTimer.current);
    toastTimer.current = window.setTimeout(() => setToastMsg(null), 2600);
  }, []);

  // Aplicar tema claro / oscuro en <html class="dark">
  useEffect(() => {
    const root = document.documentElement;
    if (generalSettings.theme === "dark") {
      root.classList.add("dark");
    } else {
      root.classList.remove("dark");
    }
  }, [generalSettings.theme]);

  useEffect(() => saveLocal(STORAGE_KEYS.savedQueries, savedQueries), [savedQueries]);
  useEffect(() => saveLocal(STORAGE_KEYS.importHistory, importHistory), [importHistory]);
  useEffect(() => saveLocal(STORAGE_KEYS.dashboards, customDashboards), [customDashboards]);
  useEffect(() => saveLocal(STORAGE_KEYS.catalogDescriptions, catalogDescriptions), [catalogDescriptions]);
  useEffect(() => saveLocal(STORAGE_KEYS.generalSettings, generalSettings), [generalSettings]);
  useEffect(() => saveLocal(STORAGE_KEYS.computeSettings, computeSettings), [computeSettings]);
  useEffect(() => saveLocal(STORAGE_KEYS.agents, agents), [agents]);
  useEffect(() => saveLocal(STORAGE_KEYS.mcpTools, mcpTools), [mcpTools]);
  useEffect(() => saveLocal(STORAGE_KEYS.mlModels, mlModels), [mlModels]);
  useEffect(() => saveLocal(STORAGE_KEYS.workspaceApps, workspaceApps), [workspaceApps]);
  useEffect(() => saveLocal(STORAGE_KEYS.automations, automations), [automations]);

  const refreshDbTree = useCallback(async () => {
    try {
      setDbLoading(true);
      const tree = await workspaceApi.getDatabaseTree();
      setDbTree(tree);
    } catch {
      // Si el backend no está encendido aún, el árbol queda vacío sin romper la UI
    } finally {
      setDbLoading(false);
    }
  }, []);

  useEffect(() => {
    void refreshDbTree();
  }, [refreshDbTree]);

  const openOrFocusTab = (newTab: TabItem) => {
    setTabs((prev) => (prev.some((t) => t.id === newTab.id) ? prev : [...prev, newTab]));
    setActiveTabId(newTab.id);
  };

  const openNewSqlTab = (initialSql = "", customTitle?: string) => {
    const id = `sql-${Date.now()}-${sqlCounter}`;
    const title = customTitle || `Consulta_${sqlCounter}.sql`;
    setSqlCounter((c) => c + 1);
    openOrFocusTab({ id, type: "sql", title, sql: initialSql });
  };

  const closeTab = (id: string) => {
    setTabs((prev) => {
      const next = prev.filter((t) => t.id !== id);
      if (activeTabId === id) {
        setActiveTabId(next[next.length - 1]?.id || "home");
      }
      return next;
    });
  };

  const openTableTab = (schema: SchemaName, table: string) => {
    openOrFocusTab({
      id: `table-${schema}-${table}`,
      type: "table",
      title: table,
      schema,
      table,
    });
  };

  const handleNavigate = (key: NavSectionKey) => {
    switch (key) {
      case "home":
        openOrFocusTab({ id: "home", type: "home", title: "Home" });
        break;
      case "search":
        openOrFocusTab({ id: "search", type: "search", title: "Search" });
        break;
      case "automations":
        openOrFocusTab({ id: "automations", type: "automations", title: "Automations" });
        break;
      case "worksheets": {
        const existingSql = tabs.find((t) => t.type === "sql");
        if (existingSql) {
          setActiveTabId(existingSql.id);
        } else {
          openNewSqlTab("SELECT * FROM ventas LIMIT 20;\n");
        }
        break;
      }
      case "saved-queries":
        openOrFocusTab({ id: "saved-queries", type: "saved-queries", title: "Saved Queries" });
        break;
      case "dashboards":
        openOrFocusTab({ id: "dashboards", type: "dashboards", title: "Dashboards" });
        break;
      case "upload":
        openOrFocusTab({ id: "upload", type: "upload", title: "Add data" });
        break;
      case "import-history":
        openOrFocusTab({ id: "import-history", type: "import-history", title: "Import History" });
        break;
      case "pipelines":
        openOrFocusTab({ id: "pipelines", type: "pipelines", title: "Pipelines" });
        break;
      case "stage-bronze":
        openOrFocusTab({ id: "stage-bronze", type: "stage-bronze", title: "Bronze" });
        break;
      case "stage-silver":
        openOrFocusTab({ id: "stage-silver", type: "stage-silver", title: "Silver" });
        break;
      case "stage-gold":
        openOrFocusTab({ id: "stage-gold", type: "stage-gold", title: "Gold" });
        break;
      case "ai-agents":
        openOrFocusTab({ id: "ai-agents", type: "ai-agents", title: "Agent Studio" });
        break;
      case "ai-analyst":
        openOrFocusTab({ id: "ai-analyst", type: "ai-analyst", title: "Analyst" });
        break;
      case "ai-mcp":
        openOrFocusTab({ id: "ai-mcp", type: "ai-mcp", title: "MCP & tools" });
        break;
      case "ai-functions":
        openOrFocusTab({ id: "ai-functions", type: "ai-functions", title: "AI Functions" });
        break;
      case "ml-models":
        openOrFocusTab({ id: "ml-models", type: "ml-models", title: "Models" });
        break;
      case "ml-features":
        openOrFocusTab({ id: "ml-features", type: "ml-features", title: "Features" });
        break;
      case "ml-experiments":
        openOrFocusTab({ id: "ml-experiments", type: "ml-experiments", title: "Experiments" });
        break;
      case "ml-functions":
        openOrFocusTab({ id: "ml-functions", type: "ml-functions", title: "ML Functions" });
        break;
      case "apps":
        openOrFocusTab({ id: "apps", type: "apps", title: "Apps" });
        break;
      case "history":
        openOrFocusTab({ id: "history", type: "history", title: "Query History" });
        break;
      case "query-details":
        openOrFocusTab({ id: "query-details", type: "query-details", title: "Query Details" });
        break;
      case "activity":
        openOrFocusTab({ id: "activity", type: "activity", title: "Activity" });
        break;
      case "databases":
        openOrFocusTab({ id: "databases", type: "databases", title: "Databases" });
        break;
      case "schemas":
        openOrFocusTab({ id: "schemas", type: "schemas", title: "Schemas" });
        break;
      case "tables":
        openOrFocusTab({ id: "tables", type: "tables", title: "Tables" });
        break;
      case "data-catalog":
        openOrFocusTab({ id: "data-catalog", type: "data-catalog", title: "Data Catalog" });
        break;
      case "users-roles":
        openOrFocusTab({ id: "users-roles", type: "users-roles", title: "Users & Roles" });
        break;
      case "permissions":
        openOrFocusTab({ id: "permissions", type: "permissions", title: "Permissions" });
        break;
      case "compute-settings":
        openOrFocusTab({ id: "compute-settings", type: "compute-settings", title: "Compute Settings" });
        break;
      case "general-settings":
        openOrFocusTab({ id: "general-settings", type: "general-settings", title: "General Settings" });
        break;
    }
  };

  const openQueryDetails = (id: number) => {
    setTabs((prev) => {
      const exists = prev.some((t) => t.id === "query-details");
      if (exists) {
        return prev.map((t) =>
          t.id === "query-details" && t.type === "query-details"
            ? { ...t, queryId: id }
            : t
        );
      }
      return [...prev, { id: "query-details", type: "query-details", title: "Query Details", queryId: id }];
    });
    setActiveTabId("query-details");
  };

  const handleSaveQueryFromWorksheet = (sql: string, title: string) => {
    const cleanName = title.toLowerCase().endsWith(".sql") ? title : `${title}.sql`;
    const newItem: SavedQueryLocal = {
      id: `sq-${Date.now()}`,
      name: cleanName,
      folder: "Worksheets",
      description: "Guardada desde el editor SQL.",
      sql: sql.trim(),
      updatedAt: nowFormatted(),
      owner: "Usuario local",
    };
    setSavedQueries((prev) => [newItem, ...prev]);
    showToast(`Guardada en Saved Queries: ${cleanName} (local)`);
  };

  const handleImportRecorded = (entry: {
    fileName: string;
    schema: SchemaName;
    tableName: string;
    rows: number;
    operation: UploadMode;
  }) => {
    const rec: ImportHistoryRecord = {
      id: `imp-api-${Date.now()}`,
      fileName: entry.fileName,
      date: nowFormatted(),
      schema: entry.schema,
      tableName: entry.tableName,
      rows: entry.rows,
      operation: entry.operation,
      status: "Success",
      source: "api",
    };
    setImportHistory((prev) => [rec, ...prev]);
  };

  const handleSaveCatalogDescription = (
    fullKey: string,
    patch: { description?: string; owner?: string; columnName?: string; columnDescription?: string }
  ) => {
    setCatalogDescriptions((prev) => {
      const curr = prev[fullKey] ?? { description: "", owner: "", columns: {} };
      const nextCols = { ...curr.columns };
      if (patch.columnName !== undefined) {
        nextCols[patch.columnName] = patch.columnDescription ?? "";
      }
      return {
        ...prev,
        [fullKey]: {
          description: patch.description !== undefined ? patch.description : curr.description,
          owner: patch.owner !== undefined ? patch.owner : curr.owner,
          columns: nextCols,
        },
      };
    });
    showToast(`Descripción guardada localmente para ${fullKey}`);
  };

  const handleResetTempData = () => {
    clearAllTempLocalData();
    setSavedQueries(DEFAULT_SAVED_QUERIES);
    setImportHistory(DEFAULT_IMPORT_HISTORY);
    setCustomDashboards(DEFAULT_DASHBOARDS);
    setCatalogDescriptions(DEFAULT_CATALOG_DESCRIPTIONS);
    setGeneralSettings(DEFAULT_GENERAL_SETTINGS);
    setComputeSettings(DEFAULT_COMPUTE_SETTINGS);
    setAgents(DEFAULT_AGENTS);
    setMcpTools(DEFAULT_MCP_TOOLS);
    setMlModels(DEFAULT_ML_MODELS);
    setWorkspaceApps(DEFAULT_WORKSPACE_APPS);
    setAutomations(DEFAULT_AUTOMATIONS);
  };

  const toggleTheme = () => {
    setGeneralSettings((prev) => ({
      ...prev,
      theme: prev.theme === "dark" ? "light" : "dark",
    }));
  };

  const activeTab = tabs.find((t) => t.id === activeTabId) || tabs[0];
  const activeNav = activeTab.type === "sql" ? "worksheets" : activeTab.type === "table" ? "tables" : activeTab.type;

  return (
    <div className="h-screen w-screen flex overflow-hidden bg-white text-slate-800">
      {!focusMode && (
        <Rail
          activeNav={activeNav}
          sidebarOpen={sidebarOpen}
          theme={generalSettings.theme}
          onToggleSidebar={() => setSidebarOpen((v) => !v)}
          onToggleTheme={toggleTheme}
          onNavigate={handleNavigate}
        />
      )}

      {sidebarOpen && !focusMode && (
        <Sidebar
          activeNav={activeNav}
          compact={generalSettings.compactSidebar}
          workspaceName={generalSettings.workspaceName}
          dbTree={dbTree}
          dbLoading={dbLoading}
          onRefreshDb={() => void refreshDbTree()}
          onNavigate={handleNavigate}
          onNewSql={() => openNewSqlTab()}
          onOpenTable={openTableTab}
        />
      )}

      <main className="flex-1 min-w-0 flex flex-col">
        <TabBar
          tabs={tabs}
          activeTabId={activeTabId}
          focusMode={focusMode}
          onSelect={setActiveTabId}
          onClose={closeTab}
          onNewSql={() => openNewSqlTab()}
          onToggleFocus={() => setFocusMode((v) => !v)}
        />

        <div className="flex-1 min-h-0 overflow-auto">
          {activeTab.type === "home" && (
            <HomePage
              dbTree={dbTree}
              savedQueriesCount={savedQueries.length}
              dashboardsCount={customDashboards.length}
              importsCount={importHistory.length}
              pipelinesCount={DEFAULT_PIPELINES.length}
              onNavigate={handleNavigate}
              onNewSql={() => openNewSqlTab()}
              onReuseQuery={(sql, title) => openNewSqlTab(sql, title)}
              onViewQueryDetails={openQueryDetails}
            />
          )}

          {activeTab.type === "search" && (
            <SearchPage
              dbTree={dbTree}
              savedQueries={savedQueries}
              dashboards={customDashboards}
              agents={agents}
              models={mlModels}
              apps={workspaceApps}
              onOpenTable={openTableTab}
              onOpenSql={(sql, title) => openNewSqlTab(sql, title)}
              onGo={(sec) => handleNavigate(sec)}
            />
          )}

          {activeTab.type === "automations" && (
            <AutomationsPage
              automations={automations}
              showMockNotices={generalSettings.showMockNotices}
              onAddFromTemplate={(tpl) => {
                setAutomations((prev) => [
                  { ...tpl, id: `auto-${Date.now()}`, enabled: false, lastRun: "—" },
                  ...prev,
                ]);
                showToast(`Plantilla agregada: ${tpl.name}`);
              }}
              onToggleAutomation={(id) =>
                setAutomations((prev) =>
                  prev.map((a) => (a.id === id ? { ...a, enabled: !a.enabled } : a))
                )
              }
              onDeleteAutomation={(id) => {
                setAutomations((prev) => prev.filter((a) => a.id !== id));
                showToast("Automatización eliminada");
              }}
            />
          )}

          {activeTab.type === "saved-queries" && (
            <SavedQueriesPage
              queries={savedQueries}
              showMockNotices={generalSettings.showMockNotices}
              onCreate={(q) => {
                setSavedQueries((prev) => [
                  { ...q, id: `sq-${Date.now()}`, updatedAt: nowFormatted() },
                  ...prev,
                ]);
                showToast(`Consulta guardada: ${q.name}`);
              }}
              onUpdate={(id, patch) => {
                setSavedQueries((prev) =>
                  prev.map((item) =>
                    item.id === id ? { ...item, ...patch, updatedAt: nowFormatted() } : item
                  )
                );
                showToast("Consulta actualizada");
              }}
              onDelete={(id) => {
                setSavedQueries((prev) => prev.filter((item) => item.id !== id));
                showToast("Consulta eliminada");
              }}
              onOpenInWorksheet={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {activeTab.type === "dashboards" && (
            <DashboardsPage
              customDashboards={customDashboards}
              showMockNotices={generalSettings.showMockNotices}
              onCreateDashboard={(name, description) => {
                const newDash: CustomDashboard = {
                  id: `dash-${Date.now()}`,
                  name,
                  description: description || "Tablero personalizado (almacenado localmente).",
                  updatedAt: nowFormatted(),
                  widgets: [],
                };
                setCustomDashboards((prev) => [newDash, ...prev]);
                showToast(`Dashboard creado: ${name}`);
              }}
              onDeleteDashboard={(id) => {
                setCustomDashboards((prev) => prev.filter((d) => d.id !== id));
                showToast("Dashboard eliminado");
              }}
              onAddWidget={(dashboardId, widget: Omit<DashboardWidget, "id">) => {
                setCustomDashboards((prev) =>
                  prev.map((d) =>
                    d.id === dashboardId
                      ? {
                          ...d,
                          updatedAt: nowFormatted(),
                          widgets: [...d.widgets, { ...widget, id: `w-${Date.now()}` }],
                        }
                      : d
                  )
                );
                showToast(`Tarjeta agregada: ${widget.title}`);
              }}
              onDeleteWidget={(dashboardId, widgetId) => {
                setCustomDashboards((prev) =>
                  prev.map((d) =>
                    d.id === dashboardId
                      ? {
                          ...d,
                          updatedAt: nowFormatted(),
                          widgets: d.widgets.filter((w) => w.id !== widgetId),
                        }
                      : d
                  )
                );
              }}
            />
          )}

          {activeTab.type === "upload" && (
            <DataUploadPage
              onUploadSuccess={(schema, table) => {
                void refreshDbTree();
                openTableTab(schema, table);
              }}
              onImportRecorded={handleImportRecorded}
            />
          )}

          {activeTab.type === "import-history" && (
            <ImportHistoryPage
              records={importHistory}
              showMockNotices={generalSettings.showMockNotices}
              onGoUpload={() => handleNavigate("upload")}
              onOpenTable={openTableTab}
            />
          )}

          {(activeTab.type === "pipelines" ||
            activeTab.type === "stage-bronze" ||
            activeTab.type === "stage-silver" ||
            activeTab.type === "stage-gold") && (
            <PipelinesPage
              mode={
                activeTab.type === "stage-bronze"
                  ? "bronze"
                  : activeTab.type === "stage-silver"
                    ? "silver"
                    : activeTab.type === "stage-gold"
                      ? "gold"
                      : "all"
              }
              dbTree={dbTree}
              pipelines={DEFAULT_PIPELINES}
              showMockNotices={generalSettings.showMockNotices}
              onOpenTable={openTableTab}
              onSelectStage={(stage) => {
                handleNavigate(
                  stage === "all"
                    ? "pipelines"
                    : stage === "bronze"
                      ? "stage-bronze"
                      : stage === "silver"
                        ? "stage-silver"
                        : "stage-gold"
                );
              }}
            />
          )}

          {(activeTab.type === "ai-agents" ||
            activeTab.type === "ai-analyst" ||
            activeTab.type === "ai-mcp" ||
            activeTab.type === "ai-functions") && (
            <AiStudioPage
              view={activeTab.type}
              agents={agents}
              tools={mcpTools}
              dbTree={dbTree}
              showMockNotices={generalSettings.showMockNotices}
              onCreateAgent={(ag) => {
                setAgents((prev) => [
                  { ...ag, id: `ag-${Date.now()}`, updatedAt: nowFormatted() },
                  ...prev,
                ]);
                showToast(`Agente creado: ${ag.name} (preview)`);
              }}
              onDeleteAgent={(id) => {
                setAgents((prev) => prev.filter((a) => a.id !== id));
                showToast("Agente eliminado");
              }}
              onToggleTool={(id) =>
                setMcpTools((prev) =>
                  prev.map((t) => (t.id === id ? { ...t, enabled: !t.enabled } : t))
                )
              }
              onOpenInWorksheet={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {(activeTab.type === "ml-models" ||
            activeTab.type === "ml-features" ||
            activeTab.type === "ml-experiments" ||
            activeTab.type === "ml-functions") && (
            <MachineLearningPage
              view={activeTab.type}
              models={mlModels}
              showMockNotices={generalSettings.showMockNotices}
              onCreateModel={(m) => {
                setMlModels((prev) => [
                  { ...m, id: `ml-${Date.now()}`, createdAt: nowFormatted().slice(0, 10) },
                  ...prev,
                ]);
                showToast(`Modelo registrado: ${m.name} (preview)`);
              }}
              onDeleteModel={(id) => {
                setMlModels((prev) => prev.filter((m) => m.id !== id));
                showToast("Modelo eliminado");
              }}
            />
          )}

          {activeTab.type === "apps" && (
            <AppsPage
              apps={workspaceApps}
              showMockNotices={generalSettings.showMockNotices}
              onCreateApp={(app) => {
                setWorkspaceApps((prev) => [
                  { ...app, id: `app-${Date.now()}`, updatedAt: nowFormatted().slice(0, 10) },
                  ...prev,
                ]);
                showToast(`App creada: ${app.name} (preview)`);
              }}
              onDeleteApp={(id) => {
                setWorkspaceApps((prev) => prev.filter((a) => a.id !== id));
                showToast("App eliminada");
              }}
              onOpenDashboards={() => handleNavigate("dashboards")}
            />
          )}

          {activeTab.type === "history" && (
            <QueryHistoryPage
              onReuseQuery={(sql, title) => openNewSqlTab(sql, title)}
              onViewDetails={openQueryDetails}
            />
          )}

          {(activeTab.type === "query-details" || activeTab.type === "activity") && (
            <MonitoringPage
              view={activeTab.type}
              selectedQueryId={activeTab.type === "query-details" ? activeTab.queryId : undefined}
              importRecords={importHistory}
              onOpenInWorksheet={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {(activeTab.type === "databases" ||
            activeTab.type === "schemas" ||
            activeTab.type === "tables" ||
            activeTab.type === "data-catalog") && (
            <DataCatalogPage
              mode={activeTab.type}
              dbTree={dbTree}
              dbLoading={dbLoading}
              descriptions={catalogDescriptions}
              showMockNotices={generalSettings.showMockNotices}
              onRefreshDb={() => void refreshDbTree()}
              onSaveDescription={handleSaveCatalogDescription}
              onOpenTableExplorer={openTableTab}
              onOpenInWorksheet={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {(activeTab.type === "users-roles" || activeTab.type === "permissions") && (
            <GovernancePage
              view={activeTab.type}
              showMockNotices={generalSettings.showMockNotices}
            />
          )}

          {(activeTab.type === "compute-settings" || activeTab.type === "general-settings") && (
            <SettingsPage
              view={activeTab.type}
              generalSettings={generalSettings}
              computeSettings={computeSettings}
              onUpdateGeneral={setGeneralSettings}
              onUpdateCompute={setComputeSettings}
              onResetTempData={handleResetTempData}
            />
          )}

          {activeTab.type === "table" && (
            <TableExplorerPage
              schema={activeTab.schema}
              table={activeTab.table}
              onOpenInSql={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {activeTab.type === "sql" && (
            <SqlEditorPage
              title={activeTab.title}
              sql={activeTab.sql}
              onChangeSql={(nextSql) =>
                setTabs((prev) =>
                  prev.map((t) =>
                    t.id === activeTab.id && t.type === "sql" ? { ...t, sql: nextSql } : t
                  )
                )
              }
              onSaveToLibrary={handleSaveQueryFromWorksheet}
            />
          )}
        </div>
      </main>

      {toastMsg && (
        <div className="fixed bottom-5 right-5 bg-slate-900 text-white text-xs px-4 py-2.5 rounded-lg shadow-lg z-50">
          {toastMsg}
        </div>
      )}
    </div>
  );
}
