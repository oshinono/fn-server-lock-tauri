import { useTranslation } from "react-i18next";
import { useStore } from "../store/useStore";
import { invoke } from "@tauri-apps/api/core";
import { Activity, Play, Square } from "lucide-react";

export default function ConnectionMonitor() {
  const { t } = useTranslation();
  const { connections, monitoring, setMonitoring, setError } = useStore();

  const handleStart = async () => {
    try {
      await invoke("start_monitoring");
      setMonitoring(true);
    } catch (e) {
      setError(String(e));
    }
  };

  const handleStop = async () => {
    try {
      await invoke("stop_monitoring");
      setMonitoring(false);
    } catch (e) {
      setError(String(e));
    }
  };

  return (
    <div
      style={{
        background: "var(--surface)",
        border: "1px solid var(--border)",
        borderRadius: 12,
        padding: 16,
        display: "flex",
        flexDirection: "column",
      }}
    >
      <div
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          marginBottom: 12,
        }}
      >
        <h2 style={{ fontSize: 16, fontWeight: 600 }}>
          <Activity size={16} style={{ marginRight: 8, verticalAlign: "middle" }} />
          {t("monitor.title")}
        </h2>
        <button
          onClick={monitoring ? handleStop : handleStart}
          style={{
            padding: "8px 14px",
            borderRadius: 8,
            fontSize: 13,
            background: monitoring ? "var(--red)" : "var(--accent)",
            color: "#fff",
          }}
        >
          {monitoring ? (
            <><Square size={14} style={{ marginRight: 4 }} />{t("monitor.stop")}</>
          ) : (
            <><Play size={14} style={{ marginRight: 4 }} />{t("monitor.start")}</>
          )}
        </button>
      </div>

      <div style={{ flex: 1, overflow: "auto" }}>
        {connections.length === 0 ? (
          <p style={{ color: "var(--text-muted)", fontSize: 13 }}>
            {t("monitor.no_connections")}
          </p>
        ) : (
          <table style={{ width: "100%", fontSize: 12, borderCollapse: "collapse" }}>
            <thead>
              <tr style={{ color: "var(--text-muted)", borderBottom: "1px solid var(--border)" }}>
                <th style={{ textAlign: "left", padding: "6px 8px" }}>{t("monitor.ip")}</th>
                <th style={{ textAlign: "left", padding: "6px 8px" }}>{t("monitor.port")}</th>
                <th style={{ textAlign: "left", padding: "6px 8px" }}>{t("monitor.provider")}</th>
                <th style={{ textAlign: "left", padding: "6px 8px" }}>{t("monitor.region")}</th>
              </tr>
            </thead>
            <tbody>
              {connections.map((c, i) => (
                <tr
                  key={i}
                  style={{ borderBottom: "1px solid var(--border)" }}
                >
                  <td style={{ padding: "6px 8px", fontFamily: "monospace" }}>
                    {c.remote_ip}
                  </td>
                  <td style={{ padding: "6px 8px" }}>{c.local_port}</td>
                  <td style={{ padding: "6px 8px" }}>
                    <span
                      style={{
                        background: c.provider ? "var(--surface-hover)" : "transparent",
                        padding: "2px 6px",
                        borderRadius: 4,
                        fontSize: 11,
                      }}
                    >
                      {c.provider || "-"}
                    </span>
                  </td>
                  <td style={{ padding: "6px 8px" }}>{c.region || "-"}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
}
