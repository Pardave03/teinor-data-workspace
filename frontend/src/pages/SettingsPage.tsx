import { useState } from "react";
import { RefreshCw, RotateCcw, Save } from "lucide-react";
import { workspaceApi } from "../api/workspaceApi";
import { getErrorMessage } from "../api/client";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import type { ComputeSettings, GeneralSettings, HealthResponse, SchemaName } from "../types/api";

interface SettingsPageProps {
  view: "compute-settings" | "general-settings";
  generalSettings: GeneralSettings;
  computeSettings: ComputeSettings;
  onUpdateGeneral: (next: GeneralSettings) => void;
  onUpdateCompute: (next: ComputeSettings) => void;
  onResetTempData: () => void;
}

export function SettingsPage({
  view,
  generalSettings,
  computeSettings,
  onUpdateGeneral,
  onUpdateCompute,
  onResetTempData,
}: SettingsPageProps) {
  const [genDraft, setGenDraft] = useState<GeneralSettings>(generalSettings);
  const [compDraft, setCompDraft] = useState<ComputeSettings>(computeSettings);
  const [savedMsg, setSavedMsg] = useState<string | null>(null);
  const [health, setHealth] = useState<HealthResponse | null>(null);
  const [checking, setChecking] = useState(false);
  const [healthErr, setHealthErr] = useState<string | null>(null);

  const flashSaved = (msg: string) => {
    setSavedMsg(msg);
    window.setTimeout(() => setSavedMsg(null), 2400);
  };

  const checkBackend = async () => {
    try {
      setChecking(true);
      setHealthErr(null);
      const res = await workspaceApi.getHealth();
      setHealth(res);
    } catch (err) {
      setHealth(null);
      setHealthErr(getErrorMessage(err));
    } finally {
      setChecking(false);
    }
  };

  return (
    <div className="p-7 max-w-4xl space-y-5">
      <PageHeader
        title={view === "general-settings" ? "General Settings" : "Compute Settings"}
        description={
          view === "general-settings"
            ? "Preferencias generales de visualización y comportamiento del frontend."
            : "Preferencias de ejecución SQL (límite por defecto, rol y perfil de warehouse mostrado en el editor)."
        }
        badge="local"
        badgeLabel="Preferencias en LocalStorage"
      />

      <MockDataBanner
        visible={generalSettings.showMockNotices}
        message="Estas configuraciones se guardan localmente en tu navegador (pendiente de endpoint de configuración en backend)."
      />

      {savedMsg && (
        <div className="p-3 rounded-lg bg-emerald-50 border border-emerald-200 text-xs text-emerald-800">
          {savedMsg}
        </div>
      )}

      {view === "general-settings" ? (
        <div className="space-y-5">
          <div className="border border-slate-200 rounded-lg bg-white p-5 space-y-4">
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Nombre del workspace
                </label>
                <input
                  type="text"
                  value={genDraft.workspaceName}
                  onChange={(e) => setGenDraft({ ...genDraft, workspaceName: e.target.value })}
                  className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm"
                />
              </div>

              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Esquema por defecto
                </label>
                <select
                  value={genDraft.defaultSchema}
                  onChange={(e) =>
                    setGenDraft({ ...genDraft, defaultSchema: e.target.value as SchemaName })
                  }
                  className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="bronze">bronze</option>
                  <option value="silver">silver</option>
                  <option value="gold">gold</option>
                </select>
              </div>

              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Formato numérico
                </label>
                <select
                  value={genDraft.numberLocale}
                  onChange={(e) =>
                    setGenDraft({ ...genDraft, numberLocale: e.target.value as "es-PE" | "en-US" })
                  }
                  className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="es-PE">es-PE (1,234.56)</option>
                  <option value="en-US">en-US (1,234.56)</option>
                </select>
              </div>

              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Idioma de la interfaz
                </label>
                <select
                  value={genDraft.language}
                  onChange={(e) =>
                    setGenDraft({ ...genDraft, language: e.target.value as "es" | "en" })
                  }
                  className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="es">Español</option>
                  <option value="en">English (referencia)</option>
                </select>
              </div>

              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Tema de la interfaz (estilo Snowflake)
                </label>
                <select
                  value={genDraft.theme}
                  onChange={(e) =>
                    setGenDraft({ ...genDraft, theme: e.target.value as "light" | "dark" })
                  }
                  className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="light">Claro (Light)</option>
                  <option value="dark">Oscuro (Dark — estilo Snowflake)</option>
                </select>
              </div>
            </div>

            <div className="space-y-2.5 pt-2 border-t border-slate-100">
              <label className="flex items-center gap-2.5 text-sm text-slate-700 cursor-pointer">
                <input
                  type="checkbox"
                  checked={genDraft.showMockNotices}
                  onChange={(e) => setGenDraft({ ...genDraft, showMockNotices: e.target.checked })}
                />
                Mostrar avisos identificando datos temporales / pendientes de API
              </label>

              <label className="flex items-center gap-2.5 text-sm text-slate-700 cursor-pointer">
                <input
                  type="checkbox"
                  checked={genDraft.compactSidebar}
                  onChange={(e) => setGenDraft({ ...genDraft, compactSidebar: e.target.checked })}
                />
                Usar menú lateral compacto
              </label>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-2 pt-2">
              <button
                type="button"
                onClick={() => {
                  onResetTempData();
                  flashSaved("Datos temporales locales restablecidos a los valores iniciales.");
                }}
                className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-red-50 hover:text-red-700 text-xs inline-flex items-center gap-1.5 text-slate-600"
              >
                <RotateCcw size={13} /> Restablecer datos temporales
              </button>

              <button
                type="button"
                onClick={() => {
                  onUpdateGeneral(genDraft);
                  flashSaved("Preferencias generales guardadas en localStorage.");
                }}
                className="px-4 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
              >
                <Save size={13} /> Guardar preferencias
              </button>
            </div>
          </div>

          <div className="border border-slate-200 rounded-lg bg-white p-5 space-y-3">
            <div className="flex items-center justify-between">
              <div>
                <h3 className="text-sm font-semibold text-slate-800">Estado de conexión con Backend</h3>
                <p className="text-xs text-slate-500">Prueba en vivo contra GET /api/health</p>
              </div>
              <button
                type="button"
                onClick={() => void checkBackend()}
                disabled={checking}
                className="px-3 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1.5"
              >
                <RefreshCw size={13} className={checking ? "animate-spin" : ""} /> Probar API
              </button>
            </div>
            {health && (
              <div className="p-3 rounded-lg bg-emerald-50 border border-emerald-200 text-xs text-emerald-900">
                Conectado a <strong>{health.service}</strong> · Base de datos: {health.database} ({health.db_path})
              </div>
            )}
            {healthErr && (
              <div className="p-3 rounded-lg bg-red-50 border border-red-200 text-xs text-red-700">
                Sin conexión: {healthErr}
              </div>
            )}
          </div>
        </div>
      ) : (
        <div className="border border-slate-200 rounded-lg bg-white p-5 space-y-4">
          <div className="grid grid-cols-1 sm:grid-cols-2 gap-4">
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Límite de filas por defecto (SQL)
              </label>
              <select
                value={compDraft.defaultQueryLimit}
                onChange={(e) =>
                  setCompDraft({ ...compDraft, defaultQueryLimit: Number(e.target.value) })
                }
                className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
              >
                <option value={50}>50 filas</option>
                <option value={100}>100 filas</option>
                <option value={500}>500 filas</option>
                <option value={1000}>1,000 filas</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Warehouse referencial
              </label>
              <select
                value={compDraft.defaultWarehouse}
                onChange={(e) => setCompDraft({ ...compDraft, defaultWarehouse: e.target.value })}
                className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
              >
                <option value="COMPUTE_WH">COMPUTE_WH (X-Small)</option>
                <option value="ANALYTICS_WH">ANALYTICS_WH (Small)</option>
                <option value="TEINOR_LEARNING_WH">TEINOR_LEARNING_WH (X-Small)</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Rol referencial
              </label>
              <select
                value={compDraft.defaultRole}
                onChange={(e) => setCompDraft({ ...compDraft, defaultRole: e.target.value })}
                className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-white"
              >
                <option value="DATA_ENGINEER">DATA_ENGINEER</option>
                <option value="ACCOUNTADMIN">ACCOUNTADMIN</option>
                <option value="SYSADMIN">SYSADMIN</option>
                <option value="PUBLIC">PUBLIC</option>
              </select>
            </div>

            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Tiempo máximo de ejecución backend
              </label>
              <input
                type="text"
                disabled
                value="5.0 segundos (definido en SQLite authorizer)"
                className="w-full px-3 py-2 border border-slate-200 rounded-md text-sm bg-slate-50 text-slate-500"
              />
            </div>
          </div>

          <div className="flex justify-end">
            <button
              type="button"
              onClick={() => {
                onUpdateCompute(compDraft);
                flashSaved("Preferencias de cómputo guardadas en localStorage.");
              }}
              className="px-4 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
            >
              <Save size={13} /> Guardar Compute Settings
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
