import { cn } from "../lib/utils";

interface RegionCardProps {
  code: string;
  pingMs: number | null;
  isPinging: boolean;
  isSelected: boolean;
  isActive: boolean;
  onSelect: (code: string) => void;
  onPing: (code: string) => void;
}

export function RegionCard({
  code,
  pingMs,
  isPinging,
  isSelected,
  isActive,
  onSelect,
  onPing,
}: RegionCardProps) {
  return (
    <button
      onClick={() => onSelect(code)}
      className={cn(
        "w-full flex items-center gap-3 px-4 py-3 rounded-lg border text-left transition-all",
        isSelected
          ? "border-blue-500 bg-blue-950/40 ring-1 ring-blue-500/30"
          : "border-slate-700/50 bg-slate-800/30 hover:bg-slate-800/50 hover:border-slate-600",
      )}
    >
      <div
        className={cn(
          "w-2 h-2 rounded-full shrink-0",
          isActive ? "bg-green-500 shadow-sm shadow-green-500/50" : "bg-slate-600",
        )}
      />

      <span className="text-sm font-medium text-slate-200 flex-1">{code}</span>

      <div className="flex items-center gap-2">
        {pingMs !== null ? (
          <span
            className={cn(
              "text-xs tabular-nums",
              pingMs < 50
                ? "text-green-400"
                : pingMs < 120
                  ? "text-yellow-400"
                  : "text-red-400",
            )}
          >
            {pingMs.toFixed(0)}ms
          </span>
        ) : null}

        <button
          onClick={(e) => {
            e.stopPropagation();
            onPing(code);
          }}
          disabled={isPinging}
          className={cn(
            "p-1.5 rounded-md transition-colors",
            isPinging
              ? "text-slate-600 cursor-not-allowed"
              : "text-slate-400 hover:text-slate-200 hover:bg-slate-700",
          )}
          title={`Ping ${code}`}
        >
          {isPinging ? (
            <svg className="w-3.5 h-3.5 animate-spin" viewBox="0 0 16 16" fill="none">
              <circle cx="8" cy="8" r="6" stroke="currentColor" strokeWidth="2" strokeDasharray="28" strokeLinecap="round" />
            </svg>
          ) : (
            <svg className="w-3.5 h-3.5" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round">
              <path d="M3 13L10 3" />
              <path d="M6 13L13 3" />
              <path d="M13 8L3 8" />
            </svg>
          )}
        </button>
      </div>
    </button>
  );
}
