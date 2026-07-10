import { useState, useEffect } from "react";
import { useTranslation } from "react-i18next";
import { useStore } from "../store/useStore";
import { invoke } from "@tauri-apps/api/core";
import { Shield, ShieldOff, Loader } from "lucide-react";

export default function FirewallControl() {
  const { t } = useTranslation();
  const {
    selectedRegions,
    firewallActive,
    setFirewallActive,
    setError,
  } = useStore();
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    invoke("get_firewall_status")
      .then((active) => setFirewallActive(Boolean(active)))
      .catch(() => {});
  }, []);

  const handleApply = async () => {
    if (selectedRegions.length === 0) {
      setError(t("firewall.no_regions"));
      return;
    }
    setBusy(true);
    try {
      await invoke("apply_firewall_rules", { selectedRegions });
      setFirewallActive(true);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  const handleClear = async () => {
    setBusy(true);
    try {
      await invoke("clear_firewall_rules");
      setFirewallActive(false);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div
      style={{
        background: "var(--surface)",
        border: "1px solid var(--border)",
        borderRadius: 12,
        padding: 16,
      }}
    >
      <h2 style={{ fontSize: 16, fontWeight: 600, marginBottom: 12 }}>
        {t("firewall.title")}
      </h2>

      <div
        style={{
          display: "flex",
          alignItems: "center",
          gap: 12,
          marginBottom: 12,
        }}
      >
        {firewallActive ? (
          <Shield size={20} color="var(--green)" />
        ) : (
          <ShieldOff size={20} color="var(--text-muted)" />
        )}
        <span style={{ fontSize: 14 }}>
          {firewallActive ? t("firewall.active") : t("firewall.inactive")}
        </span>
      </div>

      <div style={{ display: "flex", gap: 8 }}>
        <button
          onClick={handleApply}
          disabled={busy || selectedRegions.length === 0}
          style={{
            flex: 1,
            padding: "10px 16px",
            borderRadius: 8,
            fontSize: 14,
            background:
              selectedRegions.length === 0
                ? "var(--surface-hover)"
                : "var(--accent)",
            color: selectedRegions.length === 0 ? "var(--text-muted)" : "#fff",
            opacity: busy ? 0.6 : 1,
          }}
        >
          {busy ? <Loader size={16} /> : t("firewall.apply")}
        </button>
        <button
          onClick={handleClear}
          disabled={busy}
          style={{
            padding: "10px 16px",
            borderRadius: 8,
            fontSize: 14,
            background: "var(--surface-hover)",
            color: "var(--text)",
            opacity: busy ? 0.6 : 1,
          }}
        >
          {t("firewall.clear")}
        </button>
      </div>
    </div>
  );
}
