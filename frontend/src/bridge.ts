import { invoke, isTauri } from "@tauri-apps/api/core";
import {
  parseBootstrapInfo,
  parseCredentialProbeResult,
  parseDiagnosticProbeResult,
  type BootstrapInfo,
  type CredentialProbeResult,
  type DiagnosticProbeResult,
} from "./contracts";

export function hasNativeRuntime(): boolean {
  return isTauri();
}

export async function readBootstrapInfo(): Promise<BootstrapInfo> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to check the native runtime.");
  }
  return parseBootstrapInfo(await invoke<unknown>("bootstrap_info"));
}

export async function runDiagnosticIpcProbe(probeId: string): Promise<DiagnosticProbeResult> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to run native IPC boundary checks.");
  }
  return parseDiagnosticProbeResult(
    await invoke<unknown>("diagnostic_ipc_probe", { payload: { probeId } }),
  );
}

export interface DeniedBoundaryChecks {
  validProbeId: string;
  unexpectedPayloadDenied: string;
  unauthorizedCommandDenied: string;
}

export async function verifyDeniedIpcBoundaries(): Promise<DeniedBoundaryChecks> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to verify native IPC denials.");
  }
  const valid = await runDiagnosticIpcProbe("jwd-002-ok");

  let unexpectedPayloadDenied = "";
  try {
    await invoke<unknown>("diagnostic_ipc_probe", {
      payload: { probeId: "jwd-002-bad", unexpectedField: "synthetic-only" },
    });
    throw new Error("Unexpected payload was not denied by Rust.");
  } catch (error: unknown) {
    unexpectedPayloadDenied = typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }

  let unauthorizedCommandDenied = "";
  try {
    await invoke<unknown>("denied_privileged_probe");
    throw new Error("Unauthorized command was not denied by Tauri ACL.");
  } catch (error: unknown) {
    unauthorizedCommandDenied = typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }

  return {
    validProbeId: valid.probeId,
    unexpectedPayloadDenied,
    unauthorizedCommandDenied,
  };
}

export async function runCredentialDiagnosticProbe(): Promise<CredentialProbeResult> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to run credential diagnostics.");
  }
  return parseCredentialProbeResult(await invoke<unknown>("dev_credential_roundtrip_probe"));
}
