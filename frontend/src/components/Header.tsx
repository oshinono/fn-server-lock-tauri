import { useTranslation } from "react-i18next";

export default function Header() {
  const { t, i18n } = useTranslation();

  const toggleLang = () => {
    i18n.changeLanguage(i18n.language === "en" ? "ru" : "en");
  };

  return (
    <header
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        padding: "12px 24px",
        background: "var(--surface)",
        borderBottom: "1px solid var(--border)",
      }}
    >
      <div>
        <h1 style={{ fontSize: 20, fontWeight: 700 }}>{t("app.title")}</h1>
        <p style={{ fontSize: 12, color: "var(--text-muted)" }}>
          {t("app.subtitle")}
        </p>
      </div>
      <button
        onClick={toggleLang}
        style={{
          background: "var(--surface-hover)",
          color: "var(--text)",
          padding: "6px 12px",
          borderRadius: 6,
          fontSize: 13,
        }}
      >
        {t("lang.en")} / {t("lang.ru")}
      </button>
    </header>
  );
}
