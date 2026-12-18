interface DataStatusBadgeProps {
  kind: "api" | "local" | "temporal" | "mixed";
  label?: string;
}

const STYLES: Record<DataStatusBadgeProps["kind"], string> = {
  api: "bg-emerald-50 text-emerald-700 border-emerald-200",
  local: "bg-amber-50 text-amber-800 border-amber-200",
  temporal: "bg-slate-100 text-slate-600 border-slate-200",
  mixed: "bg-blue-50 text-blue-700 border-blue-200",
};

const DEFAULT_LABELS: Record<DataStatusBadgeProps["kind"], string> = {
  api: "Conectado a API (SQLite)",
  local: "Temporal · LocalStorage (pendiente de API)",
  temporal: "Datos temporales (pendiente de endpoint)",
  mixed: "API real + datos temporales",
};

export function DataStatusBadge({ kind, label }: DataStatusBadgeProps) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11px] font-medium border whitespace-nowrap ${STYLES[kind]}`}
    >
      <span
        className={`w-1.5 h-1.5 rounded-full ${
          kind === "api"
            ? "bg-emerald-500"
            : kind === "local"
              ? "bg-amber-500"
              : kind === "mixed"
                ? "bg-blue-500"
                : "bg-slate-400"
        }`}
      />
      {label ?? DEFAULT_LABELS[kind]}
    </span>
  );
}
