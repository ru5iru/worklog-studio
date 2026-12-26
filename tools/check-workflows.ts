/** Narrow, fail-closed policy for the two current read-only CI workflows. */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const manifest = JSON.parse(readFileSync(resolve(root, "tools/ci-actions.json"), "utf8"));

interface JobSpec {
  timeout: number;
  expectedActions: string[];
  requiredRuns: string[];
  requireFinalUpload?: boolean;
}

const profiles: Record<string, { events: string[]; jobs: Record<string, JobSpec> }> = {
  "baseline-quality.yml": {
    events: ["push", "pull_request", "workflow_dispatch"],
    jobs: {
      "docs-and-frontend": {
        timeout: 20,
        expectedActions: ["actions/checkout", "actions/setup-python", "actions/setup-node", "oven-sh/setup-bun"],
        requiredRuns: ["bun install --frozen-lockfile --ignore-scripts", "bun run check", "git diff --exit-code"],
      },
    },
  },
  "native-readiness.yml": {
    events: ["push", "pull_request", "workflow_dispatch"],
    jobs: {
      "windows-native-test": {
        timeout: 30,
        expectedActions: ["actions/checkout", "actions/setup-python", "actions/setup-node", "oven-sh/setup-bun", "dtolnay/rust-toolchain"],
        requiredRuns: [
          "bun install --frozen-lockfile --ignore-scripts",
          "bun run check:dependencies",
          "bun run check:dependency-probes",
          "python tools/check_environment.py --native",
          "cargo fmt --all -- --check",
          "cargo test --workspace --locked",
        ],
      },
      "windows-native-clippy": {
        timeout: 30,
        expectedActions: ["actions/checkout", "dtolnay/rust-toolchain"],
        requiredRuns: ["cargo clippy --workspace --all-targets --locked -- -D warnings"],
      },
      "windows-native-build": {
        timeout: 30,
        expectedActions: ["actions/checkout", "actions/setup-python", "actions/setup-node", "oven-sh/setup-bun", "dtolnay/rust-toolchain", "actions/upload-artifact"],
        requiredRuns: [
          "bun install --frozen-lockfile --ignore-scripts",
          "bun run desktop:build",
          "git diff --exit-code -- Cargo.lock bun.lock",
          "python tools/package_native.py",
        ],
        requireFinalUpload: true,
      },
    },
  },
};

const inputs: Record<string, Record<string, unknown>> = {
  "actions/checkout": { "persist-credentials": false, "fetch-depth": 1 },
  "actions/setup-python": { "python-version": "3.13.14", "check-latest": false },
  "actions/setup-node": { "node-version": "22.22.1", "check-latest": false, "package-manager-cache": false },
  "oven-sh/setup-bun": { "bun-version": "1.4.4", "no-cache": true },
  "dtolnay/rust-toolchain": { toolchain: "1.100.1", components: "rustfmt, clippy" },
  "actions/upload-artifact": {
    name: "worklog-studio-native", path: "target/readiness-artifact/*",
    "if-no-files-found": "error", "retention-days": 1, "compression-level": 0,
    "include-hidden-files": false, overwrite: false, archive: true,
  },
};

function object(value: unknown): value is Record<string, any> {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}
function sameKeys(value: Record<string, unknown>, keys: string[]) {
  return Object.keys(value).sort().join("|") === [...keys].sort().join("|");
}
function sameObject(value: unknown, expected: Record<string, unknown>): boolean {
  return object(value) && sameKeys(value, Object.keys(expected)) &&
    Object.entries(expected).every(([key, item]) => value[key] === item);
}
function literalValues(value: unknown, seen = new Set<object>(), depth = 0): boolean {
  if (depth > 20) return false;
  if (typeof value === "string") return !value.includes("${{");
  if (value === null || typeof value !== "object") return true;
  if (seen.has(value)) return false;
  seen.add(value);
  return Object.values(value).every(item => literalValues(item, seen, depth + 1));
}

export function checkWorkflow(name: string, document: unknown): string[] {
  const errors: string[] = [];
  const require = (condition: unknown, rule: string) => { if (!condition) errors.push(rule); };
  const profile = profiles[name];
  if (!profile || !object(document)) return ["Unreviewed workflow or invalid document"];
  require(Object.entries(document).every(([key, value]) => key === "concurrency" || literalValues(value)), "Expressions/aliases outside reviewed concurrency need security review");
  require(sameKeys(document, ["name", "on", "permissions", "concurrency", "defaults", "jobs"]), "Unreviewed workflow-level field");
  require(sameObject(document.permissions, {}), "Workflow default permissions must deny all");
  require(typeof document.name === "string" && document.name.length > 0, "Workflow name required");
  require(object(document.on) && sameKeys(document.on, profile.events) &&
    Object.values(document.on).every(value => value === null), "Only reviewed unprivileged events, without filters/inputs, are allowed");
  const expectedGroup = "${{ github.workflow }}-${{ github.event.pull_request.number || github.ref }}";
  require(sameObject(document.concurrency, { group: expectedGroup, "cancel-in-progress": true }), "Bound workflow concurrency");
  require(object(document.defaults) && sameKeys(document.defaults, ["run"]) &&
    sameObject(document.defaults.run, { shell: "pwsh" }), "Explicit PowerShell defaults required");
  const jobNames = Object.keys(profile.jobs);
  if (!object(document.jobs) || !sameKeys(document.jobs, jobNames)) return [...errors, "Unreviewed job/reusable workflow"];

  for (const jobName of jobNames) {
    const spec = profile.jobs[jobName];
    const job = document.jobs[jobName];
    if (!object(job)) { errors.push(`Invalid job ${jobName}`); continue; }
    require(sameKeys(job, ["runs-on", "timeout-minutes", "permissions", "steps"]), "No privileged environment, service, container, secrets or extra job fields");
    require(job["runs-on"] === "windows-2025", "Use the reviewed ephemeral hosted runner");
    require(job["timeout-minutes"] === spec.timeout, "Bound job runtime");
    require(sameObject(job.permissions, { contents: "read" }), "Job token must be contents:read only");
    if (!Array.isArray(job.steps) || job.steps.length === 0 || job.steps.length > 25) {
      errors.push("Bounded step list required");
      continue;
    }
    const seen = new Set<string>();
    for (const step of job.steps) {
      if (!object(step)) { errors.push("Invalid step"); continue; }
      require(Object.keys(step).every(key => ["name", "uses", "with", "run", "shell"].includes(key)), "No step environment, conditional bypass or unreviewed fields");
      require(("uses" in step) !== ("run" in step), "Each step must be an action or script");
      if ("uses" in step) {
        if (typeof step.uses !== "string") { errors.push("Invalid action reference"); continue; }
        const match = /^([\w-]+\/[\w-]+)@([a-f0-9]{40})$/.exec(step.uses);
        if (!match || manifest.actions[match[1]]?.sha !== match[2]) { errors.push("Action must match reviewed official immutable SHA"); continue; }
        const action = match[1];
        require(!seen.has(action), "Duplicate setup action"); seen.add(action);
        require(sameObject(step.with, inputs[action]), "Unreviewed action inputs, cache or credential persistence");
        require(!("run" in step) && !("shell" in step), "Script fields cannot accompany an action");
      } else {
        require(typeof step.run === "string" && step.run.length <= 8192 && !step.run.includes("${{"), "Do not interpolate event/expression content into scripts");
        require(!("with" in step) && (!("shell" in step) || step.shell === "pwsh"), "Unreviewed script options");
      }
    }
    require(job.steps[0]?.uses === `actions/checkout@${manifest.actions["actions/checkout"].sha}`, "Checkout must be first");
    require([...seen].sort().join() === [...spec.expectedActions].sort().join(), "Reviewed setup actions required");
    const runs = job.steps.filter((step: any) => "run" in step).map((step: any) => step.run);
    require(runs.join("\n") === spec.requiredRuns.join("\n"), `Every required gate in ${jobName} must run exactly once in reviewed order`);
    if (spec.requireFinalUpload) {
      require(job.steps.at(-1)?.uses === `actions/upload-artifact@${manifest.actions["actions/upload-artifact"].sha}`,
        "Upload only after native checks and bounded packaging");
    }
  }
  return errors;
}

export function checkText(name: string, text: string): string[] {
  if (text.length > 128 * 1024) return ["Workflow exceeds policy size bound"];
  try { return checkWorkflow(name, Bun.YAML.parse(text)); }
  catch { return ["Workflow YAML parsing/policy failed"]; }
}

export function checkDirectory(directory: string): string[] {
  const names = readdirSync(directory);
  const workflowNames = names.filter(name => /\.ya?ml$/i.test(name));
  const errors = workflowNames.sort().join() === Object.keys(profiles).sort().join() ? [] : ["Workflow inventory needs security review"];
  for (const name of workflowNames) {
    const path = resolve(directory, name);
    if (statSync(path).size > 128 * 1024) { errors.push(`${name}: file too large`); continue; }
    errors.push(...checkText(name, readFileSync(path, "utf8")).map(rule => `${name}: ${rule}`));
  }
  return errors;
}

if (import.meta.main) {
  try {
    const errors = checkDirectory(resolve(root, ".github/workflows"));
    for (const error of errors) console.error(`ERROR: ${error}`);
    if (!errors.length) console.log("PASS: reviewed read-only workflow policy; remote protections not asserted.");
    process.exitCode = errors.length ? 1 : 0;
  } catch { console.error("ERROR: workflow input unavailable; check did not pass."); process.exitCode = 1; }
}
