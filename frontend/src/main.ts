import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-sans/latin-600.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "./styles.css";
import {
  closeDiagnosticChildWindow,
  hasNativeRuntime,
  incrementDiagnosticSequence,
  openDiagnosticChildWindow,
  readBootstrapInfo,
  readDiagnosticSequence,
  runCredentialDiagnosticProbe,
  subscribeDiagnosticSequence,
  verifyChildCredentialDenied,
  verifyDeniedIpcBoundaries,
} from "./bridge";
import type { SequenceSnapshot } from "./contracts";

const app = document.querySelector<HTMLDivElement>("#app");
if (!app) throw new Error("Application mount point is missing.");

const isChildView = new URLSearchParams(window.location.search).get("view") === "child";

function formatSequence(snap: SequenceSnapshot): string {
  return `seq=${snap.sequence} (by ${snap.lastUpdatedBy}) | child open=${snap.childIsOpen} (opens=${snap.childOpenCount}, closes=${snap.childCloseCount})`;
}

if (isChildView) {
  app.innerHTML = `
    <header class="brand-row">
      <svg class="product-mark" viewBox="0 0 28 28" aria-hidden="true"><path d="M5 4v20h18M10 18v-5m5 5V8m5 10V5" /></svg>
      <span class="product-name">Worklog Studio</span>
      <span class="scope">Diagnostic Child (JWD-004)</span>
    </header>
    <main style="padding: 1.5rem;">
      <h1>Secondary window diagnostics</h1>
      <p class="subtitle">Observes Rust-owned sequence state with restricted child capabilities (no credential or window-management commands).</p>
      <section class="settings-row" aria-labelledby="child-seq-heading">
        <div><h2 id="child-seq-heading">Shared Rust sequence</h2><p>Updated via Rust Tauri events without browser globals.</p></div>
        <div class="diagnostic-panel">
          <p id="child-seq-status" role="status" aria-live="polite">Loading…</p>
          <button id="child-seq-inc" type="button">Increment from child</button>
          <p id="child-seq-detail" class="detail"></p>
        </div>
      </section>
      <section class="settings-row" aria-labelledby="child-acl-heading">
        <div><h2 id="child-acl-heading">Child capability isolation</h2><p>Attempts a credential command that must be denied by Tauri ACL.</p></div>
        <div class="diagnostic-panel">
          <p id="child-acl-status" role="status" aria-live="polite">Not checked</p>
          <button id="child-cred-deny" type="button">Verify credential command denied</button>
          <p id="child-acl-detail" class="detail"></p>
        </div>
      </section>
    </main>`;

  const seqStatus = document.querySelector<HTMLParagraphElement>("#child-seq-status");
  const seqDetail = document.querySelector<HTMLParagraphElement>("#child-seq-detail");
  const incBtn = document.querySelector<HTMLButtonElement>("#child-seq-inc");
  const aclStatus = document.querySelector<HTMLParagraphElement>("#child-acl-status");
  const aclDetail = document.querySelector<HTMLParagraphElement>("#child-acl-detail");
  const aclBtn = document.querySelector<HTMLButtonElement>("#child-cred-deny");
  if (!seqStatus || !seqDetail || !incBtn || !aclStatus || !aclDetail || !aclBtn) {
    throw new Error("Child diagnostic controls are missing.");
  }

  let eventUpdates = 0;
  const renderSnap = (snap: SequenceSnapshot) => {
    seqStatus.textContent = `Sequence ${snap.sequence}`;
    seqDetail.textContent = `${formatSequence(snap)} | events=${eventUpdates}`;
  };

  void (async () => {
    const unlisten = await subscribeDiagnosticSequence((snap) => {
      eventUpdates += 1;
      renderSnap(snap);
    });
    window.addEventListener("beforeunload", () => { unlisten(); }, { once: true });
    window.addEventListener("pagehide", () => { unlisten(); }, { once: true });
    if (hasNativeRuntime()) {
      renderSnap(await readDiagnosticSequence());
    } else {
      seqStatus.textContent = "Browser preview";
      seqDetail.textContent = "Secondary window diagnostics require the Windows desktop build.";
    }
  })();

  incBtn.addEventListener("click", async () => {
    incBtn.disabled = true;
    try {
      renderSnap(await incrementDiagnosticSequence());
    } catch (error: unknown) {
      seqStatus.textContent = "Sequence update failed";
      seqDetail.textContent = error instanceof Error ? error.message : String(error);
    } finally {
      incBtn.disabled = false;
    }
  });

  aclBtn.addEventListener("click", async () => {
    aclBtn.disabled = true;
    try {
      const deniedMsg = await verifyChildCredentialDenied();
      aclStatus.textContent = "Child credential denial verified";
      aclDetail.textContent = deniedMsg;
    } catch (error: unknown) {
      aclStatus.textContent = "Child capability check failed";
      aclDetail.textContent = error instanceof Error ? error.message : String(error);
    } finally {
      aclBtn.disabled = false;
    }
  });
} else {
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
        <dl class="scope-list"><dt>First target</dt><dd>Windows</dd><dt>Application core</dt><dd>Rust</dd><dt>Active spike</dt><dd class="mono">JWD-004</dd></dl>
      </aside>
      <main>
        <div class="title-row"><div><h1>Startup diagnostics</h1><p class="subtitle">Verify the desktop connection, Rust IPC boundary, Windows Credential Manager, and multi-window lifecycle before product development.</p></div><span class="baseline-label">Pre-development</span></div>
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
        <section class="settings-row" aria-labelledby="win-heading">
          <div><h2 id="win-heading">Two-window lifecycle diagnostics</h2><p>Opens a restricted secondary window sharing Rust-owned sequence state and event subscriptions.</p></div>
          <div class="diagnostic-panel">
            <p id="seq-status" role="status" aria-live="polite">Not checked</p>
            <div style="display:flex;gap:0.5rem;flex-wrap:wrap;">
              <button id="child-open" type="button">Open child window</button>
              <button id="seq-inc" type="button">Increment sequence</button>
              <button id="child-close" type="button">Close child window</button>
            </div>
            <p id="seq-detail" class="detail"></p>
          </div>
        </section>
        <section class="settings-row" aria-labelledby="jira-heading">
          <div><h2 id="jira-heading">Jira connection</h2><p>Setup, issues, worklogs and reporting will be added through the implementation roadmap.</p></div>
          <div class="plain-panel"><strong>Not implemented</strong><p>No account is connected. This starter does not request or store real credentials.</p></div>
        </section>
        <section class="next-step" aria-labelledby="next-heading"><h2 id="next-heading">Next development step</h2><p><span class="mono">JWD-004</span> — Prove secondary-window events and lifecycle behavior.</p><p class="detail">See the repository README and task skill for commands and acceptance checks.</p></section>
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
  const seqStatus = document.querySelector<HTMLParagraphElement>("#seq-status");
  const seqDetail = document.querySelector<HTMLParagraphElement>("#seq-detail");
  const childOpenBtn = document.querySelector<HTMLButtonElement>("#child-open");
  const seqIncBtn = document.querySelector<HTMLButtonElement>("#seq-inc");
  const childCloseBtn = document.querySelector<HTMLButtonElement>("#child-close");
  if (!button || !status || !detail || !ipcButton || !ipcStatus || !ipcDetail
      || !credButton || !credStatus || !credDetail
      || !seqStatus || !seqDetail || !childOpenBtn || !seqIncBtn || !childCloseBtn) {
    throw new Error("Diagnostic controls are missing.");
  }

  let mainEventCount = 0;
  const renderMainSnap = (snap: SequenceSnapshot) => {
    seqStatus.textContent = `Sequence ${snap.sequence}`;
    seqDetail.textContent = `${formatSequence(snap)} | events=${mainEventCount}`;
  };

  if (!hasNativeRuntime()) {
    status.textContent = "Browser preview";
    detail.textContent = "Native runtime verification is unavailable here.";
    ipcStatus.textContent = "Browser preview";
    ipcDetail.textContent = "Native IPC boundary checks require the Windows desktop build.";
    credStatus.textContent = "Browser preview";
    credDetail.textContent = "Windows Credential Manager diagnostics require the Windows desktop build.";
    seqStatus.textContent = "Browser preview";
    seqDetail.textContent = "Two-window lifecycle diagnostics require the Windows desktop build.";
  } else {
    void (async () => {
      const unlisten = await subscribeDiagnosticSequence((snap) => {
        mainEventCount += 1;
        renderMainSnap(snap);
      });
      window.addEventListener("beforeunload", () => { unlisten(); }, { once: true });
      renderMainSnap(await readDiagnosticSequence());
    })();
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

  childOpenBtn.addEventListener("click", async () => {
    childOpenBtn.disabled = true;
    try {
      renderMainSnap(await openDiagnosticChildWindow());
    } catch (error: unknown) {
      seqStatus.textContent = "Child window open failed";
      seqDetail.textContent = error instanceof Error ? error.message : String(error);
    } finally {
      childOpenBtn.disabled = false;
    }
  });

  seqIncBtn.addEventListener("click", async () => {
    seqIncBtn.disabled = true;
    try {
      renderMainSnap(await incrementDiagnosticSequence());
    } catch (error: unknown) {
      seqStatus.textContent = "Sequence update failed";
      seqDetail.textContent = error instanceof Error ? error.message : String(error);
    } finally {
      seqIncBtn.disabled = false;
    }
  });

  childCloseBtn.addEventListener("click", async () => {
    childCloseBtn.disabled = true;
    try {
      await closeDiagnosticChildWindow();
    } catch (error: unknown) {
      seqStatus.textContent = "Child window close failed";
      seqDetail.textContent = error instanceof Error ? error.message : String(error);
    } finally {
      childCloseBtn.disabled = false;
    }
  });
}
