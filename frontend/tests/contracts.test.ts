import { describe, expect, test } from "bun:test";
import {
  parseBootstrapInfo,
  parseCredentialProbeResult,
  parseDiagnosticProbeResult,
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
