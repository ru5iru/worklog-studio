import { invoke, isTauri } from "@tauri-apps/api/core";
import { parseBootstrapInfo, type BootstrapInfo } from "./contracts";

export function hasNativeRuntime(): boolean {
  return isTauri();
}

export async function readBootstrapInfo(): Promise<BootstrapInfo> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to check the native runtime.");
  }
  return parseBootstrapInfo(await invoke<unknown>("bootstrap_info"));
}
