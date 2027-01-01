import { describe, expect, test } from "bun:test";
import { Glob } from "bun";
import { parseClockNow } from "../src/contracts";

describe("start context (JWD-151)", () => {
  test("product sources carry no fixed calendar dates", async () => {
    const offenders: string[] = [];
    for await (const file of new Glob("**/*.{ts,tsx}").scan("frontend/src")) {
      const text = await Bun.file(`frontend/src/${file}`).text();
      if (/\b20\d\d-\d\d-\d\d\b|year:\s*20\d\d/.test(text)) offenders.push(file);
    }
    expect(offenders).toEqual([]);
  });

  test("clock contract is validated", () => {
    expect(parseClockNow({ schemaVersion: 1, ianaZone: "UTC", localIso: "x" }).ianaZone).toBe("UTC");
    expect(() => parseClockNow({ schemaVersion: 1 })).toThrow();
  });
});
