import { describe, expect, test } from "bun:test";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { checkDirectory, checkText, checkWorkflow } from "./check-workflows";

const names = ["baseline-quality.yml", "native-readiness.yml"];
const texts = Object.fromEntries(await Promise.all(names.map(async name =>
  [name, await Bun.file(new URL(`../.github/workflows/${name}`, import.meta.url)).text()])));
const baseline = () => Bun.YAML.parse(texts[names[0]]) as any;
const deny = (mutate: (doc: any, job: any) => void) => {
  const doc = baseline(); mutate(doc, doc.jobs["docs-and-frontend"]);
  expect(checkWorkflow(names[0], doc).length).toBeGreaterThan(0);
};
const cleanup = (directory: string) => {
  if (dirname(resolve(directory)) !== resolve(tmpdir()) || !basename(directory).startsWith("wls-ci-"))
    throw new Error("Refusing cleanup outside the test-owned temporary directory");
  rmSync(directory, { recursive: true, force: true });
};

describe("CI trust boundary", () => {
  for (const name of names) test(`accept reviewed ${name}`, () => expect(checkText(name, texts[name])).toEqual([]));
  test("native gate cannot become manual, drop a parallel job, skip a command or broaden artifact transfer", () => {
    const fresh = () => Bun.YAML.parse(texts["native-readiness.yml"]) as any;
    for (const mutate of [
      (doc: any) => { delete doc.on.push; },
      (doc: any) => { delete doc.jobs["windows-native-clippy"]; },
      (doc: any) => { doc.jobs["windows-native-test"].steps = doc.jobs["windows-native-test"].steps.filter((s: any) => s.run !== "bun run check:dependencies"); },
      (doc: any) => { doc.jobs["windows-native-test"].steps = doc.jobs["windows-native-test"].steps.filter((s: any) => s.run !== "bun run check:dependency-probes"); },
      (doc: any) => { doc.jobs["windows-native-test"].steps = doc.jobs["windows-native-test"].steps.filter((s: any) => s.run !== "cargo test --workspace --locked"); },
      (doc: any) => { doc.jobs["windows-native-build"].steps.at(-1).with.path = "**/*"; },
      (doc: any) => { doc.jobs["windows-native-build"].steps.at(-1).with["retention-days"] = 90; },
      (doc: any) => { doc.jobs["windows-native-build"].steps.at(-1).with["include-hidden-files"] = true; },
    ]) {
      const doc = fresh(); mutate(doc);
      expect(checkWorkflow("native-readiness.yml", doc).length).toBeGreaterThan(0);
    }
  });
  test("deny privileged PR target event", () => deny(doc => { doc.on.pull_request_target = null; }));
  test("baseline cannot omit the quality/dependency gate", () => deny((_doc, job) => { job.steps = job.steps.filter((s: any) => s.run !== "bun run check"); }));
  test("deny write and OIDC permission escalation", () => deny((_doc, job) => { job.permissions = { contents: "write", "id-token": "write" }; }));
  test("deny secrets inherited by a reusable job", () => deny(doc => { doc.jobs.privileged = { uses: "./release.yml", secrets: "inherit" }; }));
  test("deny a signing secret bound to PR execution", () => deny((_doc, job) => { job.env = { SIGNING_KEY: "${{ secrets.SYNTHETIC_SIGNING_KEY }}" }; }));
  test("deny release environment and self-hosted authority", () => deny((_doc, job) => { job.environment = "release"; job["runs-on"] = "self-hosted"; }));
  test("deny movable action ref", () => deny((_doc, job) => { job.steps[0].uses = "actions/checkout@v7"; }));
  test("deny an unreviewed full SHA", () => deny((_doc, job) => { job.steps[0].uses = "actions/checkout@" + "0".repeat(40); }));
  test("deny checkout credential persistence", () => deny((_doc, job) => { job.steps[0].with["persist-credentials"] = true; }));
  test("deny shared package cache", () => deny((_doc, job) => { job.steps[2].with.cache = "npm"; }));
  test("deny shared Bun executable cache", () => deny((_doc, job) => { job.steps[3].with["no-cache"] = false; }));
  test("deny artifact and cache actions", () => deny((_doc, job) => { job.steps.push({ uses: "actions/upload-artifact@" + "0".repeat(40) }); }));
  test("deny untrusted event interpolation into a shell", () => deny((_doc, job) => { job.steps.push({ run: "echo ${{ github.event.pull_request.title }}" }); }));
  test("deny continue-on-error bypass", () => deny((_doc, job) => { job.steps.at(-1)["continue-on-error"] = true; }));
  test("deny malformed YAML and oversized input", () => {
    expect(checkText(names[0], "jobs: [").length).toBeGreaterThan(0);
    expect(checkText(names[0], " ".repeat(128 * 1024 + 1)).length).toBeGreaterThan(0);
  });
  test("deny missing/extra workflow inventory", () => {
    const directory = mkdtempSync(join(tmpdir(), "wls-ci-policy-"));
    try {
      expect(checkDirectory(directory).length).toBeGreaterThan(0);
      for (const name of names) writeFileSync(join(directory, name), texts[name]);
      expect(checkDirectory(directory)).toEqual([]);
      writeFileSync(join(directory, "release.yml"), "on: pull_request_target\n");
      expect(checkDirectory(directory).length).toBeGreaterThan(0);
    } finally { cleanup(directory); }
  });
  test("untrusted command text is parsed, never executed", () => {
    const directory = mkdtempSync(join(tmpdir(), "wls-ci-canary-"));
    try {
      const doc = baseline();
      const marker = join(directory, "untrusted-created-file");
      doc.jobs["docs-and-frontend"].steps.push({ run: `New-Item -ItemType File -Path '${marker.replaceAll("'", "''")}'\necho \${{ github.event.pull_request.title }}` });
      expect(checkWorkflow(names[0], doc)).toContain("Do not interpolate event/expression content into scripts");
      expect(existsSync(marker)).toBe(false);
    } finally { cleanup(directory); }
  });
});
