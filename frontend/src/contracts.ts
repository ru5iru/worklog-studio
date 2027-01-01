/** Bootstrap and diagnostic IPC transport contracts only. Product rules are implemented in Rust. */
export interface BootstrapInfo {
  schemaVersion: 1;
  kind: "starter";
  appVersion: string;
  businessLogicRuntime: "rust";
}

export interface DiagnosticProbeResult {
  schemaVersion: 1;
  probeId: string;
  windowLabel: "main";
  boundary: "rust-validated";
}

export interface CredentialProbeResult {
  schemaVersion: 1;
  targetScope: string;
  created: boolean;
  readMatched: boolean;
  replaced: boolean;
  replacedReadMatched: boolean;
  deleted: boolean;
  confirmedAbsent: boolean;
  unavailableStoreError: string;
}

export interface SequenceSnapshot {
  schemaVersion: 1;
  sequence: number;
  lastUpdatedBy: "rust-init" | "main" | "diagnostic-child";
  childOpenCount: number;
  childCloseCount: number;
  childIsOpen: boolean;
}

export interface InstanceOwnershipStatus {
  schemaVersion: 1;
  pid: number;
  scope: string;
  isPrimary: boolean;
  duplicateLaunchCount: number;
  locked: boolean;
  lastFocusPreservedLock: boolean;
  mainWindowVisible: boolean;
}

export interface StorageDiagnostics {
  schemaVersion: 1;
  initialized: boolean;
  dbSchemaVersion: number;
  expectedSchemaVersion: number;
  migrationsApplied: number;
  foreignKeysEnabled: boolean;
  journalMode: string;
  tableCount: number;
  hasPublishedHistoryTable: boolean;
  recoveryGuidance: string | null;
}

export interface WorkspaceProfile {
  schemaVersion: 1;
  profileId: string;
  displayName: string;
  lockEnabled: boolean;
  createdAtUtc: string;
}

export interface LocalProject {
  schemaVersion: 1;
  projectId: string;
  profileId: string;
  name: string;
  archived: boolean;
}

export interface LocalTask {
  schemaVersion: 1;
  taskId: string;
  projectId: string;
  title: string;
  archived: boolean;
}

export interface LocalWorklog {
  schemaVersion: 1;
  localId: string;
  profileId: string;
  projectId: string | null;
  taskId: string | null;
  connectionId: string | null;
  targetIssueKey: string | null;
  approvalHash: string | null;
  changeKind: string | null;
  splitGroupId: string | null;
  revision: number;
  durationSecs: number;
  startUtc: string;
  /** Rust-rendered local form of startUtc in ianaZone, for edit fields. */
  startLocalIso: string;
  ianaZone: string;
  description: string;
  draftState: "local_only";
}

export interface ClockNow {
  schemaVersion: 1;
  ianaZone: string;
  localIso: string;
}

export function parseClockNow(value: unknown): ClockNow {
  const item = (value ?? {}) as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.ianaZone !== "string"
      || typeof item.localIso !== "string") {
    throw new Error("Unsupported clock contract.");
  }
  return item as unknown as ClockNow;
}

export interface LocalDailySummary {
  schemaVersion: 1;
  localDate: string;
  ianaZone: string;
  scopeLabel: string;
  totalSeconds: number;
  totalMatchingEntries: number;
  entries: LocalWorklog[];
}

export interface AppLockStatus {
  schemaVersion: 1;
  enabled: boolean;
  locked: boolean;
  availability: string;
  availabilityDetail: string;
  liveDbDisclosure: string;
}

export interface JiraConnection {
  schemaVersion: 1;
  connectionId: string;
  profileId: string;
  providerKind: string;
  resourceId: string;
  verifiedUserId: string;
  safeName: string;
  generation: number;
}

export interface JiraConnectionsList {
  schemaVersion: 1;
  authModeDisclosure: string;
  connections: JiraConnection[];
}

export interface ConnectJiraResult {
  schemaVersion: 1;
  connection: JiraConnection;
  updatedExisting: boolean;
  verifiedDisplayName: string;
  authModeDisclosure: string;
}

export interface TestJiraConnectionResult {
  schemaVersion: 1;
  ok: boolean;
  verifiedAccountId: string;
  verifiedDisplayName: string;
  siteUrl: string;
}

export interface ExternalIssue {
  schemaVersion: 1;
  connectionId: string;
  itemKey: string;
  summary: string;
  statusName: string;
  priorityName: string | null;
  dueDate: string | null;
  updatedAt: string | null;
  assigneeName: string | null;
  originalEstimateSecs: number | null;
  remainingEstimateSecs: number | null;
  timeSpentSecs: number | null;
  browseUrl: string | null;
}

export interface AssignedIssuesList {
  schemaVersion: 1;
  connectionId: string;
  jql: string;
  complete: boolean;
  assignedCount: number;
  items: ExternalIssue[];
}

export interface RemoteWorklog {
  schemaVersion: 1;
  remoteWorklogId: string;
  itemKey: string;
  authorId: string;
  startedUtc: string;
  durationSecs: number;
  description: string;
}

export interface IssueWorklogs {
  schemaVersion: 1;
  connectionId: string;
  issueKey: string;
  complete: boolean;
  verifiedUserId: string;
  items: RemoteWorklog[];
}

export interface PublicationReceipt {
  schemaVersion: 1;
  operationId: string;
  originalLocalId: string;
  connectionId: string;
  remoteWorklogId: string;
  outcome: string;
  confirmedAtUtc: string;
}

export interface PendingOperation {
  schemaVersion: 1;
  operationId: string;
  changeId: string;
  localId: string;
  connectionId: string;
  targetIssueKey: string;
  boundRevision: number;
  state: string;
  createdAtUtc: string;
}

export interface ReceiptsAndPending {
  schemaVersion: 1;
  receipts: PublicationReceipt[];
  pendingOperations: PendingOperation[];
}

export interface WorklogBaseline {
  remoteWorklogId: string;
  itemKey: string;
  startedUtc: string;
  durationSecs: number;
  description: string;
}

export interface PreflightConflict {
  kind: "remote_modified" | "remote_deleted";
  summary: string;
  base: WorklogBaseline;
  localDesired: WorklogBaseline;
  latestRemote: WorklogBaseline | null;
}

export interface PublishDraftResult {
  schemaVersion: 1;
  outcome: "confirmed" | "rejected" | "needs_checking" | "conflict";
  operationId: string;
  message: string;
  receipt: PublicationReceipt | null;
  conflict: PreflightConflict | null;
}

export interface IssueTransition {
  transitionId: string;
  name: string;
}

export interface TransitionResult {
  schemaVersion: 1;
  outcome: "confirmed" | "rejected" | "needs_checking";
  issueKey: string;
  transitionId: string;
  message: string;
  refreshedIssue: ExternalIssue | null;
}

export interface DeletedUndoBuffer {
  connectionId: string;
  itemKey: string;
  originalRemoteId: string;
  durationSecs: number;
  startedUtc: string;
  description: string;
  sessionOnlyNotice: string;
}

export interface StageSplitResult {
  schemaVersion: 1;
  splitGroupId: string;
  part1: LocalWorklog;
  part2: LocalWorklog;
}

export interface SplitExecutionResult {
  schemaVersion: 1;
  outcome: "confirmed" | "partial_needs_checking" | "conflict" | "rejected";
  operationId: string;
  originalRemoteId: string | null;
  knownNewPartId: string | null;
  message: string;
}

export interface ReconciliationCheck {
  schemaVersion: 1;
  operation: PendingOperation;
  strongEvidenceRemoteId: string | null;
  evidenceReason: string | null;
  candidateCount: number;
  candidates: RemoteWorklog[];
}

export interface ActiveTimer {
  schemaVersion: 1;
  sessionId: string;
  profileId: string;
  revision: number;
  state: "running" | "paused" | "review";
  startedAtEpochSecs: number;
  startedAtUtc: string;
  elapsedWorkSecs: number;
  suggestedDurationInput: string;
  pauseCount: number;
  projectId: string | null;
  taskId: string | null;
  connectionId: string | null;
  targetIssueKey: string | null;
  description: string;
}

export interface SaveTimerDraftResult {
  schemaVersion: 1;
  savedWorklog: LocalWorklog;
  nextTimer: ActiveTimer | null;
}

export interface QuitCheckResult {
  schemaVersion: 1;
  outcome: "prompt_required" | "exiting";
  activeTimer: ActiveTimer | null;
}

export function parseActiveTimer(value: unknown): ActiveTimer {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid active timer response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.sessionId !== "string"
      || typeof item.profileId !== "string" || typeof item.revision !== "number"
      || (item.state !== "running" && item.state !== "paused" && item.state !== "review")
      || typeof item.elapsedWorkSecs !== "number"
      || typeof item.suggestedDurationInput !== "string") {
    throw new Error("Unsupported active timer contract.");
  }
  return item as unknown as ActiveTimer;
}

export function parseBootstrapInfo(value: unknown): BootstrapInfo {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid native bootstrap response.");
  }
  const item = value as Record<string, unknown>;
  const expected = ["schemaVersion", "kind", "appVersion", "businessLogicRuntime"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1 || item.kind !== "starter"
      || item.businessLogicRuntime !== "rust"
      || typeof item.appVersion !== "string" || !/^\d+\.\d+\.\d+$/.test(item.appVersion)) {
    throw new Error("Unsupported native bootstrap contract.");
  }
  return item as unknown as BootstrapInfo;
}

export function parseDiagnosticProbeResult(value: unknown): DiagnosticProbeResult {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid diagnostic probe response.");
  }
  const item = value as Record<string, unknown>;
  const expected = ["schemaVersion", "probeId", "windowLabel", "boundary"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1 || item.windowLabel !== "main"
      || item.boundary !== "rust-validated"
      || typeof item.probeId !== "string" || !/^[A-Za-z0-9_-]{1,32}$/.test(item.probeId)) {
    throw new Error("Unsupported diagnostic probe contract.");
  }
  return item as unknown as DiagnosticProbeResult;
}

export function parseCredentialProbeResult(value: unknown): CredentialProbeResult {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid credential diagnostic response.");
  }
  const item = value as Record<string, unknown>;
  const expected = [
    "schemaVersion",
    "targetScope",
    "created",
    "readMatched",
    "replaced",
    "replacedReadMatched",
    "deleted",
    "confirmedAbsent",
    "unavailableStoreError",
  ];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1
      || typeof item.targetScope !== "string" || !item.targetScope.startsWith("worklog-studio.dev.jwd003.")
      || typeof item.created !== "boolean" || typeof item.readMatched !== "boolean"
      || typeof item.replaced !== "boolean" || typeof item.replacedReadMatched !== "boolean"
      || typeof item.deleted !== "boolean" || typeof item.confirmedAbsent !== "boolean"
      || typeof item.unavailableStoreError !== "string" || item.unavailableStoreError.length === 0
      || item.unavailableStoreError.includes("wls-synthetic-")) {
    throw new Error("Unsupported credential diagnostic contract.");
  }
  return item as unknown as CredentialProbeResult;
}

export function parseSequenceSnapshot(value: unknown): SequenceSnapshot {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid sequence snapshot response.");
  }
  const item = value as Record<string, unknown>;
  const expected = [
    "schemaVersion",
    "sequence",
    "lastUpdatedBy",
    "childOpenCount",
    "childCloseCount",
    "childIsOpen",
  ];
  const validActors = ["rust-init", "main", "diagnostic-child"];
  if (Object.keys(item).length !== expected.length || expected.some((key) => !(key in item))
      || item.schemaVersion !== 1
      || typeof item.sequence !== "number" || !Number.isInteger(item.sequence) || item.sequence < 0
      || typeof item.lastUpdatedBy !== "string" || !validActors.includes(item.lastUpdatedBy)
      || typeof item.childOpenCount !== "number" || !Number.isInteger(item.childOpenCount) || item.childOpenCount < 0
      || typeof item.childCloseCount !== "number" || !Number.isInteger(item.childCloseCount) || item.childCloseCount < 0
      || typeof item.childIsOpen !== "boolean") {
    throw new Error("Unsupported sequence snapshot contract.");
  }
  return item as unknown as SequenceSnapshot;
}

export function parseInstanceOwnershipStatus(value: unknown): InstanceOwnershipStatus {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid instance ownership response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.pid !== "number"
      || typeof item.scope !== "string" || typeof item.isPrimary !== "boolean"
      || typeof item.duplicateLaunchCount !== "number" || typeof item.locked !== "boolean"
      || typeof item.lastFocusPreservedLock !== "boolean"
      || typeof item.mainWindowVisible !== "boolean") {
    throw new Error("Unsupported instance ownership contract.");
  }
  return item as unknown as InstanceOwnershipStatus;
}

export function parseStorageDiagnostics(value: unknown): StorageDiagnostics {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid storage diagnostics response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.initialized !== "boolean"
      || typeof item.dbSchemaVersion !== "number" || typeof item.expectedSchemaVersion !== "number"
      || typeof item.migrationsApplied !== "number" || typeof item.foreignKeysEnabled !== "boolean"
      || typeof item.journalMode !== "string" || typeof item.tableCount !== "number"
      || typeof item.hasPublishedHistoryTable !== "boolean"
      || (item.recoveryGuidance !== null && typeof item.recoveryGuidance !== "string")) {
    throw new Error("Unsupported storage diagnostics contract.");
  }
  return item as unknown as StorageDiagnostics;
}

export function parseWorkspaceProfile(value: unknown): WorkspaceProfile {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid workspace profile response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.profileId !== "string"
      || typeof item.displayName !== "string" || typeof item.lockEnabled !== "boolean"
      || typeof item.createdAtUtc !== "string") {
    throw new Error("Unsupported workspace profile contract.");
  }
  return item as unknown as WorkspaceProfile;
}

export function parseLocalProject(value: unknown): LocalProject {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid local project response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.projectId !== "string"
      || typeof item.profileId !== "string" || typeof item.name !== "string"
      || typeof item.archived !== "boolean") {
    throw new Error("Unsupported local project contract.");
  }
  return item as unknown as LocalProject;
}

export function parseLocalTask(value: unknown): LocalTask {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid local task response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.taskId !== "string"
      || typeof item.projectId !== "string" || typeof item.title !== "string"
      || typeof item.archived !== "boolean") {
    throw new Error("Unsupported local task contract.");
  }
  return item as unknown as LocalTask;
}

export function parseLocalWorklog(value: unknown): LocalWorklog {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid local worklog response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.localId !== "string"
      || typeof item.profileId !== "string"
      || (item.projectId !== null && typeof item.projectId !== "string")
      || (item.taskId !== null && typeof item.taskId !== "string")
      || (item.connectionId !== null && typeof item.connectionId !== "string")
      || (item.targetIssueKey !== undefined && item.targetIssueKey !== null && typeof item.targetIssueKey !== "string")
      || (item.approvalHash !== undefined && item.approvalHash !== null && typeof item.approvalHash !== "string")
      || typeof item.revision !== "number" || typeof item.durationSecs !== "number"
      || typeof item.startUtc !== "string" || typeof item.ianaZone !== "string" || typeof item.startLocalIso !== "string"
      || typeof item.description !== "string" || item.draftState !== "local_only") {
    throw new Error("Unsupported local worklog contract.");
  }
  return {
    ...(item as unknown as LocalWorklog),
    targetIssueKey: typeof item.targetIssueKey === "string" ? item.targetIssueKey : null,
    approvalHash: typeof item.approvalHash === "string" ? item.approvalHash : null,
    changeKind: typeof item.changeKind === "string" ? item.changeKind : null,
    splitGroupId: typeof item.splitGroupId === "string" ? item.splitGroupId : null,
  };
}

export function parseLocalDailySummary(value: unknown): LocalDailySummary {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid daily summary response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.localDate !== "string"
      || typeof item.ianaZone !== "string" || typeof item.scopeLabel !== "string"
      || typeof item.totalSeconds !== "number" || typeof item.totalMatchingEntries !== "number"
      || !Array.isArray(item.entries)) {
    throw new Error("Unsupported daily summary contract.");
  }
  return {
    ...(item as unknown as LocalDailySummary),
    entries: item.entries.map(parseLocalWorklog),
  };
}

export function parseAppLockStatus(value: unknown): AppLockStatus {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid app lock status response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.enabled !== "boolean"
      || typeof item.locked !== "boolean" || typeof item.availability !== "string"
      || typeof item.availabilityDetail !== "string" || typeof item.liveDbDisclosure !== "string") {
    throw new Error("Unsupported app lock status contract.");
  }
  return item as unknown as AppLockStatus;
}

export function parseJiraConnection(value: unknown): JiraConnection {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid Jira connection response.");
  }
  const item = value as Record<string, unknown>;
  if ("apiToken" in item || "token" in item || "password" in item) {
    throw new Error("Forbidden credential field in Jira connection DTO.");
  }
  if (item.schemaVersion !== 1 || typeof item.connectionId !== "string"
      || typeof item.profileId !== "string" || typeof item.resourceId !== "string"
      || typeof item.verifiedUserId !== "string" || typeof item.safeName !== "string"
      || typeof item.generation !== "number") {
    throw new Error("Unsupported Jira connection contract.");
  }
  return item as unknown as JiraConnection;
}

export function parseJiraConnectionsList(value: unknown): JiraConnectionsList {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid Jira connections list response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.authModeDisclosure !== "string"
      || !Array.isArray(item.connections)) {
    throw new Error("Unsupported Jira connections list contract.");
  }
  return {
    schemaVersion: 1,
    authModeDisclosure: item.authModeDisclosure,
    connections: item.connections.map(parseJiraConnection),
  };
}

export function parseExternalIssue(value: unknown): ExternalIssue {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid external issue response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.connectionId !== "string"
      || typeof item.itemKey !== "string" || typeof item.summary !== "string"
      || typeof item.statusName !== "string") {
    throw new Error("Unsupported external issue contract.");
  }
  return item as unknown as ExternalIssue;
}

export function parseAssignedIssuesList(value: unknown): AssignedIssuesList {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid assigned issues list response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.connectionId !== "string"
      || typeof item.jql !== "string" || typeof item.complete !== "boolean"
      || typeof item.assignedCount !== "number" || !Array.isArray(item.items)) {
    throw new Error("Unsupported assigned issues list contract.");
  }
  return {
    schemaVersion: 1,
    connectionId: item.connectionId,
    jql: item.jql,
    complete: item.complete,
    assignedCount: item.assignedCount,
    items: item.items.map(parseExternalIssue),
  };
}

export function parseRemoteWorklog(value: unknown): RemoteWorklog {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid remote worklog response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.remoteWorklogId !== "string"
      || typeof item.itemKey !== "string" || typeof item.authorId !== "string"
      || typeof item.startedUtc !== "string" || typeof item.durationSecs !== "number"
      || typeof item.description !== "string") {
    throw new Error("Unsupported remote worklog contract.");
  }
  return item as unknown as RemoteWorklog;
}

export function parseIssueWorklogs(value: unknown): IssueWorklogs {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid issue worklogs response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.connectionId !== "string"
      || typeof item.issueKey !== "string" || typeof item.complete !== "boolean"
      || typeof item.verifiedUserId !== "string" || !Array.isArray(item.items)) {
    throw new Error("Unsupported issue worklogs contract.");
  }
  return {
    schemaVersion: 1,
    connectionId: item.connectionId,
    issueKey: item.issueKey,
    complete: item.complete,
    verifiedUserId: item.verifiedUserId,
    items: item.items.map(parseRemoteWorklog),
  };
}

export function parsePublicationReceipt(value: unknown): PublicationReceipt {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid publication receipt response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.operationId !== "string"
      || typeof item.originalLocalId !== "string" || typeof item.connectionId !== "string"
      || typeof item.remoteWorklogId !== "string" || typeof item.outcome !== "string"
      || typeof item.confirmedAtUtc !== "string") {
    throw new Error("Unsupported publication receipt contract.");
  }
  return item as unknown as PublicationReceipt;
}

export function parsePendingOperation(value: unknown): PendingOperation {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid pending operation response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.operationId !== "string"
      || typeof item.changeId !== "string" || typeof item.localId !== "string"
      || typeof item.connectionId !== "string" || typeof item.targetIssueKey !== "string"
      || typeof item.boundRevision !== "number" || typeof item.state !== "string"
      || typeof item.createdAtUtc !== "string") {
    throw new Error("Unsupported pending operation contract.");
  }
  return item as unknown as PendingOperation;
}

export function parseReceiptsAndPending(value: unknown): ReceiptsAndPending {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid receipts/pending response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || !Array.isArray(item.receipts)
      || !Array.isArray(item.pendingOperations)) {
    throw new Error("Unsupported receipts/pending contract.");
  }
  return {
    schemaVersion: 1,
    receipts: item.receipts.map(parsePublicationReceipt),
    pendingOperations: item.pendingOperations.map(parsePendingOperation),
  };
}

export function parsePublishDraftResult(value: unknown): PublishDraftResult {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid publish draft result.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1
      || (item.outcome !== "confirmed" && item.outcome !== "rejected"
        && item.outcome !== "needs_checking" && item.outcome !== "conflict")
      || typeof item.operationId !== "string" || typeof item.message !== "string") {
    throw new Error("Unsupported publish draft result contract.");
  }
  return {
    schemaVersion: 1,
    outcome: item.outcome,
    operationId: item.operationId,
    message: item.message,
    receipt: item.receipt ? parsePublicationReceipt(item.receipt) : null,
    conflict: (item.conflict as PreflightConflict | null | undefined) ?? null,
  };
}

export function parseReconciliationCheck(value: unknown): ReconciliationCheck {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new Error("Invalid reconciliation check response.");
  }
  const item = value as Record<string, unknown>;
  if (item.schemaVersion !== 1 || typeof item.candidateCount !== "number"
      || !Array.isArray(item.candidates)) {
    throw new Error("Unsupported reconciliation check contract.");
  }
  return {
    schemaVersion: 1,
    operation: parsePendingOperation(item.operation),
    strongEvidenceRemoteId: typeof item.strongEvidenceRemoteId === "string" ? item.strongEvidenceRemoteId : null,
    evidenceReason: typeof item.evidenceReason === "string" ? item.evidenceReason : null,
    candidateCount: item.candidateCount,
    candidates: item.candidates.map(parseRemoteWorklog),
  };
}


// ---------- Summary & On-Demand History Contracts (JWD-030..JWD-035) ----------

export interface SummaryWorklogRow {
  rowId: string;
  source: "local" | "pending_overlay" | "remote";
  localId: string | null;
  connectionId: string | null;
  connectionLabel: string | null;
  remoteWorklogId: string | null;
  itemKey: string;
  itemSummary: string;
  projectKey: string;
  projectLabel: string;
  localDate: string;
  startedUtcIso: string;
  durationSecs: number;
  description: string;
}

export interface SummaryDailyTotal {
  localDate: string;
  isWeekday: boolean;
  totalSeconds: number;
  onTarget: boolean;
}

export interface SummaryWeekRow {
  itemKey: string;
  itemSummary: string;
  projectKey: string;
  connectionId: string | null;
  daySeconds: number[];
  totalSeconds: number;
}

export interface SummaryProjectItem {
  itemKey: string;
  itemSummary: string;
  totalSeconds: number;
}

export interface SummaryProjectRow {
  projectKey: string;
  projectLabel: string;
  totalSeconds: number;
  entryCount: number;
  items: SummaryProjectItem[];
}

export interface SummaryReportRow {
  itemKey: string;
  itemSummary: string;
  projectKey: string;
  connectionId: string | null;
  connectionLabel: string | null;
  selectedPeriodSeconds: number;
  estimatesAvailable: boolean;
  originalEstimateSecs: number | null;
  jiraTotalSpentSecs: number | null;
  remainingEstimateSecs: number | null;
  varianceSecs: number | null;
}

export interface SummaryPeriodBundle {
  startDate: string;
  endDate: string;
  ianaZone: string;
  scopeLabel: string;
  hasConnections: boolean;
  remoteComplete: boolean;
  lastRefreshUtc: string | null;
  unavailableScope: string | null;
  loadedMonthCount: number;
  requestedMonthCount: number;
  totalSeconds: number;
  loggedDays: number;
  averagePerLoggedDaySecs: number;
  weekdayCount: number;
  onTargetWeekdays: number;
  onTargetRateBps: number;
  dailyTotals: SummaryDailyTotal[];
  needsCheckingCount: number;
  needsCheckingSeconds: number;
  rows: SummaryWorklogRow[];
  weekDates: string[];
  weekDayTotals: number[];
  weekRows: SummaryWeekRow[];
  projects: SummaryProjectRow[];
  reportRows: SummaryReportRow[];
}

export interface HeatmapDayCell {
  localDate: string;
  dayOfMonth: number;
  totalSeconds: number;
  distinctIssues: number;
  hoursLevel: string;
  issuesLevel: string;
}

export interface HeatmapMonthBlock {
  year: number;
  month: number;
  firstWeekdayMon0: number;
  days: HeatmapDayCell[];
}

export interface SummaryHeatmap {
  anchorYear: number;
  anchorMonth: number;
  ianaZone: string;
  scopeLabel: string;
  remoteComplete: boolean;
  lastRefreshUtc: string | null;
  unavailableScope: string | null;
  months: HeatmapMonthBlock[];
}


// ---------- CSV Export, Notes, Templates, and Recents (JWD-036, 038, 039, 040, 041) ----------

export interface CsvExportResult {
  outcome: "saved" | "cancelled";
  filePath: string | null;
  rowCount: number;
  scopeLabel: string;
  remoteComplete: boolean;
  suggestedFilename: string;
}

export interface NoteRecord {
  noteId: string;
  scopeKind: "local_project" | "local_task" | "external_item";
  scopeId: string;
  connectionId: string | null;
  body: string;
  updatedAtUtc: string;
}

export interface NotesFileExchangeResult {
  outcome: "imported" | "exported" | "cancelled";
  filePath: string | null;
  count: number;
  connectionId: string;
}

export interface WorklogTemplate {
  templateId: string;
  name: string;
  projectId: string | null;
  taskId: string | null;
  connectionId: string | null;
  targetIssueKey: string | null;
  durationInput: string;
  description: string;
  updatedAtUtc: string;
}

export interface RecentItem {
  recentId: string;
  scopeKind: "local_task" | "external_item";
  scopeId: string;
  connectionId: string | null;
  label: string;
  lastUsedAtUtc: string;
}
