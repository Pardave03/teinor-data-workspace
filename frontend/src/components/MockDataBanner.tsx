import { Info } from "lucide-react";

interface MockDataBannerProps {
  visible?: boolean;
  message: string;
}

export function MockDataBanner({ visible = true, message }: MockDataBannerProps) {
  if (!visible) return null;
  return (
    <div className="flex items-start gap-2.5 px-3.5 py-2.5 rounded-lg bg-amber-50 border border-amber-200 text-amber-900 text-xs">
      <Info size={15} className="shrink-0 mt-0.5 text-amber-600" />
      <span>{message}</span>
    </div>
  );
}
