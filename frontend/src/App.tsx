import { useCallback, useEffect, useState } from "react";
import { workspaceApi } from "./api/workspaceApi";
import { Rail } from "./layouts/Rail";
import { Sidebar } from "./layouts/Sidebar";
import { TabBar } from "./layouts/TabBar";
import { DashboardsPage } from "./pages/DashboardsPage";
import { DataUploadPage } from "./pages/DataUploadPage";
import { HomePage } from "./pages/HomePage";
import { QueryHistoryPage } from "./pages/QueryHistoryPage";
import { SqlEditorPage } from "./pages/SqlEditorPage";
import { TableExplorerPage } from "./pages/TableExplorerPage";
import type { DatabaseTreeResponse, SchemaName, TabItem } from "./types/api";

export default function App() {
  const [tabs, setTabs] = useState<TabItem[]>([
    { id: "home", type: "home", title: "Home" },
  ]);
  const [activeTabId, setActiveTabId] = useState<string>("home");
  const [panelOpen, setPanelOpen] = useState(true);
  const [panelTab, setPanelTab] = useState<"ws" | "db">("db");
  const [dbTree, setDbTree] = useState<DatabaseTreeResponse | null>(null);
  const [dbLoading, setDbLoading] = useState(false);
  const [sqlCounter, setSqlCounter] = useState(1);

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
    refreshDbTree();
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

  const handleTogglePanel = (tab: "ws" | "db") => {
    if (panelOpen && panelTab === tab) {
      setPanelOpen(false);
    } else {
      setPanelTab(tab);
      setPanelOpen(true);
    }
  };

  const activeTab = tabs.find((t) => t.id === activeTabId) || tabs[0];
  const sqlTabs = tabs.filter((t): t is Extract<TabItem, { type: "sql" }> => t.type === "sql");

  return (
    <div className="h-screen w-screen flex overflow-hidden bg-white text-slate-800">
      <Rail
        activeTabId={activeTabId}
        panelOpen={panelOpen}
        panelTab={panelTab}
        onOpenHome={() => setActiveTabId("home")}
        onOpenHistory={() =>
          openOrFocusTab({ id: "history", type: "history", title: "Query History" })
        }
        onOpenUpload={() =>
          openOrFocusTab({ id: "upload", type: "upload", title: "Data Upload" })
        }
        onOpenDashboards={() =>
          openOrFocusTab({ id: "dashboards", type: "dashboards", title: "Dashboards" })
        }
        onTogglePanel={handleTogglePanel}
        onNewSql={() => openNewSqlTab()}
      />

      {panelOpen && (
        <Sidebar
          panelTab={panelTab}
          onChangePanelTab={setPanelTab}
          dbTree={dbTree}
          dbLoading={dbLoading}
          onRefreshDb={refreshDbTree}
          onOpenTable={(schema: SchemaName, table: string) =>
            openOrFocusTab({
              id: `table-${schema}-${table}`,
              type: "table",
              title: table,
              schema,
              table,
            })
          }
          sqlTabs={sqlTabs}
          activeTabId={activeTabId}
          onSelectTab={setActiveTabId}
          onNewSql={() => openNewSqlTab()}
        />
      )}

      <main className="flex-1 min-w-0 flex flex-col">
        <TabBar
          tabs={tabs}
          activeTabId={activeTabId}
          onSelect={setActiveTabId}
          onClose={closeTab}
          onNewSql={() => openNewSqlTab()}
        />

        <div className="flex-1 min-h-0 overflow-auto">
          {activeTab.type === "home" && (
            <HomePage
              onNewSql={() => openNewSqlTab()}
              onOpenUpload={() =>
                openOrFocusTab({ id: "upload", type: "upload", title: "Data Upload" })
              }
              onOpenDatabases={() => {
                setPanelTab("db");
                setPanelOpen(true);
              }}
              onOpenDashboards={() =>
                openOrFocusTab({ id: "dashboards", type: "dashboards", title: "Dashboards" })
              }
              onReuseQuery={(sql, title) => openNewSqlTab(sql, title)}
            />
          )}

          {activeTab.type === "history" && (
            <QueryHistoryPage onReuseQuery={(sql, title) => openNewSqlTab(sql, title)} />
          )}

          {activeTab.type === "upload" && (
            <DataUploadPage
              onUploadSuccess={(schema, table) => {
                refreshDbTree();
                openOrFocusTab({
                  id: `table-${schema}-${table}`,
                  type: "table",
                  title: table,
                  schema,
                  table,
                });
              }}
            />
          )}

          {activeTab.type === "dashboards" && <DashboardsPage />}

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
            />
          )}
        </div>
      </main>
    </div>
  );
}
