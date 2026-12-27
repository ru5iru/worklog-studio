import { useCallback, useEffect, useState } from "react";
import {
  closeDiagnosticChildWindow,
  getActiveTimer,
  hasNativeRuntime,
  hideMainWindowForDiagnostic,
  incrementDiagnosticSequence,
  openDiagnosticChildWindow,
  pauseTimerSession,
  readBootstrapInfo,
  readDiagnosticSequence,
  readInstanceOwnershipStatus,
  readStorageDiagnostics,
  resumeTimerSession,
  runCredentialDiagnosticProbe,
  setDiagnosticLockState,
  subscribeDiagnosticSequence,
  subscribeInstanceFocus,
  subscribeTimerUpdates,
  verifyChildCredentialDenied,
  verifyDeniedIpcBoundaries,
} from "./bridge";
import { OverlayDialog } from "./components/OverlayDialog";
import { PersonalWorkspace } from "./components/PersonalWorkspace";
import type {
  ActiveTimer,
  InstanceOwnershipStatus,
  SequenceSnapshot,
  StorageDiagnostics,
} from "./contracts";

function formatSequence(snap: SequenceSnapshot, events: number): string {
  return `seq=${snap.sequence} (by ${snap.lastUpdatedBy}) | child open=${snap.childIsOpen} (opens=${snap.childOpenCount}, closes=${snap.childCloseCount}) | events=${events}`;
}

function BrandHeader({ scopeLabel }: { scopeLabel: string }) {
  return (
    <header className="brand-row">
      <svg className="product-mark" viewBox="0 0 28 28" aria-hidden="true">
        <path d="M5 4v20h18M10 18v-5m5 5V8m5 10V5" />
      </svg>
      <span className="product-name">Worklog Studio</span>
      <span className="scope">{scopeLabel}</span>
    </header>
  );
}

function ChildDiagnosticView() {
  const native = hasNativeRuntime();
  const [seqStatus, setSeqStatus] = useState(native ? "Loading…" : "Browser preview");
  const [seqDetail, setSeqDetail] = useState(
    native ? "" : "Secondary window diagnostics require the Windows desktop build.",
  );
  const [aclStatus, setAclStatus] = useState("Not checked");
  const [aclDetail, setAclDetail] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!native) return;
    let active = true;
    let events = 0;
    let unlisten: (() => void) | undefined;

    const applySnap = (snap: SequenceSnapshot) => {
      if (!active) return;
      setSeqStatus(`Sequence ${snap.sequence}`);
      setSeqDetail(formatSequence(snap, events));
    };

    void (async () => {
      unlisten = await subscribeDiagnosticSequence((snap) => {
        events += 1;
        applySnap(snap);
      });
      const initial = await readDiagnosticSequence();
      applySnap(initial);
    })();

    return () => {
      active = false;
      unlisten?.();
    };
  }, [native]);

  const onIncrement = async () => {
    setBusy(true);
    try {
      const snap = await incrementDiagnosticSequence();
      setSeqStatus(`Sequence ${snap.sequence}`);
    } catch (error: unknown) {
      setSeqStatus("Sequence update failed");
      setSeqDetail(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };

  const onCheckAcl = async () => {
    setBusy(true);
    try {
      const deniedMsg = await verifyChildCredentialDenied();
      setAclStatus("Child credential denial verified");
      setAclDetail(deniedMsg);
    } catch (error: unknown) {
      setAclStatus("Child capability check failed");
      setAclDetail(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <BrandHeader scopeLabel="Diagnostic Child (JWD-004)" />
      <main className="child-main">
        <h1>Secondary window diagnostics</h1>
        <p className="subtitle">
          Observes Rust-owned sequence state with restricted child capabilities (no credential or
          window-management commands).
        </p>
        <section className="settings-row" aria-labelledby="child-seq-heading">
          <div>
            <h2 id="child-seq-heading">Shared Rust sequence</h2>
            <p>Updated via Rust Tauri events without browser globals.</p>
          </div>
          <div className="diagnostic-panel">
            <p id="child-seq-status" role="status" aria-live="polite">{seqStatus}</p>
            <button id="child-seq-inc" type="button" disabled={busy} onClick={onIncrement}>
              Increment from child
            </button>
            <p id="child-seq-detail" className="detail">{seqDetail}</p>
          </div>
        </section>
        <section className="settings-row" aria-labelledby="child-acl-heading">
          <div>
            <h2 id="child-acl-heading">Child capability isolation</h2>
            <p>Attempts a credential command that must be denied by Tauri ACL.</p>
          </div>
          <div className="diagnostic-panel">
            <p id="child-acl-status" role="status" aria-live="polite">{aclStatus}</p>
            <button id="child-cred-deny" type="button" disabled={busy} onClick={onCheckAcl}>
              Verify credential command denied
            </button>
            <p id="child-acl-detail" className="detail">{aclDetail}</p>
          </div>
        </section>
      </main>
    </>
  );
}

function MainDiagnosticView() {
  const native = hasNativeRuntime();
  const [rtStatus, setRtStatus] = useState(native ? "Not checked" : "Browser preview");
  const [rtDetail, setRtDetail] = useState(
    native ? "" : "Native runtime verification is unavailable here.",
  );
  const [rtBusy, setRtBusy] = useState(false);

  const [ipcStatus, setIpcStatus] = useState(native ? "Not checked" : "Browser preview");
  const [ipcDetail, setIpcDetail] = useState(
    native ? "" : "Native IPC boundary checks require the Windows desktop build.",
  );
  const [ipcBusy, setIpcBusy] = useState(false);

  const [credStatus, setCredStatus] = useState(native ? "Not checked" : "Browser preview");
  const [credDetail, setCredDetail] = useState(
    native ? "" : "Windows Credential Manager diagnostics require the Windows desktop build.",
  );
  const [credBusy, setCredBusy] = useState(false);

  const [seqStatus, setSeqStatus] = useState(native ? "Not checked" : "Browser preview");
  const [seqDetail, setSeqDetail] = useState(
    native ? "" : "Two-window lifecycle diagnostics require the Windows desktop build.",
  );
  const [winBusy, setWinBusy] = useState(false);

  const [overlayOpen, setOverlayOpen] = useState(false);
  const closeOverlay = useCallback(() => setOverlayOpen(false), []);
  const [activeTab, setActiveTab] = useState<"workspace" | "diagnostics">("workspace");

  const [instStatus, setInstStatus] = useState(native ? "Not checked" : "Browser preview");
  const [instDetail, setInstDetail] = useState(
    native ? "" : "Single-instance ownership requires the Windows desktop build.",
  );
  const [instLocked, setInstLocked] = useState(false);

  const [storageStatus, setStorageStatus] = useState(native ? "Not checked" : "Browser preview");
  const [storageDetail, setStorageDetail] = useState(
    native ? "" : "SQLite storage diagnostics require the Windows desktop build.",
  );

  const formatInstance = (s: InstanceOwnershipStatus) =>
    `pid=${s.pid} | scope=${s.scope} | duplicates=${s.duplicateLaunchCount} | locked=${s.locked} | preservedLock=${s.lastFocusPreservedLock} | visible=${s.mainWindowVisible}`;

  const formatStorage = (d: StorageDiagnostics) =>
    `v${d.dbSchemaVersion}/${d.expectedSchemaVersion} | migrations=${d.migrationsApplied} | fk=${d.foreignKeysEnabled} | journal=${d.journalMode} | tables=${d.tableCount} | publishedHistoryTable=${d.hasPublishedHistoryTable}${d.recoveryGuidance ? ` | guidance=${d.recoveryGuidance}` : ""}`;

  useEffect(() => {
    if (!native) return;
    let active = true;
    let unlistenFocus: (() => void) | undefined;
    void (async () => {
      try {
        unlistenFocus = await subscribeInstanceFocus((snap) => {
          if (!active) return;
          setInstLocked(snap.locked);
          setInstStatus(snap.locked ? "Primary (locked)" : "Primary instance");
          setInstDetail(formatInstance(snap));
        });
        const cur = await readInstanceOwnershipStatus();
        if (active) {
          setInstLocked(cur.locked);
          setInstStatus(cur.locked ? "Primary (locked)" : "Primary instance");
          setInstDetail(formatInstance(cur));
        }
        const st = await readStorageDiagnostics();
        if (active) {
          setStorageStatus(st.initialized ? `SQLite v${st.dbSchemaVersion} ready` : "Storage recovery required");
          setStorageDetail(formatStorage(st));
        }
      } catch (error: unknown) {
        if (active) {
          setStorageStatus("Storage diagnostic failed");
          setStorageDetail(error instanceof Error ? error.message : String(error));
        }
      }
    })();
    return () => {
      active = false;
      unlistenFocus?.();
    };
  }, [native]);

  const onRefreshInstance = async () => {
    try {
      const cur = await readInstanceOwnershipStatus();
      setInstLocked(cur.locked);
      setInstStatus(cur.locked ? "Primary (locked)" : "Primary instance");
      setInstDetail(formatInstance(cur));
    } catch (error: unknown) {
      setInstStatus("Instance check failed");
      setInstDetail(error instanceof Error ? error.message : String(error));
    }
  };

  const onToggleLock = async () => {
    try {
      const cur = await setDiagnosticLockState(!instLocked);
      setInstLocked(cur.locked);
      setInstStatus(cur.locked ? "Primary (locked)" : "Primary instance");
      setInstDetail(formatInstance(cur));
    } catch (error: unknown) {
      setInstStatus("Lock toggle failed");
      setInstDetail(error instanceof Error ? error.message : String(error));
    }
  };

  const onHideMain = async () => {
    try {
      await hideMainWindowForDiagnostic();
    } catch (error: unknown) {
      setInstDetail(error instanceof Error ? error.message : String(error));
    }
  };

  const onCheckStorage = async () => {
    try {
      const st = await readStorageDiagnostics();
      setStorageStatus(st.initialized ? `SQLite v${st.dbSchemaVersion} ready` : "Storage recovery required");
      setStorageDetail(formatStorage(st));
    } catch (error: unknown) {
      setStorageStatus("Storage diagnostic failed");
      setStorageDetail(error instanceof Error ? error.message : String(error));
    }
  };

  useEffect(() => {
    if (!native) return;
    let active = true;
    let events = 0;
    let unlisten: (() => void) | undefined;

    const applySnap = (snap: SequenceSnapshot) => {
      if (!active) return;
      setSeqStatus(`Sequence ${snap.sequence}`);
      setSeqDetail(formatSequence(snap, events));
    };

    void (async () => {
      unlisten = await subscribeDiagnosticSequence((snap) => {
        events += 1;
        applySnap(snap);
      });
      const initial = await readDiagnosticSequence();
      applySnap(initial);
    })();

    return () => {
      active = false;
      unlisten?.();
    };
  }, [native]);

  const onCheckRuntime = async () => {
    setRtBusy(true);
    setRtStatus("Checking native runtime…");
    setRtDetail("");
    try {
      const result = await readBootstrapInfo();
      setRtStatus("Rust runtime responded");
      setRtDetail(`Starter version ${result.appVersion}. Jira functionality is not implemented.`);
    } catch (error: unknown) {
      setRtStatus("Native runtime not verified");
      setRtDetail(error instanceof Error ? error.message : "The native runtime check failed.");
    } finally {
      setRtBusy(false);
    }
  };

  const onCheckIpc = async () => {
    setIpcBusy(true);
    setIpcStatus("Checking IPC boundaries…");
    setIpcDetail("");
    try {
      const result = await verifyDeniedIpcBoundaries();
      setIpcStatus("IPC boundary denials verified");
      setIpcDetail(
        `Valid: ${result.validProbeId} | Invalid payload denied: ${result.unexpectedPayloadDenied} | Unauthorized command denied: ${result.unauthorizedCommandDenied}`,
      );
    } catch (error: unknown) {
      setIpcStatus("IPC boundary check failed");
      setIpcDetail(error instanceof Error ? error.message : "Native IPC boundary check failed.");
    } finally {
      setIpcBusy(false);
    }
  };

  const onCheckCreds = async () => {
    setCredBusy(true);
    setCredStatus("Running synthetic credential round-trip…");
    setCredDetail("");
    try {
      const result = await runCredentialDiagnosticProbe();
      const ok = result.created && result.readMatched && result.replaced
        && result.replacedReadMatched && result.deleted && result.confirmedAbsent;
      setCredStatus(ok ? "Windows Credential Manager verified" : "Credential round-trip incomplete");
      setCredDetail(
        `Scope: ${result.targetScope} | create/read/replace/delete/absent: ${ok ? "PASS" : "FAIL"} | Unavailable store error: ${result.unavailableStoreError}`,
      );
    } catch (error: unknown) {
      setCredStatus("Credential diagnostic failed");
      setCredDetail(error instanceof Error ? error.message : "Credential diagnostic failed.");
    } finally {
      setCredBusy(false);
    }
  };

  const onOpenChild = async () => {
    setWinBusy(true);
    try {
      const snap = await openDiagnosticChildWindow();
      setSeqStatus(`Sequence ${snap.sequence}`);
    } catch (error: unknown) {
      setSeqStatus("Child window open failed");
      setSeqDetail(error instanceof Error ? error.message : String(error));
    } finally {
      setWinBusy(false);
    }
  };

  const onIncSeq = async () => {
    setWinBusy(true);
    try {
      const snap = await incrementDiagnosticSequence();
      setSeqStatus(`Sequence ${snap.sequence}`);
    } catch (error: unknown) {
      setSeqStatus("Sequence update failed");
      setSeqDetail(error instanceof Error ? error.message : String(error));
    } finally {
      setWinBusy(false);
    }
  };

  const onCloseChild = async () => {
    setWinBusy(true);
    try {
      await closeDiagnosticChildWindow();
    } catch (error: unknown) {
      setSeqStatus("Child window close failed");
      setSeqDetail(error instanceof Error ? error.message : String(error));
    } finally {
      setWinBusy(false);
    }
  };

  return (
    <>
      <BrandHeader scopeLabel="Offline personal workspace" />
      <div className="workspace">
        <aside aria-label="Workspace navigation">
          <p className="aside-title">Worklog Studio</p>
          <p>Offline-first local workspace backed by versioned SQLite and Rust validation.</p>
          <div className="button-row">
            <button
              id="nav-workspace"
              type="button"
              onClick={() => setActiveTab("workspace")}
            >
              Personal workspace
            </button>
            <button
              id="nav-diagnostics"
              type="button"
              onClick={() => setActiveTab("diagnostics")}
            >
              Diagnostics
            </button>
          </div>
          <dl className="scope-list">
            <dt>First target</dt><dd>Windows</dd>
            <dt>Application core</dt><dd>Rust + SQLite</dd>
            <dt>Presentation</dt><dd>React 19 + TS</dd>
            <dt>Milestone</dt><dd className="mono">Phase 1</dd>
          </dl>
        </aside>
        <main>
          <div className="title-row">
            <div>
              <h1>{activeTab === "workspace" ? "Personal workspace" : "Startup diagnostics"}</h1>
              <p className="subtitle">
                {activeTab === "workspace"
                  ? "Local-only personal profile, projects/tasks, and provider-independent worklog drafts."
                  : "Honest React diagnostic view wired to the Rust native boundary with bundled assets and topmost-overlay keyboard focus management."}
              </p>
            </div>
            <span className="baseline-label">Offline milestone</span>
          </div>

          {activeTab === "workspace" ? (
            <PersonalWorkspace />
          ) : (
            <>

          <section className="settings-row" aria-labelledby="runtime-heading">
            <div>
              <h2 id="runtime-heading">Native runtime</h2>
              <p>The desktop application answers this check. A browser preview cannot verify Rust.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="runtime-status" role="status" aria-live="polite">{rtStatus}</p>
              <button id="runtime-check" type="button" disabled={rtBusy} onClick={onCheckRuntime}>
                Check native runtime
              </button>
              <p id="runtime-detail" className="detail">{rtDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="ipc-heading">
            <div>
              <h2 id="ipc-heading">IPC boundary checks</h2>
              <p>Exercises valid Rust command validation alongside denied unexpected payloads and unauthorized commands.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="ipc-status" role="status" aria-live="polite">{ipcStatus}</p>
              <button id="ipc-deny-check" type="button" disabled={ipcBusy} onClick={onCheckIpc}>
                Verify denied IPC attempts
              </button>
              <p id="ipc-detail" className="detail">{ipcDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="cred-heading">
            <div>
              <h2 id="cred-heading">Developer credential diagnostics</h2>
              <p>Pre-release spike only (removed before release). Exercises synthetic create/read/replace/delete/cleanup in Windows Credential Manager without returning secrets.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="cred-status" role="status" aria-live="polite">{credStatus}</p>
              <button id="cred-check" type="button" disabled={credBusy} onClick={onCheckCreds}>
                Run synthetic credential round-trip
              </button>
              <p id="cred-detail" className="detail">{credDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="win-heading">
            <div>
              <h2 id="win-heading">Two-window lifecycle diagnostics</h2>
              <p>Opens a restricted secondary window sharing Rust-owned sequence state and event subscriptions.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="seq-status" role="status" aria-live="polite">{seqStatus}</p>
              <div className="button-row">
                <button id="child-open" type="button" disabled={winBusy} onClick={onOpenChild}>Open child window</button>
                <button id="seq-inc" type="button" disabled={winBusy} onClick={onIncSeq}>Increment sequence</button>
                <button id="child-close" type="button" disabled={winBusy} onClick={onCloseChild}>Close child window</button>
              </div>
              <p id="seq-detail" className="detail">{seqDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="focus-heading">
            <div>
              <h2 id="focus-heading">Overlay focus boundary</h2>
              <p>Exercises the reusable topmost-overlay dialog, Escape dismissal, and trigger focus restoration.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="overlay-status" role="status" aria-live="polite">
                {overlayOpen ? "Overlay open" : "Overlay closed"}
              </p>
              <button id="overlay-open" type="button" onClick={() => setOverlayOpen(true)}>
                Open focus overlay
              </button>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="instance-heading">
            <div>
              <h2 id="instance-heading">Single-instance ownership</h2>
              <p>OS-kernel mutex and Named Pipe focus routing (JWD-089). Duplicate launches focus this window without unlocking.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="instance-status" role="status" aria-live="polite">{instStatus}</p>
              <div className="button-row">
                <button id="instance-refresh" type="button" onClick={onRefreshInstance}>Refresh status</button>
                <button id="instance-lock-toggle" type="button" onClick={onToggleLock}>
                  {instLocked ? "Unlock diagnostic" : "Lock diagnostic"}
                </button>
                <button id="instance-hide" type="button" onClick={onHideMain}>Hide main window</button>
              </div>
              <p id="instance-detail" className="detail">{instDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="storage-heading">
            <div>
              <h2 id="storage-heading">SQLite storage diagnostics</h2>
              <p>Versioned local schema health only (JWD-007). Zero business data or published history tables.</p>
            </div>
            <div className="diagnostic-panel">
              <p id="storage-status" role="status" aria-live="polite">{storageStatus}</p>
              <button id="storage-check" type="button" onClick={onCheckStorage}>Inspect schema status</button>
              <p id="storage-detail" className="detail">{storageDetail}</p>
            </div>
          </section>

          <section className="settings-row" aria-labelledby="jira-heading">
            <div>
              <h2 id="jira-heading">Jira connection</h2>
              <p>Setup, issues, worklogs and reporting will be added through the implementation roadmap.</p>
            </div>
            <div className="plain-panel">
              <strong>Not implemented</strong>
              <p>No account is connected. This foundation does not request or store real credentials.</p>
            </div>
          </section>
            </>
          )}
        </main>
      </div>

      <OverlayDialog
        id="diagnostic-overlay"
        title="Overlay focus contract"
        open={overlayOpen}
        onClose={closeOverlay}
      >
        <p>Press Escape or activate Close to dismiss this topmost overlay and restore keyboard focus to the trigger button.</p>
      </OverlayDialog>
    </>
  );
}

function FloatingTimerView() {
  const native = hasNativeRuntime();
  const profileId = new URLSearchParams(window.location.search).get("profileId") ?? "";
  const [timer, setTimer] = useState<ActiveTimer | null>(null);
  const [statusMsg, setStatusMsg] = useState(native ? "Syncing timer…" : "Browser preview");
  const [aclMsg, setAclMsg] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    if (!native || !profileId) return;
    let active = true;
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        unlisten = await subscribeTimerUpdates((next) => {
          if (!active) return;
          setTimer(next);
          setStatusMsg(next ? `State: ${next.state} (rev ${next.revision})` : "No active timer");
        });
        const initial = await getActiveTimer(profileId);
        if (active) {
          setTimer(initial);
          setStatusMsg(initial ? `State: ${initial.state} (rev ${initial.revision})` : "No active timer");
        }
      } catch (err: unknown) {
        if (active) setStatusMsg(err instanceof Error ? err.message : String(err));
      }
    })();
    return () => {
      active = false;
      unlisten?.();
    };
  }, [native, profileId]);

  const onPause = async () => {
    if (!profileId) return;
    setBusy(true);
    try {
      const next = await pauseTimerSession(profileId);
      setTimer(next);
      setStatusMsg(`State: ${next.state} (rev ${next.revision})`);
    } catch (err: unknown) {
      setStatusMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const onResume = async () => {
    if (!profileId) return;
    setBusy(true);
    try {
      const next = await resumeTimerSession(profileId);
      setTimer(next);
      setStatusMsg(`State: ${next.state} (rev ${next.revision})`);
    } catch (err: unknown) {
      setStatusMsg(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  };

  const onVerifyDenied = async () => {
    try {
      const denied = await verifyChildCredentialDenied();
      setAclMsg(`Denied: ${denied}`);
    } catch (err: unknown) {
      setAclMsg(err instanceof Error ? err.message : String(err));
    }
  };

  return (
    <>
      <BrandHeader scopeLabel="Floating Timer (JWD-018)" />
      <main className="child-main">
        <p id="floating-timer-status" role="status" className="mono">{statusMsg}</p>
        {timer && (
          <p id="floating-timer-detail" className="detail mono">
            {timer.sessionId} | elapsed={timer.elapsedWorkSecs}s | pauses={timer.pauseCount} | target={timer.targetIssueKey ?? "local"}
          </p>
        )}
        <div className="button-row">
          <button id="floating-pause-btn" type="button" disabled={busy || !timer || timer.state !== "running"} onClick={onPause}>
            Pause
          </button>
          <button id="floating-resume-btn" type="button" disabled={busy || !timer || timer.state !== "paused"} onClick={onResume}>
            Resume
          </button>
          <button id="floating-acl-btn" type="button" onClick={onVerifyDenied}>
            Verify child ACL
          </button>
        </div>
        {aclMsg && <p id="floating-acl-msg" className="detail">{aclMsg}</p>}
      </main>
    </>
  );
}

export function App() {
  const view = new URLSearchParams(window.location.search).get("view");
  if (view === "child") return <ChildDiagnosticView />;
  if (view === "floating-timer") return <FloatingTimerView />;
  return <MainDiagnosticView />;
}
