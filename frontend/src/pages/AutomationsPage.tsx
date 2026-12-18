import {
  Bell,
  CalendarClock,
  CheckCircle2,
  Clock,
  LayoutDashboard,
  Plus,
  Trash2,
} from "lucide-react";
import { PageHeader } from "../components/PageHeader";
import { MockDataBanner } from "../components/MockDataBanner";
import { AUTOMATION_TEMPLATES } from "../data/tempData";
import type { AutomationRule } from "../types/api";

interface AutomationsPageProps {
  automations: AutomationRule[];
  showMockNotices: boolean;
  onAddFromTemplate: (tpl: Omit<AutomationRule, "id" | "enabled" | "lastRun">) => void;
  onToggleAutomation: (id: string) => void;
  onDeleteAutomation: (id: string) => void;
}

export function AutomationsPage({
  automations,
  showMockNotices,
  onAddFromTemplate,
  onToggleAutomation,
  onDeleteAutomation,
}: AutomationsPageProps) {
  const iconFor = (cat: AutomationRule["category"]) => {
    switch (cat) {
      case "Dashboard":
        return <LayoutDashboard size={16} />;
      case "Calidad":
        return <CheckCircle2 size={16} />;
      case "Rendimiento":
        return <Clock size={16} />;
      case "Alerta":
        return <Bell size={16} />;
    }
  };

  return (
    <div className="p-7 max-w-6xl space-y-6">
      <PageHeader
        title="Automations"
        description="Reglas automáticas de calidad de datos, rendimiento SQL y reportes diarios (inspirado en Snowflake Automations)."
        badge="local"
        badgeLabel="PREVIEW · LocalStorage (sin scheduler en backend)"
      />

      <MockDataBanner
        visible={showMockNotices}
        message="Estas automatizaciones se guardan solo como definición visual en localStorage. Para ejecutarlas por horario se requerirá un scheduler (APScheduler / cron / Airflow) en el backend."
      />

      <div className="space-y-3">
        <h3 className="text-sm font-semibold text-slate-800">
          Automatizaciones configuradas ({automations.length})
        </h3>
        {automations.length === 0 ? (
          <div className="border border-slate-200 rounded-lg bg-white p-10 text-center space-y-2">
            <CalendarClock size={26} className="text-slate-400 mx-auto" />
            <div className="text-sm font-medium text-slate-700">No automations yet</div>
            <p className="text-xs text-slate-500">Elige una plantilla debajo para comenzar.</p>
          </div>
        ) : (
          <div className="border border-slate-200 rounded-lg bg-white divide-y divide-slate-100">
            {automations.map((auto) => (
              <div key={auto.id} className="px-4 py-3 flex flex-wrap items-center justify-between gap-3">
                <div className="flex items-start gap-3 min-w-0">
                  <span className="w-8 h-8 rounded-lg bg-brand-soft text-brand grid place-items-center shrink-0">
                    {iconFor(auto.category)}
                  </span>
                  <div className="min-w-0">
                    <div className="text-sm font-medium text-slate-800">{auto.name}</div>
                    <div className="text-xs text-slate-500">{auto.description}</div>
                    <div className="text-[11px] text-slate-400 mt-0.5">
                      {auto.schedule} · Última ejecución: {auto.lastRun}
                    </div>
                  </div>
                </div>
                <div className="flex items-center gap-2 shrink-0">
                  <label className="inline-flex items-center gap-1.5 text-xs text-slate-600 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={auto.enabled}
                      onChange={() => onToggleAutomation(auto.id)}
                    />
                    {auto.enabled ? "Activa (demo)" : "Pausada"}
                  </label>
                  <button
                    type="button"
                    onClick={() => onDeleteAutomation(auto.id)}
                    className="p-1.5 rounded hover:bg-red-50 text-slate-400 hover:text-red-600"
                    title="Eliminar"
                  >
                    <Trash2 size={13} />
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <div className="space-y-3">
        <h3 className="text-sm font-semibold text-slate-800">Get Started (Plantillas)</h3>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-3.5">
          {AUTOMATION_TEMPLATES.map((tpl) => (
            <button
              key={tpl.name}
              type="button"
              onClick={() => onAddFromTemplate(tpl)}
              className="border border-slate-200 hover:border-brand/60 rounded-lg bg-white p-4 text-left flex items-start gap-3 transition-colors"
            >
              <span className="w-9 h-9 rounded-lg bg-brand-soft text-brand grid place-items-center shrink-0">
                {iconFor(tpl.category)}
              </span>
              <div className="min-w-0 flex-1">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-sm font-medium text-slate-800">{tpl.name}</span>
                  <Plus size={14} className="text-brand shrink-0" />
                </div>
                <p className="text-xs text-slate-500 mt-1">{tpl.description}</p>
                <div className="text-[11px] text-slate-400 mt-1.5">
                  {tpl.schedule} · {tpl.category}
                </div>
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
