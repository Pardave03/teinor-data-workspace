import { useMemo, useState } from "react";
import { Cpu, FlaskConical, Plus, Search, Trash2, Wand2, X } from "lucide-react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import {
  DEFAULT_ML_EXPERIMENTS,
  DEFAULT_ML_FEATURES,
  DEFAULT_ML_FUNCTIONS,
} from "../data/tempData";
import type { MlModelItem } from "../types/api";

interface MachineLearningPageProps {
  view: "ml-models" | "ml-features" | "ml-experiments" | "ml-functions";
  models: MlModelItem[];
  showMockNotices: boolean;
  onCreateModel: (model: Omit<MlModelItem, "id" | "createdAt">) => void;
  onDeleteModel: (id: string) => void;
}

export function MachineLearningPage({
  view,
  models,
  showMockNotices,
  onCreateModel,
  onDeleteModel,
}: MachineLearningPageProps) {
  const [modelTab, setModelTab] = useState<"all" | "User Model" | "Base Model">("all");
  const [search, setSearch] = useState("");
  const [modalOpen, setModalOpen] = useState(false);

  const [name, setName] = useState("");
  const [type, setType] = useState<"User Model" | "Base Model">("User Model");
  const [framework, setFramework] = useState("scikit-learn");
  const [task, setTask] = useState<MlModelItem["task"]>("Series de tiempo");
  const [schema, setSchema] = useState("gold");
  const [description, setDescription] = useState("");

  const filteredModels = useMemo(() => {
    const q = search.trim().toLowerCase();
    return models.filter((m) => {
      if (modelTab !== "all" && m.type !== modelTab) return false;
      if (!q) return true;
      return (
        m.name.toLowerCase().includes(q) ||
        m.framework.toLowerCase().includes(q) ||
        m.task.toLowerCase().includes(q)
      );
    });
  }, [models, modelTab, search]);

  const handleRegister = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    onCreateModel({
      name: name.trim(),
      type,
      framework,
      task,
      database: "teinor.db",
      schema,
      version: "v0.1",
      metricLabel: "Estado",
      metricValue: "Pendiente",
      status: "Draft",
      description: description.trim() || "Modelo registrado en vista previa (sin entrenamiento real aún).",
    });
    setName("");
    setDescription("");
    setModalOpen(false);
  };

  if (view === "ml-features") {
    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="Features"
          description="Catálogo de variables (feature store) reutilizables para entrenar modelos de Machine Learning."
          badge="temporal"
          badgeLabel="PREVIEW · Pendiente de backend ML"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Variables de ejemplo para mostrar cómo se organizarán las features derivadas de las capas Silver y Gold."
        />
        <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
          <table className="w-full text-left text-sm border-collapse">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-4 py-2.5 font-medium text-slate-600">Feature</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Tabla origen</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Entidad</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Tipo</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Descripción</th>
                <th className="px-4 py-2.5 font-medium text-slate-600">Actualizado</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {DEFAULT_ML_FEATURES.map((f) => (
                <tr key={f.id} className="hover:bg-slate-50">
                  <td className="px-4 py-2.5 font-mono text-xs font-semibold text-slate-800">
                    <span className="inline-flex items-center gap-1.5">
                      <Wand2 size={12} className="text-brand" /> {f.name}
                    </span>
                  </td>
                  <td className="px-4 py-2.5 font-mono text-xs text-slate-600">{f.sourceTable}</td>
                  <td className="px-4 py-2.5 font-mono text-xs text-slate-600">{f.entity}</td>
                  <td className="px-4 py-2.5 text-xs text-slate-500">{f.dataType}</td>
                  <td className="px-4 py-2.5 text-xs text-slate-500">{f.description}</td>
                  <td className="px-4 py-2.5 text-xs text-slate-400">{f.updatedAt}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    );
  }

  if (view === "ml-experiments") {
    const chartData = DEFAULT_ML_EXPERIMENTS.map((e) => ({
      label: e.name,
      value: e.accuracyOrScore,
    }));

    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="Experiments"
          description="Comparativa de corridas de entrenamiento, algoritmos y métricas (estilo MLflow / Snowflake ML)."
          badge="temporal"
          badgeLabel="PREVIEW · Datos temporales de referencia"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Las métricas mostradas son ejemplos referenciales. Para entrenamientos reales se integrará scikit-learn / XGBoost / MLflow en el backend Python."
        />

        <div className="border border-slate-200 rounded-lg bg-white p-4">
          <h3 className="text-sm font-medium text-slate-800 mb-3 flex items-center gap-2">
            <FlaskConical size={15} className="text-brand" /> Comparativa de score por corrida (Demo)
          </h3>
          <div className="h-56">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={chartData}>
                <CartesianGrid strokeDasharray="3 3" stroke="#E2E8F0" />
                <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                <YAxis domain={[0, 1]} tick={{ fontSize: 11 }} />
                <Tooltip />
                <Bar dataKey="value" fill="#1D6FDC" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        </div>

        <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
          <table className="w-full text-left text-sm border-collapse">
            <thead className="bg-slate-50 border-b border-slate-200">
              <tr>
                <th className="px-4 py-2 font-medium text-slate-600">Experimento</th>
                <th className="px-4 py-2 font-medium text-slate-600">Modelo</th>
                <th className="px-4 py-2 font-medium text-slate-600">Algoritmo</th>
                <th className="px-4 py-2 font-medium text-slate-600 text-right">Métrica</th>
                <th className="px-4 py-2 font-medium text-slate-600 text-right">Duración</th>
                <th className="px-4 py-2 font-medium text-slate-600">Estado</th>
                <th className="px-4 py-2 font-medium text-slate-600">Fecha</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {DEFAULT_ML_EXPERIMENTS.map((exp) => (
                <tr key={exp.id} className="hover:bg-slate-50">
                  <td className="px-4 py-2.5 font-mono text-xs font-semibold text-slate-800">{exp.name}</td>
                  <td className="px-4 py-2.5 text-xs text-slate-600">{exp.modelName}</td>
                  <td className="px-4 py-2.5 text-xs text-slate-600">{exp.algorithm}</td>
                  <td className="px-4 py-2.5 text-xs text-right tabular-nums">
                    <strong>{exp.accuracyOrScore}</strong>{" "}
                    <span className="text-slate-400">{exp.metricName}</span>
                  </td>
                  <td className="px-4 py-2.5 text-xs text-right text-slate-500">{exp.durationSec} s</td>
                  <td className="px-4 py-2.5">
                    <span className="px-2 py-0.5 rounded-full bg-green-100 text-green-800 text-xs">
                      {exp.status}
                    </span>
                  </td>
                  <td className="px-4 py-2.5 text-xs text-slate-400">{exp.runAt}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>
    );
  }

  if (view === "ml-functions") {
    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="ML Functions"
          description="Funciones de inferencia que conectan modelos entrenados con consultas SQL y agentes IA."
          badge="temporal"
          badgeLabel="PREVIEW · Pendiente de backend ML"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Referencia visual de cómo los modelos registrados se expondrán como funciones invocables desde SQL o desde MCP & tools."
        />
        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {DEFAULT_ML_FUNCTIONS.map((fn) => (
            <div key={fn.name} className="border border-slate-200 rounded-lg bg-white p-4 space-y-2">
              <div className="flex items-center justify-between">
                <span className="font-mono text-sm font-semibold text-slate-900">{fn.name}</span>
                <span className="px-2 py-0.5 rounded bg-slate-100 text-[10px] font-medium text-slate-600">
                  → {fn.outputType}
                </span>
              </div>
              <div className="text-xs text-brand font-mono">Modelo: {fn.modelRef}</div>
              <div className="text-xs font-mono bg-slate-50 border border-slate-200 rounded px-2.5 py-1.5 text-slate-600">
                {fn.name}{fn.inputSignature}
              </div>
              <p className="text-xs text-slate-500">{fn.description}</p>
            </div>
          ))}
        </div>
      </div>
    );
  }

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Models"
        description="Registro de modelos ML y referencias de modelos base LLM (inspirado en Snowflake Machine Learning → Models)."
        badge="local"
        badgeLabel="PREVIEW · LocalStorage (sin motor ML conectado)"
        actions={
          <button
            type="button"
            onClick={() => setModalOpen(true)}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={14} /> Registrar modelo
          </button>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Registro visual de metadatos de modelos en localStorage. Para entrenar o inferir de verdad se requiere integrar Python (scikit-learn / XGBoost / MLflow) o Ollama/LLM en backend."
      />

      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex rounded-md border border-slate-200 bg-slate-50 p-0.5 text-xs">
          {(["all", "User Model", "Base Model"] as const).map((t) => (
            <button
              key={t}
              type="button"
              onClick={() => setModelTab(t)}
              className={`px-3 py-1 rounded font-medium ${
                modelTab === t ? "bg-white text-brand shadow-sm" : "text-slate-600"
              }`}
            >
              {t === "all" ? `Todos (${models.length})` : t}
            </button>
          ))}
        </div>

        <div className="relative">
          <Search size={14} className="absolute left-3 top-2.5 text-slate-400" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Buscar modelo, framework..."
            className="pl-8 pr-3 py-1.5 border border-slate-200 rounded-md text-sm w-64 bg-white"
          />
        </div>
      </div>

      <div className="border border-slate-200 rounded-lg overflow-auto bg-white">
        <table className="w-full text-left text-sm border-collapse">
          <thead className="bg-slate-50 border-b border-slate-200">
            <tr>
              <th className="px-4 py-2.5 font-medium text-slate-600">Name</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Model Type</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Framework</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Task</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Database / Schema</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Metric</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Status</th>
              <th className="px-4 py-2.5 font-medium text-slate-600">Created</th>
              <th className="px-4 py-2.5"></th>
            </tr>
          </thead>
          <tbody className="divide-y divide-slate-100">
            {filteredModels.map((m) => (
              <tr key={m.id} className="hover:bg-slate-50">
                <td className="px-4 py-2.5">
                  <div className="inline-flex items-center gap-2 font-medium text-slate-900">
                    <Cpu size={14} className="text-brand" />
                    <span>{m.name}</span>
                    <span className="text-[10px] text-slate-400 font-mono">{m.version}</span>
                  </div>
                  <div className="text-xs text-slate-500 mt-0.5">{m.description}</div>
                </td>
                <td className="px-4 py-2.5 text-xs text-slate-600 whitespace-nowrap">{m.type}</td>
                <td className="px-4 py-2.5 text-xs text-slate-600 whitespace-nowrap">{m.framework}</td>
                <td className="px-4 py-2.5 text-xs text-slate-600 whitespace-nowrap">{m.task}</td>
                <td className="px-4 py-2.5 font-mono text-xs text-slate-500 whitespace-nowrap">
                  {m.database}.{m.schema}
                </td>
                <td className="px-4 py-2.5 text-xs whitespace-nowrap">
                  <span className="text-slate-400">{m.metricLabel}:</span>{" "}
                  <strong className="text-slate-700">{m.metricValue}</strong>
                </td>
                <td className="px-4 py-2.5 whitespace-nowrap">
                  <span
                    className={`px-2 py-0.5 rounded-full text-xs font-medium ${
                      m.status === "Registered"
                        ? "bg-green-100 text-green-800"
                        : m.status === "Staging"
                          ? "bg-blue-100 text-blue-800"
                          : "bg-slate-100 text-slate-600"
                    }`}
                  >
                    {m.status}
                  </span>
                </td>
                <td className="px-4 py-2.5 text-xs text-slate-400 whitespace-nowrap">{m.createdAt}</td>
                <td className="px-4 py-2.5 text-right">
                  <button
                    type="button"
                    onClick={() => onDeleteModel(m.id)}
                    className="p-1.5 rounded hover:bg-red-50 text-slate-400 hover:text-red-600"
                    title="Eliminar registro"
                  >
                    <Trash2 size={13} />
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {modalOpen && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setModalOpen(false)}
        >
          <form
            onSubmit={handleRegister}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[460px] max-w-[92vw] p-5 space-y-4"
          >
            <div className="flex items-center justify-between">
              <h3 className="text-base font-semibold text-slate-900">Registrar modelo (Preview)</h3>
              <button
                type="button"
                onClick={() => setModalOpen(false)}
                className="p-1 rounded hover:bg-slate-100 text-slate-500"
              >
                <X size={16} />
              </button>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Nombre del modelo</label>
              <input
                type="text"
                required
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ej. demanda_mensual_xgb"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Tipo</label>
                <select
                  value={type}
                  onChange={(e) => setType(e.target.value as "User Model" | "Base Model")}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="User Model">User Model</option>
                  <option value="Base Model">Base Model (LLM)</option>
                </select>
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Framework</label>
                <select
                  value={framework}
                  onChange={(e) => setFramework(e.target.value)}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="scikit-learn">scikit-learn</option>
                  <option value="XGBoost">XGBoost</option>
                  <option value="PyTorch">PyTorch</option>
                  <option value="Ollama / vLLM">Ollama / vLLM</option>
                </select>
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Tarea</label>
                <select
                  value={task}
                  onChange={(e) => setTask(e.target.value as MlModelItem["task"])}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="Series de tiempo">Series de tiempo</option>
                  <option value="Regresión">Regresión</option>
                  <option value="Clasificación">Clasificación</option>
                  <option value="Anomalías">Anomalías</option>
                  <option value="LLM">LLM</option>
                </select>
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Esquema</label>
                <select
                  value={schema}
                  onChange={(e) => setSchema(e.target.value)}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="gold">gold</option>
                  <option value="silver">silver</option>
                  <option value="bronze">bronze</option>
                  <option value="MODELS">MODELS</option>
                </select>
              </div>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Descripción</label>
              <input
                type="text"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Objetivo de negocio del modelo"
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
                Registrar
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
