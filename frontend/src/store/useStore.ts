import { create } from "zustand";

export interface ServerEndpoint {
  cidr: string;
  provider: string;
  region: string;
}

export interface RegionInfo {
  code: string;
  provider: string;
  count: number;
}

export interface ActiveConnection {
  remote_ip: string;
  remote_port: number;
  local_port: number;
  provider: string | null;
  region: string | null;
}

interface AppStore {
  endpoints: ServerEndpoint[];
  regions: RegionInfo[];
  selectedRegions: string[];
  firewallActive: boolean;
  monitoring: boolean;
  connections: ActiveConnection[];
  loading: boolean;
  error: string | null;

  setEndpoints: (eps: ServerEndpoint[]) => void;
  setRegions: (rs: RegionInfo[]) => void;
  setSelectedRegions: (rs: string[]) => void;
  setFirewallActive: (a: boolean) => void;
  setMonitoring: (m: boolean) => void;
  setConnections: (c: ActiveConnection[]) => void;
  setLoading: (l: boolean) => void;
  setError: (e: string | null) => void;
}

export const useStore = create<AppStore>((set) => ({
  endpoints: [],
  regions: [],
  selectedRegions: [],
  firewallActive: false,
  monitoring: false,
  connections: [],
  loading: false,
  error: null,

  setEndpoints: (endpoints) => set({ endpoints }),
  setRegions: (regions) => set({ regions }),
  setSelectedRegions: (selectedRegions) => set({ selectedRegions }),
  setFirewallActive: (firewallActive) => set({ firewallActive }),
  setMonitoring: (monitoring) => set({ monitoring }),
  setConnections: (connections) => set({ connections }),
  setLoading: (loading) => set({ loading }),
  setError: (error) => set({ error }),
}));
