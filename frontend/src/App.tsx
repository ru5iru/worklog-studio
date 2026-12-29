import {
  Activity,
  BarChart3,
  Briefcase,
  CheckSquare,
  Clock,
  FolderKanban,
  Layers,
  Moon,
  Pause,
  Play,
  Settings,
  ShieldAlert,
  Sun,
  Monitor,
} from "lucide-react";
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
import { PersonalWorkspace, type WorkspaceSection } from "./components/PersonalWorkspace";
import {
  Banner,
  Button,
  KeyBadge,
  Panel,
  SegmentedControl,
  StatusBadge,
} from "./components/ui/Controls";
import type {
  ActiveTimer,
  InstanceOwnershipStatus,
  SequenceSnapshot,
  StorageDiagnostics,
} from "./contracts";
import { useThemeController, type ThemePreference } from "./theme";

function formatSequence(snap: SequenceSnapshot, events: number): string {
  return `seq=${snap.sequence} (by ${snap.lastUpdatedBy}) | child open=${snap.childIsOpen} (opens=${snap.childOpenCount}, closes=${snap.childCloseCount}) | events=${events}`;
}

function formatClock(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

function BrandMark() {
  return (
    <span className="brand-mark" aria-hidden="true">
      <svg viewBox="0 0 24 24">
        <path d="M4 4v16h16M9 16v-4m4 4V8m4 8V5" />
      </svg>
    </span>
  );
}

function ChildDiagnosticView() {
  useThemeController("secondary");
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
    <div className="app-shell">
      <header className="navbar">
        <span className="navbar-brand">
          <BrandMark />
          <span>Worklog Studio</span>
        </span>
        <StatusBadge tone="neutral">Developer diagnostic window</StatusBadge>
      </header>
      <main className="shell-main">
        <div className="child-main">
          <Panel
            title="Shared Rust sequence"
            subtitle="Updated via Rust Tauri events without browser globals."
          >
            <p id="child-seq-status" role="status" aria-live="polite">
              {seqStatus}
            </p>
            <div className="btn-row">
              <Button id="child-seq-inc" variant="primary" disabled={busy} onClick={onIncrement}>
                Increment from child
              </Button>
            </div>
            <p id="child-seq-detail" className="detail-text mono">
              {seqDetail}
            </p>
          </Panel>
          <Panel
            title="Child capability isolation"
            subtitle="Attempts a credential command that must be denied by Tauri ACL."
          >
            <p id="child-acl-status" role="status" aria-live="polite">
              {aclStatus}
            </p>
            <div className="btn-row">
              <Button id="child-cred-deny" disabled={busy} onClick={onCheckAcl}>
                Verify credential command denied
              </Button>
            </div>
            <p id="child-acl-detail" className="detail-text mono">
              {aclDetail}
            </p>
          </Panel>
        </div>
      </main>
      <footer className="statusbar">
        <span>Restricted child window</span>
      </footer>
    </div>
  );
}

function DeveloperDiagnosticsPanel() {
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
          setStorageStatus(
            st.initialized ? `SQLite v${st.dbSchemaVersion} ready` : "Storage recovery required",
          );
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
      setRtDetail(`Version ${result.appVersion}.`);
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
      const ok =
        result.created &&
        result.readMatched &&
        result.replaced &&
        result.replacedReadMatched &&
        result.deleted &&
        result.confirmedAbsent;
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
      setStorageStatus(
        st.initialized ? `SQLite v${st.dbSchemaVersion} ready` : "Storage recovery required",
      );
      setStorageDetail(formatStorage(st));
    } catch (error: unknown) {
      setStorageStatus("Storage diagnostic failed");
      setStorageDetail(error instanceof Error ? error.message : String(error));
    }
  };

  return (
    <div className="page-pad" id="developer-diagnostics-view">
      <Banner tone="info">
        Developer diagnostics are separated from daily workspace routes. They inspect local Rust
        runtime, IPC boundaries, SQLite health, and multi-window capabilities.
      </Banner>
      <div className="diag-grid">
        <Panel title="Native runtime" subtitle="Verifies Rust desktop host availability.">
          <p id="runtime-status" role="status" aria-live="polite">
            {rtStatus}
          </p>
          <div className="btn-row">
            <Button id="runtime-check" loading={rtBusy} onClick={onCheckRuntime}>
              Check native runtime
            </Button>
          </div>
          <p id="runtime-detail" className="detail-text mono">
            {rtDetail}
          </p>
        </Panel>

        <Panel title="IPC boundary checks" subtitle="Validates denied payloads and commands.">
          <p id="ipc-status" role="status" aria-live="polite">
            {ipcStatus}
          </p>
          <div className="btn-row">
            <Button id="ipc-deny-check" loading={ipcBusy} onClick={onCheckIpc}>
              Verify denied IPC attempts
            </Button>
          </div>
          <p id="ipc-detail" className="detail-text mono">
            {ipcDetail}
          </p>
        </Panel>

        <Panel
          title="Credential store diagnostic"
          subtitle="Synthetic pre-release round-trip without returning secrets."
        >
          <p id="cred-status" role="status" aria-live="polite">
            {credStatus}
          </p>
          <div className="btn-row">
            <Button id="cred-check" loading={credBusy} onClick={onCheckCreds}>
              Run synthetic credential round-trip
            </Button>
          </div>
          <p id="cred-detail" className="detail-text mono">
            {credDetail}
          </p>
        </Panel>

        <Panel title="Secondary window lifecycle" subtitle="Shared Rust-owned sequence events.">
          <p id="seq-status" role="status" aria-live="polite">
            {seqStatus}
          </p>
          <div className="btn-row">
            <Button id="child-open" disabled={winBusy} onClick={onOpenChild}>
              Open child window
            </Button>
            <Button id="seq-inc" disabled={winBusy} onClick={onIncSeq}>
              Increment sequence
            </Button>
            <Button id="child-close" disabled={winBusy} onClick={onCloseChild}>
              Close child window
            </Button>
          </div>
          <p id="seq-detail" className="detail-text mono">
            {seqDetail}
          </p>
        </Panel>

        <Panel title="Overlay focus boundary" subtitle="Topmost Escape and focus restoration.">
          <p id="overlay-status" role="status" aria-live="polite">
            {overlayOpen ? "Overlay open" : "Overlay closed"}
          </p>
          <div className="btn-row">
            <Button id="overlay-open" onClick={() => setOverlayOpen(true)}>
              Open focus overlay
            </Button>
          </div>
        </Panel>

        <Panel title="Single-instance ownership" subtitle="OS mutex and focus routing.">
          <p id="instance-status" role="status" aria-live="polite">
            {instStatus}
          </p>
          <div className="btn-row">
            <Button id="instance-refresh" onClick={onRefreshInstance}>
              Refresh status
            </Button>
            <Button id="instance-lock-toggle" onClick={onToggleLock}>
              {instLocked ? "Unlock diagnostic" : "Lock diagnostic"}
            </Button>
            <Button id="instance-hide" onClick={onHideMain}>
              Hide main window
            </Button>
          </div>
          <p id="instance-detail" className="detail-text mono">
            {instDetail}
          </p>
        </Panel>

        <Panel title="SQLite storage health" subtitle="Versioned local schema verification.">
          <p id="storage-status" role="status" aria-live="polite">
            {storageStatus}
          </p>
          <div className="btn-row">
            <Button id="storage-check" onClick={onCheckStorage}>
              Inspect schema status
            </Button>
          </div>
          <p id="storage-detail" className="detail-text mono">
            {storageDetail}
          </p>
        </Panel>
      </div>

      <OverlayDialog
        id="diagnostic-overlay"
        title="Overlay focus contract"
        open={overlayOpen}
        onClose={closeOverlay}
        footer={
          <Button variant="primary" onClick={closeOverlay}>
            Done
          </Button>
        }
      >
        <p>
          Press Escape or activate Close to dismiss this topmost overlay and restore keyboard focus
          to the trigger button.
        </p>
      </OverlayDialog>
    </div>
  );
}

function MainAppShell() {
  const { preference, resolved, setPreference } = useThemeController("main");
  const [section, setSection] = useState<WorkspaceSection | "diagnostics">("today");
  const [statusMeta, setStatusMeta] = useState({
    profileName: "Local workspace",
    locked: false,
    draftCount: 0,
    dailyTotalText: "0m",
  });

  const themeOptions: Array<{ value: ThemePreference; label: string; id: string }> = [
    { value: "dark", label: "Dark", id: "theme-dark-btn" },
    { value: "light", label: "Light", id: "theme-light-btn" },
    { value: "system", label: "System", id: "theme-system-btn" },
  ];

  const cycleTheme = () => {
    const next: ThemePreference =
      preference === "dark" ? "light" : preference === "light" ? "system" : "dark";
    setPreference(next);
  };

  return (
    <div className="app-shell">
      <header className="navbar">
        <span className="navbar-brand">
          <BrandMark />
          <span className="brand-label">Worklog Studio</span>
        </span>

        <nav className="navbar-nav" aria-label="Workspace sections">
          <button
            id="nav-today"
            type="button"
            className={`nav-item ${section === "today" ? "active" : ""}`}
            aria-current={section === "today" ? "page" : undefined}
            onClick={() => setSection("today")}
          >
            <Clock aria-hidden="true" />
            <span>Today &amp; Entries</span>
          </button>
          <button
            id="nav-projects"
            type="button"
            className={`nav-item ${section === "projects" ? "active" : ""}`}
            aria-current={section === "projects" ? "page" : undefined}
            onClick={() => setSection("projects")}
          >
            <FolderKanban aria-hidden="true" />
            <span>Projects</span>
          </button>
          <button
            id="nav-issues"
            type="button"
            className={`nav-item ${section === "issues" ? "active" : ""}`}
            aria-current={section === "issues" ? "page" : undefined}
            onClick={() => setSection("issues")}
          >
            <Briefcase aria-hidden="true" />
            <span>Issues</span>
          </button>
          <button
            id="nav-pending"
            type="button"
            className={`nav-item ${section === "pending" ? "active" : ""}`}
            aria-current={section === "pending" ? "page" : undefined}
            onClick={() => setSection("pending")}
          >
            <Layers aria-hidden="true" />
            <span>Pending</span>
          </button>
          <button
            id="nav-summary"
            type="button"
            className={`nav-item ${section === "summary" ? "active" : ""}`}
            aria-current={section === "summary" ? "page" : undefined}
            onClick={() => setSection("summary")}
          >
            <BarChart3 aria-hidden="true" />
            <span>Summary</span>
          </button>
          <button
            id="nav-settings"
            type="button"
            className={`nav-item ${section === "settings" ? "active" : ""}`}
            aria-current={section === "settings" ? "page" : undefined}
            onClick={() => setSection("settings")}
          >
            <Settings aria-hidden="true" />
            <span>Settings</span>
          </button>
        </nav>

        <div className="navbar-spacer" />

        <div className="navbar-tools">
          <Button
            id="theme-cycle-btn"
            variant="ghost"
            size="sm"
            onClick={cycleTheme}
            title={`Theme: ${preference} (session-only; restart persistence in Settings later)`}
            aria-label={`Switch theme (current: ${preference})`}
          >
            {preference === "dark" ? (
              <Moon aria-hidden="true" />
            ) : preference === "light" ? (
              <Sun aria-hidden="true" />
            ) : (
              <Monitor aria-hidden="true" />
            )}
            <span className="statusbar-optional">{preference}</span>
          </Button>
          <Button
            id="nav-diagnostics"
            variant={section === "diagnostics" ? "primary" : "ghost"}
            size="sm"
            iconOnly
            onClick={() =>
              setSection((prev) => (prev === "diagnostics" ? "today" : "diagnostics"))
            }
            title="Developer diagnostics"
            aria-label="Developer diagnostics"
          >
            <Activity aria-hidden="true" />
          </Button>
        </div>
      </header>

      <main className="shell-main">
        {section === "diagnostics" ? (
          <DeveloperDiagnosticsPanel />
        ) : (
          <PersonalWorkspace
            activeSection={section}
            onNavigateSection={(next) => setSection(next)}
            themePreference={preference}
            resolvedTheme={resolved}
            themeOptions={themeOptions}
            onChangeTheme={setPreference}
            onStatusMetaChange={setStatusMeta}
          />
        )}
      </main>

      <footer className="statusbar" aria-label="Workspace status">
        <span>
          <span
            className={`statusbar-dot ${statusMeta.locked ? "locked" : ""}`}
            aria-hidden="true"
          />
          <strong>{statusMeta.profileName}</strong>
        </span>
        <span className="mono">
          Today: <strong>{statusMeta.dailyTotalText}</strong>
        </span>
        <span className="mono statusbar-optional">
          Drafts: <strong>{statusMeta.draftCount}</strong>
        </span>
        <span className="statusbar-spacer" />
        <span className="statusbar-optional">CSV export: upcoming</span>
        <span className="mono" id="statusbar-theme">
          Theme: {resolved} ({preference})
        </span>
      </footer>
    </div>
  );
}

function FloatingTimerView() {
  const { resolved } = useThemeController("secondary");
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
          setStatusMsg(next ? `${next.state}` : "No active timer");
        });
        const initial = await getActiveTimer(profileId);
        if (active) {
          setTimer(initial);
          setStatusMsg(initial ? `${initial.state}` : "No active timer");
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

  // Poll Rust-owned elapsed reading every second while running (never computes elapsed in JS).
  useEffect(() => {
    if (!native || !profileId || timer?.state !== "running") return;
    let active = true;
    const id = window.setInterval(() => {
      void getActiveTimer(profileId)
        .then((next) => {
          if (active) setTimer(next);
        })
        .catch(() => {});
    }, 1000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, [native, profileId, timer?.state]);

  const onPause = async () => {
    if (!profileId) return;
    setBusy(true);
    try {
      const next = await pauseTimerSession(profileId);
      setTimer(next);
      setStatusMsg(next.state);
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
      setStatusMsg(next.state);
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

  const isPaused = timer?.state === "paused";
  const isRunning = timer?.state === "running";

  return (
    <div className="floating-timer-shell" data-paused={isPaused ? "true" : "false"} data-theme={resolved}>
      <header className="floating-timer-header">
        <span className="navbar-brand">
          <BrandMark />
          <span>Floating Timer</span>
        </span>
        <StatusBadge tone={isRunning ? "accent" : isPaused ? "warn" : "neutral"}>
          <span id="floating-timer-status" role="status">
            {statusMsg}
          </span>
        </StatusBadge>
      </header>

      <main className="floating-timer-body">
        <div className="floating-timer-row">
          <div>
            <KeyBadge>{timer?.targetIssueKey ?? "Local draft"}</KeyBadge>
            <div
              id="floating-timer-elapsed"
              className="timer-elapsed-lg"
              data-paused={isPaused ? "true" : "false"}
            >
              {timer ? formatClock(timer.elapsedWorkSecs) : "00:00:00"}
            </div>
            {timer && (
              <p id="floating-timer-detail" className="detail-text mono">
                {timer.description || "Untitled session"} | pauses={timer.pauseCount}
              </p>
            )}
          </div>

          <div className="btn-row">
            <button
              id="floating-pause-btn"
              type="button"
              className="tc-pause-circle"
              disabled={busy || !isRunning}
              onClick={onPause}
              aria-label="Pause timer"
              title="Pause timer"
            >
              <Pause size={16} aria-hidden="true" />
            </button>
            <button
              id="floating-resume-btn"
              type="button"
              className="tc-pause-circle"
              disabled={busy || !isPaused}
              onClick={onResume}
              aria-label="Resume timer"
              title="Resume timer"
            >
              <Play size={16} aria-hidden="true" />
            </button>
          </div>
        </div>

        <div className="btn-row">
          <Button id="floating-acl-btn" variant="ghost" size="sm" onClick={onVerifyDenied}>
            <ShieldAlert size={14} aria-hidden="true" />
            <span>Verify child ACL</span>
          </Button>
          <span className="detail-text mono" id="floating-theme-label">
            Theme: {resolved}
          </span>
        </div>
        {aclMsg && (
          <p id="floating-acl-msg" className="detail-text mono">
            {aclMsg}
          </p>
        )}
      </main>
    </div>
  );
}

export function App() {
  const view = new URLSearchParams(window.location.search).get("view");
  if (view === "child") return <ChildDiagnosticView />;
  if (view === "floating-timer") return <FloatingTimerView />;
  return <MainAppShell />;
}

export type { CheckSquare, SegmentedControl };
