import { useMemo, useState } from "react";
import { Edit3, Folder, Play, Plus, Search, Trash2, X } from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import type { SavedQueryLocal } from "../types/api";

interface SavedQueriesPageProps {
  queries: SavedQueryLocal[];
  showMockNotices: boolean;
  onCreate: (q: Omit<SavedQueryLocal, "id" | "updatedAt">) => void;
  onUpdate: (id: string, patch: Partial<Omit<SavedQueryLocal, "id">>) => void;
  onDelete: (id: string) => void;
  onOpenInWorksheet: (sql: string, title: string) => void;
}

export function SavedQueriesPage({
  queries,
  showMockNotices,
  onCreate,
  onUpdate,
  onDelete,
  onOpenInWorksheet,
}: SavedQueriesPageProps) {
  const [search, setSearch] = useState("");
  const [folderFilter, setFolderFilter] = useState("");
  const [modalOpen, setModalOpen] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);

  const [name, setName] = useState("");
  const [folder, setFolder] = useState("General");
  const [description, setDescription] = useState("");
  const [sql, setSql] = useState("");

  const folders = useMemo(
    () => Array.from(new Set(queries.map((q) => q.folder))).sort(),
    [queries]
  );

  const filtered = useMemo(() => {
    const term = search.trim().toLowerCase();
    return queries.filter((q) => {
      if (folderFilter && q.folder !== folderFilter) return false;
      if (!term) return true;
      return (
        q.name.toLowerCase().includes(term) ||
        q.folder.toLowerCase().includes(term) ||
        q.description.toLowerCase().includes(term) ||
        q.sql.toLowerCase().includes(term)
      );
    });
  }, [queries, search, folderFilter]);

  const openNewModal = () => {
    setEditingId(null);
    setName("");
    setFolder("General");
    setDescription("");
    setSql("SELECT *\nFROM ventas\nLIMIT 25;");
    setModalOpen(true);
  };

  const openEditModal = (q: SavedQueryLocal) => {
    setEditingId(q.id);
    setName(q.name);
    setFolder(q.folder);
    setDescription(q.description);
    setSql(q.sql);
    setModalOpen(true);
  };

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !sql.trim()) return;
    const normalizedName = name.trim().toLowerCase().endsWith(".sql")
      ? name.trim()
      : `${name.trim()}.sql`;

    if (editingId) {
      onUpdate(editingId, {
        name: normalizedName,
        folder: folder.trim() || "General",
        description: description.trim(),
        sql: sql.trim(),
      });
    } else {
      onCreate({
        name: normalizedName,
        folder: folder.trim() || "General",
        description: description.trim(),
        sql: sql.trim(),
        owner: "Usuario local",
      });
    }
    setModalOpen(false);
  };

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Saved Queries"
        description="Lista, busca, guarda, edita y organiza tus consultas SQL por carpeta. Cualquier consulta puede abrirse directamente en Worksheets."
        badge="local"
        actions={
          <button
            type="button"
            onClick={openNewModal}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={14} /> Nueva consulta guardada
          </button>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Módulo temporal en frontend: el backend aún no tiene endpoint de Saved Queries. Los cambios se guardan en localStorage de tu navegador para conservarlos entre recargas."
      />

      <div className="flex flex-wrap items-center gap-3">
        <div className="relative">
          <Search size={14} className="absolute left-3 top-2.5 text-slate-400" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Buscar por nombre, carpeta o SQL..."
            className="pl-8 pr-3 py-1.5 border border-slate-200 rounded-md text-sm w-72 bg-white"
          />
        </div>
        <select
          value={folderFilter}
          onChange={(e) => setFolderFilter(e.target.value)}
          className="px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
        >
          <option value="">Todas las carpetas ({queries.length})</option>
          {folders.map((f) => (
            <option key={f} value={f}>
              Carpeta: {f}
            </option>
          ))}
        </select>
      </div>

      <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
        <table className="w-full text-left border-collapse text-sm">
          <thead className="bg-slate-50 border-b border-slate-200">
            <tr>
              <th className="px-3.5 py-2 font-medium text-slate-600">Consulta</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Carpeta</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Vista SQL</th>
              <th className="px-3.5 py-2 font-medium text-slate-600">Actualizado</th>
              <th className="px-3.5 py-2 font-medium text-slate-600 text-right">Acciones</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {filtered.length === 0 ? (
              <tr>
                <td colSpan={5} className="px-4 py-8 text-center text-slate-500">
                  No se encontraron consultas guardadas con ese filtro.
                </td>
              </tr>
            ) : (
              filtered.map((q) => (
                <tr key={q.id} className="hover:bg-slate-50">
                  <td className="px-3.5 py-2.5">
                    <div className="flex items-center gap-2 font-medium text-slate-800">
                      <span className="text-[8px] font-bold border border-brand text-brand rounded px-1 leading-tight">
                        SQL
                      </span>
                      <span>{q.name}</span>
                    </div>
                    {q.description && (
                      <div className="text-xs text-slate-500 mt-0.5">{q.description}</div>
                    )}
                  </td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-600 whitespace-nowrap">
                    <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-slate-100 text-slate-700">
                      <Folder size={12} /> {q.folder}
                    </span>
                  </td>
                  <td className="px-3.5 py-2.5 font-mono text-xs text-slate-500 max-w-xs truncate" title={q.sql}>
                    {q.sql.replace(/\s+/g, " ")}
                  </td>
                  <td className="px-3.5 py-2.5 text-xs text-slate-400 whitespace-nowrap">
                    {q.updatedAt}
                  </td>
                  <td className="px-3.5 py-2.5 text-right whitespace-nowrap">
                    <div className="inline-flex items-center gap-1.5">
                      <button
                        type="button"
                        onClick={() => onOpenInWorksheet(q.sql, q.name)}
                        className="px-2.5 py-1 rounded bg-brand hover:bg-brand-hover text-white text-xs inline-flex items-center gap-1"
                      >
                        <Play size={12} /> Abrir
                      </button>
                      <button
                        type="button"
                        onClick={() => openEditModal(q)}
                        title="Editar consulta"
                        className="p-1.5 rounded border border-slate-200 hover:bg-slate-100 text-slate-600"
                      >
                        <Edit3 size={13} />
                      </button>
                      <button
                        type="button"
                        onClick={() => onDelete(q.id)}
                        title="Eliminar consulta"
                        className="p-1.5 rounded border border-slate-200 hover:bg-red-50 hover:text-red-600 text-slate-500"
                      >
                        <Trash2 size={13} />
                      </button>
                    </div>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </div>

      {modalOpen && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setModalOpen(false)}
        >
          <form
            onSubmit={handleSave}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[540px] max-w-[94vw] p-5 space-y-4"
          >
            <div className="flex items-center justify-between">
              <h3 className="text-base font-semibold text-slate-900">
                {editingId ? "Editar consulta guardada" : "Nueva consulta guardada"}
              </h3>
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="p-1 rounded hover:bg-slate-100 text-slate-500"
              >
                <X size={16} />
              </button>
            </div>

            <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Nombre de archivo
                </label>
                <input
                  type="text"
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="ej. ventas_por_mes.sql"
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">
                  Carpeta
                </label>
                <input
                  type="text"
                  value={folder}
                  onChange={(e) => setFolder(e.target.value)}
                  placeholder="Ventas, KPIs, General..."
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
                />
              </div>
            </div>

            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Descripción
              </label>
              <input
                type="text"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Breve explicación de qué analiza esta consulta"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>

            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">
                Consulta SQL
              </label>
              <textarea
                required
                rows={7}
                value={sql}
                onChange={(e) => setSql(e.target.value)}
                className="w-full px-3 py-2 border border-slate-200 rounded-md font-mono text-xs"
                spellCheck={false}
              />
            </div>

            <div className="flex justify-end gap-2">
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="px-3.5 py-1.5 rounded-md border border-slate-200 hover:bg-slate-50 text-xs"
              >
                Cancelar
              </button>
              <button
                type="submit"
                className="px-3.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium"
              >
                {editingId ? "Guardar cambios" : "Guardar consulta"}
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
