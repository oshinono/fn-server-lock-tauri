import { Shield, ShieldOff } from "lucide-react";
import { cn } from "../lib/utils";

interface StatusBarProps {
  active: boolean;
  region: string | null;
}

export function StatusBar({ active, region }: StatusBarProps) {
  return (
    <div
      className={cn(
        "flex items-center gap-2 px-3 py-1.5 rounded-md text-xs font-medium",
        active
          ? "bg-green-950/40 text-green-400 border border-green-800/40"
          : "bg-slate-800/40 text-slate-400 border border-slate-700/40",
      )}
    >
      {active ? (
        <Shield className="w-3.5 h-3.5" />
      ) : (
        <ShieldOff className="w-3.5 h-3.5" />
      )}
      <span>
        {active
          ? region
            ? `Locked to ${region}`
            : "Active"
          : "Inactive"}
      </span>
    </div>
  );
}
