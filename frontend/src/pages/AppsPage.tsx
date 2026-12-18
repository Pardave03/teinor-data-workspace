import { useState } from "react";
import { LayoutGrid, Plus, Trash2, X } from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import type { WorkspaceAppItem } from "../types/api";

interface AppsPageProps {
  apps: WorkspaceAppItem[];
  showMockNotices: boolean;
  onCreateApp: (app: Omit<WorkspaceAppItem, "id" | "updatedAt">) => void;
  onDeleteApp: (id: string) => void;
  onOpenDashboards: () => void;
}

export function AppsPage({
  apps,
  showMockNotices,
  onCreateApp,
  onDeleteApp,
  onOpenDashboards,
}: AppsPageProps) {
  const [modalOpen, setModalOpen] = useState(false);
  const [name, setName] = useState("");
  const [type, setType] = useState<WorkspaceAppItem["type"]>("Dashboard App");
  const [owner, setOwner] = useState("BI Team");
  const [description, setDescription] = useState("");

  const handleCreate = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    onCreateApp({
      name: name.trim(),
      type,
      owner: owner.trim() || "Usuario local",
      description: description.trim() || "Aplicación interna registrada en vista previa.",
      status: "Draft",
    });
    setName("");
    setDescription("");
    setModalOpen(false);
  };

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Apps"
        description="Galería de aplicaciones internas y reportes interactivos (inspirado en Snowflake Apps Gallery)."
        badge="local"
        badgeLabel="PREVIEW · LocalStorage (pendiente de runtime en backend)"
        actions={
          <button
            type="button"
            onClick={() => setModalOpen(true)}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={14} /> Create app
          </button>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Espacio visual para registrar aplicaciones de datos internas (ej. tableros ejecutivos, validadores CSV o Streamlit/React apps futuras)."
      />

      {apps.length === 0 ? (
        <div className="border border-slate-200 rounded-lg bg-white p-12 text-center space-y-3">
          <div className="w-12 h-12 rounded-xl bg-brand-soft text-brand grid place-items-center mx-auto">
            <LayoutGrid size={22} />
          </div>
          <div className="text-base font-semibold text-slate-800">No apps yet</div>
          <p className="text-xs text-slate-500 max-w-md mx-auto">
            Crea tu primera aplicación interna para centralizar reportes y flujos de datos de TEINOR.
          </p>
          <button
            type="button"
            onClick={() => setModalOpen(true)}
            className="px-4 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={14} /> Create app
          </button>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {apps.map((app) => (
            <div key={app.id} className="border border-slate-200 rounded-lg bg-white p-4 flex flex-col gap-3">
              <div className="flex items-start justify-between gap-2">
                <div className="inline-flex items-center gap-2 font-semibold text-slate-900">
                  <span className="w-8 h-8 rounded-lg bg-brand-soft text-brand grid place-items-center shrink-0">
                    <LayoutGrid size={16} />
                  </span>
                  <div>
                    <div className="text-sm">{app.name}</div>
                    <div className="text-[11px] font-normal text-slate-500">{app.type}</div>
                  </div>
                </div>
                <button
                  type="button"
                  onClick={() => onDeleteApp(app.id)}
                  className="p-1 rounded hover:bg-red-50 text-slate-400 hover:text-red-600"
                  title="Eliminar"
                >
                  <Trash2 size={13} />
                </button>
              </div>
              <p className="text-xs text-slate-500 flex-1">{app.description}</p>
              <div className="flex items-center justify-between text-[11px] text-slate-400 pt-2 border-t border-slate-100">
                <span>{app.owner} · {app.updatedAt}</span>
                {app.type === "Dashboard App" ? (
                  <button
                    type="button"
                    onClick={onOpenDashboards}
                    className="text-brand font-medium hover:underline"
                  >
                    Abrir
                  </button>
                ) : (
                  <span className="px-1.5 py-0.5 rounded bg-slate-100 text-slate-500 font-medium">
                    {app.status}
                  </span>
                )}
              </div>
            </div>
          ))}
        </div>
      )}

      {modalOpen && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setModalOpen(false)}
        >
          <form
            onSubmit={handleCreate}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[440px] max-w-[92vw] p-5 space-y-4"
          >
            <div className="flex items-center justify-between">
              <h3 className="text-base font-semibold text-slate-900">Nueva App (Preview)</h3>
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="p-1 rounded hover:bg-slate-100 text-slate-500"
              >
                <X size={16} />
              </button>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Nombre</label>
              <input
                type="text"
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ej. Portal Inventario Comercial"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Tipo</label>
                <select
                  value={type}
                  onChange={(e) => setType(e.target.value as WorkspaceAppItem["type"])}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="Dashboard App">Dashboard App</option>
                  <option value="Data App">Data App</option>
                  <option value="Report">Report</option>
                </select>
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Equipo / Dueño</label>
                <input
                  type="text"
                  value={owner}
                  onChange={(e) => setOwner(e.target.value)}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
                />
              </div>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Descripción</label>
              <input
                type="text"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Qué mostrará o resolverá esta app"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="px-3.5 py-1.5 rounded-md border border-slate-200 text-xs"
              >
                Cancelar
              </button>
              <button
                type="submit"
                className="px-3.5 py-1.5 rounded-md bg-brand text-white text-xs font-medium"
              >
                Crear app
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
