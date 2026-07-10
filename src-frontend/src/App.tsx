import { useState, useEffect, useCallback } from "react";
import { ShieldCheck, ShieldX, RefreshCw, Loader2 } from "lucide-react";
import { RegionCard } from "./components/RegionCard";
import { StatusBar } from "./components/StatusBar";
import { LogPanel } from "./components/LogPanel";
import { cn } from "./lib/utils";
import {
  getRegions,
  applyRegionLock,
  clearRegionLock,
  getStatus,
  pingRegions,
} from "./api";
import type { ConnectionLogEntry } from "./types";

function App() {
  const [regions, setRegions] = useState<string[]>([]);
  const [pingResults, setPingResults] = useState<Map<string, number>>(
    new Map(),
  );
  const [pingingRegions, setPingingRegions] = useState<Set<string>>(new Set());
  const [selectedRegion, setSelectedRegion] = useState<string | null>(null);
  const [firewallActive, setFirewallActive] = useState(false);
  const [activeRegion, setActiveRegion] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [applying, setApplying] = useState(false);
  const [logs, setLogs] = useState<ConnectionLogEntry[]>([]);

  const addLog = useCallback(
    (message: string, type: ConnectionLogEntry["type"] = "info") => {
      const now = new Date();
      const timestamp = `${now.getHours().toString().padStart(2, "0")}:${now.getMinutes().toString().padStart(2, "0")}:${now.getSeconds().toString().padStart(2, "0")}`;
      setLogs((prev) => [...prev.slice(-99), { timestamp, message, type }]);
    },
    [],
  );

  const loadData = useCallback(async () => {
    try {
      const [regionList, active] = await Promise.all([
        getRegions(),
        getStatus(),
      ]);
      setRegions(regionList);
      setFirewallActive(active);
      if (active) {
        addLog("Firewall active", "success");
      }
    } catch (e) {
      addLog(`Failed to load: ${e}`, "error");
    } finally {
      setLoading(false);
    }
  }, [addLog]);

  useEffect(() => {
    loadData();
  }, [loadData]);

  const handlePing = useCallback(
    async (code: string) => {
      setPingingRegions((prev) => new Set(prev).add(code));
      addLog(`Pinging ${code}...`, "info");
      try {
        const results = await pingRegions([code]);
        if (results.length > 0) {
          const [, rtt] = results[0];
          setPingResults((prev) => new Map(prev).set(code, rtt));
          addLog(`${code}: ${rtt.toFixed(0)}ms`, "success");
        } else {
          addLog(`${code}: unreachable`, "warning");
        }
      } catch (e) {
        addLog(`Ping ${code}: ${e}`, "error");
      } finally {
        setPingingRegions((prev) => {
          const next = new Set(prev);
          next.delete(code);
          return next;
        });
      }
    },
    [addLog],
  );

  const handlePingAll = useCallback(async () => {
    const batch = regions.filter((r) => !pingResults.has(r));
    if (batch.length === 0) {
      addLog("All regions already pinged", "info");
      return;
    }
    addLog(`Pinging ${batch.length} regions...`, "info");
    try {
      const results = await pingRegions(batch);
      const updated = new Map(pingResults);
      for (const [code, rtt] of results) {
        updated.set(code, rtt);
      }
      setPingResults(updated);
      addLog(`Pinged ${results.length} regions`, "success");
    } catch (e) {
      addLog(`Ping all: ${e}`, "error");
    }
  }, [regions, pingResults, addLog]);

  const handleApply = useCallback(async () => {
    if (!selectedRegion) return;
    setApplying(true);
    addLog(`Applying lock to ${selectedRegion}...`, "info");
    try {
      await applyRegionLock(selectedRegion);
      setFirewallActive(true);
      setActiveRegion(selectedRegion);
      addLog(`Locked to ${selectedRegion}`, "success");
    } catch (e) {
      addLog(`Apply failed: ${e}`, "error");
    } finally {
      setApplying(false);
    }
  }, [selectedRegion, addLog]);

  const handleClear = useCallback(async () => {
    setApplying(true);
    addLog("Clearing firewall rules...", "info");
    try {
      await clearRegionLock();
      setFirewallActive(false);
      setActiveRegion(null);
      addLog("Rules cleared", "success");
    } catch (e) {
      addLog(`Clear failed: ${e}`, "error");
    } finally {
      setApplying(false);
    }
  }, [addLog]);

  if (loading) {
    return (
      <div className="h-screen flex items-center justify-center bg-slate-900">
        <Loader2 className="w-6 h-6 text-blue-400 animate-spin" />
      </div>
    );
  }

  return (
    <div className="h-screen bg-slate-900 flex flex-col">
      <header className="shrink-0 border-b border-slate-800 px-6 py-3 flex items-center justify-between">
        <div className="flex items-center gap-3">
          <ShieldCheck className="w-5 h-5 text-blue-400" />
          <h1 className="text-sm font-semibold text-slate-200">
            Fortnite Region Lock
          </h1>
        </div>
        <StatusBar active={firewallActive} region={activeRegion} />
      </header>

      <div className="flex-1 flex gap-4 p-4 min-h-0">
        <div className="flex-1 flex flex-col gap-3 min-w-0">
          <div className="flex items-center justify-between shrink-0">
            <h2 className="text-xs font-medium text-slate-400 uppercase tracking-wider">
              Regions ({regions.length})
            </h2>
            <button
              onClick={handlePingAll}
              className="flex items-center gap-1.5 text-xs text-slate-400 hover:text-slate-200 transition-colors"
            >
              <RefreshCw className="w-3 h-3" />
              Ping All
            </button>
          </div>

          <div className="flex-1 overflow-y-auto space-y-1.5 pr-1">
            {regions.map((code) => (
              <RegionCard
                key={code}
                code={code}
                pingMs={pingResults.get(code) ?? null}
                isPinging={pingingRegions.has(code)}
                isSelected={selectedRegion === code}
                isActive={activeRegion === code && firewallActive}
                onSelect={setSelectedRegion}
                onPing={handlePing}
              />
            ))}
          </div>
        </div>

        <div className="w-72 shrink-0 flex flex-col gap-3">
          <div className="bg-slate-800/50 border border-slate-700/50 rounded-lg p-4 space-y-3">
            <h3 className="text-xs font-medium text-slate-400 uppercase tracking-wider">
              Actions
            </h3>

            <button
              onClick={handleApply}
              disabled={!selectedRegion || applying}
              className={cn(
                "w-full flex items-center justify-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-all",
                selectedRegion && !applying
                  ? "bg-blue-600 text-white hover:bg-blue-500 active:bg-blue-700"
                  : "bg-slate-800 text-slate-500 cursor-not-allowed",
              )}
            >
              {applying ? (
                <Loader2 className="w-4 h-4 animate-spin" />
              ) : (
                <ShieldCheck className="w-4 h-4" />
              )}
              {applying ? "Applying..." : "Lock Region"}
            </button>

            <button
              onClick={handleClear}
              disabled={!firewallActive || applying}
              className={cn(
                "w-full flex items-center justify-center gap-2 px-4 py-2 rounded-lg text-sm font-medium transition-all",
                firewallActive && !applying
                  ? "bg-red-600 text-white hover:bg-red-500 active:bg-red-700"
                  : "bg-slate-800 text-slate-500 cursor-not-allowed",
              )}
            >
              <ShieldX className="w-4 h-4" />
              Clear Lock
            </button>
          </div>

          <div className="flex-1 flex flex-col gap-2">
            <h3 className="text-xs font-medium text-slate-400 uppercase tracking-wider">
              Event Log
            </h3>
            <LogPanel entries={logs} />
          </div>
        </div>
      </div>
    </div>
  );
}

export default App;
