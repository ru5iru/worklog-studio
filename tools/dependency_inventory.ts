/** Parse the real Bun JSONC lock with the pinned package manager, never eval. */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

export function inventory(root: string) {
  const lock = Bun.JSONC.parse(readFileSync(resolve(root, "bun.lock"), "utf8")) as any;
  const manifest = JSON.parse(readFileSync(resolve(root, "package.json"), "utf8"));
  if (lock.lockfileVersion !== 2 || !lock.packages || Object.keys(lock.workspaces ?? {}).join() !== "")
    throw new Error("Unsupported Bun lock/workspace format");
  for (const field of ["dependencies", "devDependencies", "optionalDependencies"]) {
    const sorted = (value: any) => JSON.stringify(Object.entries(value ?? {}).sort());
    if (sorted(manifest[field]) !== sorted(lock.workspaces[""][field])) throw new Error("Manifest/lock mismatch");
  }
  const packages = Object.entries(lock.packages).map(([key, value]: [string, any]) => {
    if (!Array.isArray(value) || typeof value[0] !== "string" || value[1] !== "" ||
        typeof value[3] !== "string" || !/^sha(256|512)-[A-Za-z0-9+/=]+$/.test(value[3]))
      throw new Error("Unsupported non-registry or unchecked Bun dependency");
    const at = value[0].lastIndexOf("@");
    const name = value[0].slice(0, at), version = value[0].slice(at + 1);
    if (!/^(?:@[a-z0-9._-]+\/)?[a-z0-9._-]+$/.test(name) ||
        !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/.test(version))
      throw new Error("Unsupported Bun package identity");
    return { name, version, key };
  });
  if (!packages.length || packages.length > 10000) throw new Error("Invalid package count");
  const direct = Object.assign({}, manifest.dependencies, manifest.devDependencies, manifest.optionalDependencies);
  for (const [name, version] of Object.entries(direct))
    if (!packages.some(p => p.key === name && p.version === version)) throw new Error("Direct dependency is not exactly locked");
  return { packages, direct: Object.keys(direct).length };
}

export function npmFindings(input: any) {
  if (!input.advisories || typeof input.advisories !== "object" || Array.isArray(input.advisories))
    throw new Error("Invalid npm advisory response");
  return Object.entries(input.advisories).flatMap(([name, entries]: [string, any]) => {
    if (!Array.isArray(entries) || !entries.length) throw new Error("Invalid npm advisory entries");
    return entries.flatMap((advisory: any) => {
      if (!advisory || typeof advisory.vulnerable_versions !== "string" || !Number.isSafeInteger(advisory.id))
        throw new Error("Invalid npm advisory identity/range");
      const matches = input.packages.filter((p: any) => p.name === name && Bun.semver.satisfies(p.version, advisory.vulnerable_versions));
      if (!matches.length) throw new Error("Advisory does not match audited graph or has unsupported range");
      return matches.map((p: any) => ({ ecosystem: "npm", package: name, version: p.version,
        advisory: /GHSA-[a-z0-9-]+/.exec(advisory.url ?? "")?.[0] ?? String(advisory.id),
        kind: "vulnerability", severity: advisory.severity, url: advisory.url }));
    });
  });
}

if (import.meta.main) {
  try {
    const result = process.argv[2] === "npm"
      ? npmFindings(JSON.parse(await Bun.stdin.text())) : inventory(process.argv[2]);
    process.stdout.write(JSON.stringify(result));
  } catch { console.error("Unsupported or invalid dependency inventory/advisory input"); process.exitCode = 2; }
}
