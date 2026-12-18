import { useMemo, useState } from "react";
import {
  Bot,
  MessageSquareText,
  Play,
  Plus,
  Send,
  Sparkles,
  Trash2,
  Wrench,
  X,
} from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import { DEFAULT_AI_FUNCTIONS } from "../data/tempData";
import type {
  AgentDefinition,
  DatabaseTreeResponse,
  McpToolDefinition,
  SchemaName,
} from "../types/api";

interface AiStudioPageProps {
  view: "ai-agents" | "ai-analyst" | "ai-mcp" | "ai-functions";
  agents: AgentDefinition[];
  tools: McpToolDefinition[];
  dbTree: DatabaseTreeResponse | null;
  showMockNotices: boolean;
  onCreateAgent: (agent: Omit<AgentDefinition, "id" | "updatedAt">) => void;
  onDeleteAgent: (id: string) => void;
  onToggleTool: (id: string) => void;
  onOpenInWorksheet: (sql: string, title?: string) => void;
}

interface SimMessage {
  role: "user" | "assistant";
  text: string;
  suggestedSql?: string;
}

export function AiStudioPage({
  view,
  agents,
  tools,
  dbTree,
  showMockNotices,
  onCreateAgent,
  onDeleteAgent,
  onToggleTool,
  onOpenInWorksheet,
}: AiStudioPageProps) {
  const realTables = useMemo(() => {
    const out: string[] = [];
    (["bronze", "silver", "gold"] as SchemaName[]).forEach((schema) => {
      (dbTree?.schemas?.[schema] ?? []).forEach((t) => out.push(`${schema}.${t}`));
    });
    return out;
  }, [dbTree]);

  const firstTableShort =
    realTables[0]?.split(".").pop() || "ventas";

  // Estado Agent Studio
  const [selectedAgentId, setSelectedAgentId] = useState<string>(agents[0]?.id ?? "");
  const [modalOpen, setModalOpen] = useState(false);
  const [name, setName] = useState("");
  const [description, setDescription] = useState("");
  const [model, setModel] = useState("Gemini / Qwen (por conectar)");
  const [systemPrompt, setSystemPrompt] = useState(
    "Eres un agente analítico de TEINOR. Consulta las tablas disponibles y devuelve conclusiones claras con SQL."
  );
  const [pickedTools, setPickedTools] = useState<string[]>(["listar_tablas", "ejecutar_sql_lectura"]);
  const [pickedTables, setPickedTables] = useState<string[]>(realTables.slice(0, 2));

  // Simulador de chat (solo vista previa — no llama a ningún LLM real)
  const [chatInput, setChatInput] = useState("");
  const [messages, setMessages] = useState<SimMessage[]>([
    {
      role: "assistant",
      text: "Vista previa del agente: escribe una pregunta para ver el flujo planeado (selección de tabla + SQL de lectura sugerido). Aún no hay un LLM conectado en el backend.",
    },
  ]);

  // Estado Analyst
  const [analystPrompt, setAnalystPrompt] = useState("");
  const [analystSql, setAnalystSql] = useState(
    `-- Plantilla generada en vista previa\nSELECT *\nFROM ${firstTableShort}\nLIMIT 25;`
  );

  const selectedAgent =
    agents.find((a) => a.id === selectedAgentId) ?? agents[0] ?? null;

  const handleCreate = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim()) return;
    onCreateAgent({
      name: name.trim(),
      description: description.trim() || "Agente configurado desde Agent Studio (preview).",
      model: model.trim() || "Gemini / Qwen (por conectar)",
      systemPrompt: systemPrompt.trim(),
      tools: pickedTools,
      tables: pickedTables,
      status: "Draft",
    });
    setName("");
    setDescription("");
    setModalOpen(false);
  };

  const buildPreviewSql = (question: string) => {
    const q = question.toLowerCase();
    if (q.includes("cont") || q.includes("cuant") || q.includes("total")) {
      return `SELECT COUNT(*) AS total_registros\nFROM ${firstTableShort};`;
    }
    if (q.includes("categor") || q.includes("segment")) {
      return `SELECT categoria, COUNT(*) AS registros\nFROM ${firstTableShort}\nGROUP BY categoria\nORDER BY registros DESC;`;
    }
    if (q.includes("product") || q.includes("top")) {
      return `SELECT producto, SUM(cantidad) AS total\nFROM ${firstTableShort}\nGROUP BY producto\nORDER BY total DESC\nLIMIT 10;`;
    }
    return `SELECT *\nFROM ${firstTableShort}\nLIMIT 25;`;
  };

  const handleSendSim = (e: React.FormEvent) => {
    e.preventDefault();
    if (!chatInput.trim()) return;
    const question = chatInput.trim();
    const sql = buildPreviewSql(question);
    setMessages((prev) => [
      ...prev,
      { role: "user", text: question },
      {
        role: "assistant",
        text: `[Simulación sin LLM real] El agente "${selectedAgent?.name ?? "TEINOR"}" usaría las herramientas [${(selectedAgent?.tools ?? ["listar_tablas", "ejecutar_sql_lectura"]).join(", ")}] sobre la tabla "${firstTableShort}". Puedes abrir el SQL sugerido en Worksheets para ejecutarlo de verdad contra SQLite.`,
        suggestedSql: sql,
      },
    ]);
    setChatInput("");
  };

  const togglePickTool = (toolName: string) => {
    setPickedTools((prev) =>
      prev.includes(toolName) ? prev.filter((t) => t !== toolName) : [...prev, toolName]
    );
  };

  const togglePickTable = (tbl: string) => {
    setPickedTables((prev) =>
      prev.includes(tbl) ? prev.filter((t) => t !== tbl) : [...prev, tbl]
    );
  };

  if (view === "ai-mcp") {
    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="MCP & tools"
          description="Catálogo de herramientas que los agentes de Agent Studio podrán invocar sobre el catálogo, SQL, ML y gráficos."
          badge="local"
          badgeLabel="PREVIEW · LocalStorage (pendiente de servidor MCP/backend)"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Aquí puedes activar o desactivar herramientas en vista previa. Para ejecutar agentes con tool-calling real se requiere conectar un LLM y exponer estos tools en FastAPI."
        />

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {tools.map((tool) => (
            <div key={tool.id} className="border border-slate-200 rounded-lg bg-white p-4 space-y-2.5">
              <div className="flex items-start justify-between gap-3">
                <div>
                  <div className="flex items-center gap-2">
                    <Wrench size={14} className="text-brand" />
                    <span className="font-mono text-sm font-semibold text-slate-900">
                      {tool.name}
                    </span>
                    <span className="px-2 py-0.5 rounded bg-slate-100 text-[10px] font-medium text-slate-600">
                      {tool.category}
                    </span>
                  </div>
                  <p className="text-xs text-slate-500 mt-1">{tool.description}</p>
                </div>
                <label className="inline-flex items-center gap-1.5 text-xs text-slate-600 shrink-0 cursor-pointer">
                  <input
                    type="checkbox"
                    checked={tool.enabled}
                    onChange={() => onToggleTool(tool.id)}
                  />
                  {tool.enabled ? "Activo" : "Off"}
                </label>
              </div>
              <div className="font-mono text-[11px] bg-slate-50 border border-slate-200 rounded px-2.5 py-1.5 text-slate-600">
                {tool.paramsSignature}
              </div>
              {tool.requiresBackend && (
                <div className="text-[11px] text-amber-700">
                  Requiere nuevo endpoint en backend para funcionar de verdad.
                </div>
              )}
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (view === "ai-functions") {
    return (
      <div className="p-7 max-w-6xl space-y-5">
        <PageHeader
          title="AI Functions"
          description="Funciones planeadas tipo Snowflake Cortex para aplicar IA directamente desde consultas SQL."
          badge="temporal"
          badgeLabel="PREVIEW · Pendiente de motor LLM en backend"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Estas funciones SQL de IA aún no existen en SQLite. Sirven como especificación visual y de contrato para una futura fase."
        />

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          {DEFAULT_AI_FUNCTIONS.map((fn) => (
            <div key={fn.name} className="border border-slate-200 rounded-lg bg-white p-4 space-y-3">
              <div className="flex items-center justify-between">
                <span className="inline-flex items-center gap-2 font-mono text-sm font-semibold text-slate-900">
                  <Sparkles size={14} className="text-brand" /> {fn.name}
                </span>
                <span className="px-2 py-0.5 rounded-full bg-brand-soft text-brand text-[10px] font-medium">
                  {fn.category}
                </span>
              </div>
              <div className="font-mono text-xs text-slate-600">{fn.signature}</div>
              <p className="text-xs text-slate-500">{fn.description}</p>
              <pre className="p-2.5 rounded bg-slate-50 border border-slate-200 font-mono text-[11px] overflow-auto text-slate-700">
                {fn.exampleSql}
              </pre>
              <button
                type="button"
                onClick={() => onOpenInWorksheet(fn.exampleSql, `${fn.name.toLowerCase()}.sql`)}
                className="px-2.5 py-1 rounded border border-slate-200 hover:bg-slate-50 text-xs inline-flex items-center gap-1"
              >
                <Play size={12} /> Copiar a Worksheets
              </button>
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (view === "ai-analyst") {
    return (
      <div className="p-7 max-w-5xl space-y-5">
        <PageHeader
          title="Analyst"
          description="Espacio de preguntas en lenguaje natural hacia SQL sobre las tablas reales de SQLite."
          badge="mixed"
          badgeLabel="Tablas reales (API) · Generación SQL simulada"
        />
        <MockDataBanner
          visible={showMockNotices}
          message="Cuando se conecte un LLM en backend, este módulo convertirá preguntas reales en SQL validado. Hoy arma plantillas referenciales usando tus tablas reales y las abre en Worksheets."
        />

        <div className="border border-slate-200 rounded-lg bg-white p-5 space-y-4">
          <div className="flex items-center gap-2 text-xs text-slate-500">
            <MessageSquareText size={14} className="text-brand" />
            <span>
              Tablas detectadas en API:{" "}
              <strong>{realTables.length > 0 ? realTables.join(", ") : "Ninguna (usa ejemplo 'ventas')"}</strong>
            </span>
          </div>

          <div className="flex flex-wrap gap-2">
            {[
              `¿Cuántos registros hay en ${firstTableShort}?`,
              `Dame el top de productos de ${firstTableShort}`,
              `Agrupa ${firstTableShort} por categoría`,
            ].map((q) => (
              <button
                key={q}
                type="button"
                onClick={() => {
                  setAnalystPrompt(q);
                  setAnalystSql(buildPreviewSql(q));
                }}
                className="px-2.5 py-1 rounded-full border border-slate-200 hover:bg-slate-50 text-xs text-slate-600"
              >
                {q}
              </button>
            ))}
          </div>

          <form
            onSubmit={(e) => {
              e.preventDefault();
              setAnalystSql(buildPreviewSql(analystPrompt));
            }}
            className="flex gap-2"
          >
            <input
              type="text"
              value={analystPrompt}
              onChange={(e) => setAnalystPrompt(e.target.value)}
              placeholder="Ej. ¿Cuál es el total de registros por categoría?"
              className="flex-1 px-3 py-2 border border-slate-200 rounded-md text-sm"
            />
            <button
              type="submit"
              className="px-4 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
            >
              <Sparkles size={14} /> Generar SQL (preview)
            </button>
          </form>

          <div className="space-y-2">
            <div className="text-xs font-medium text-slate-600">SQL sugerido:</div>
            <pre className="p-3.5 rounded-lg bg-slate-900 text-slate-100 font-mono text-xs overflow-auto">
              {analystSql}
            </pre>
            <button
              type="button"
              onClick={() => onOpenInWorksheet(analystSql, "analyst_query.sql")}
              className="px-3.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
            >
              <Play size={13} /> Abrir y ejecutar en Worksheets
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="p-7 max-w-6xl space-y-5">
      <PageHeader
        title="Agent Studio"
        description="Crea, configura y prueba visualmente agentes de IA conectados al catálogo, herramientas SQL/MCP y modelos ML."
        badge="local"
        badgeLabel="PREVIEW · LocalStorage (sin conexión LLM real)"
        actions={
          <button
            type="button"
            onClick={() => setModalOpen(true)}
            className="px-3.5 py-2 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1.5"
          >
            <Plus size={14} /> Crear agente
          </button>
        }
      />

      <MockDataBanner
        visible={showMockNotices}
        message="La configuración de agentes se guarda en localStorage. Para activar respuestas IA reales, el backend necesitará conectarse a una API de LLM (Gemini / OpenAI) o a un modelo local (Ollama / Qwen)."
      />

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-5">
        {/* Lista de agentes */}
        <div className="border border-slate-200 rounded-lg bg-white overflow-hidden">
          <div className="px-3.5 py-2.5 bg-slate-50 border-b border-slate-200 text-xs font-semibold text-slate-600">
            Agentes ({agents.length})
          </div>
          <div className="divide-y divide-slate-100">
            {agents.map((ag) => (
              <div
                key={ag.id}
                onClick={() => setSelectedAgentId(ag.id)}
                className={`p-3.5 cursor-pointer hover:bg-slate-50 ${
                  selectedAgent?.id === ag.id ? "bg-brand-soft/60" : ""
                }`}
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5 text-sm font-semibold text-slate-800">
                      <Bot size={14} className="text-brand shrink-0" />
                      <span className="truncate">{ag.name}</span>
                    </div>
                    <p className="text-xs text-slate-500 mt-1 line-clamp-2">{ag.description}</p>
                  </div>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      onDeleteAgent(ag.id);
                    }}
                    className="p-1 rounded hover:bg-red-50 text-slate-400 hover:text-red-600"
                    title="Eliminar agente"
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
                <div className="flex items-center justify-between mt-2 text-[10px] text-slate-400">
                  <span>{ag.tools.length} tools</span>
                  <span className="px-1.5 py-0.5 rounded bg-slate-100 text-slate-600 font-medium">
                    {ag.status}
                  </span>
                </div>
              </div>
            ))}
          </div>
        </div>

        {/* Detalle + Simulador */}
        <div className="lg:col-span-2 space-y-4">
          {selectedAgent && (
            <div className="border border-slate-200 rounded-lg bg-white p-4 space-y-3">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div>
                  <h3 className="text-base font-semibold text-slate-900">{selectedAgent.name}</h3>
                  <div className="text-xs text-slate-500">Motor: {selectedAgent.model}</div>
                </div>
                <span className="px-2 py-0.5 rounded-full bg-amber-50 border border-amber-200 text-amber-800 text-[11px]">
                  Simulación local
                </span>
              </div>
              <div className="text-xs bg-slate-50 border border-slate-200 rounded p-2.5 text-slate-600">
                <strong>Instrucciones (System Prompt):</strong> {selectedAgent.systemPrompt}
              </div>
              <div className="flex flex-wrap gap-1.5">
                {selectedAgent.tools.map((t) => (
                  <span
                    key={t}
                    className="px-2 py-0.5 rounded bg-brand-soft text-brand font-mono text-[11px]"
                  >
                    {t}
                  </span>
                ))}
                {selectedAgent.tables.map((t) => (
                  <span
                    key={t}
                    className="px-2 py-0.5 rounded bg-slate-100 text-slate-600 font-mono text-[11px]"
                  >
                    tabla: {t}
                  </span>
                ))}
              </div>
            </div>
          )}

          {/* Chat de prueba visual */}
          <div className="border border-slate-200 rounded-lg bg-white flex flex-col h-[360px]">
            <div className="px-4 py-2 border-b border-slate-200 bg-slate-50 text-xs font-semibold text-slate-600">
              Prueba visual del flujo del agente (sin LLM conectado)
            </div>
            <div className="flex-1 overflow-auto p-4 space-y-3">
              {messages.map((m, idx) => (
                <div
                  key={idx}
                  className={`flex ${m.role === "user" ? "justify-end" : "justify-start"}`}
                >
                  <div
                    className={`max-w-[85%] rounded-lg px-3.5 py-2.5 text-xs space-y-2 ${
                      m.role === "user"
                        ? "bg-brand text-white"
                        : "bg-slate-100 text-slate-800"
                    }`}
                  >
                    <p>{m.text}</p>
                    {m.suggestedSql && (
                      <div className="space-y-1.5">
                        <pre className="p-2 rounded bg-slate-900 text-slate-100 font-mono text-[11px] overflow-auto">
                          {m.suggestedSql}
                        </pre>
                        <button
                          type="button"
                          onClick={() => onOpenInWorksheet(m.suggestedSql!, "agent_sql.sql")}
                          className="px-2.5 py-1 rounded bg-white border border-slate-200 text-slate-700 hover:bg-slate-50 text-[11px] inline-flex items-center gap-1"
                        >
                          <Play size={11} /> Ejecutar en Worksheets
                        </button>
                      </div>
                    )}
                  </div>
                </div>
              ))}
            </div>
            <form onSubmit={handleSendSim} className="p-3 border-t border-slate-200 flex gap-2">
              <input
                type="text"
                value={chatInput}
                onChange={(e) => setChatInput(e.target.value)}
                placeholder="Ej. ¿Cuántos registros totales hay?"
                className="flex-1 px-3 py-1.5 border border-slate-200 rounded-md text-xs"
              />
              <button
                type="submit"
                className="px-3.5 py-1.5 rounded-md bg-brand hover:bg-brand-hover text-white text-xs font-medium inline-flex items-center gap-1"
              >
                <Send size={13} /> Probar
              </button>
            </form>
          </div>
        </div>
      </div>

      {modalOpen && (
        <div
          className="fixed inset-0 bg-slate-900/40 grid place-items-center z-50"
          onClick={() => setModalOpen(false)}
        >
          <form
            onSubmit={handleCreate}
            onClick={(e) => e.stopPropagation()}
            className="bg-white rounded-xl border border-slate-200 shadow-xl w-[520px] max-w-[94vw] p-5 space-y-4"
          >
            <div className="flex items-center justify-between">
              <h3 className="text-base font-semibold text-slate-900">Nuevo Agente IA (Preview)</h3>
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
                <label className="block text-xs font-medium text-slate-700 mb-1">Nombre</label>
                <input
                  type="text"
                  required
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  placeholder="Ej. Agente Inventario SAP"
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
                />
              </div>
              <div>
                <label className="block text-xs font-medium text-slate-700 mb-1">Modelo LLM</label>
                <select
                  value={model}
                  onChange={(e) => setModel(e.target.value)}
                  className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm bg-white"
                >
                  <option value="Gemini / Qwen (por conectar)">Gemini API (futuro)</option>
                  <option value="OpenAI GPT (futuro)">OpenAI API (futuro)</option>
                  <option value="Ollama Qwen local (futuro)">Ollama / Qwen local (futuro)</option>
                </select>
              </div>
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">Descripción</label>
              <input
                type="text"
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Qué problema resuelve este agente"
                className="w-full px-3 py-1.5 border border-slate-200 rounded-md text-sm"
              />
            </div>
            <div>
              <label className="block text-xs font-medium text-slate-700 mb-1">System Prompt</label>
              <textarea
                rows={3}
                value={systemPrompt}
                onChange={(e) => setSystemPrompt(e.target.value)}
                className="w-full px-3 py-2 border border-slate-200 rounded-md text-xs"
              />
            </div>
            <div>
              <div className="text-xs font-medium text-slate-700 mb-1">Herramientas (MCP Tools)</div>
              <div className="flex flex-wrap gap-1.5">
                {tools.map((t) => (
                  <button
                    key={t.id}
                    type="button"
                    onClick={() => togglePickTool(t.name)}
                    className={`px-2 py-1 rounded text-[11px] font-mono border ${
                      pickedTools.includes(t.name)
                        ? "bg-brand-soft border-brand text-brand"
                        : "border-slate-200 text-slate-600"
                    }`}
                  >
                    {t.name}
                  </button>
                ))}
              </div>
            </div>
            {realTables.length > 0 && (
              <div>
                <div className="text-xs font-medium text-slate-700 mb-1">Tablas conectadas (API)</div>
                <div className="flex flex-wrap gap-1.5">
                  {realTables.map((t) => (
                    <button
                      key={t}
                      type="button"
                      onClick={() => togglePickTable(t)}
                      className={`px-2 py-1 rounded text-[11px] font-mono border ${
                        pickedTables.includes(t)
                          ? "bg-emerald-50 border-emerald-300 text-emerald-700"
                          : "border-slate-200 text-slate-600"
                      }`}
                    >
                      {t}
                    </button>
                  ))}
                </div>
              </div>
            )}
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
                Guardar agente
              </button>
            </div>
          </form>
        </div>
      )}
    </div>
  );
}
