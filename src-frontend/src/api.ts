import { invoke } from "@tauri-apps/api/core";

export async function getRegions(): Promise<string[]> {
  return invoke("get_regions");
}

export async function applyRegionLock(region: string): Promise<void> {
  return invoke("apply_region_lock", { region });
}

export async function clearRegionLock(): Promise<void> {
  return invoke("clear_region_lock");
}

export async function getStatus(): Promise<boolean> {
  return invoke("get_status");
}

export async function pingRegions(
  regions: string[],
): Promise<[string, number][]> {
  return invoke("ping_regions", { regions });
}
