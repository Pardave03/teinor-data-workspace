import type { ReactNode } from "react";
import { DataStatusBadge } from "./DataStatusBadge";

interface PageHeaderProps {
  title: string;
  description: string;
  badge?: "api" | "local" | "temporal" | "mixed";
  badgeLabel?: string;
  actions?: ReactNode;
}

export function PageHeader({
  title,
  description,
  badge,
  badgeLabel,
  actions,
}: PageHeaderProps) {
  return (
    <div className="flex flex-wrap items-start justify-between gap-3">
      <div className="space-y-1">
        <div className="flex flex-wrap items-center gap-2.5">
          <h2 className="text-xl font-semibold text-slate-900">{title}</h2>
          {badge && <DataStatusBadge kind={badge} label={badgeLabel} />}
        </div>
        <p className="text-xs text-slate-500">{description}</p>
      </div>
      {actions && <div className="flex items-center gap-2">{actions}</div>}
    </div>
  );
}
