import {
  Archive,
  Clock,
  Edit3,
  ExternalLink,
  FolderPlus,
  Lock,
  Pause,
  Play,
  Plus,
  Power,
  RotateCcw,
  Save,
  Square,
  Trash2,
  Unlock,
} from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  cancelTimerReview,
  closeFloatingTimerWindow,
  confirmAppQuitAction,
  createLocalProject,
  createLocalTask,
  createLocalWorklog,
  createWorkspaceProfile,
  deleteTemplate,
  disableAppLock,
  discardTimerSession,
  enableAppLock,
  getActiveTimer,
  getWorkspaceProfile,
  hasNativeRuntime,
  listLocalProjects,
  listLocalTasks,
  listLocalWorklogs,
  listRecentItems,
  listTemplates,
  lockAppNow,
  openFloatingTimerWindow,
  openTimerReview,
  pauseTimerSession,
  readAppLockStatus,
  readClockNow,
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
  upsertTemplate,
} from "../bridge";
import type {
  ActiveTimer,
  AppLockStatus,
  LocalDailySummary,
  LocalProject,
  LocalTask,
  LocalWorklog,
  RecentItem,
  WorklogTemplate,
  WorkspaceProfile,
} from "../contracts";
import type { ResolvedTheme, ThemePreference } from "../theme";
import { JiraWorkspace } from "./JiraWorkspace";
import { OverlayDialog } from "./OverlayDialog";
import { SummaryWorkspace } from "./SummaryWorkspace";
import {
  Banner,
  Button,
  ConfirmDialog,
  EmptyState,
  Field,
  KeyBadge,
  Panel,
  SegmentedControl,
  StatusBadge,
} from "./ui/Controls";

export type WorkspaceSection = "today" | "projects" | "issues" | "pending" | "summary" | "settings";

interface PersonalWorkspaceProps {
  activeSection: WorkspaceSection;
  onNavigateSection: (next: WorkspaceSection) => void;
  themePreference: ThemePreference;
  resolvedTheme: ResolvedTheme;
  themeOptions: Array<{ value: ThemePreference; label: string; id: string }>;
  onChangeTheme: (next: ThemePreference) => void;
  onStatusMetaChange: (meta: {
    profileName: string;
    locked: boolean;
    draftCount: number;
    dailyTotalText: string;
  }) => void;
}

function formatDuration(secs: number): string {
  const hrs = Math.floor(secs / 3600);
  const mins = Math.floor((secs % 3600) / 60);
  if (hrs > 0 && mins > 0) return `${hrs}h ${mins}m`;
  if (hrs > 0) return `${hrs}h`;
  return `${mins}m`;
}

function formatClock(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export function PersonalWorkspace({
  activeSection,
  onNavigateSection,
  themePreference,
  resolvedTheme,
  themeOptions,
  onChangeTheme,
  onStatusMetaChange,
}: PersonalWorkspaceProps) {
  const native = hasNativeRuntime();
  const [loading, setLoading] = useState(native);
  // Bumped after unlocking at startup, to load the workspace that was withheld.
  const [unlockCount, setUnlockCount] = useState(0);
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
  const [startLocalIso, setStartLocalIso] = useState("");
  const [ianaZone, setIanaZone] = useState("UTC");
  const [description, setDescription] = useState("");
  const [editingEntry, setEditingEntry] = useState<LocalWorklog | null>(null);
  const [today, setToday] = useState("");
  const [entryError, setEntryError] = useState("");
  const [entryStatus, setEntryStatus] = useState("");

  const [summaryDate, setSummaryDate] = useState("");
  const [summaryZone, setSummaryZone] = useState("UTC");
  const [dailySummary, setDailySummary] = useState<LocalDailySummary | null>(null);

  const [appLock, setAppLock] = useState<AppLockStatus | null>(null);
  const [appLockMsg, setAppLockMsg] = useState("");

  const [activeTimer, setActiveTimer] = useState<ActiveTimer | null>(null);
  const [timerDescInput, setTimerDescInput] = useState("");
  const [timerMsg, setTimerMsg] = useState("");
  const [timerErr, setTimerErr] = useState("");
  const [reviewDuration, setReviewDuration] = useState("");
  const [reviewDesc, setReviewDesc] = useState("");
  const [reviewSwitchNextDesc, setReviewSwitchNextDesc] = useState("");
  const [discardDialogOpen, setDiscardDialogOpen] = useState(false);
  const [quitDialogOpen, setQuitDialogOpen] = useState(false);
  const [quitDuration, setQuitDuration] = useState("");
  const [quitErr, setQuitErr] = useState("");

  const [templates, setTemplates] = useState<WorklogTemplate[]>([]);
  const [tplName, setTplName] = useState("");
  const [tplDuration, setTplDuration] = useState("30m");
  const [tplIssueKey, setTplIssueKey] = useState("");
  const [tplDesc, setTplDesc] = useState("");
  const [tplMsg, setTplMsg] = useState("");
  const [tplErr, setTplErr] = useState("");
  const [recentItems, setRecentItems] = useState<RecentItem[]>([]);

  const refreshWorkspaceData = useCallback(
    async (prof: WorkspaceProfile, dateOverride?: string, zoneOverride?: string) => {
      const date = dateOverride ?? summaryDate;
      const [projList, wlList, summary, lockStat, timerStat, tplList, recList] = await Promise.all([
        listLocalProjects(prof.profileId, true),
        listLocalWorklogs(prof.profileId),
        date
          ? readLocalDailySummary(prof.profileId, date, zoneOverride ?? summaryZone)
          : Promise.resolve(null),
        readAppLockStatus(),
        getActiveTimer(prof.profileId),
        listTemplates(prof.profileId),
        listRecentItems(prof.profileId),
      ]);
      setProjects(projList);
      setWorklogs(wlList);
      setDailySummary(summary);
      setAppLock(lockStat);
      setActiveTimer(timerStat);
      setTemplates(tplList);
      setRecentItems(recList);
    },
    [summaryDate, summaryZone],
  );

  useEffect(() => {
    onStatusMetaChange({
      profileName: profile?.displayName ?? "No local profile",
      locked: Boolean(appLock?.locked),
      draftCount: worklogs.length,
      dailyTotalText: formatDuration(dailySummary?.totalSeconds ?? 0),
    });
  }, [profile, appLock, worklogs.length, dailySummary, onStatusMetaChange]);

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
        // The tray path must offer the real elapsed time, not a default.
        void getWorkspaceProfile()
          .then((current) => (current ? getActiveTimer(current.profileId) : null))
          .then((timer) => {
            if (!active) return;
            setActiveTimer(timer);
            setQuitDuration(timer?.suggestedDurationInput ?? "");
            setQuitDialogOpen(true);
          })
          .catch((error: unknown) => {
            if (!active) return;
            setQuitDuration("");
            setQuitErr(error instanceof Error ? error.message : String(error));
            setQuitDialogOpen(true);
          });
      });
    })();
    return () => {
      active = false;
      unlistenTimer?.();
      unlistenQuit?.();
    };
  }, [native]);

  useEffect(() => {
    if (!native || !profile || activeTimer?.state !== "running") return;
    let active = true;
    const id = window.setInterval(() => {
      void getActiveTimer(profile.profileId)
        .then((next) => {
          if (active) setActiveTimer(next);
        })
        .catch(() => {});
    }, 1000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, [native, profile, activeTimer?.state]);

  useEffect(() => {
    if (!native) return;
    let active = true;
    void (async () => {
      try {
        const lockStat = await readAppLockStatus();
        if (!active) return;
        setAppLock(lockStat);
        if (lockStat.locked) return;
        const now = await readClockNow();
        if (!active) return;
        const date = now.localIso.slice(0, 10);
        setToday(date);
        setIanaZone(now.ianaZone);
        setSummaryZone(now.ianaZone);
        setSummaryDate(date);
        setStartLocalIso(now.localIso);
        const existing = await getWorkspaceProfile();
        if (!active) return;
        setProfile(existing);
        if (existing) {
          await refreshWorkspaceData(existing, date, now.ianaZone);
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
    // Load once per unlock: date and zone edits refresh explicitly and must not reset the form.
  }, [native, unlockCount]);

  // A session reopened in review state gets its elapsed time as the proposed duration.
  useEffect(() => {
    if (activeTimer?.state === "review") {
      setReviewDuration((current) => current || activeTimer.suggestedDurationInput);
    } else if (!activeTimer) {
      setReviewDuration("");
    }
  }, [activeTimer?.sessionId, activeTimer?.state]);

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
      <div className="page-pad">
        <Panel
          title="Offline Personal Workspace"
          subtitle="SQLite storage and provider connections run exclusively in the Windows desktop build."
        >
          <Banner tone="info">
            Browser preview mode — launch the Windows desktop application to create a local
            profile, manage projects, track time, and stage optional Jira updates.
          </Banner>
        </Panel>
      </div>
    );
  }

  if (loading) {
    return (
      <div className="page-pad">
        <p id="workspace-loading" role="status">
          Loading local workspace…
        </p>
      </div>
    );
  }

  if (!profile && appLock?.locked) {
    const onUnlockToLoad = async () => {
      setAppLockMsg("");
      try {
        const next = await unlockAppNow();
        setAppLock(next);
        if (!next.locked) {
          setLoading(true);
          setUnlockCount((count) => count + 1);
        }
      } catch (error: unknown) {
        setAppLockMsg(error instanceof Error ? error.message : String(error));
      }
    };

    return (
      <div className="page-pad">
        <Panel title="Worklog Studio is locked" subtitle={appLock.liveDbDisclosure}>
          <div className="panel-body">
            <p className="detail-text">{appLock.availabilityDetail}</p>
            <div className="btn-row">
              <Button id="applock-gate-unlock-btn" variant="primary" size="lg" onClick={onUnlockToLoad}>
                <Unlock aria-hidden="true" />
                <span>Unlock with Windows</span>
              </Button>
            </div>
            {appLockMsg && (
              <Banner id="applock-gate-message" tone="warn">
                {appLockMsg}
              </Banner>
            )}
          </div>
        </Panel>
      </div>
    );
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
      <div className="page-pad">
        <Panel
          title="Create local personal workspace"
          subtitle="Works 100% offline. No hosted account, email verification, or Jira connection is required."
        >
          <form onSubmit={onCreateProfile} className="panel-body">
            <Field
              label="Profile display name"
              htmlFor="profile-name-input"
              error={profileError || undefined}
            >
              <input
                id="profile-name-input"
                type="text"
                value={profileNameInput}
                onChange={(e) => setProfileNameInput(e.target.value)}
                placeholder="e.g. Rusiru (Local)"
                aria-invalid={Boolean(profileError)}
              />
            </Field>
            <div className="btn-row">
              <Button id="profile-create-btn" type="submit" variant="primary" size="lg">
                Create local profile
              </Button>
            </div>
          </form>
        </Panel>
      </div>
    );
  }

  const activeProjects = projects.filter((p) => !p.archived);
  const projectNameById = new Map(projects.map((p) => [p.projectId, p.name]));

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
      const renamed = await renameLocalProject(
        profile.profileId,
        proj.projectId,
        `${proj.name} (Renamed)`,
      );
      setProjectMessage(`Renamed project to "${renamed.name}".`);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setProjectMessage(error instanceof Error ? error.message : String(error));
    }
  };

  const onToggleProjectArchive = async (proj: LocalProject) => {
    setProjectMessage("");
    try {
      const updated = await setLocalProjectArchived(
        profile.profileId,
        proj.projectId,
        !proj.archived,
      );
      setProjectMessage(
        updated.archived ? `Archived "${updated.name}".` : `Restored "${updated.name}".`,
      );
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
          startLocalIso:
            startLocalIso === editingEntry.startLocalIso && ianaZone === editingEntry.ianaZone
              ? editingEntry.startUtc
              : startLocalIso,
          ianaZone,
          description,
        });
        setEntryStatus(`Saved locally (updated ${formatDuration(updated.durationSecs)}).`);
        setEditingEntry(null);
        await resetStartToNow();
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
            ? `Saved locally for ${created.targetIssueKey} (unpublished; zero remote changes).`
            : `Saved locally (${formatDuration(created.durationSecs)}, unpublished).`,
        );
      }
      setDescription("");
      setEntryConnectionId(null);
      setEntryIssueKey(null);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setEntryError(error instanceof Error ? error.message : String(error));
    }
  };

  // After editing, a new entry must not silently inherit the edited entry's start.
  const resetStartToNow = async () => {
    const now = await readClockNow();
    setStartLocalIso(now.localIso);
    setIanaZone(now.ianaZone);
  };

  const onCancelEdit = () => {
    setEditingEntry(null);
    setDurationInput("");
    setDescription("");
    setEntryStatus("");
    void resetStartToNow().catch((error: unknown) => setEntryError(String(error)));
  };

  const onStartEdit = (wl: LocalWorklog) => {
    setEditingEntry(wl);
    setEntryProjectId(wl.projectId ?? "");
    setEntryTaskId(wl.taskId ?? "");
    setDurationInput(formatDuration(wl.durationSecs));
    setStartLocalIso(wl.startLocalIso);
    setIanaZone(wl.ianaZone);
    setDescription(wl.description);
    setEntryError("");
    setEntryStatus("Editing saved local draft.");
    onNavigateSection("today");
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
      setTimerMsg("Timer started locally.");
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onPauseTimer = async () => {
    setTimerErr("");
    try {
      const t = await pauseTimerSession(profile.profileId);
      setActiveTimer(t);
      setTimerMsg(`Timer paused (${t.pauseCount} pause${t.pauseCount === 1 ? "" : "s"}).`);
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onResumeTimer = async () => {
    setTimerErr("");
    try {
      const t = await resumeTimerSession(profile.profileId);
      setActiveTimer(t);
      setTimerMsg("Timer resumed.");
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
      setTimerMsg(`Review cancelled; timer kept (${t.state}).`);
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
        startLocalIso: activeTimer.startedAtUtc,
        ianaZone,
        description: reviewDesc,
        switchNext: reviewSwitchNextDesc.trim()
          ? { description: reviewSwitchNextDesc.trim() }
          : null,
      });
      setActiveTimer(res.nextTimer);
      setTimerMsg(
        res.nextTimer
          ? "Saved locally and started next timer."
          : "Saved locally (unpublished; zero Jira writes).",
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
        setQuitDuration(res.activeTimer?.suggestedDurationInput ?? "");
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
          startLocalIso: activeTimer.startedAtUtc,
          ianaZone,
          description: activeTimer.description || "Saved on quit",
        },
      });
    } catch (error: unknown) {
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
      setTimerMsg(included ? "Sleep gap included in timer." : "Sleep gap excluded from timer.");
    } catch (error: unknown) {
      setTimerErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onSaveTemplate = async (e: FormEvent) => {
    e.preventDefault();
    setTplErr("");
    setTplMsg("");
    try {
      const saved = await upsertTemplate({
        profileId: profile.profileId,
        name: tplName,
        projectId: entryProjectId || null,
        taskId: entryTaskId || null,
        connectionId: entryConnectionId,
        targetIssueKey: tplIssueKey.trim() || entryIssueKey,
        durationInput: tplDuration,
        description: tplDesc,
      });
      setTplName("");
      setTplIssueKey("");
      setTplDesc("");
      setTplMsg(`Saved template "${saved.name}".`);
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setTplErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onApplyTemplate = (tpl: WorklogTemplate) => {
    setEditingEntry(null);
    setEntryProjectId(tpl.projectId ?? "");
    setEntryTaskId(tpl.taskId ?? "");
    setEntryConnectionId(tpl.connectionId);
    setEntryIssueKey(tpl.targetIssueKey);
    setDurationInput(tpl.durationInput);
    setDescription(tpl.description);
    setEntryError("");
    setEntryStatus(`Applied template "${tpl.name}" to Quick Entry (review before saving locally).`);
  };

  const onDeleteTemplate = async (templateId: string) => {
    setTplErr("");
    setTplMsg("");
    try {
      await deleteTemplate(profile.profileId, templateId);
      setTplMsg("Deleted template (worklogs and active timer untouched).");
      await refreshWorkspaceData(profile);
    } catch (error: unknown) {
      setTplErr(error instanceof Error ? error.message : String(error));
    }
  };

  return (
    <>
      {activeSection === "today" && (
        <>
          <div className="kpi-strip" aria-label="Local workspace overview">
            <div className="kpi-cell">
              <span className="kpi-label">Daily Total</span>
              <span className="kpi-value" id="daily-total-kpi">
                {formatDuration(dailySummary?.totalSeconds ?? 0)}
              </span>
              <span className="kpi-sub">
                {dailySummary?.localDate ?? summaryDate} ({dailySummary?.ianaZone ?? summaryZone})
              </span>
            </div>
            <div className="kpi-cell">
              <span className="kpi-label">Local Drafts</span>
              <span className="kpi-value">{worklogs.length}</span>
              <span className="kpi-sub">Saved locally, unpublished</span>
            </div>
            <div className="kpi-cell">
              <span className="kpi-label">Local Projects</span>
              <span className="kpi-value">{activeProjects.length}</span>
              <span className="kpi-sub">{projects.length} total including archived</span>
            </div>
            <div className="kpi-cell">
              <span className="kpi-label">Active Timer</span>
              <span className="kpi-value">
                {activeTimer ? formatClock(activeTimer.elapsedWorkSecs) : "Idle"}
              </span>
              <span className="kpi-sub">
                {activeTimer ? `${activeTimer.state} · local session` : "Ready to start"}
              </span>
            </div>
          </div>

          <div className="page-pad">
            {/* Timer Bar */}
            <Panel
              id="timer-section"
              title="Timer"
              subtitle="Clock-derived elapsed work time stored locally. Stopping opens review and saves locally only."
            >
              {!activeTimer ? (
                <form onSubmit={onStartTimer} className="btn-row">
                  <input
                    id="timer-desc-input"
                    type="text"
                    value={timerDescInput}
                    onChange={(e) => setTimerDescInput(e.target.value)}
                    placeholder="What are you timing?"
                    aria-label="Timer description"
                  />
                  <Button id="timer-start-btn" type="submit" variant="primary">
                    <Play aria-hidden="true" />
                    <span>Start timer</span>
                  </Button>
                </form>
              ) : (
                <div id="active-timer-panel" className="btn-row">
                  <div
                    className="timer-chip"
                    data-paused={activeTimer.state === "paused" ? "true" : "false"}
                  >
                    <KeyBadge>{activeTimer.targetIssueKey ?? "Local"}</KeyBadge>
                    <span id="timer-elapsed-display" className="timer-elapsed">
                      {formatClock(activeTimer.elapsedWorkSecs)}
                    </span>
                    <StatusBadge
                      tone={
                        activeTimer.state === "running"
                          ? "accent"
                          : activeTimer.state === "paused"
                            ? "warn"
                            : "neutral"
                      }
                    >
                      <span id="timer-state-text" role="status">
                        {activeTimer.state}
                      </span>
                    </StatusBadge>
                  </div>
                  <Button
                    id="timer-pause-btn"
                    size="sm"
                    disabled={activeTimer.state !== "running"}
                    onClick={onPauseTimer}
                  >
                    <Pause aria-hidden="true" />
                    <span>Pause</span>
                  </Button>
                  <Button
                    id="timer-resume-btn"
                    size="sm"
                    variant="primary"
                    disabled={activeTimer.state !== "paused"}
                    onClick={onResumeTimer}
                  >
                    <Play aria-hidden="true" />
                    <span>Resume</span>
                  </Button>
                  <Button id="timer-review-btn" size="sm" onClick={onOpenReview}>
                    <Square aria-hidden="true" />
                    <span>Stop &amp; Review</span>
                  </Button>
                  <Button
                    id="timer-discard-btn"
                    size="sm"
                    variant="danger"
                    onClick={() => setDiscardDialogOpen(true)}
                  >
                    <Trash2 aria-hidden="true" />
                    <span>Discard</span>
                  </Button>
                  <Button
                    id="timer-open-floating-btn"
                    size="sm"
                    variant="ghost"
                    onClick={() => void openFloatingTimerWindow(profile.profileId)}
                  >
                    <ExternalLink aria-hidden="true" />
                    <span>Floating window</span>
                  </Button>
                  <Button
                    id="timer-close-floating-btn"
                    size="sm"
                    variant="ghost"
                    onClick={() => void closeFloatingTimerWindow()}
                  >
                    Close floating
                  </Button>
                  <Button
                    id="timer-sleep-gap-exclude-btn"
                    size="sm"
                    variant="ghost"
                    onClick={() => void onResolveSleepGap(false)}
                  >
                    Exclude sleep gap
                  </Button>
                  <Button
                    id="timer-sleep-gap-include-btn"
                    size="sm"
                    variant="ghost"
                    onClick={() => void onResolveSleepGap(true)}
                  >
                    Include sleep gap
                  </Button>
                </div>
              )}
              {timerMsg && (
                <Banner id="timer-msg" tone="info">
                  {timerMsg}
                </Banner>
              )}
              {timerErr && (
                <Banner id="timer-err" tone="err">
                  {timerErr}
                </Banner>
              )}
            </Panel>

            {/* Quick Local Entry */}
            <Panel
              title={editingEntry ? "Edit local worklog draft" : "Quick entry — save locally"}
              subtitle="Validates duration and IANA timezone locally with zero network calls."
            >
              <form onSubmit={onSaveWorklog} className="panel-body">
                <div className="form-grid-3">
                  <Field label="Duration" htmlFor="entry-duration">
                    <input
                      id="entry-duration"
                      type="text"
                      className="mono"
                      value={durationInput}
                      onChange={(e) => setDurationInput(e.target.value)}
                      placeholder="e.g. 1h 30m"
                    />
                  </Field>
                  <Field label="Start (YYYY-MM-DDTHH:MM)" htmlFor="entry-start">
                    <input
                      id="entry-start"
                      type="text"
                      className="mono"
                      value={startLocalIso}
                      onChange={(e) => setStartLocalIso(e.target.value)}
                    />
                  </Field>
                  <Field label="IANA timezone" htmlFor="entry-zone">
                    <input
                      id="entry-zone"
                      type="text"
                      className="mono"
                      value={ianaZone}
                      onChange={(e) => setIanaZone(e.target.value)}
                    />
                  </Field>
                </div>

                <div className="form-grid-2">
                  <Field label="Project (optional)" htmlFor="entry-project">
                    <select
                      id="entry-project"
                      value={entryProjectId}
                      onChange={(e) => setEntryProjectId(e.target.value)}
                    >
                      <option value="">Unassigned</option>
                      {activeProjects.map((p) => (
                        <option key={p.projectId} value={p.projectId}>
                          {p.name}
                        </option>
                      ))}
                    </select>
                  </Field>

                  {entryProjectId ? (
                    <Field label="Task (optional)" htmlFor="entry-task">
                      <select
                        id="entry-task"
                        value={entryTaskId}
                        onChange={(e) => setEntryTaskId(e.target.value)}
                      >
                        <option value="">No task</option>
                        {entryTasks.map((t) => (
                          <option key={t.taskId} value={t.taskId}>
                            {t.title}
                          </option>
                        ))}
                      </select>
                    </Field>
                  ) : (
                    <Field label="Description" htmlFor="entry-description">
                      <input
                        id="entry-description"
                        type="text"
                        value={description}
                        onChange={(e) => setDescription(e.target.value)}
                        placeholder="What did you work on?"
                      />
                    </Field>
                  )}
                </div>

                {entryProjectId && (
                  <Field label="Description" htmlFor="entry-description">
                    <input
                      id="entry-description"
                      type="text"
                      value={description}
                      onChange={(e) => setDescription(e.target.value)}
                      placeholder="What did you work on?"
                    />
                  </Field>
                )}

                {entryConnectionId && entryIssueKey && (
                  <Banner id="entry-bound-target" tone="info">
                    <span>
                      Linked destination: <KeyBadge>{entryIssueKey}</KeyBadge> (saved locally only
                      until reviewed and confirmed in Pending).
                    </span>{" "}
                    <Button
                      id="entry-clear-target-btn"
                      size="sm"
                      variant="ghost"
                      onClick={() => {
                        setEntryConnectionId(null);
                        setEntryIssueKey(null);
                      }}
                    >
                      Clear target
                    </Button>
                  </Banner>
                )}

                <div className="btn-row">
                  <Button id="entry-save-btn" type="submit" variant="primary">
                    <Save aria-hidden="true" />
                    <span>{editingEntry ? "Update local draft" : "Save locally"}</span>
                  </Button>
                  {editingEntry && (
                    <Button onClick={onCancelEdit}>Cancel edit</Button>
                  )}
                </div>
                {entryStatus && (
                  <Banner id="entry-status" tone="ok">
                    {entryStatus}
                  </Banner>
                )}
                {entryError && (
                  <Banner id="entry-error" tone="err">
                    {entryError}
                  </Banner>
                )}
              </form>
            </Panel>

            {/* Reusable Worklog Templates & Recents */}
            <Panel
              id="templates-panel"
              title={`Worklog templates (${templates.length})`}
              subtitle="Apply a template to pre-fill Quick Entry for review without saving or publishing."
            >
              <form onSubmit={onSaveTemplate} className="form-grid-3">
                <Field label="Template name" htmlFor="tpl-name-input">
                  <input
                    id="tpl-name-input"
                    type="text"
                    value={tplName}
                    onChange={(e) => setTplName(e.target.value)}
                    placeholder="e.g. Daily standup"
                  />
                </Field>
                <Field label="Duration" htmlFor="tpl-dur-input">
                  <input
                    id="tpl-dur-input"
                    type="text"
                    className="mono"
                    value={tplDuration}
                    onChange={(e) => setTplDuration(e.target.value)}
                    placeholder="e.g. 30m"
                  />
                </Field>
                <Field label="Optional issue key" htmlFor="tpl-key-input">
                  <input
                    id="tpl-key-input"
                    type="text"
                    className="mono"
                    value={tplIssueKey}
                    onChange={(e) => setTplIssueKey(e.target.value)}
                    placeholder="e.g. WLS-201"
                  />
                </Field>
                <Field label="Description" htmlFor="tpl-desc-input">
                  <input
                    id="tpl-desc-input"
                    type="text"
                    value={tplDesc}
                    onChange={(e) => setTplDesc(e.target.value)}
                    placeholder="Default description"
                  />
                </Field>
                <div className="btn-row">
                  <Button id="tpl-save-btn" type="submit" variant="primary" size="sm">
                    <Plus aria-hidden="true" />
                    <span>Save template</span>
                  </Button>
                </div>
              </form>
              {tplMsg && (
                <Banner id="tpl-msg" tone="ok">
                  {tplMsg}
                </Banner>
              )}
              {tplErr && (
                <Banner id="tpl-err" tone="err">
                  {tplErr}
                </Banner>
              )}
              {templates.length > 0 && (
                <ul id="templates-list" className="list-rows">
                  {templates.map((tpl) => (
                    <li key={tpl.templateId} className="list-row">
                      <div className="list-row-main">
                        <span className="list-row-title">{tpl.name}</span>
                        <span className="list-row-meta mono">
                          {tpl.durationInput}
                          {tpl.targetIssueKey ? ` · ${tpl.targetIssueKey}` : ""}
                          {tpl.description ? ` · ${tpl.description}` : ""}
                        </span>
                      </div>
                      <div className="btn-row">
                        <Button
                          size="sm"
                          variant="primary"
                          data-apply-template={tpl.templateId}
                          onClick={() => onApplyTemplate(tpl)}
                        >
                          Apply
                        </Button>
                        <Button
                          size="sm"
                          variant="ghost"
                          data-delete-template={tpl.templateId}
                          onClick={() => void onDeleteTemplate(tpl.templateId)}
                        >
                          <Trash2 aria-hidden="true" />
                        </Button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
              {recentItems.length > 0 && (
                <div className="btn-row" id="local-recents-strip">
                  <span className="detail-text">Recent items:</span>
                  {recentItems.map((r) => (
                    <Button
                      key={r.recentId}
                      size="sm"
                      variant="ghost"
                      onClick={() => {
                        if (r.scopeKind === "external_item") {
                          setEntryConnectionId(r.connectionId);
                          setEntryIssueKey(r.scopeId);
                        } else {
                          setEntryTaskId(r.scopeId);
                        }
                        setEntryStatus(`Selected recent item ${r.label} (local save only).`);
                      }}
                    >
                      <KeyBadge>{r.label}</KeyBadge>
                    </Button>
                  ))}
                </div>
              )}
            </Panel>

            {/* Daily Total & Saved Drafts */}
            <Panel
              title="Daily total & saved local drafts"
              subtitle={
                dailySummary?.scopeLabel ?? "Local entries only; no Jira connection configured"
              }
              actions={
                <form onSubmit={onRefreshSummary} className="btn-row">
                  <input
                    id="summary-date"
                    type="text"
                    className="mono"
                    value={summaryDate}
                    onChange={(e) => setSummaryDate(e.target.value)}
                    aria-label="Summary date YYYY-MM-DD"
                  />
                  <input
                    id="summary-zone"
                    type="text"
                    className="mono"
                    value={summaryZone}
                    onChange={(e) => setSummaryZone(e.target.value)}
                    aria-label="Summary IANA timezone"
                  />
                  <Button id="summary-refresh-btn" type="submit" size="sm">
                    Update day
                  </Button>
                </form>
              }
              noBodyPad
            >
              <div className="toolbar">
                <span id="daily-total-value" role="status" className="mono">
                  Daily total ({dailySummary?.localDate ?? summaryDate},{" "}
                  {dailySummary?.ianaZone ?? summaryZone}):{" "}
                  <strong>{formatDuration(dailySummary?.totalSeconds ?? 0)}</strong> (
                  {dailySummary?.totalMatchingEntries ?? 0} entries)
                </span>
                <span id="daily-scope-label" className="detail-text">
                  {dailySummary?.scopeLabel ?? "Local entries only"}
                </span>
              </div>

              {worklogs.length === 0 ? (
                <EmptyState
                  icon={<Clock size={24} aria-hidden="true" />}
                  title="No local drafts saved yet"
                  description="Use Quick entry or start the timer above to record work offline."
                />
              ) : (
                <ul id="drafts-list" className="list-rows">
                  {worklogs.map((wl) => (
                    <li key={wl.localId} className="list-row">
                      <div className="list-row-main">
                        <div className="list-row-title">
                          {wl.description || "(no description)"}
                        </div>
                        <div className="list-row-meta">
                          <KeyBadge>
                            {wl.targetIssueKey
                              ? wl.targetIssueKey
                              : wl.projectId
                                ? (projectNameById.get(wl.projectId) ?? "Project")
                                : "Unassigned"}
                          </KeyBadge>
                          <StatusBadge tone="neutral">Saved locally · {wl.draftState}</StatusBadge>
                          <span className="mono">
                            {wl.startUtc} ({wl.ianaZone})
                          </span>
                        </div>
                      </div>
                      <div className="btn-row">
                        <span className="mono">
                          <strong>{formatDuration(wl.durationSecs)}</strong>
                        </span>
                        <Button
                          size="sm"
                          variant="ghost"
                          data-draft-edit={wl.localId}
                          onClick={() => onStartEdit(wl)}
                        >
                          <Edit3 aria-hidden="true" />
                          <span>Edit</span>
                        </Button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </Panel>
          </div>
        </>
      )}

      {activeSection === "projects" && (
        <div className="page-pad">
          <Panel
            title="Local projects & optional tasks"
            subtitle="Organize offline work without creating external Jira projects. Archiving preserves saved entries."
          >
            <form onSubmit={onCreateProject} className="btn-row">
              <input
                id="project-name-input"
                type="text"
                value={projectNameInput}
                onChange={(e) => setProjectNameInput(e.target.value)}
                placeholder="New local project name"
                aria-label="New local project name"
              />
              <Button id="project-create-btn" type="submit" variant="primary">
                <FolderPlus aria-hidden="true" />
                <span>Add project</span>
              </Button>
            </form>

            {projectMessage && (
              <Banner id="project-message" tone="info">
                {projectMessage}
              </Banner>
            )}

            {projects.length === 0 ? (
              <EmptyState
                title="No local projects yet"
                description="Create a project to group offline entries, or log unassigned entries directly."
              />
            ) : (
              <ul id="project-list" className="list-rows">
                {projects.map((p) => (
                  <li
                    key={p.projectId}
                    className={`list-row ${selectedProjectId === p.projectId ? "selected" : ""}`}
                  >
                    <div className="list-row-main">
                      <span className="list-row-title">{p.name}</span>
                      <div className="list-row-meta">
                        <StatusBadge tone={p.archived ? "warn" : "ok"}>
                          {p.archived ? "Archived" : "Active"}
                        </StatusBadge>
                      </div>
                    </div>
                    <div className="btn-row">
                      <Button
                        size="sm"
                        variant={selectedProjectId === p.projectId ? "primary" : "default"}
                        data-project-select={p.projectId}
                        onClick={() => setSelectedProjectId(p.projectId)}
                      >
                        Tasks
                      </Button>
                      <Button
                        size="sm"
                        variant="ghost"
                        data-project-rename={p.projectId}
                        onClick={() => onRenameSelectedProject(p)}
                      >
                        Rename
                      </Button>
                      <Button
                        size="sm"
                        variant="ghost"
                        data-project-archive={p.projectId}
                        onClick={() => onToggleProjectArchive(p)}
                      >
                        {p.archived ? <RotateCcw aria-hidden="true" /> : <Archive aria-hidden="true" />}
                        <span>{p.archived ? "Restore" : "Archive"}</span>
                      </Button>
                    </div>
                  </li>
                ))}
              </ul>
            )}

            {selectedProjectId && (
              <Panel
                title={`Tasks in ${projectNameById.get(selectedProjectId) ?? "selected project"}`}
                subtitle="Optional sub-items for local entries."
              >
                <form onSubmit={onCreateTask} className="btn-row">
                  <input
                    id="task-title-input"
                    type="text"
                    value={taskTitleInput}
                    onChange={(e) => setTaskTitleInput(e.target.value)}
                    placeholder="Optional task title"
                    aria-label="Optional task title"
                  />
                  <Button id="task-create-btn" type="submit" variant="primary" size="sm">
                    <Plus aria-hidden="true" />
                    <span>Add task</span>
                  </Button>
                </form>
                <ul id="task-list" className="list-rows">
                  {tasks.map((t) => (
                    <li key={t.taskId} className="list-row">
                      <span className="list-row-title">
                        {t.title} {t.archived ? "(archived)" : ""}
                      </span>
                      <Button
                        size="sm"
                        variant="ghost"
                        data-task-archive={t.taskId}
                        onClick={() => onToggleTaskArchive(t)}
                      >
                        {t.archived ? "Restore" : "Archive"}
                      </Button>
                    </li>
                  ))}
                </ul>
              </Panel>
            )}
          </Panel>
        </div>
      )}

      {(activeSection === "issues" || activeSection === "pending") && (
        <JiraWorkspace
          profileId={profile.profileId}
          worklogs={worklogs}
          mode={activeSection}
          deviceZone={summaryZone}
          onRefreshWorkspace={() => void refreshWorkspaceData(profile)}
          onPrefillFromIssue={(connectionId, issueKey) => {
            setEditingEntry(null);
            setEntryConnectionId(connectionId);
            setEntryIssueKey(issueKey);
            setEntryStatus(
              `Pre-filled Quick Entry for ${issueKey}. Save commits locally only (zero Jira write).`,
            );
            setEntryError("");
            onNavigateSection("today");
          }}
        />
      )}

      {activeSection === "summary" && (
        <SummaryWorkspace
          profileId={profile.profileId}
          today={today}
          deviceZone={summaryZone}
          onLogForDate={(localDate, connId, issueKey) => {
            setEditingEntry(null);
            setStartLocalIso(`${localDate}T09:00`);
            setEntryConnectionId(connId);
            setEntryIssueKey(issueKey);
            setEntryStatus(
              issueKey
                ? `Pre-filled Quick Entry for ${issueKey} on ${localDate} (local save only).`
                : `Pre-filled Quick Entry for ${localDate} (local save only).`,
            );
            setEntryError("");
            onNavigateSection("today");
          }}
        />
      )}

      {activeSection === "settings" && (
        <div className="page-pad">
          <Panel
            title="Appearance"
            subtitle="Session-only theme preference. Applies to main and floating timer windows together without recreating the timer or making network calls."
          >
            <div className="btn-row">
              <SegmentedControl
                ariaLabel="Theme preference (session only)"
                value={themePreference}
                options={themeOptions}
                onChange={onChangeTheme}
              />
              <StatusBadge tone="neutral">
                Active: {resolvedTheme} (session-only; restart persistence upcoming)
              </StatusBadge>
            </div>
          </Panel>

          <Panel
            title="Active local profile"
            subtitle="Device-local SQLite workspace. Zero external provider connections required."
          >
            <dl className="kv-grid">
              <dt>Display name</dt>
              <dd id="active-profile-name">
                <strong>{profile.displayName}</strong>
              </dd>
              <dt>Profile ID</dt>
              <dd id="active-profile-id" className="mono">
                {profile.profileId}
              </dd>
            </dl>
            <div className="btn-row">
              <Button id="app-explicit-quit-btn" variant="danger" onClick={onRequestQuit}>
                <Power aria-hidden="true" />
                <span>Quit Worklog Studio</span>
              </Button>
            </div>
          </Panel>

          <Panel
            title="Privacy — Optional Windows app lock"
            subtitle={
              appLock?.liveDbDisclosure ??
              "Optional app lock restricts application commands using Windows verification, but does not encrypt the live SQLite database on disk."
            }
          >
            <p id="applock-status" role="status">
              Status:{" "}
              <StatusBadge
                tone={appLock?.locked ? "warn" : appLock?.enabled ? "ok" : "neutral"}
              >
                {appLock?.locked ? "Locked" : appLock?.enabled ? "Enabled (unlocked)" : "Disabled"}
              </StatusBadge>{" "}
              <span className="detail-text mono">
                Verifier: {appLock?.availability ?? "checking"}
              </span>
            </p>
            <p id="applock-detail" className="detail-text">
              {appLock?.availabilityDetail ?? ""}
            </p>
            <div className="btn-row">
              <Button id="applock-enable-btn" onClick={onEnableLock}>
                <Lock aria-hidden="true" />
                <span>Enable app lock</span>
              </Button>
              <Button id="applock-lock-btn" onClick={onLockNow}>
                Lock now
              </Button>
              <Button id="applock-unlock-btn" onClick={onUnlockNow}>
                <Unlock aria-hidden="true" />
                <span>Unlock</span>
              </Button>
              <Button id="applock-disable-btn" variant="ghost" onClick={onDisableLock}>
                Disable
              </Button>
            </div>
            {appLockMsg && (
              <Banner id="applock-message" tone="warn">
                {appLockMsg}
              </Banner>
            )}
          </Panel>
        </div>
      )}

      {/* Timer Review Dialog */}
      <OverlayDialog
        id="timer-review-dialog"
        title="Review timer & save locally"
        open={activeTimer?.state === "review"}
        onClose={() => void onCancelReview(false)}
        footer={
          <>
            <Button id="timer-review-cancel-btn" onClick={() => void onCancelReview(false)}>
              Cancel review (keep paused)
            </Button>
            <Button
              id="timer-review-save-btn"
              type="submit"
              form="timer-review-form"
              variant="primary"
            >
              <Save aria-hidden="true" />
              <span>Save locally</span>
            </Button>
          </>
        }
      >
        {activeTimer && (
          <form id="timer-review-form" onSubmit={onCommitTimerDraft} className="panel-body">
            <Banner tone="info">
              Saving creates a local unpublished draft only (zero Jira writes). Elapsed:{" "}
              <strong className="mono">{formatClock(activeTimer.elapsedWorkSecs)}</strong>
            </Banner>
            <Field label="Duration" htmlFor="timer-review-duration">
              <input
                id="timer-review-duration"
                type="text"
                className="mono"
                value={reviewDuration}
                onChange={(e) => setReviewDuration(e.target.value)}
              />
            </Field>
            <Field label="Description" htmlFor="timer-review-desc">
              <input
                id="timer-review-desc"
                type="text"
                value={reviewDesc}
                onChange={(e) => setReviewDesc(e.target.value)}
              />
            </Field>
            <Field
              label="Optional: switch & start next task immediately"
              htmlFor="timer-review-switch-next"
              help="Leave blank to stay idle after saving locally."
            >
              <input
                id="timer-review-switch-next"
                type="text"
                value={reviewSwitchNextDesc}
                onChange={(e) => setReviewSwitchNextDesc(e.target.value)}
                placeholder="Next task description"
              />
            </Field>
            {timerErr && (
              <Banner id="timer-review-err" tone="err">
                {timerErr}
              </Banner>
            )}
          </form>
        )}
      </OverlayDialog>

      {/* Discard Timer Confirmation */}
      <ConfirmDialog
        id="timer-discard-dialog"
        title="Discard active timer"
        open={discardDialogOpen && activeTimer !== null}
        onCancel={() => setDiscardDialogOpen(false)}
        onConfirm={onConfirmDiscard}
        confirmLabel="Confirm discard"
        confirmId="timer-discard-confirm-btn"
        cancelId="timer-discard-cancel-btn"
        destructive
      >
        <p>
          Discarding removes the active timer session and creates neither a local worklog nor a Jira
          write.
        </p>
      </ConfirmDialog>

      {/* Active-Timer Quit Dialog */}
      <OverlayDialog
        id="quit-confirm-dialog"
        title="Active timer running"
        open={quitDialogOpen}
        onClose={() => setQuitDialogOpen(false)}
        footer={
          <>
            <Button id="quit-cancel-btn" onClick={() => setQuitDialogOpen(false)}>
              Cancel
            </Button>
            <Button id="quit-pause-btn" onClick={onConfirmQuitPause}>
              Pause and quit
            </Button>
            <Button id="quit-save-btn" variant="primary" onClick={onConfirmQuitSave}>
              Save locally and quit
            </Button>
          </>
        }
      >
        <p>
          Choose how to handle your active timer before exiting. Saving commits locally only (zero
          Jira writes); a failed save keeps the app open and preserves your session.
        </p>
        <Field label="Duration for local save" htmlFor="quit-save-duration">
          <input
            id="quit-save-duration"
            type="text"
            className="mono"
            value={quitDuration}
            onChange={(e) => setQuitDuration(e.target.value)}
          />
        </Field>
        {quitErr && (
          <Banner id="quit-err" tone="err">
            {quitErr}
          </Banner>
        )}
      </OverlayDialog>
    </>
  );
}
