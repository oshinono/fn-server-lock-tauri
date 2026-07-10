import { cn } from "../lib/utils";
import type { ConnectionLogEntry } from "../types";

interface LogPanelProps {
  entries: ConnectionLogEntry[];
}

export function LogPanel({ entries }: LogPanelProps) {
  return (
    <div className="bg-slate-900/60 border border-slate-700/50 rounded-lg h-32 overflow-y-auto">
      {entries.length === 0 ? (
        <div className="flex items-center justify-center h-full text-xs text-slate-500">
          No events yet
        </div>
      ) : (
        <div className="p-2 space-y-0.5">
          {entries.map((entry, i) => (
            <div key={i} className="flex gap-2 text-xs font-mono leading-5">
              <span className="text-slate-600 shrink-0 w-16">
                {entry.timestamp}
              </span>
              <span
                className={cn(
                  "shrink-0 w-4",
                  entry.type === "error" && "text-red-400",
                  entry.type === "success" && "text-green-400",
                  entry.type === "warning" && "text-yellow-400",
                  entry.type === "info" && "text-blue-400",
                )}
              >
                {entry.type === "error"
                  ? "✗"
                  : entry.type === "success"
                    ? "✓"
                    : entry.type === "warning"
                      ? "!"
                      : "i"}
              </span>
              <span className="text-slate-400">{entry.message}</span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
