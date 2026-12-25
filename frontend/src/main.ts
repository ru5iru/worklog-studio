import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "./styles.css";
import {
  hasNativeRuntime,
  readBootstrapInfo,
  runCredentialDiagnosticProbe,
  verifyDeniedIpcBoundaries,
} from "./bridge";

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("Application mount point is missing.");

// Static shell only. Untrusted command data is rendered using textContent below.
app.innerHTML = `
  <header class="brand-row">
    <svg class="product-mark" viewBox="0 0 28 28" aria-hidden="true"><path d="M5 4v20h18M10 18v-5m5 5V8m5 10V5" /></svg>
    <span class="product-name">Worklog Studio</span>
    <span class="scope">Local development</span>
  </header>
  <div class="workspace">
    <aside aria-label="Starter context">
      <p class="aside-title">Development baseline</p>
      <p>The local worklog foundation is being prepared. Product workflows are not available yet.</p>
      <dl class="scope-list"><dt>First target</dt><dd>Windows</dd><dt>Application core</dt><dd>Rust</dd><dt>Active spike</dt><dd class="mono">JWD-003</dd></dl>
    </aside>
    <main>
      <div class="title-row"><div><h1>Startup diagnostics</h1><p class="subtitle">Verify the desktop connection, Rust IPC boundary, and Windows Credential Manager adapter before product development.</p></div><span class="baseline-label">Pre-development</span></div>
      <section class="settings-row" aria-labelledby="runtime-heading">
        <div><h2 id="runtime-heading">Native runtime</h2><p>The desktop application answers this check. A browser preview cannot verify Rust.</p></div>
        <div class="diagnostic-panel"><p id="runtime-status" role="status" aria-live="polite">Not checked</p><button id="runtime-check" type="button">Check native runtime</button><p id="runtime-detail" class="detail"></p></div>
      </section>
      <section class="settings-row" aria-labelledby="ipc-heading">
        <div><h2 id="ipc-heading">IPC boundary checks</h2><p>Exercises valid Rust command validation alongside denied unexpected payloads and unauthorized commands.</p></div>
        <div class="diagnostic-panel"><p id="ipc-status" role="status" aria-live="polite">Not checked</p><button id="ipc-deny-check" type="button">Verify denied IPC attempts</button><p id="ipc-detail" class="detail"></p></div>
      </section>
      <section class="settings-row" aria-labelledby="cred-heading">
        <div><h2 id="cred-heading">Developer credential diagnostics</h2><p>Pre-release spike only (removed before release). Exercises synthetic create/read/replace/delete/cleanup in Windows Credential Manager without returning secrets.</p></div>
        <div class="diagnostic-panel"><p id="cred-status" role="status" aria-live="polite">Not checked</p><button id="cred-check" type="button">Run synthetic credential round-trip</button><p id="cred-detail" class="detail"></p></div>
      </section>
      <section class="settings-row" aria-labelledby="jira-heading">
        <div><h2 id="jira-heading">Jira connection</h2><p>Setup, issues, worklogs and reporting will be added through the implementation roadmap.</p></div>
        <div class="plain-panel"><strong>Not implemented</strong><p>No account is connected. This starter does not request or store real credentials.</p></div>
      </section>
      <section class="next-step" aria-labelledby="next-heading"><h2 id="next-heading">Next development step</h2><p><span class="mono">JWD-003</span> — Prove the Windows credential adapter with synthetic secrets.</p><p class="detail">See the repository README and task skill for commands and acceptance checks.</p></section>
    </main>
  </div>`;

const button = document.querySelector<HTMLButtonElement>("#runtime-check");
const status = document.querySelector<HTMLParagraphElement>("#runtime-status");
const detail = document.querySelector<HTMLParagraphElement>("#runtime-detail");
const ipcButton = document.querySelector<HTMLButtonElement>("#ipc-deny-check");
const ipcStatus = document.querySelector<HTMLParagraphElement>("#ipc-status");
const ipcDetail = document.querySelector<HTMLParagraphElement>("#ipc-detail");
const credButton = document.querySelector<HTMLButtonElement>("#cred-check");
const credStatus = document.querySelector<HTMLParagraphElement>("#cred-status");
const credDetail = document.querySelector<HTMLParagraphElement>("#cred-detail");
if (!button || !status || !detail || !ipcButton || !ipcStatus || !ipcDetail || !credButton || !credStatus || !credDetail) {
  throw new Error("Diagnostic controls are missing.");
}

if (!hasNativeRuntime()) {
  status.textContent = "Browser preview";
  detail.textContent = "Native runtime verification is unavailable here.";
  ipcStatus.textContent = "Browser preview";
  ipcDetail.textContent = "Native IPC boundary checks require the Windows desktop build.";
  credStatus.textContent = "Browser preview";
  credDetail.textContent = "Windows Credential Manager diagnostics require the Windows desktop build.";
}

button.addEventListener("click", async () => {
  button.disabled = true;
  status.textContent = "Checking native runtime…";
  detail.textContent = "";
  try {
    const result = await readBootstrapInfo();
    status.textContent = "Rust runtime responded";
    detail.textContent = `Starter version ${result.appVersion}. Jira functionality is not implemented.`;
  } catch (error: unknown) {
    status.textContent = "Native runtime not verified";
    detail.textContent = error instanceof Error ? error.message : "The native runtime check failed.";
  } finally {
    button.disabled = false;
  }
});

ipcButton.addEventListener("click", async () => {
  ipcButton.disabled = true;
  ipcStatus.textContent = "Checking IPC boundaries…";
  ipcDetail.textContent = "";
  try {
    const result = await verifyDeniedIpcBoundaries();
    ipcStatus.textContent = "IPC boundary denials verified";
    ipcDetail.textContent = `Valid: ${result.validProbeId} | Invalid payload denied: ${result.unexpectedPayloadDenied} | Unauthorized command denied: ${result.unauthorizedCommandDenied}`;
  } catch (error: unknown) {
    ipcStatus.textContent = "IPC boundary check failed";
    ipcDetail.textContent = error instanceof Error ? error.message : "Native IPC boundary check failed.";
  } finally {
    ipcButton.disabled = false;
  }
});

credButton.addEventListener("click", async () => {
  credButton.disabled = true;
  credStatus.textContent = "Running synthetic credential round-trip…";
  credDetail.textContent = "";
  try {
    const result = await runCredentialDiagnosticProbe();
    const ok = result.created && result.readMatched && result.replaced
      && result.replacedReadMatched && result.deleted && result.confirmedAbsent;
    credStatus.textContent = ok ? "Windows Credential Manager verified" : "Credential round-trip incomplete";
    credDetail.textContent = `Scope: ${result.targetScope} | create/read/replace/delete/absent: ${ok ? "PASS" : "FAIL"} | Unavailable store error: ${result.unavailableStoreError}`;
  } catch (error: unknown) {
    credStatus.textContent = "Credential diagnostic failed";
    credDetail.textContent = error instanceof Error ? error.message : "Credential diagnostic failed.";
  } finally {
    credButton.disabled = false;
  }
});
