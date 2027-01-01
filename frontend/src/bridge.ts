import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  parseActiveTimer,
  parseAppLockStatus,
  parseAssignedIssuesList,
  parseBootstrapInfo,
  parseCredentialProbeResult,
  parseDiagnosticProbeResult,
  parseExternalIssue,
  parseInstanceOwnershipStatus,
  parseIssueWorklogs,
  parseJiraConnection,
  parseJiraConnectionsList,
  parseClockNow,
  parseLocalDailySummary,
  parseLocalProject,
  parseLocalTask,
  parseLocalWorklog,
  parsePublicationReceipt,
  parsePublishDraftResult,
  parseReceiptsAndPending,
  parseReconciliationCheck,
  parseSequenceSnapshot,
  parseStorageDiagnostics,
  parseWorkspaceProfile,
  type ActiveTimer,
  type AppLockStatus,
  type AssignedIssuesList,
  type BootstrapInfo,
  type ConnectJiraResult,
  type CredentialProbeResult,
  type DeletedUndoBuffer,
  type DiagnosticProbeResult,
  type ExternalIssue,
  type InstanceOwnershipStatus,
  type IssueTransition,
  type IssueWorklogs,
  type JiraConnectionsList,
  type ClockNow,
  type LocalDailySummary,
  type LocalProject,
  type LocalTask,
  type LocalWorklog,
  type PublicationReceipt,
  type PublishDraftResult,
  type QuitCheckResult,
  type ReceiptsAndPending,
  type ReconciliationCheck,
  type SaveTimerDraftResult,
  type SequenceSnapshot,
  type SplitExecutionResult,
  type StageSplitResult,
  type StorageDiagnostics,
  type TestJiraConnectionResult,
  type TransitionResult,
  type WorkspaceProfile,
} from "./contracts";

export const DIAGNOSTIC_SEQUENCE_EVENT = "diagnostic://sequence-updated";
export const INSTANCE_FOCUS_EVENT = "worklog-instance-focused";
export const TIMER_UPDATED_EVENT = "worklog://timer-updated";
export const QUIT_REQUESTED_EVENT = "worklog://quit-requested";

export function hasNativeRuntime(): boolean {
  return isTauri();
}

export async function readBootstrapInfo(): Promise<BootstrapInfo> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to check the native runtime.");
  }
  return parseBootstrapInfo(await invoke<unknown>("bootstrap_info"));
}

export async function runDiagnosticIpcProbe(probeId: string): Promise<DiagnosticProbeResult> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to run native IPC boundary checks.");
  }
  return parseDiagnosticProbeResult(
    await invoke<unknown>("diagnostic_ipc_probe", { payload: { probeId } }),
  );
}

export interface DeniedBoundaryChecks {
  validProbeId: string;
  unexpectedPayloadDenied: string;
  unauthorizedCommandDenied: string;
}

export async function verifyDeniedIpcBoundaries(): Promise<DeniedBoundaryChecks> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to verify native IPC denials.");
  }
  const valid = await runDiagnosticIpcProbe("jwd-002-ok");

  let unexpectedPayloadDenied = "";
  try {
    await invoke<unknown>("diagnostic_ipc_probe", {
      payload: { probeId: "jwd-002-bad", unexpectedField: "synthetic-only" },
    });
    throw new Error("Unexpected payload was not denied by Rust.");
  } catch (error: unknown) {
    unexpectedPayloadDenied = typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }

  let unauthorizedCommandDenied = "";
  try {
    await invoke<unknown>("denied_privileged_probe");
    throw new Error("Unauthorized command was not denied by Tauri ACL.");
  } catch (error: unknown) {
    unauthorizedCommandDenied = typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }

  return {
    validProbeId: valid.probeId,
    unexpectedPayloadDenied,
    unauthorizedCommandDenied,
  };
}

export async function runCredentialDiagnosticProbe(): Promise<CredentialProbeResult> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to run credential diagnostics.");
  }
  return parseCredentialProbeResult(await invoke<unknown>("dev_credential_roundtrip_probe"));
}

export async function readDiagnosticSequence(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to read Rust-owned sequence state.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("diagnostic_sequence_state"));
}

export async function incrementDiagnosticSequence(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to increment Rust-owned sequence state.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("diagnostic_sequence_increment"));
}

export async function openDiagnosticChildWindow(): Promise<SequenceSnapshot> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to open the secondary window.");
  }
  return parseSequenceSnapshot(await invoke<unknown>("open_diagnostic_child_window"));
}

export async function closeDiagnosticChildWindow(): Promise<boolean> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to close the secondary window.");
  }
  return Boolean(await invoke<unknown>("close_diagnostic_child_window"));
}

export async function subscribeDiagnosticSequence(
  onUpdate: (snapshot: SequenceSnapshot) => void,
): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) {
    return () => {};
  }
  return listen<unknown>(DIAGNOSTIC_SEQUENCE_EVENT, (event) => {
    onUpdate(parseSequenceSnapshot(event.payload));
  });
}

export async function verifyChildCredentialDenied(): Promise<string> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to verify child window denial.");
  }
  try {
    await invoke<unknown>("dev_credential_roundtrip_probe");
    throw new Error("Child window unexpectedly invoked credential diagnostic command.");
  } catch (error: unknown) {
    return typeof error === "string"
      ? error
      : error instanceof Error ? error.message : String(error);
  }
}

export async function readInstanceOwnershipStatus(): Promise<InstanceOwnershipStatus> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to inspect single-instance ownership.");
  }
  return parseInstanceOwnershipStatus(await invoke<unknown>("instance_ownership_status"));
}

export async function setDiagnosticLockState(locked: boolean): Promise<InstanceOwnershipStatus> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to toggle diagnostic lock state.");
  }
  return parseInstanceOwnershipStatus(
    await invoke<unknown>("dev_set_diagnostic_lock_state", { payload: { locked } }),
  );
}

export async function hideMainWindowForDiagnostic(): Promise<boolean> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to hide the main window.");
  }
  return Boolean(await invoke<unknown>("dev_hide_main_window"));
}

export async function subscribeInstanceFocus(
  onFocus: (status: InstanceOwnershipStatus) => void,
): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) {
    return () => {};
  }
  return listen<unknown>(INSTANCE_FOCUS_EVENT, (event) => {
    onFocus(parseInstanceOwnershipStatus(event.payload));
  });
}

export async function readStorageDiagnostics(): Promise<StorageDiagnostics> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to inspect SQLite storage diagnostics.");
  }
  return parseStorageDiagnostics(await invoke<unknown>("storage_diagnostics"));
}

export async function getWorkspaceProfile(): Promise<WorkspaceProfile | null> {
  if (!hasNativeRuntime()) return null;
  const raw = await invoke<unknown>("workspace_get_profile");
  return raw === null ? null : parseWorkspaceProfile(raw);
}

export async function createWorkspaceProfile(displayName: string): Promise<WorkspaceProfile> {
  if (!hasNativeRuntime()) {
    throw new Error("Open the Windows desktop build to create a local profile.");
  }
  return parseWorkspaceProfile(
    await invoke<unknown>("workspace_create_profile", { payload: { displayName } }),
  );
}

export async function listLocalProjects(
  profileId: string,
  includeArchived = false,
): Promise<LocalProject[]> {
  if (!hasNativeRuntime()) return [];
  const raw = await invoke<unknown[]>("workspace_list_projects", {
    payload: { profileId, includeArchived },
  });
  return raw.map(parseLocalProject);
}

export async function createLocalProject(
  profileId: string,
  name: string,
): Promise<LocalProject> {
  return parseLocalProject(
    await invoke<unknown>("workspace_create_project", { payload: { profileId, name } }),
  );
}

export async function renameLocalProject(
  profileId: string,
  projectId: string,
  name: string,
): Promise<LocalProject> {
  return parseLocalProject(
    await invoke<unknown>("workspace_rename_project", {
      payload: { profileId, projectId, name },
    }),
  );
}

export async function setLocalProjectArchived(
  profileId: string,
  projectId: string,
  archived: boolean,
): Promise<LocalProject> {
  return parseLocalProject(
    await invoke<unknown>("workspace_set_project_archived", {
      payload: { profileId, projectId, archived },
    }),
  );
}

export async function listLocalTasks(
  profileId: string,
  projectId: string,
  includeArchived = false,
): Promise<LocalTask[]> {
  if (!hasNativeRuntime()) return [];
  const raw = await invoke<unknown[]>("workspace_list_tasks", {
    payload: { profileId, projectId, includeArchived },
  });
  return raw.map(parseLocalTask);
}

export async function createLocalTask(
  profileId: string,
  projectId: string,
  title: string,
): Promise<LocalTask> {
  return parseLocalTask(
    await invoke<unknown>("workspace_create_task", {
      payload: { profileId, projectId, title },
    }),
  );
}

export async function renameLocalTask(
  profileId: string,
  taskId: string,
  title: string,
): Promise<LocalTask> {
  return parseLocalTask(
    await invoke<unknown>("workspace_rename_task", {
      payload: { profileId, taskId, title },
    }),
  );
}

export async function setLocalTaskArchived(
  profileId: string,
  taskId: string,
  archived: boolean,
): Promise<LocalTask> {
  return parseLocalTask(
    await invoke<unknown>("workspace_set_task_archived", {
      payload: { profileId, taskId, archived },
    }),
  );
}

export async function listLocalWorklogs(profileId: string): Promise<LocalWorklog[]> {
  if (!hasNativeRuntime()) return [];
  const raw = await invoke<unknown[]>("workspace_list_worklogs", {
    payload: { profileId },
  });
  return raw.map(parseLocalWorklog);
}

export async function createLocalWorklog(input: {
  profileId: string;
  projectId: string | null;
  taskId: string | null;
  connectionId?: string | null;
  targetIssueKey?: string | null;
  durationInput: string;
  startLocalIso: string;
  ianaZone: string;
  description: string;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_create_worklog", { payload: input }),
  );
}

export async function bindDraftDestination(input: {
  profileId: string;
  localId: string;
  expectedRevision: number;
  connectionId: string | null;
  targetIssueKey: string | null;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_bind_draft_destination", { payload: input }),
  );
}

export async function updateLocalWorklog(input: {
  profileId: string;
  localId: string;
  expectedRevision: number;
  projectId: string | null;
  taskId: string | null;
  durationInput: string;
  startLocalIso: string;
  ianaZone: string;
  description: string;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_update_worklog", { payload: input }),
  );
}

/** Rust owns date/time conversion; the webview only reports which zone the device uses. */
export async function readClockNow(): Promise<ClockNow> {
  return parseClockNow(
    await invoke<unknown>("clock_now", {
      payload: { ianaZone: Intl.DateTimeFormat().resolvedOptions().timeZone ?? "UTC" },
    }),
  );
}

export async function readLocalDailySummary(
  profileId: string,
  localDate: string,
  ianaZone: string,
): Promise<LocalDailySummary> {
  return parseLocalDailySummary(
    await invoke<unknown>("workspace_daily_summary", {
      payload: { profileId, localDate, ianaZone },
    }),
  );
}

export async function readAppLockStatus(): Promise<AppLockStatus> {
  return parseAppLockStatus(await invoke<unknown>("app_lock_status"));
}

export async function enableAppLock(): Promise<AppLockStatus> {
  return parseAppLockStatus(await invoke<unknown>("app_lock_enable"));
}

export async function lockAppNow(): Promise<AppLockStatus> {
  return parseAppLockStatus(await invoke<unknown>("app_lock_lock"));
}

export async function unlockAppNow(): Promise<AppLockStatus> {
  return parseAppLockStatus(await invoke<unknown>("app_lock_unlock"));
}

export async function disableAppLock(): Promise<AppLockStatus> {
  return parseAppLockStatus(await invoke<unknown>("app_lock_disable"));
}

export async function listJiraConnections(profileId: string): Promise<JiraConnectionsList> {
  return parseJiraConnectionsList(
    await invoke<unknown>("jira_list_connections", { payload: { profileId } }),
  );
}

export async function connectJiraAccount(input: {
  profileId: string;
  siteUrl: string;
  email: string;
  apiToken: string;
  safeName: string | null;
}): Promise<ConnectJiraResult> {
  const raw = await invoke<Record<string, unknown>>("jira_connect_account", { payload: input });
  return {
    schemaVersion: 1,
    connection: parseJiraConnection(raw.connection),
    updatedExisting: Boolean(raw.updatedExisting),
    verifiedDisplayName: String(raw.verifiedDisplayName ?? ""),
    authModeDisclosure: String(raw.authModeDisclosure ?? ""),
  };
}

export async function testJiraConnection(
  profileId: string,
  connectionId: string,
): Promise<TestJiraConnectionResult> {
  return (await invoke<unknown>("jira_test_connection", {
    payload: { profileId, connectionId },
  })) as TestJiraConnectionResult;
}

export async function loadAssignedJiraIssues(
  profileId: string,
  connectionId: string,
): Promise<AssignedIssuesList> {
  return parseAssignedIssuesList(
    await invoke<unknown>("jira_load_assigned_issues", {
      payload: { profileId, connectionId },
    }),
  );
}

export async function browseAssignedJiraIssues(
  profileId: string,
  connectionId: string,
  sortBy: string,
  filterText: string,
): Promise<AssignedIssuesList> {
  return parseAssignedIssuesList(
    await invoke<unknown>("jira_browse_assigned_issues", {
      payload: { profileId, connectionId, sortBy, filterText },
    }),
  );
}

export async function findJiraIssueByKey(
  profileId: string,
  connectionId: string,
  issueKey: string,
): Promise<ExternalIssue> {
  return parseExternalIssue(
    await invoke<unknown>("jira_find_issue_by_key", {
      payload: { profileId, connectionId, issueKey },
    }),
  );
}

export async function validateExternalJiraIssueUrl(
  profileId: string,
  connectionId: string,
  issueKey: string,
): Promise<string> {
  return String(
    await invoke<unknown>("jira_validate_external_issue_url", {
      payload: { profileId, connectionId, issueKey },
    }),
  );
}

export async function fetchJiraIssueWorklogs(
  profileId: string,
  connectionId: string,
  issueKey: string,
): Promise<IssueWorklogs> {
  return parseIssueWorklogs(
    await invoke<unknown>("jira_fetch_issue_worklogs", {
      payload: { profileId, connectionId, issueKey },
    }),
  );
}

export async function publishJiraDraft(input: {
  profileId: string;
  localId: string;
  expectedRevision: number;
  connectionId: string;
  targetIssueKey: string;
  approvalHash: string;
}): Promise<PublishDraftResult> {
  return parsePublishDraftResult(
    await invoke<unknown>("jira_publish_draft", { payload: input }),
  );
}

export async function listJiraReceiptsAndPending(
  profileId: string,
): Promise<ReceiptsAndPending> {
  return parseReceiptsAndPending(
    await invoke<unknown>("jira_list_receipts_and_pending", {
      payload: { profileId },
    }),
  );
}

export async function reconcileCheckCandidates(
  profileId: string,
  operationId: string,
): Promise<ReconciliationCheck> {
  return parseReconciliationCheck(
    await invoke<unknown>("jira_reconcile_check_candidates", {
      payload: { profileId, operationId },
    }),
  );
}

export async function reconcileLinkConfirmed(
  profileId: string,
  operationId: string,
  remoteWorklogId: string,
): Promise<PublicationReceipt> {
  return parsePublicationReceipt(
    await invoke<unknown>("jira_reconcile_link_confirmed", {
      payload: { profileId, operationId, remoteWorklogId },
    }),
  );
}

export async function reconcileMarkNotApplied(
  profileId: string,
  operationId: string,
): Promise<boolean> {
  return Boolean(
    await invoke<unknown>("jira_reconcile_mark_not_applied", {
      payload: { profileId, operationId },
    }),
  );
}

export async function getActiveTimer(profileId: string): Promise<ActiveTimer | null> {
  if (!hasNativeRuntime()) return null;
  const raw = await invoke<unknown>("timer_get_state", { payload: { profileId } });
  return raw === null ? null : parseActiveTimer(raw);
}

export async function startTimerSession(input: {
  profileId: string;
  projectId?: string | null;
  taskId?: string | null;
  connectionId?: string | null;
  targetIssueKey?: string | null;
  description?: string;
}): Promise<ActiveTimer> {
  return parseActiveTimer(await invoke<unknown>("timer_start", { payload: input }));
}

export async function pauseTimerSession(profileId: string): Promise<ActiveTimer> {
  return parseActiveTimer(await invoke<unknown>("timer_pause", { payload: { profileId } }));
}

export async function resumeTimerSession(profileId: string): Promise<ActiveTimer> {
  return parseActiveTimer(await invoke<unknown>("timer_resume", { payload: { profileId } }));
}

export async function openTimerReview(profileId: string): Promise<ActiveTimer> {
  return parseActiveTimer(await invoke<unknown>("timer_open_review", { payload: { profileId } }));
}

export async function cancelTimerReview(
  profileId: string,
  resumeRunning: boolean,
): Promise<ActiveTimer> {
  return parseActiveTimer(
    await invoke<unknown>("timer_cancel_review", { payload: { profileId, resumeRunning } }),
  );
}

export async function saveTimerLocalAndResolve(input: {
  profileId: string;
  expectedRevision: number;
  projectId: string | null;
  taskId: string | null;
  connectionId?: string | null;
  targetIssueKey?: string | null;
  durationInput: string;
  startLocalIso: string;
  ianaZone: string;
  description: string;
  switchNext?: {
    projectId?: string | null;
    taskId?: string | null;
    connectionId?: string | null;
    targetIssueKey?: string | null;
    description?: string;
  } | null;
}): Promise<SaveTimerDraftResult> {
  const raw = await invoke<Record<string, unknown>>("timer_save_local_and_resolve", {
    payload: input,
  });
  return {
    schemaVersion: 1,
    savedWorklog: parseLocalWorklog(raw.savedWorklog),
    nextTimer: raw.nextTimer ? parseActiveTimer(raw.nextTimer) : null,
  };
}

export async function discardTimerSession(
  profileId: string,
  expectedRevision: number,
): Promise<boolean> {
  return Boolean(
    await invoke<unknown>("timer_discard", { payload: { profileId, expectedRevision } }),
  );
}

export async function openFloatingTimerWindow(profileId: string): Promise<boolean> {
  return Boolean(
    await invoke<unknown>("open_floating_timer_window", { payload: { profileId } }),
  );
}

export async function closeFloatingTimerWindow(): Promise<boolean> {
  return Boolean(await invoke<unknown>("close_floating_timer_window"));
}

export async function requestAppQuit(): Promise<QuitCheckResult> {
  const raw = await invoke<Record<string, unknown>>("app_request_quit");
  return {
    schemaVersion: 1,
    outcome: raw.outcome === "prompt_required" ? "prompt_required" : "exiting",
    activeTimer: raw.activeTimer ? parseActiveTimer(raw.activeTimer) : null,
  };
}

export async function confirmAppQuitAction(input: {
  action: "pause_and_quit" | "save_local_and_quit";
  profileId?: string | null;
  savePayload?: {
    profileId: string;
    expectedRevision: number;
    projectId: string | null;
    taskId: string | null;
    connectionId?: string | null;
    targetIssueKey?: string | null;
    durationInput: string;
    startLocalIso: string;
    ianaZone: string;
    description: string;
  } | null;
}): Promise<boolean> {
  return Boolean(await invoke<unknown>("app_confirm_quit_action", { payload: input }));
}

export async function subscribeTimerUpdates(
  onUpdate: (timer: ActiveTimer | null) => void,
): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) return () => {};
  return listen<unknown>(TIMER_UPDATED_EVENT, (event) => {
    onUpdate(event.payload === null ? null : parseActiveTimer(event.payload));
  });
}

export async function subscribeQuitRequested(onQuit: () => void): Promise<UnlistenFn> {
  if (!hasNativeRuntime()) return () => {};
  return listen<unknown>(QUIT_REQUESTED_EVENT, () => {
    onQuit();
  });
}

export async function resolveTimerSleepGap(input: {
  profileId: string;
  expectedRevision: number;
  gapStartEpochSecs: number;
  gapEndEpochSecs: number;
  included: boolean;
}): Promise<ActiveTimer> {
  return parseActiveTimer(await invoke<unknown>("timer_resolve_sleep_gap", { payload: input }));
}

export async function createBulkLocalWorklogs(input: {
  profileId: string;
  items: Array<{
    projectId?: string | null;
    taskId?: string | null;
    connectionId?: string | null;
    targetIssueKey?: string | null;
    durationInput: string;
    startLocalIso: string;
    ianaZone: string;
    description: string;
  }>;
}): Promise<LocalWorklog[]> {
  const raw = await invoke<unknown[]>("workspace_create_bulk_worklogs", { payload: input });
  return raw.map(parseLocalWorklog);
}

export async function listJiraIssueTransitions(
  profileId: string,
  connectionId: string,
  issueKey: string,
): Promise<IssueTransition[]> {
  return (await invoke<unknown[]>("jira_list_issue_transitions", {
    payload: { profileId, connectionId, issueKey },
  })) as IssueTransition[];
}

export async function executeJiraIssueTransition(input: {
  profileId: string;
  connectionId: string;
  issueKey: string;
  transitionId: string;
}): Promise<TransitionResult> {
  const raw = await invoke<Record<string, unknown>>("jira_execute_issue_transition", {
    payload: input,
  });
  return {
    schemaVersion: 1,
    outcome: raw.outcome as TransitionResult["outcome"],
    issueKey: String(raw.issueKey ?? input.issueKey),
    transitionId: String(raw.transitionId ?? input.transitionId),
    message: String(raw.message ?? ""),
    refreshedIssue: raw.refreshedIssue ? parseExternalIssue(raw.refreshedIssue) : null,
  };
}

export async function stageRemoteWorklogEdit(input: {
  profileId: string;
  connectionId: string;
  issueKey: string;
  remoteWorklogId: string;
  baseStartedUtc: string;
  baseDurationSecs: number;
  baseDescription: string;
  durationInput: string;
  startLocalIso: string;
  ianaZone: string;
  description: string;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_stage_remote_edit", { payload: input }),
  );
}

export async function stageRemoteWorklogDelete(input: {
  profileId: string;
  connectionId: string;
  issueKey: string;
  remoteWorklogId: string;
  baseStartedUtc: string;
  baseDurationSecs: number;
  baseDescription: string;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_stage_remote_delete", { payload: input }),
  );
}

export async function undoStagedPendingChange(
  profileId: string,
  localId: string,
  expectedRevision: number,
): Promise<boolean> {
  return Boolean(
    await invoke<unknown>("workspace_undo_staged_change", {
      payload: { profileId, localId, expectedRevision },
    }),
  );
}

export async function getDeletedUndoBuffer(): Promise<DeletedUndoBuffer | null> {
  const raw = await invoke<unknown>("jira_get_deleted_undo_buffer");
  return raw === null ? null : (raw as DeletedUndoBuffer);
}

export async function recreateFromDeletedUndoBuffer(profileId: string): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("jira_recreate_from_undo_buffer", { payload: { profileId } }),
  );
}

export async function stageRemoteWorklogSplit(input: {
  profileId: string;
  connectionId: string;
  issueKey: string;
  remoteWorklogId: string;
  baseStartedUtc: string;
  baseDurationSecs: number;
  baseDescription: string;
  part1DurationInput: string;
  part1Description: string;
  part2DurationInput: string;
  part2Description: string;
  startLocalIso: string;
  ianaZone: string;
}): Promise<StageSplitResult> {
  const raw = await invoke<Record<string, unknown>>("workspace_stage_remote_split", {
    payload: input,
  });
  return {
    schemaVersion: 1,
    splitGroupId: String(raw.splitGroupId),
    part1: parseLocalWorklog(raw.part1),
    part2: parseLocalWorklog(raw.part2),
  };
}

export async function executeSplitGroup(input: {
  profileId: string;
  connectionId: string;
  issueKey: string;
  part1LocalId: string;
  part1ExpectedRevision: number;
  part1ApprovalHash: string;
  part2LocalId: string;
  part2ExpectedRevision: number;
  part2ApprovalHash: string;
}): Promise<SplitExecutionResult> {
  return (await invoke<unknown>("jira_execute_split_group", {
    payload: input,
  })) as SplitExecutionResult;
}

export async function resolveConflictReviseLocal(input: {
  profileId: string;
  localId: string;
  expectedRevision: number;
  remoteWorklogId: string;
  issueKey: string;
  latestRemoteStartedUtc: string;
  latestRemoteDurationSecs: number;
  latestRemoteDescription: string;
  durationInput: string;
  startLocalIso: string;
  ianaZone: string;
  description: string;
}): Promise<LocalWorklog> {
  return parseLocalWorklog(
    await invoke<unknown>("workspace_resolve_conflict_revise_local", { payload: input }),
  );
}


export async function loadSummaryPeriod(input: {
  profileId: string;
  periodKind: "week" | "month" | "custom";
  startDate: string;
  endDate?: string | null;
  ianaZone: string;
  connectionId?: string | null;
  dailyTargetSecs?: number;
  forceRefresh?: boolean;
}): Promise<import("./contracts").SummaryPeriodBundle> {
  return (await invoke<unknown>("summary_load_period", {
    payload: {
      profileId: input.profileId,
      periodKind: input.periodKind,
      startDate: input.startDate,
      endDate: input.endDate ?? null,
      ianaZone: input.ianaZone,
      connectionId: input.connectionId ?? null,
      dailyTargetSecs: input.dailyTargetSecs ?? 28800,
      forceRefresh: input.forceRefresh ?? false,
    },
  })) as import("./contracts").SummaryPeriodBundle;
}

export async function loadSummaryHeatmap(input: {
  profileId: string;
  anchorYear: number;
  anchorMonth: number;
  ianaZone: string;
  connectionId?: string | null;
  dailyTargetSecs?: number;
  forceRefresh?: boolean;
}): Promise<import("./contracts").SummaryHeatmap> {
  return (await invoke<unknown>("summary_load_heatmap", {
    payload: {
      profileId: input.profileId,
      anchorYear: input.anchorYear,
      anchorMonth: input.anchorMonth,
      ianaZone: input.ianaZone,
      connectionId: input.connectionId ?? null,
      dailyTargetSecs: input.dailyTargetSecs ?? 28800,
      forceRefresh: input.forceRefresh ?? false,
    },
  })) as import("./contracts").SummaryHeatmap;
}


export async function exportSummaryCsv(input: {
  profileId: string;
  periodKind: "week" | "month" | "custom";
  startDate: string;
  endDate?: string | null;
  ianaZone: string;
  connectionId?: string | null;
  dailyTargetSecs?: number;
}): Promise<import("./contracts").CsvExportResult> {
  return (await invoke<unknown>("summary_export_csv", {
    payload: {
      profileId: input.profileId,
      periodKind: input.periodKind,
      startDate: input.startDate,
      endDate: input.endDate ?? null,
      ianaZone: input.ianaZone,
      connectionId: input.connectionId ?? null,
      dailyTargetSecs: input.dailyTargetSecs ?? 28800,
      forceRefresh: false,
    },
  })) as import("./contracts").CsvExportResult;
}

export async function getNote(input: {
  profileId: string;
  scopeKind: "local_project" | "local_task" | "external_item";
  scopeId: string;
  connectionId?: string | null;
}): Promise<import("./contracts").NoteRecord | null> {
  return (await invoke<unknown>("notes_get", {
    payload: {
      profileId: input.profileId,
      scopeKind: input.scopeKind,
      scopeId: input.scopeId,
      connectionId: input.connectionId ?? null,
    },
  })) as import("./contracts").NoteRecord | null;
}

export async function saveNote(input: {
  profileId: string;
  scopeKind: "local_project" | "local_task" | "external_item";
  scopeId: string;
  connectionId?: string | null;
  body: string;
}): Promise<import("./contracts").NoteRecord> {
  return (await invoke<unknown>("notes_save", {
    payload: {
      profileId: input.profileId,
      scopeKind: input.scopeKind,
      scopeId: input.scopeId,
      connectionId: input.connectionId ?? null,
      body: input.body,
    },
  })) as import("./contracts").NoteRecord;
}

export async function importNotesFile(
  profileId: string,
  connectionId: string,
): Promise<import("./contracts").NotesFileExchangeResult> {
  return (await invoke<unknown>("notes_import_file", {
    payload: { profileId, connectionId },
  })) as import("./contracts").NotesFileExchangeResult;
}

export async function exportNotesFile(
  profileId: string,
  connectionId: string,
): Promise<import("./contracts").NotesFileExchangeResult> {
  return (await invoke<unknown>("notes_export_file", {
    payload: { profileId, connectionId },
  })) as import("./contracts").NotesFileExchangeResult;
}

export async function listTemplates(
  profileId: string,
): Promise<import("./contracts").WorklogTemplate[]> {
  return (await invoke<unknown>("templates_list", {
    payload: { profileId },
  })) as import("./contracts").WorklogTemplate[];
}

export async function upsertTemplate(input: {
  profileId: string;
  templateId?: string | null;
  name: string;
  projectId?: string | null;
  taskId?: string | null;
  connectionId?: string | null;
  targetIssueKey?: string | null;
  durationInput: string;
  description: string;
}): Promise<import("./contracts").WorklogTemplate> {
  return (await invoke<unknown>("templates_upsert", {
    payload: {
      profileId: input.profileId,
      templateId: input.templateId ?? null,
      name: input.name,
      projectId: input.projectId ?? null,
      taskId: input.taskId ?? null,
      connectionId: input.connectionId ?? null,
      targetIssueKey: input.targetIssueKey ?? null,
      durationInput: input.durationInput,
      description: input.description,
    },
  })) as import("./contracts").WorklogTemplate;
}

export async function deleteTemplate(profileId: string, templateId: string): Promise<boolean> {
  return (await invoke<unknown>("templates_delete", {
    payload: { profileId, templateId },
  })) as boolean;
}

export async function listRecentItems(
  profileId: string,
): Promise<import("./contracts").RecentItem[]> {
  return (await invoke<unknown>("recents_list", {
    payload: { profileId },
  })) as import("./contracts").RecentItem[];
}
