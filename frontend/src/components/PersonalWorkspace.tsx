import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  cancelTimerReview,
  closeFloatingTimerWindow,
  confirmAppQuitAction,
  createLocalProject,
  createLocalTask,
  createLocalWorklog,
  createWorkspaceProfile,
  disableAppLock,
  discardTimerSession,
  enableAppLock,
  getActiveTimer,
  getWorkspaceProfile,
  hasNativeRuntime,
  listLocalProjects,
  listLocalTasks,
  listLocalWorklogs,
  lockAppNow,
  openFloatingTimerWindow,
  openTimerReview,
  pauseTimerSession,
  readAppLockStatus,
  readLocalDailySummary,
  renameLocalProject,
  requestAppQuit,
  resolveTimerSleepGap,
  resumeTimerSession,
  saveTimerLocalAndResolve,
  setLocalProjectArchived,
  setLocalTaskArchived,
  startTimerSession,
  subscribeQuitRequested,
  subscribeTimerUpdates,
  unlockAppNow,
  updateLocalWorklog,
} from "../bridge";
import type {
  ActiveTimer,
  AppLockStatus,
  LocalDailySummary,
  LocalProject,
  LocalTask,
  LocalWorklog,
  WorkspaceProfile,
} from "../contracts";
import { JiraWorkspace } from "./JiraWorkspace";
import { OverlayDialog } from "./OverlayDialog";

function formatDuration(secs: number): string {
  const hrs = Math.floor(secs / 3600);
  const mins = Math.floor((secs % 3600) / 60);
  if (hrs > 0 && mins > 0) return `${hrs}h ${mins}m`;
  if (hrs > 0) return `${hrs}h`;
  return `${mins}m`;
}

export function PersonalWorkspace() {
  const native = hasNativeRuntime();
  const [loading, setLoading] = useState(native);
  const [profile, setProfile] = useState<WorkspaceProfile | null>(null);
  const [profileNameInput, setProfileNameInput] = useState("");
  const [profileError, setProfileError] = useState("");

  const [projects, setProjects] = useState<LocalProject[]>([]);
  const [selectedProjectId, setSelectedProjectId] = useState<string>("");
  const [tasks, setTasks] = useState<LocalTask[]>([]);
  const [projectNameInput, setProjectNameInput] = useState("");
  const [taskTitleInput, setTaskTitleInput] = useState("");
  const [projectMessage, setProjectMessage] = useState("");

  const [worklogs, setWorklogs] = useState<LocalWorklog[]>([]);
  const [entryProjectId, setEntryProjectId] = useState<string>("");
  const [entryTasks, setEntryTasks] = useState<LocalTask[]>([]);
  const [entryTaskId, setEntryTaskId] = useState<string>("");
  const [entryConnectionId, setEntryConnectionId] = useState<string | null>(null);
  const [entryIssueKey, setEntryIssueKey] = useState<string | null>(null);
  const [durationInput, setDurationInput] = useState("1h 30m");
  const [startLocalIso, setStartLocalIso] = useState("2026-12-26T09:00");
  const [ianaZone, setIanaZone] = useState("UTC");
  const [description, setDescription] = useState("");
  const [editingEntry, setEditingEntry] = useState<LocalWorklog | null>(null);
  const [entryError, setEntryError] = useState("");
  const [entryStatus, setEntryStatus] = useState("");

  const [summaryDate, setSummaryDate] = useState("2026-12-26");
  const [summaryZone, setSummaryZone] = useState("UTC");
  const [dailySummary, setDailySummary] = useState<LocalDailySummary | null>(null);

  const [appLock, setAppLock] = useState<AppLockStatus | null>(null);
  const [appLockMsg, setAppLockMsg] = useState("");

  const [activeTimer, setActiveTimer] = useState<ActiveTimer | null>(null);
  const [timerDescInput, setTimerDescInput] = useState("");
  const [timerMsg, setTimerMsg] = useState("");
  const [timerErr, setTimerErr] = useState("");
  const [reviewDuration, setReviewDuration] = useState("15m");
  const [reviewDesc, setReviewDesc] = useState("");
  const [reviewSwitchNextDesc, setReviewSwitchNextDesc] = useState("");
  const [discardDialogOpen, setDiscardDialogOpen] = useState(false);
  const [quitDialogOpen, setQuitDialogOpen] = useState(false);
  const [quitDuration, setQuitDuration] = useState("15m");
  const [quitErr, setQuitErr] = useState("");

  const refreshWorkspaceData = useCallback(
    async (prof: WorkspaceProfile, dateOverride?: string, zoneOverride?: string) => {
      const [projList, wlList, summary, lockStat, timerStat] = await Promise.all([
        listLocalProjects(prof.profileId, true),
        listLocalWorklogs(prof.profileId),
        readLocalDailySummary(
          prof.profileId,
          dateOverride ?? summaryDate,
          zoneOverride ?? summaryZone,
        ),
        readAppLockStatus(),
        getActiveTimer(prof.profileId),
      ]);
      setProjects(projList);
      setWorklogs(wlList);
      setDailySummary(summary);
      setAppLock(lockStat);
      setActiveTimer(timerStat);
    },
    [summaryDate, summaryZone],
  );

  useEffect(() => {
    if (!native) return;
    let active = true;
    let unlistenTimer: (() => void) | undefined;
    let unlistenQuit: (() => void) | undefined;
    void (async () => {
      unlistenTimer = await subscribeTimerUpdates((next) => {
        if (active) setActiveTimer(next);
      });
      unlistenQuit = await subscribeQuitRequested(() => {
        if (active) setQuitDialogOpen(true);
      });
    })();
    return () => {
      active = false;
      unlistenTimer?.();
      unlistenQuit?.();
    };
  }, [native]);

  useEffect(() => {
    if (!native) return;
    let active = true;
    void (async () => {
      try {
        const existing = await getWorkspaceProfile();
        if (!active) return;
        setProfile(existing);
        if (existing) {
          await refreshWorkspaceData(existing);
        }
      } catch (error: unknown) {
        if (active) {
          setProfileError(error instanceof Error ? error.message : String(error));
        }
      } finally {
        if (active) setLoading(false);
      }
    })();
    return () => {
      active = false;
    };
  }, [native, refreshWorkspaceData]);

  useEffect(() => {
    if (!profile || !selectedProjectId) {
      setTasks([]);
      return;
    }
    void listLocalTasks(profile.profileId, selectedProjectId, true).then(setTasks);
  }, [profile, selectedProjectId]);

  useEffect(() => {
    if (!profile || !entryProjectId) {
      setEntryTasks([]);
      setEntryTaskId("");
      return;
    }
    void listLocalTasks(profile.profileId, entryProjectId, false).then(setEntryTasks);
  }, [profile, entryProjectId]);

  if (!native) {
    return (
      <section className="settings-row">
        <div>
          <h2>Offline Personal Workspace</h2>
          <p>Launch the Windows desktop build to create a local profile, manage projects/tasks, and save offline drafts.</p>
        </div>
        <div className="plain-panel">
          <strong>Browser preview</strong>
          <p>SQLite storage is owned exclusively by the Rust desktop host.</p>
        </div>
      </section>
    );
  }

  if (loading) {
    return <p id="workspace-loading" role="status">Loading local workspace…</p>;
  }

  if (!profile) {
    const onCreateProfile = async (e: FormEvent) => {
      e.preventDefault();
      setProfileError("");
      try {
        const created = await createWorkspaceProfile(profileNameInput);
        setProfile(created);
        setProfileNameInput("");
        await refreshWorkspaceData(created);
      } catch (error: unknown) {
        setProfileError(error instanceof Error ? error.message : String(error));
      }
    };

    return (
      <section className="settings-row" aria-labelledby="first-launch-heading">
        <div>
          <h2 id="first-launch-heading">Create local personal workspace</h2>
          <p>Works 100% offline. No hosted account, email verification, or Jira connection is required.</p>
        </div>
        <form className="diagnostic-panel" onSubmit={onCreateProfile}>
          <label htmlFor="profile-name-input">Profile display name</label>
          <input
            id="profile-name-input"
            type="text"
            value={profileNameInput}
            onChange={(e) => setProfileNameInput(e.target.value)}
            placeholder="e.g. Rusiru (Local)"
          />
          <button id="profile-create-btn" type="submit">Create local profile</button>
          {profileError && <p id="profile-error" role="alert" className="detail">{profileError}</p>}
        </form>
      </section>
    );
  }

  const activeProjects = projects.filter((p) => !p.archived);

  const onCreateProject = async (e: FormEvent) => {
    e.preventDefault();
    setProjectMessage("");
    try {
      const created = await createLocalProject(profile.profileId, projectNameInput);
      setProjectNameInput("");
      setSelectedProjectId(created.projectId);
      setProjectMessage(`Created project "${created.name}".`);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onRenameSelectedProject = async (proj: LocalProject) => {
    setProjectMessage("");
    try {
      const renamed = await renameLocalProject(profile.profileId, proj.projectId, `${proj.name} (Renamed)`);
      setProjectMessage(`Renamed project to "${renamed.name}".`);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onToggleProjectArchive = async (proj: LocalProject) => {
    setProjectMessage("");
    try {
      const updated = await setLocalProjectArchived(profile.profileId, proj.projectId, !proj.archived);
      setProjectMessage(updated.archived ? `Archived "${updated.name}".` : `Restored "${updated.name}".`);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onCreateTask = async (e: FormEvent) => {
    e.preventDefault();
    if (!selectedProjectId) return;
    setProjectMessage("");
    try {
      const created = await createLocalTask(profile.profileId, selectedProjectId, taskTitleInput);
      setTaskTitleInput("");
      setProjectMessage(`Created task "${created.title}".`);
      setTasks(await listLocalTasks(profile.profileId, selectedProjectId, true));
      if (entryProjectId === selectedProjectId) {
        setEntryTasks(await listLocalTasks(profile.profileId, selectedProjectId, false));
      }
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onToggleTaskArchive = async (task: LocalTask) => {
    setProjectMessage("");
    try {
      await setLocalTaskArchived(profile.profileId, task.taskId, !task.archived);
      setTasks(await listLocalTasks(profile.profileId, task.projectId, true));
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onSaveWorklog = async (e: FormEvent) => {
    e.preventDefault();
    setEntryError("");
    setEntryStatus("");
    try {
      if (editingEntry) {
        const updated = await updateLocalWorklog({
          profileId: profile.profileId,
          localId: editingEntry.localId,
          expectedRevision: editingEntry.revision,
          projectId: entryProjectId || null,
          taskId: entryTaskId || null,
          durationInput,
          startLocalIso,
          ianaZone,
          description,
        });
        setEntryStatus(`Updated draft ${updated.localId} (rev ${updated.revision}).`);
        setEditingEntry(null);
      } else {
        const created = await createLocalWorklog({
          profileId: profile.profileId,
          projectId: entryProjectId || null,
          taskId: entryTaskId || null,
          connectionId: entryConnectionId,
          targetIssueKey: entryIssueKey,
          durationInput,
          startLocalIso,
          ianaZone,
          description,
        });
        setEntryStatus(
          created.targetIssueKey
            ? `Saved local draft ${created.localId} for ${created.targetIssueKey} (rev ${created.revision}, unpublished).`
            : `Saved draft ${created.localId} (rev ${created.revision}, ${formatDuration(created.durationSecs)}).`,
        );
      }
      setDescription("");
      setEntryConnectionId(null);
      setEntryIssueKey(null);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      // Retain all form values on error (JWD-063 acceptance)
      setEntryError(error instanceof Error ? error.message : String(error));
    }
  };

  const onStartEdit = (wl: LocalWorklog) => {
    setEditingEntry(wl);
    setEntryProjectId(wl.projectId ?? "");
    setEntryTaskId(wl.taskId ?? "");
    setDurationInput(formatDuration(wl.durationSecs));
    setIanaZone(wl.ianaZone);
    setDescription(wl.description);
    setEntryError("");
    setEntryStatus(`Editing ${wl.localId} (rev ${wl.revision})`);
  };

  const onRefreshSummary = async (e: FormEvent) => {
    e.preventDefault();
    try {
      const next = await readLocalDailySummary(profile.profileId, summaryDate, summaryZone);
      setDailySummary(next);
    } catch (error: unknown) {
      setEntryError(error instanceof Error ? error.message : String(error));
    }
  };

  const onEnableLock = async () => {
    setAppLockMsg("");
    try {
      const next = await enableAppLock();
      setAppLock(next);
      setAppLockMsg("Optional Windows app lock enabled.");
    } catch (error: unknown) {
      setAppLockMsg(error instanceof Error ? error.message : String(error));
      setAppLock(await readAppLockStatus());
    }
  };

  const onLockNow = async () => {
    setAppLockMsg("");
    try {
      setAppLock(await lockAppNow());
    } catch (error: unknown) {
      setAppLockMsg(error instanceof Error ? error.message : String(error));
    }
  };

  const onUnlockNow = async () => {
    setAppLockMsg("");
    try {
      setAppLock(await unlockAppNow());
    } catch (error: unknown) {
      setAppLockMsg(error instanceof Error ? error.message : String(error));
    }
  };

  const onDisableLock = async () => {
    setAppLockMsg("");
    try {
      setAppLock(await disableAppLock());
    } catch (error: unknown) {
      setAppLockMsg(error instanceof Error ? error.message : String(error));
    }
  };

  const onStartTimer = async (e: FormEvent) => {
    e.preventDefault();
    setTimerErr("");
    setTimerMsg("");
    try {
      const t = await startTimerSession({
        profileId: profile.profileId,
        projectId: entryProjectId || null,
        taskId: entryTaskId || null,
        connectionId: entryConnectionId,
        targetIssueKey: entryIssueKey,
        description: timerDescInput,
      });
      setActiveTimer(t);
      setTimerDescInput("");
      setTimerMsg(`Started timer ${t.sessionId} (rev ${t.revision}).`);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onPauseTimer = async () => {
    setTimerErr("");
    try {
      const t = await pauseTimerSession(profile.profileId);
      setActiveTimer(t);
      setTimerMsg(`Paused timer (rev ${t.revision}, pauses=${t.pauseCount}).`);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onResumeTimer = async () => {
    setTimerErr("");
    try {
      const t = await resumeTimerSession(profile.profileId);
      setActiveTimer(t);
      setTimerMsg(`Resumed timer (rev ${t.revision}).`);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onOpenReview = async () => {
    setTimerErr("");
    try {
      const t = await openTimerReview(profile.profileId);
      setActiveTimer(t);
      setReviewDuration(t.suggestedDurationInput);
      setReviewDesc(t.description);
      setReviewSwitchNextDesc("");
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onCancelReview = async (resumeRunning: boolean) => {
    setTimerErr("");
    try {
      const t = await cancelTimerReview(profile.profileId, resumeRunning);
      setActiveTimer(t);
      setTimerMsg(`Review cancelled; session ${t.sessionId} preserved (${t.state}).`);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onCommitTimerDraft = async (e: FormEvent) => {
    e.preventDefault();
    if (!activeTimer) return;
    setTimerErr("");
    try {
      const res = await saveTimerLocalAndResolve({
        profileId: profile.profileId,
        expectedRevision: activeTimer.revision,
        projectId: activeTimer.projectId,
        taskId: activeTimer.taskId,
        connectionId: activeTimer.connectionId,
        targetIssueKey: activeTimer.targetIssueKey,
        durationInput: reviewDuration,
        startLocalIso,
        ianaZone,
        description: reviewDesc,
        switchNext: reviewSwitchNextDesc.trim()
          ? { description: reviewSwitchNextDesc.trim() }
          : null,
      });
      setActiveTimer(res.nextTimer);
      setTimerMsg(
        res.nextTimer
          ? `Saved local draft ${res.savedWorklog.localId} and started next timer ${res.nextTimer.sessionId}.`
          : `Saved local draft ${res.savedWorklog.localId} (unpublished; zero Jira write).`,
      );
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmDiscard = async () => {
    if (!activeTimer) return;
    setTimerErr("");
    try {
      await discardTimerSession(profile.profileId, activeTimer.revision);
      setActiveTimer(null);
      setDiscardDialogOpen(false);
      setTimerMsg("Discarded timer (zero local worklogs and zero Jira writes).");
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onRequestQuit = async () => {
    setQuitErr("");
    try {
      const res = await requestAppQuit();
      if (res.outcome === "prompt_required") {
        setActiveTimer(res.activeTimer);
        setQuitDuration(res.activeTimer?.suggestedDurationInput ?? "15m");
        setQuitDialogOpen(true);
      }
    } catch (error: unknown) {
      setQuitErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmQuitSave = async () => {
    if (!activeTimer) return;
    setQuitErr("");
    try {
      await confirmAppQuitAction({
        action: "save_local_and_quit",
        savePayload: {
          profileId: profile.profileId,
          expectedRevision: activeTimer.revision,
          projectId: activeTimer.projectId,
          taskId: activeTimer.taskId,
          connectionId: activeTimer.connectionId,
          targetIssueKey: activeTimer.targetIssueKey,
          durationInput: quitDuration,
          startLocalIso,
          ianaZone,
          description: activeTimer.description || "Saved on quit",
        },
      });
    } catch (error: unknown) {
      // Failed local save prevents exit and preserves the session (JWD-074)
      setQuitErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmQuitPause = async () => {
    setQuitErr("");
    try {
      await confirmAppQuitAction({
        action: "pause_and_quit",
        profileId: profile.profileId,
      });
    } catch (error: unknown) {
      setQuitErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onResolveSleepGap = async (included: boolean) => {
    if (!activeTimer) return;
    setTimerErr("");
    try {
      const gapEnd = Math.floor(Date.now() / 1000);
      const gapStart = Math.max(activeTimer.startedAtEpochSecs, gapEnd - 300);
      const next = await resolveTimerSleepGap({
        profileId: profile.profileId,
        expectedRevision: activeTimer.revision,
        gapStartEpochSecs: gapStart,
        gapEndEpochSecs: gapEnd,
        included,
      });
      setActiveTimer(next);
      setTimerMsg(
        included
          ? `Sleep gap persisted as INCLUDED (rev ${next.revision}).`
          : `Sleep gap persisted as EXCLUDED (rev ${next.revision}).`,
      );
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const projectNameById = new Map(projects.map((p) => [p.projectId, p.name]));

  return (
    <>
      <section className="settings-row" aria-labelledby="active-profile-heading">
        <div>
          <h2 id="active-profile-heading">Active local profile</h2>
          <p>Device-local SQLite workspace. Zero external provider connections required.</p>
        </div>
        <div className="plain-panel">
          <strong id="active-profile-name">{profile.displayName}</strong>
          <p id="active-profile-id" className="detail mono">{profile.profileId}</p>
          <button id="app-explicit-quit-btn" type="button" onClick={onRequestQuit}>
            Quit Worklog Studio
          </button>
        </div>
      </section>

      <section className="settings-row" aria-labelledby="timer-heading">
        <div>
          <h2 id="timer-heading">Persistent Timer &amp; Floating Window (JWD-016 / JWD-017 / JWD-018 / JWD-074)</h2>
          <p>Clock-derived elapsed work time persisted in SQLite. Review saves locally only; closing main hides to tray.</p>
        </div>
        <div className="diagnostic-panel">
          {!activeTimer ? (
            <form onSubmit={onStartTimer} className="button-row">
              <input
                id="timer-desc-input"
                type="text"
                value={timerDescInput}
                onChange={(e) => setTimerDescInput(e.target.value)}
                placeholder="What are you timing?"
              />
              <button id="timer-start-btn" type="submit">Start timer</button>
            </form>
          ) : (
            <div id="active-timer-panel">
              <p id="timer-state-text" role="status" className="mono">
                {activeTimer.sessionId} | state={activeTimer.state} | rev={activeTimer.revision} | elapsed={activeTimer.elapsedWorkSecs}s | pauses={activeTimer.pauseCount}
              </p>
              <div className="button-row">
                <button id="timer-pause-btn" type="button" disabled={activeTimer.state !== "running"} onClick={onPauseTimer}>
                  Pause
                </button>
                <button id="timer-resume-btn" type="button" disabled={activeTimer.state !== "paused"} onClick={onResumeTimer}>
                  Resume
                </button>
                <button id="timer-review-btn" type="button" onClick={onOpenReview}>
                  Stop &amp; Review
                </button>
                <button id="timer-discard-btn" type="button" onClick={() => setDiscardDialogOpen(true)}>
                  Discard
                </button>
                <button
                  id="timer-open-floating-btn"
                  type="button"
                  onClick={() => void openFloatingTimerWindow(profile.profileId)}
                >
                  Open floating timer
                </button>
                <button
                  id="timer-close-floating-btn"
                  type="button"
                  onClick={() => void closeFloatingTimerWindow()}
                >
                  Close floating timer
                </button>
                <button
                  id="timer-sleep-gap-exclude-btn"
                  type="button"
                  onClick={() => void onResolveSleepGap(false)}
                >
                  Exclude wake sleep gap
                </button>
                <button
                  id="timer-sleep-gap-include-btn"
                  type="button"
                  onClick={() => void onResolveSleepGap(true)}
                >
                  Include wake sleep gap
                </button>
              </div>
            </div>
          )}
          {timerMsg && <p id="timer-msg" role="status" className="detail">{timerMsg}</p>}
          {timerErr && <p id="timer-err" role="alert" className="detail">{timerErr}</p>}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="projects-heading">
        <div>
          <h2 id="projects-heading">Local projects &amp; optional tasks</h2>
          <p>Organize offline work without creating external Jira projects. Archiving preserves saved entries.</p>
        </div>
        <div className="diagnostic-panel">
          <form onSubmit={onCreateProject} className="button-row">
            <input
              id="project-name-input"
              type="text"
              value={projectNameInput}
              onChange={(e) => setProjectNameInput(e.target.value)}
              placeholder="New local project name"
            />
            <button id="project-create-btn" type="submit">Add project</button>
          </form>

          {projects.length > 0 && (
            <ul id="project-list">
              {projects.map((p) => (
                <li key={p.projectId}>
                  <button
                    type="button"
                    data-project-select={p.projectId}
                    onClick={() => setSelectedProjectId(p.projectId)}
                  >
                    {p.name}{p.archived ? " [archived]" : ""}
                  </button>{" "}
                  <button type="button" data-project-rename={p.projectId} onClick={() => onRenameSelectedProject(p)}>
                    Rename
                  </button>{" "}
                  <button type="button" data-project-archive={p.projectId} onClick={() => onToggleProjectArchive(p)}>
                    {p.archived ? "Restore" : "Archive"}
                  </button>
                </li>
              ))}
            </ul>
          )}

          {selectedProjectId && (
            <>
              <form onSubmit={onCreateTask} className="button-row">
                <input
                  id="task-title-input"
                  type="text"
                  value={taskTitleInput}
                  onChange={(e) => setTaskTitleInput(e.target.value)}
                  placeholder="Optional task title"
                />
                <button id="task-create-btn" type="submit">Add task</button>
              </form>
              <ul id="task-list">
                {tasks.map((t) => (
                  <li key={t.taskId}>
                    <span>{t.title}{t.archived ? " [archived]" : ""}</span>{" "}
                    <button type="button" data-task-archive={t.taskId} onClick={() => onToggleTaskArchive(t)}>
                      {t.archived ? "Restore" : "Archive"}
                    </button>
                  </li>
                ))}
              </ul>
            </>
          )}
          {projectMessage && <p id="project-message" role="status" className="detail">{projectMessage}</p>}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="quick-entry-heading">
        <div>
          <h2 id="quick-entry-heading">Quick entry — save locally</h2>
          <p>Validates duration and IANA timezone in Rust (`JWD-012`) with zero network calls. Errors retain form values.</p>
        </div>
        <form className="diagnostic-panel" onSubmit={onSaveWorklog}>
          <label htmlFor="entry-project">Project (optional)</label>
          <select
            id="entry-project"
            value={entryProjectId}
            onChange={(e) => setEntryProjectId(e.target.value)}
          >
            <option value="">Unassigned</option>
            {activeProjects.map((p) => (
              <option key={p.projectId} value={p.projectId}>{p.name}</option>
            ))}
          </select>

          {entryProjectId && (
            <>
              <label htmlFor="entry-task">Task (optional)</label>
              <select
                id="entry-task"
                value={entryTaskId}
                onChange={(e) => setEntryTaskId(e.target.value)}
              >
                <option value="">No task</option>
                {entryTasks.map((t) => (
                  <option key={t.taskId} value={t.taskId}>{t.title}</option>
                ))}
              </select>
            </>
          )}

          <label htmlFor="entry-duration">Duration</label>
          <input
            id="entry-duration"
            type="text"
            value={durationInput}
            onChange={(e) => setDurationInput(e.target.value)}
            placeholder="e.g. 1h 30m"
          />

          <label htmlFor="entry-start">Start (local YYYY-MM-DDTHH:MM)</label>
          <input
            id="entry-start"
            type="text"
            value={startLocalIso}
            onChange={(e) => setStartLocalIso(e.target.value)}
          />

          <label htmlFor="entry-zone">IANA timezone</label>
          <input
            id="entry-zone"
            type="text"
            value={ianaZone}
            onChange={(e) => setIanaZone(e.target.value)}
          />

          <label htmlFor="entry-description">Description</label>
          <input
            id="entry-description"
            type="text"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="What did you work on?"
          />

          {entryConnectionId && entryIssueKey && (
            <p id="entry-bound-target" className="detail mono">
              Pre-filled Jira target: {entryIssueKey} (saved locally only until reviewed &amp; confirmed){" "}
              <button
                type="button"
                id="entry-clear-target-btn"
                onClick={() => {
                  setEntryConnectionId(null);
                  setEntryIssueKey(null);
                }}
              >
                Clear target
              </button>
            </p>
          )}

          <div className="button-row">
            <button id="entry-save-btn" type="submit">
              {editingEntry ? "Update draft" : "Save locally"}
            </button>
            {editingEntry && (
              <button type="button" onClick={() => setEditingEntry(null)}>Cancel edit</button>
            )}
          </div>
          {entryStatus && <p id="entry-status" role="status" className="detail">{entryStatus}</p>}
          {entryError && <p id="entry-error" role="alert" className="detail">{entryError}</p>}
        </form>
      </section>

      <section className="settings-row" aria-labelledby="daily-summary-heading">
        <div>
          <h2 id="daily-summary-heading">Daily total &amp; saved entries</h2>
          <p id="daily-scope-label">
            {dailySummary?.scopeLabel ?? "Local entries only; no Jira connection configured"}
          </p>
        </div>
        <div className="diagnostic-panel">
          <form onSubmit={onRefreshSummary} className="button-row">
            <input
              id="summary-date"
              type="text"
              value={summaryDate}
              onChange={(e) => setSummaryDate(e.target.value)}
              aria-label="Summary date YYYY-MM-DD"
            />
            <input
              id="summary-zone"
              type="text"
              value={summaryZone}
              onChange={(e) => setSummaryZone(e.target.value)}
              aria-label="Summary IANA timezone"
            />
            <button id="summary-refresh-btn" type="submit">Update day</button>
          </form>
          <p id="daily-total-value" role="status">
            Daily total ({dailySummary?.localDate ?? summaryDate}, {dailySummary?.ianaZone ?? summaryZone}):{" "}
            <strong>{formatDuration(dailySummary?.totalSeconds ?? 0)}</strong> ({dailySummary?.totalMatchingEntries ?? 0} local entries)
          </p>
          {dailySummary && dailySummary.entries.length > 0 && (
            <ul id="daily-entries-list">
              {dailySummary.entries.map((wl) => (
                <li key={wl.localId}>
                  <strong>{formatDuration(wl.durationSecs)}</strong> —{" "}
                  {wl.projectId ? `[${projectNameById.get(wl.projectId) ?? wl.projectId}] ` : "[Unassigned] "}
                  {wl.description || "(no description)"} | <span className="mono">local draft (unpublished) | rev={wl.revision}</span>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="saved-drafts-heading">
        <div>
          <h2 id="saved-drafts-heading">All saved local drafts ({worklogs.length})</h2>
          <p>Provider-independent durable drafts with stable IDs and revisions.</p>
        </div>
        <div className="diagnostic-panel">
          {worklogs.length === 0 ? (
            <p id="drafts-empty" className="detail">No local drafts saved yet.</p>
          ) : (
            <ul id="drafts-list">
              {worklogs.map((wl) => (
                <li key={wl.localId}>
                  <strong>{formatDuration(wl.durationSecs)}</strong> — {wl.description || "(no description)"} |{" "}
                  <span className="mono">rev={wl.revision} | {wl.draftState} | {wl.startUtc} ({wl.ianaZone})</span>{" "}
                  <button type="button" data-draft-edit={wl.localId} onClick={() => onStartEdit(wl)}>
                    Edit
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="applock-heading">
        <div>
          <h2 id="applock-heading">Settings — Privacy — Optional Windows app lock</h2>
          <p id="applock-disclosure">
            {appLock?.liveDbDisclosure ?? "Optional app lock restricts application commands using Windows verification, but does not encrypt the live SQLite database on disk."}
          </p>
        </div>
        <div className="diagnostic-panel">
          <p id="applock-status" role="status">
            Status: {appLock?.locked ? "Locked" : appLock?.enabled ? "Enabled (unlocked)" : "Disabled"} | Windows verifier:{" "}
            <span className="mono">{appLock?.availability ?? "checking"}</span>
          </p>
          <p id="applock-detail" className="detail">{appLock?.availabilityDetail ?? ""}</p>
          <div className="button-row">
            <button id="applock-enable-btn" type="button" onClick={onEnableLock}>Enable app lock</button>
            <button id="applock-lock-btn" type="button" onClick={onLockNow}>Lock now</button>
            <button id="applock-unlock-btn" type="button" onClick={onUnlockNow}>Unlock</button>
            <button id="applock-disable-btn" type="button" onClick={onDisableLock}>Disable</button>
          </div>
          {appLockMsg && <p id="applock-message" role="alert" className="detail">{appLockMsg}</p>}
        </div>
      </section>

      <JiraWorkspace
        profileId={profile.profileId}
        worklogs={worklogs}
        onRefreshWorkspace={() => void refreshWorkspaceData(profile)}
        onPrefillFromIssue={(connectionId, issueKey) => {
          setEditingEntry(null);
          setEntryConnectionId(connectionId);
          setEntryIssueKey(issueKey);
          setEntryStatus(`Pre-filled Quick Entry for ${issueKey}. Save commits locally only (zero Jira write).`);
          setEntryError("");
        }}
      />

      <OverlayDialog
        id="timer-review-dialog"
        title="Review timer & save locally (zero Jira write)"
        open={activeTimer?.state === "review"}
        onClose={() => void onCancelReview(false)}
      >
        {activeTimer && (
          <form onSubmit={onCommitTimerDraft}>
            <p className="detail mono">
              Session {activeTimer.sessionId} | rev={activeTimer.revision} | derived={activeTimer.elapsedWorkSecs}s
            </p>
            <label htmlFor="timer-review-duration">Duration</label>
            <input
              id="timer-review-duration"
              type="text"
              value={reviewDuration}
              onChange={(e) => setReviewDuration(e.target.value)}
            />
            <label htmlFor="timer-review-desc">Description</label>
            <input
              id="timer-review-desc"
              type="text"
              value={reviewDesc}
              onChange={(e) => setReviewDesc(e.target.value)}
            />
            <label htmlFor="timer-review-switch-next">Optional: switch &amp; start next task immediately</label>
            <input
              id="timer-review-switch-next"
              type="text"
              value={reviewSwitchNextDesc}
              onChange={(e) => setReviewSwitchNextDesc(e.target.value)}
              placeholder="Leave blank to stay idle after saving"
            />
            {timerErr && <p id="timer-review-err" role="alert" className="detail">{timerErr}</p>}
            <div className="button-row">
              <button id="timer-review-cancel-btn" type="button" onClick={() => void onCancelReview(false)}>
                Cancel review (keep paused)
              </button>
              <button id="timer-review-save-btn" type="submit">
                Save locally
              </button>
            </div>
          </form>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="timer-discard-dialog"
        title="Confirm discard active timer"
        open={discardDialogOpen && activeTimer !== null}
        onClose={() => setDiscardDialogOpen(false)}
      >
        <p>Discarding removes the active timer session and creates neither a local worklog nor a Jira write.</p>
        <div className="button-row">
          <button id="timer-discard-cancel-btn" type="button" onClick={() => setDiscardDialogOpen(false)}>
            Cancel
          </button>
          <button id="timer-discard-confirm-btn" type="button" onClick={onConfirmDiscard}>
            Confirm discard
          </button>
        </div>
      </OverlayDialog>

      <OverlayDialog
        id="quit-confirm-dialog"
        title="Active timer running — Explicit Quit (JWD-074)"
        open={quitDialogOpen}
        onClose={() => setQuitDialogOpen(false)}
      >
        <p>Choose how to handle your active timer before exiting. Saving commits locally only (zero Jira writes); a failed save prevents exit.</p>
        <label htmlFor="quit-save-duration">Duration for local save</label>
        <input
          id="quit-save-duration"
          type="text"
          value={quitDuration}
          onChange={(e) => setQuitDuration(e.target.value)}
        />
        {quitErr && <p id="quit-err" role="alert" className="detail">{quitErr}</p>}
        <div className="button-row">
          <button id="quit-save-btn" type="button" onClick={onConfirmQuitSave}>
            Save locally and quit
          </button>
          <button id="quit-pause-btn" type="button" onClick={onConfirmQuitPause}>
            Pause and quit
          </button>
          <button id="quit-cancel-btn" type="button" onClick={() => setQuitDialogOpen(false)}>
            Cancel
          </button>
        </div>
      </OverlayDialog>
    </>
  );
}
