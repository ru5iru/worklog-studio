import { describe, expect, test } from "bun:test";
import { parseBootstrapInfo, parseDiagnosticProbeResult } from "../src/contracts";

const valid = { schemaVersion: 1, kind: "starter", appVersion: "0.0.0", businessLogicRuntime: "rust" };
const validProbe = { schemaVersion: 1, probeId: "jwd-002-ok", windowLabel: "main", boundary: "rust-validated" };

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
