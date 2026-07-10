import { useTranslation } from "react-i18next";
import { useStore } from "../store/useStore";
import { Globe } from "lucide-react";

interface Props {
  onFetch: () => void;
}

export default function RegionSelector({ onFetch }: Props) {
  const { t } = useTranslation();
  const { regions, selectedRegions, setSelectedRegions, loading } = useStore();

  const toggleRegion = (code: string) => {
    setSelectedRegions(
      selectedRegions.includes(code)
        ? selectedRegions.filter((r) => r !== code)
        : [...selectedRegions, code]
    );
  };

  const grouped = regions.reduce<Record<string, typeof regions>>((acc, r) => {
    (acc[r.provider] ??= []).push(r);
    return acc;
  }, {});

  return (
    <div
      style={{
        background: "var(--surface)",
        border: "1px solid var(--border)",
        borderRadius: 12,
        padding: 16,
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
          <Globe size={16} style={{ marginRight: 8, verticalAlign: "middle" }} />
          {t("region.title")}
        </h2>
        <button
          onClick={onFetch}
          disabled={loading}
          style={{
            background: "var(--accent)",
            color: "#fff",
            padding: "8px 16px",
            borderRadius: 8,
            fontSize: 13,
            opacity: loading ? 0.6 : 1,
          }}
        >
          {loading ? t("region.fetching") : t("region.fetch")}
        </button>
      </div>

      {regions.length === 0 ? (
        <p style={{ color: "var(--text-muted)", fontSize: 13 }}>
          {t("region.no_data")}
        </p>
      ) : (
        <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
          {Object.entries(grouped).map(([provider, rs]) => (
            <div key={provider}>
              <p
                style={{
                  fontSize: 11,
                  color: "var(--text-muted)",
                  textTransform: "uppercase",
                  letterSpacing: "0.05em",
                  marginBottom: 4,
                }}
              >
                {provider}
              </p>
              <div style={{ display: "flex", flexWrap: "wrap", gap: 4 }}>
                {rs.map((r) => {
                  const selected = selectedRegions.includes(r.code);
                  return (
                    <button
                      key={`${r.provider}-${r.code}`}
                      onClick={() => toggleRegion(r.code)}
                      style={{
                        padding: "4px 10px",
                        borderRadius: 6,
                        fontSize: 12,
                        background: selected ? "var(--accent)" : "var(--surface-hover)",
                        color: selected ? "#fff" : "var(--text-muted)",
                        border: selected ? "1px solid var(--accent)" : "1px solid var(--border)",
                      }}
                    >
                      {r.code}
                    </button>
                  );
                })}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
