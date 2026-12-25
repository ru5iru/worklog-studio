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
