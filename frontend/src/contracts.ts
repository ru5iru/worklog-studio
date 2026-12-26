/** Bootstrap and diagnostic IPC transport contracts only. Product rules are implemented in Rust. */
export interface BootstrapInfo {
  schemaVersion: 1;
  kind: "starter";
  appVersion: string;
  businessLogicRuntime: "rust";
}

export interface DiagnosticProbeResult {
  schemaVersion: 1;
  probeId: string;
  windowLabel: "main";
  boundary: "rust-validated";
}

export interface CredentialProbeResult {
  schemaVersion: 1;
  targetScope: string;
  created: boolean;
  readMatched: boolean;
  replaced: boolean;
  replacedReadMatched: boolean;
  deleted: boolean;
  confirmedAbsent: boolean;
  unavailableStoreError: string;
}

export interface SequenceSnapshot {
  schemaVersion: 1;
  sequence: number;
  lastUpdatedBy: "rust-init" | "main" | "diagnostic-child";
  childOpenCount: number;
  childCloseCount: number;
  childIsOpen: boolean;
}

export interface InstanceOwnershipStatus {
  schemaVersion: 1;
  pid: number;
  scope: string;
  isPrimary: boolean;
  duplicateLaunchCount: number;
  locked: boolean;
  lastFocusPreservedLock: boolean;
  mainWindowVisible: boolean;
}

export interface StorageDiagnostics {
  schemaVersion: 1;
  initialized: boolean;
  dbSchemaVersion: number;
  expectedSchemaVersion: number;
  migrationsApplied: number;
  foreignKeysEnabled: boolean;
  journalMode: string;
  tableCount: number;
  hasPublishedHistoryTable: boolean;
  recoveryGuidance: string | null;
}

export function parseBootstrapInfo(value: unknown): BootstrapInfo {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid native bootstrap response.");
  }
  const item = value as Record<string, unknown>;
  const expected = ["schemaVersion", "kind", "appVersion", "businessLogicRuntime"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1 || item.kind !== "starter"
      || item.businessLogicRuntime !== "rust"
      || typeof item.appVersion !== "string" || !/^\d+\.\d+\.\d+$/.test(item.appVersion)) {
    throw new Error("Unsupported native bootstrap contract.");
  }
  return item as unknown as BootstrapInfo;
}

export function parseDiagnosticProbeResult(value: unknown): DiagnosticProbeResult {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid diagnostic probe response.");
  }
  const item = value as Record<string, unknown>;
  const expected = ["schemaVersion", "probeId", "windowLabel", "boundary"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1 || item.windowLabel !== "main"
      || item.boundary !== "rust-validated"
      || typeof item.probeId !== "string" || !/^[A-Za-z0-9_-]{1,32}$/.test(item.probeId)) {
    throw new Error("Unsupported diagnostic probe contract.");
  }
  return item as unknown as DiagnosticProbeResult;
}

export function parseCredentialProbeResult(value: unknown): CredentialProbeResult {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid credential diagnostic response.");
  }
  const item = value as Record<string, unknown>;
  const expected = [
    "schemaVersion",
    "targetScope",
    "created",
    "readMatched",
    "replaced",
    "replacedReadMatched",
    "deleted",
    "confirmedAbsent",
    "unavailableStoreError",
  ];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1
      || typeof item.targetScope !== "string" || !item.targetScope.startsWith("worklog-studio.dev.jwd003.")
      || typeof item.created !== "boolean" || typeof item.readMatched !== "boolean"
      || typeof item.replaced !== "boolean" || typeof item.replacedReadMatched !== "boolean"
      || typeof item.deleted !== "boolean" || typeof item.confirmedAbsent !== "boolean"
      || typeof item.unavailableStoreError !== "string" || item.unavailableStoreError.length === 0
      || item.unavailableStoreError.includes("wls-synthetic-")) {
    throw new Error("Unsupported credential diagnostic contract.");
  }
  return item as unknown as CredentialProbeResult;
}

export function parseSequenceSnapshot(value: unknown): SequenceSnapshot {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid sequence snapshot response.");
  }
  const item = value as Record<string, unknown>;
  const expected = [
    "schemaVersion",
    "sequence",
    "lastUpdatedBy",
    "childOpenCount",
    "childCloseCount",
    "childIsOpen",
  ];
  const validActors = ["rust-init", "main", "diagnostic-child"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1
      || typeof item.sequence !== "number" || !Number.isInteger(item.sequence) || item.sequence < 0
      || typeof item.lastUpdatedBy !== "string" || !validActors.includes(item.lastUpdatedBy)
      || typeof item.childOpenCount !== "number" || !Number.isInteger(item.childOpenCount) || item.childOpenCount < 0
      || typeof item.childCloseCount !== "number" || !Number.isInteger(item.childCloseCount) || item.childCloseCount < 0
      || typeof item.childIsOpen !== "boolean") {
    throw new Error("Unsupported sequence snapshot contract.");
  }
  return item as unknown as SequenceSnapshot;
}

export function parseInstanceOwnershipStatus(value: unknown): InstanceOwnershipStatus {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid instance ownership response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.pid !== "number"
      || typeof item.scope !== "string" || typeof item.isPrimary !== "boolean"
      || typeof item.duplicateLaunchCount !== "number" || typeof item.locked !== "boolean"
      || typeof item.lastFocusPreservedLock !== "boolean"
      || typeof item.mainWindowVisible !== "boolean") {
    throw new Error("Unsupported instance ownership contract.");
  }
  return item as unknown as InstanceOwnershipStatus;
}

export function parseStorageDiagnostics(value: unknown): StorageDiagnostics {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid storage diagnostics response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.initialized !== "boolean"
      || typeof item.dbSchemaVersion !== "number" || typeof item.expectedSchemaVersion !== "number"
      || typeof item.migrationsApplied !== "number" || typeof item.foreignKeysEnabled !== "boolean"
      || typeof item.journalMode !== "string" || typeof item.tableCount !== "number"
      || typeof item.hasPublishedHistoryTable !== "boolean"
      || (item.recoveryGuidance !== null && typeof item.recoveryGuidance !== "string")) {
    throw new Error("Unsupported storage diagnostics contract.");
  }
  return item as unknown as StorageDiagnostics;
}
