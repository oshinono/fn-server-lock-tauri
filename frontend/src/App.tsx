import { useEffect } from "react";
import { useStore } from "./store/useStore";
import RegionSelector from "./components/RegionSelector";
import FirewallControl from "./components/FirewallControl";
import ConnectionMonitor from "./components/ConnectionMonitor";
import Header from "./components/Header";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ActiveConnection } from "./store/useStore";

function App() {
  const {
    setRegions,
    setConnections,
    setLoading,
    setError,
    error,
  } = useStore();

  useEffect(() => {
    const unlisten = listen<ActiveConnection[]>("active-connections", (e) => {
      setConnections(e.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  const handleFetch = async () => {
    setLoading(true);
    setError(null);
    try {
      await invoke("fetch_ip_ranges");
      const regions = await invoke("fetch_available_regions");
      setRegions(regions as any);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  };

  return (
    <div style={{ display: "flex", flexDirection: "column", height: "100vh" }}>
      <Header />
      <main
        style={{
          flex: 1,
          padding: "24px",
          display: "grid",
          gridTemplateColumns: "1fr 1fr",
          gap: "16px",
          overflow: "auto",
        }}
      >
        <div style={{ display: "flex", flexDirection: "column", gap: "16px" }}>
          <RegionSelector onFetch={handleFetch} />
          <FirewallControl />
        </div>
        <ConnectionMonitor />
      </main>
      {error && (
        <div
          style={{
            position: "fixed",
            bottom: 16,
            right: 16,
            background: "var(--red)",
            color: "#fff",
            padding: "12px 16px",
            borderRadius: 8,
            fontSize: 14,
          }}
        >
          {error}
        </div>
      )}
    </div>
  );
}

export default App;
