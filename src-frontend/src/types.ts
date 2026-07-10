export interface PingResult {
  region: string;
  rtt_ms: number;
}

export interface AppStatus {
  firewallActive: boolean;
  selectedRegion: string | null;
}

export type ConnectionLogEntry = {
  timestamp: string;
  message: string;
  type: "info" | "success" | "error" | "warning";
};
