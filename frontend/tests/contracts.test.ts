import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import {
  parseBootstrapInfo,
  parseCredentialProbeResult,
  parseDiagnosticProbeResult,
  parseSequenceSnapshot,
} from "../src/contracts";

const valid = { schemaVersion: 1, kind: "starter", appVersion: "0.0.0", businessLogicRuntime: "rust" };
const validProbe = { schemaVersion: 1, probeId: "jwd-002-ok", windowLabel: "main", boundary: "rust-validated" };
const validCred = {
  schemaVersion: 1,
  targetScope: "worklog-studio.dev.jwd003.desktop-probe/synthetic-desktop-user",
  created: true,
  readMatched: true,
  replaced: true,
  replacedReadMatched: true,
  deleted: true,
  confirmedAbsent: true,
  unavailableStoreError: "Credential store unavailable: OS credential store is locked or unavailable; no plaintext was persisted.",
};
const validSeq = {
  schemaVersion: 1,
  sequence: 2,
  lastUpdatedBy: "diagnostic-child",
  childOpenCount: 1,
  childCloseCount: 0,
  childIsOpen: true,
};

describe("native bootstrap trust boundary", () => {
  test("accepts the current non-secret native contract", () => {
    expect(parseBootstrapInfo(valid)).toEqual(valid);
  });
  test("rejects missing native fields", () => {
    expect(() => parseBootstrapInfo({ kind: "starter" })).toThrow();
  });
  test("rejects unexpected account or credential fields", () => {
    expect(() => parseBootstrapInfo({ ...valid, apiToken: "synthetic-only" })).toThrow();
  });
  test("rejects incompatible schema versions", () => {
    expect(() => parseBootstrapInfo({ ...valid, schemaVersion: 2 })).toThrow();
  });
  test("rejects a frontend business-runtime marker", () => {
    expect(() => parseBootstrapInfo({ ...valid, businessLogicRuntime: "javascript" })).toThrow();
  });
  test("rejects non-object transport data", () => {
    for (const value of [null, undefined, [], "starter", 1]) {
      expect(() => parseBootstrapInfo(value)).toThrow();
    }
  });
  test("rejects markup in the version field", () => {
    expect(() => parseBootstrapInfo({ ...valid, appVersion: "<img src=x>" })).toThrow();
  });
});

describe("diagnostic IPC probe trust boundary", () => {
  test("accepts a validated main-window diagnostic probe response", () => {
    expect(parseDiagnosticProbeResult(validProbe)).toEqual(validProbe);
  });
  test("rejects unexpected extra fields on probe response", () => {
    expect(() => parseDiagnosticProbeResult({ ...validProbe, extra: "denied" })).toThrow();
  });
  test("rejects unauthorized window labels on probe response", () => {
    expect(() => parseDiagnosticProbeResult({ ...validProbe, windowLabel: "floating" })).toThrow();
  });
  test("rejects markup or oversized probe IDs", () => {
    expect(() => parseDiagnosticProbeResult({ ...validProbe, probeId: "<svg>" })).toThrow();
    expect(() => parseDiagnosticProbeResult({ ...validProbe, probeId: "a".repeat(33) })).toThrow();
  });
});

describe("developer credential diagnostic trust boundary", () => {
  test("accepts sanitized credential round-trip metadata", () => {
    expect(parseCredentialProbeResult(validCred)).toEqual(validCred);
  });
  test("rejects secret fields returned in credential DTO", () => {
    expect(() => parseCredentialProbeResult({ ...validCred, secret: "denied" })).toThrow();
  });
  test("rejects non-diagnostic target scopes", () => {
    expect(() => parseCredentialProbeResult({ ...validCred, targetScope: "worklog-studio.prod/jira" })).toThrow();
  });
  test("rejects leaked synthetic secret text inside error message", () => {
    expect(() => parseCredentialProbeResult({
      ...validCred,
      unavailableStoreError: "failed with wls-synthetic-v1-ephemeral",
    })).toThrow();
  });
});

describe("secondary-window sequence and capability boundary (JWD-004)", () => {
  test("accepts a valid Rust-owned sequence snapshot", () => {
    expect(parseSequenceSnapshot(validSeq)).toEqual(validSeq);
  });
  test("rejects negative sequence or untrusted actor labels", () => {
    expect(() => parseSequenceSnapshot({ ...validSeq, sequence: -1 })).toThrow();
    expect(() => parseSequenceSnapshot({ ...validSeq, lastUpdatedBy: "unknown" })).toThrow();
  });
  test("child window capability explicitly excludes credential and window-management mutations", () => {
    const capPath = resolve(import.meta.dir, "../../src-tauri/capabilities/diagnostic-child.json");
    const cap = JSON.parse(readFileSync(capPath, "utf8")) as { windows: string[]; permissions: string[] };
    expect(cap.windows).toEqual(["diagnostic-child"]);
    expect(cap.permissions).not.toContain("allow-dev-credential-roundtrip-probe");
    expect(cap.permissions).not.toContain("allow-open-diagnostic-child-window");
    expect(cap.permissions).not.toContain("allow-bootstrap-info");
  });

  test("floating-timer capability excludes credentials, Jira writes, discard, and window management (JWD-018)", () => {
    const capPath = resolve(import.meta.dir, "../../src-tauri/capabilities/floating-timer.json");
    const cap = JSON.parse(readFileSync(capPath, "utf8")) as { windows: string[]; permissions: string[] };
    expect(cap.windows).toEqual(["floating-timer"]);
    expect(cap.permissions).toContain("allow-timer-get-state");
    expect(cap.permissions).toContain("allow-timer-pause");
    expect(cap.permissions).toContain("allow-timer-resume");
    expect(cap.permissions).not.toContain("allow-jira-publish-draft");
    expect(cap.permissions).not.toContain("allow-jira-connect-account");
    expect(cap.permissions).not.toContain("allow-timer-discard");
    expect(cap.permissions).not.toContain("allow-dev-credential-roundtrip-probe");
  });
});
