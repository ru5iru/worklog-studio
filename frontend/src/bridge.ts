import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  parseBootstrapInfo,
  parseCredentialProbeResult,
  parseDiagnosticProbeResult,
  parseInstanceOwnershipStatus,
  parseSequenceSnapshot,
  parseStorageDiagnostics,
  type BootstrapInfo,
  type CredentialProbeResult,
  type DiagnosticProbeResult,
  type InstanceOwnershipStatus,
  type SequenceSnapshot,
  type StorageDiagnostics,
} from "./contracts";

export const DIAGNOSTIC_SEQUENCE_EVENT = "diagnostic://sequence-updated";
export const INSTANCE_FOCUS_EVENT = "worklog-instance-focused";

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

export async function readDiagnosticSequence(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to read Rust-owned sequence state.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("diagnostic_sequence_state"));
}

export async function incrementDiagnosticSequence(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to increment Rust-owned sequence state.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("diagnostic_sequence_increment"));
}

export async function openDiagnosticChildWindow(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to open the secondary window.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("open_diagnostic_child_window"));
}

export async function closeDiagnosticChildWindow(): Promise<boolean> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to close the secondary window.");
  }
  return Boolean(await invoke<unknown>("close_diagnostic_child_window"));
}

export async function subscribeDiagnosticSequence(
  onUpdate: (snapshot: SequenceSnapshot) => void,
): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) {
    return () => {};
  }
  return listen<unknown>(DIAGNOSTIC_SEQUENCE_EVENT, (event) => {
    onUpdate(parseSequenceSnapshot(event.payload));
  });
}

export async function verifyChildCredentialDenied(): Promise<string> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to verify child window denial.");
  }
  try {
    await invoke<unknown>("dev_credential_roundtrip_probe");
    throw new Error("Child window unexpectedly invoked credential diagnostic command.");
  } catch (error: unknown) {
    return typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }
}

export async function readInstanceOwnershipStatus(): Promise<InstanceOwnershipStatus> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to inspect single-instance ownership.");
  }
  return parseInstanceOwnershipStatus(await invoke<unknown>("instance_ownership_status"));
}

export async function setDiagnosticLockState(locked: boolean): Promise<InstanceOwnershipStatus> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to toggle diagnostic lock state.");
  }
  return parseInstanceOwnershipStatus(
    await invoke<unknown>("dev_set_diagnostic_lock_state", { payload: { locked } }),
  );
}

export async function hideMainWindowForDiagnostic(): Promise<boolean> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to hide the main window.");
  }
  return Boolean(await invoke<unknown>("dev_hide_main_window"));
}

export async function subscribeInstanceFocus(
  onFocus: (status: InstanceOwnershipStatus) => void,
): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) {
    return () => {};
  }
  return listen<unknown>(INSTANCE_FOCUS_EVENT, (event) => {
    onFocus(parseInstanceOwnershipStatus(event.payload));
  });
}

export async function readStorageDiagnostics(): Promise<StorageDiagnostics> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to inspect SQLite storage diagnostics.");
  }
  return parseStorageDiagnostics(await invoke<unknown>("storage_diagnostics"));
}
