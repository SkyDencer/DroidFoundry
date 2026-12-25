import { invoke } from "@tauri-apps/api/core";

// ── Tauri command wrappers -------------------------------------------------

export interface DeviceInfo {
  serial: string;
  device_type: string;
  state: string;
  android_version?: string;
  api_level?: number;
  avd_name?: string;
  current_package?: string;
  capabilities: string[];
}

export interface EnvStatus {
  sdk_found: boolean;
  adb_path?: string;
  platforms: string[];
}

export interface AvdInfo {
  name: string;
  device_profile?: string;
  hardware_profile?: string;
  abi?: string;
  api_level?: number;
  image_path?: string;
  state: string;
}

export interface JobSummary {
  id: string;
  job_type: string;
  state: string;
  progress: number;
  created_at: string;
}

export interface McpStatus {
  server: string;
  version: string;
  transport: string;
  core_running: boolean;
}

export interface DeviceResponse {
  devices: DeviceInfo[];
}

export const deviceList = (): Promise<DeviceResponse> =>
  invoke("device_list");

export const deviceInfo = (serial: string): Promise<DeviceInfo> =>
  invoke("device_info", { serial });

export const envStatus = (): Promise<EnvStatus> => invoke("env_status");

export const emulatorList = (): Promise<AvdInfo[]> => invoke("emulator_list");

export const emulatorStart = (
  avdName: string,
  headless?: boolean
): Promise<string> => invoke("emulator_start", { avdName, headless });

export const emulatorStop = (serial: string): Promise<void> =>
  invoke("emulator_stop", { serial });

export const jobList = (): Promise<JobSummary[]> => invoke("job_list");

export const mcpStatus = (): Promise<McpStatus> => invoke("mcp_status");
