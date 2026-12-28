import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  bindDraftDestination,
  browseAssignedJiraIssues,
  connectJiraAccount,
  createBulkLocalWorklogs,
  createLocalWorklog,
  executeJiraIssueTransition,
  executeSplitGroup,
  fetchJiraIssueWorklogs,
  findJiraIssueByKey,
  getDeletedUndoBuffer,
  listJiraConnections,
  listJiraIssueTransitions,
  listJiraReceiptsAndPending,
  loadAssignedJiraIssues,
  publishJiraDraft,
  reconcileCheckCandidates,
  reconcileLinkConfirmed,
  reconcileMarkNotApplied,
  recreateFromDeletedUndoBuffer,
  resolveConflictReviseLocal,
  stageRemoteWorklogDelete,
  stageRemoteWorklogEdit,
  stageRemoteWorklogSplit,
  testJiraConnection,
  undoStagedPendingChange,
  validateExternalJiraIssueUrl,
} from "../bridge";
import type {
  AssignedIssuesList,
  DeletedUndoBuffer,
  ExternalIssue,
  IssueTransition,
  IssueWorklogs,
  JiraConnection,
  LocalWorklog,
  PreflightConflict,
  ReceiptsAndPending,
  ReconciliationCheck,
  RemoteWorklog,
} from "../contracts";
import { OverlayDialog } from "./OverlayDialog";

function formatSecs(secs: number): string {
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  if (h > 0 && m > 0) return `${h}h ${m}m`;
  if (h > 0) return `${h}h`;
  return `${m}m`;
}

interface JiraWorkspaceProps {
  profileId: string;
  worklogs: LocalWorklog[];
  mode?: "issues" | "pending";
  onRefreshWorkspace: () => void;
  onPrefillFromIssue: (connectionId: string, issueKey: string) => void;
}

export function JiraWorkspace({
  profileId,
  worklogs,
  onRefreshWorkspace,
  onPrefillFromIssue,
}: JiraWorkspaceProps) {
  const [disclosure, setDisclosure] = useState("");
  const [connections, setConnections] = useState<JiraConnection[]>([]);
  const [selectedConnId, setSelectedConnId] = useState("");

  const [siteUrl, setSiteUrl] = useState("");
  const [email, setEmail] = useState("");
  const [apiToken, setApiToken] = useState("");
  const [safeName, setSafeName] = useState("");
  const [connMsg, setConnMsg] = useState("");
  const [connErr, setConnErr] = useState("");

  const [assigned, setAssigned] = useState<AssignedIssuesList | null>(null);
  const [sortBy, setSortBy] = useState("updated");
  const [filterText, setFilterText] = useState("");
  const [issuesErr, setIssuesErr] = useState("");

  const [findKeyInput, setFindKeyInput] = useState("");
  const [inspected, setInspected] = useState<ExternalIssue | null>(null);
  const [inspectErr, setInspectErr] = useState("");
  const [navStatus, setNavStatus] = useState("");
  const [sessionWorklogs, setSessionWorklogs] = useState<IssueWorklogs | null>(null);

  const [bindKeyInput, setBindKeyInput] = useState("");
  const [reviewDraft, setReviewDraft] = useState<LocalWorklog | null>(null);
  const [publishBusy, setPublishBusy] = useState(false);
  const [publishMsg, setPublishMsg] = useState("");
  const [publishErr, setPublishErr] = useState("");
  const [receiptsData, setReceiptsData] = useState<ReceiptsAndPending | null>(null);
  const [reconcileResult, setReconcileResult] = useState<ReconciliationCheck | null>(null);
  const [notAppliedEvidenceAck, setNotAppliedEvidenceAck] = useState(false);

  const [bulkInput, setBulkInput] = useState("");
  const [bulkMsg, setBulkMsg] = useState("");
  const [transitions, setTransitions] = useState<IssueTransition[]>([]);
  const [selectedTransitionId, setSelectedTransitionId] = useState("");
  const [transitionConfirmOpen, setTransitionConfirmOpen] = useState(false);
  const [transitionMsg, setTransitionMsg] = useState("");
  const [stagingEditWl, setStagingEditWl] = useState<RemoteWorklog | null>(null);
  const [stageEditDur, setStageEditDur] = useState("45m");
  const [stageEditDesc, setStageEditDesc] = useState("");
  const [lastConflict, setLastConflict] = useState<{
    localId: string;
    revision: number;
    connectionId: string;
    conflict: PreflightConflict;
  } | null>(null);
  const [conflictReviseDur, setConflictReviseDur] = useState("45m");
  const [conflictReviseDesc, setConflictReviseDesc] = useState("");
  const [deletedUndo, setDeletedUndo] = useState<DeletedUndoBuffer | null>(null);

  const [duplicatingWl, setDuplicatingWl] = useState<RemoteWorklog | null>(null);
  const [dupDur, setDupDur] = useState("30m");
  const [dupDesc, setDupDesc] = useState("");
  const [dupClearDest, setDupClearDest] = useState(false);

  const [splittingWl, setSplittingWl] = useState<RemoteWorklog | null>(null);
  const [splitP1Dur, setSplitP1Dur] = useState("15m");
  const [splitP1Desc, setSplitP1Desc] = useState("");
  const [splitP2Dur, setSplitP2Dur] = useState("15m");
  const [splitP2Desc, setSplitP2Desc] = useState("");
  const [reviewSplitGroup, setReviewSplitGroup] = useState<{
    groupId: string;
    part1: LocalWorklog;
    part2: LocalWorklog;
  } | null>(null);
  const [splitApprove1, setSplitApprove1] = useState(false);
  const [splitApprove2, setSplitApprove2] = useState(false);

  const refreshConnections = useCallback(async () => {
    const [res, rec] = await Promise.all([
      listJiraConnections(profileId),
      listJiraReceiptsAndPending(profileId),
    ]);
    setDisclosure(res.authModeDisclosure);
    setConnections(res.connections);
    setReceiptsData(rec);
    if (!selectedConnId && res.connections.length > 0) {
      setSelectedConnId(res.connections[0].connectionId);
    }
  }, [profileId, selectedConnId]);

  useEffect(() => {
    void refreshConnections().catch((e: unknown) => {
      setConnErr(e instanceof Error ? e.message : String(e));
    });
  }, [refreshConnections]);

  const onConnect = async (e: FormEvent) => {
    e.preventDefault();
    setConnErr("");
    setConnMsg("");
    try {
      const res = await connectJiraAccount({
        profileId,
        siteUrl,
        email,
        apiToken,
        safeName: safeName.trim() || null,
      });
      setApiToken("");
      setSelectedConnId(res.connection.connectionId);
      setConnMsg(
        res.updatedExisting
          ? `Updated existing connection "${res.connection.safeName}" (gen ${res.connection.generation}).`
          : `Connected "${res.connection.safeName}" as ${res.verifiedDisplayName}.`,
      );
      await refreshConnections();
    } catch (error: unknown) {
      setConnErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onTestConn = async (connectionId: string) => {
    setConnErr("");
    setConnMsg("");
    try {
      const res = await testJiraConnection(profileId, connectionId);
      setConnMsg(`Verified ${res.verifiedDisplayName} (${res.verifiedAccountId}) at ${res.siteUrl}.`);
    } catch (error: unknown) {
      setConnErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onLoadAssigned = async () => {
    if (!selectedConnId) return;
    setIssuesErr("");
    try {
      const loaded = await loadAssignedJiraIssues(profileId, selectedConnId);
      setAssigned(loaded);
      const browsed = await browseAssignedJiraIssues(profileId, selectedConnId, sortBy, filterText);
      setAssigned(browsed);
    } catch (error: unknown) {
      setIssuesErr(error instanceof Error ? error.message : String(error));
    }
  };

  useEffect(() => {
    if (!selectedConnId || !assigned?.complete) return;
    void browseAssignedJiraIssues(profileId, selectedConnId, sortBy, filterText)
      .then(setAssigned)
      .catch((error: unknown) => {
        setIssuesErr(error instanceof Error ? error.message : String(error));
      });
  }, [profileId, selectedConnId, sortBy, filterText, assigned?.complete]);

  const onFindByKey = async (e: FormEvent) => {
    e.preventDefault();
    if (!selectedConnId) return;
    setInspectErr("");
    setNavStatus("");
    try {
      const item = await findJiraIssueByKey(profileId, selectedConnId, findKeyInput);
      setInspected(item);
    } catch (error: unknown) {
      setInspectErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onCheckExternalUrl = async (issueKey: string) => {
    if (!selectedConnId) return;
    setNavStatus("");
    try {
      const url = await validateExternalJiraIssueUrl(profileId, selectedConnId, issueKey);
      setNavStatus(`Validated HTTPS URL: ${url}`);
    } catch (error: unknown) {
      setNavStatus(error instanceof Error ? error.message : String(error));
    }
  };

  const onLoadIssueWorklogs = async (connectionId: string, issueKey: string) => {
    setInspectErr("");
    try {
      const res = await fetchJiraIssueWorklogs(profileId, connectionId, issueKey);
      setSessionWorklogs(res);
    } catch (error: unknown) {
      setInspectErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onBindDraft = async (wl: LocalWorklog) => {
    if (!selectedConnId || !bindKeyInput.trim()) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const updated = await bindDraftDestination({
        profileId,
        localId: wl.localId,
        expectedRevision: wl.revision,
        connectionId: selectedConnId,
        targetIssueKey: bindKeyInput.trim(),
      });
      setPublishMsg(`Bound draft ${updated.localId} to ${updated.targetIssueKey ?? "none"} (rev ${updated.revision}).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmPublish = async () => {
    if (!reviewDraft || !reviewDraft.connectionId || !reviewDraft.targetIssueKey || !reviewDraft.approvalHash) {
      return;
    }
    setPublishBusy(true);
    setPublishErr("");
    setPublishMsg("");
    try {
      const res = await publishJiraDraft({
        profileId,
        localId: reviewDraft.localId,
        expectedRevision: reviewDraft.revision,
        connectionId: reviewDraft.connectionId,
        targetIssueKey: reviewDraft.targetIssueKey,
        approvalHash: reviewDraft.approvalHash,
      });
      const publishedConn = reviewDraft.connectionId;
      const publishedKey = reviewDraft.targetIssueKey;
      const publishedLocalId = reviewDraft.localId;
      const publishedRev = reviewDraft.revision;
      setReviewDraft(null);
      setLastConflict(null);
      if (res.outcome === "confirmed") {
        setPublishMsg(res.message);
        try {
          const [refreshedWl, undoBuf] = await Promise.all([
            fetchJiraIssueWorklogs(profileId, publishedConn, publishedKey),
            getDeletedUndoBuffer(),
          ]);
          setSessionWorklogs(refreshedWl);
          setDeletedUndo(undoBuf);
        } catch {
          // Best-effort refresh of session worklogs after confirmed publish
        }
      } else if (res.outcome === "conflict" && res.conflict) {
        setLastConflict({
          localId: publishedLocalId,
          revision: publishedRev,
          connectionId: publishedConn,
          conflict: res.conflict,
        });
        setConflictReviseDur(formatSecs(res.conflict.localDesired.durationSecs));
        setConflictReviseDesc(res.conflict.localDesired.description);
        setPublishErr(`[conflict] ${res.message} (op=${res.operationId})`);
      } else {
        setPublishErr(`[${res.outcome}] ${res.message} (op=${res.operationId})`);
      }
      onRefreshWorkspace();
      await refreshConnections();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    } finally {
      setPublishBusy(false);
    }
  };

  const onCheckReconcile = async (operationId: string) => {
    setPublishErr("");
    setPublishMsg("");
    setNotAppliedEvidenceAck(false);
    try {
      const res = await reconcileCheckCandidates(profileId, operationId);
      setReconcileResult(res);
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onLinkReconciled = async (operationId: string, remoteWorklogId: string) => {
    setPublishErr("");
    setPublishMsg("");
    try {
      const receipt = await reconcileLinkConfirmed(profileId, operationId, remoteWorklogId);
      setReconcileResult(null);
      setPublishMsg(`Reconciled without replay: linked remote worklog ${receipt.remoteWorklogId} and cleaned draft.`);
      onRefreshWorkspace();
      await refreshConnections();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onMarkNotApplied = async (operationId: string) => {
    setPublishErr("");
    setPublishMsg("");
    try {
      await reconcileMarkNotApplied(profileId, operationId);
      setReconcileResult(null);
      setPublishMsg(`Marked ${operationId} as not applied; draft remains available for fresh review.`);
      await refreshConnections();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onCreateBulkDrafts = async (e: FormEvent) => {
    e.preventDefault();
    if (!selectedConnId) return;
    setBulkMsg("");
    setPublishErr("");
    try {
      const lines = bulkInput
        .split("\n")
        .map((l) => l.trim())
        .filter(Boolean);
      const items = lines.map((line) => {
        const [key, dur, ...descParts] = line.split("|").map((s) => s.trim());
        return {
          connectionId: selectedConnId,
          targetIssueKey: key,
          durationInput: dur || "15m",
          startLocalIso: "2026-12-26T09:00",
          ianaZone: "UTC",
          description: descParts.join(" | "),
        };
      });
      const created = await createBulkLocalWorklogs({ profileId, items });
      setBulkInput("");
      setBulkMsg(`Created ${created.length} local draft(s) offline (0 Jira POSTs). Confirm each individually to publish.`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onLoadTransitions = async () => {
    if (!inspected) return;
    setTransitionMsg("");
    try {
      const list = await listJiraIssueTransitions(profileId, inspected.connectionId, inspected.itemKey);
      setTransitions(list);
      if (list.length > 0) setSelectedTransitionId(list[0].transitionId);
    } catch (error: unknown) {
      setTransitionMsg(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmTransition = async () => {
    if (!inspected || !selectedTransitionId) return;
    setTransitionConfirmOpen(false);
    setTransitionMsg("");
    try {
      const res = await executeJiraIssueTransition({
        profileId,
        connectionId: inspected.connectionId,
        issueKey: inspected.itemKey,
        transitionId: selectedTransitionId,
      });
      setTransitionMsg(`[${res.outcome}] ${res.message}`);
      if (res.refreshedIssue) setInspected(res.refreshedIssue);
    } catch (error: unknown) {
      setTransitionMsg(error instanceof Error ? error.message : String(error));
    }
  };

  const onSubmitStageEdit = async (e: FormEvent) => {
    e.preventDefault();
    if (!stagingEditWl || !sessionWorklogs) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const staged = await stageRemoteWorklogEdit({
        profileId,
        connectionId: sessionWorklogs.connectionId,
        issueKey: stagingEditWl.itemKey,
        remoteWorklogId: stagingEditWl.remoteWorklogId,
        baseStartedUtc: stagingEditWl.startedUtc,
        baseDurationSecs: stagingEditWl.durationSecs,
        baseDescription: stagingEditWl.description,
        durationInput: stageEditDur,
        startLocalIso: "2026-12-26T09:00",
        ianaZone: "UTC",
        description: stageEditDesc,
      });
      setStagingEditWl(null);
      setPublishMsg(`Staged pending-update ${staged.localId} for remote worklog ${stagingEditWl.remoteWorklogId} (0 provider calls).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onStageDelete = async (w: RemoteWorklog) => {
    if (!sessionWorklogs) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const staged = await stageRemoteWorklogDelete({
        profileId,
        connectionId: sessionWorklogs.connectionId,
        issueKey: w.itemKey,
        remoteWorklogId: w.remoteWorklogId,
        baseStartedUtc: w.startedUtc,
        baseDurationSecs: w.durationSecs,
        baseDescription: w.description,
      });
      setPublishMsg(`Staged pending-delete ${staged.localId} for remote worklog ${w.remoteWorklogId} (0 provider calls).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onUndoStaged = async (localId: string, revision: number) => {
    setPublishErr("");
    setPublishMsg("");
    try {
      await undoStagedPendingChange(profileId, localId, revision);
      setLastConflict(null);
      setPublishMsg(`Undid staged pending change ${localId} locally (0 provider calls).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onRecreateDeleted = async () => {
    setPublishErr("");
    setPublishMsg("");
    try {
      const recreated = await recreateFromDeletedUndoBuffer(profileId);
      setDeletedUndo(null);
      setPublishMsg(`Recreated local draft ${recreated.localId} from session Undo buffer (requires explicit Publish).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onSubmitDuplicate = async (e: FormEvent) => {
    e.preventDefault();
    if (!duplicatingWl || !sessionWorklogs) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const created = await createLocalWorklog({
        profileId,
        projectId: null,
        taskId: null,
        connectionId: dupClearDest ? null : sessionWorklogs.connectionId,
        targetIssueKey: dupClearDest ? null : duplicatingWl.itemKey,
        durationInput: dupDur,
        startLocalIso: "2026-12-26T09:00",
        ianaZone: "UTC",
        description: dupDesc,
      });
      setDuplicatingWl(null);
      setPublishMsg(`Duplicated into new local draft ${created.localId} (original untouched; 0 provider calls).`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onSubmitStageSplit = async (e: FormEvent) => {
    e.preventDefault();
    if (!splittingWl || !sessionWorklogs) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const res = await stageRemoteWorklogSplit({
        profileId,
        connectionId: sessionWorklogs.connectionId,
        issueKey: splittingWl.itemKey,
        remoteWorklogId: splittingWl.remoteWorklogId,
        baseStartedUtc: splittingWl.startedUtc,
        baseDurationSecs: splittingWl.durationSecs,
        baseDescription: splittingWl.description,
        part1DurationInput: splitP1Dur,
        part1Description: splitP1Desc,
        part2DurationInput: splitP2Dur,
        part2Description: splitP2Desc,
        startLocalIso: "2026-12-26T09:00",
        ianaZone: "UTC",
      });
      setSplittingWl(null);
      setPublishMsg(`Staged split group ${res.splitGroupId} (0 provider calls). Confirm both parts to execute.`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmExecuteSplit = async () => {
    if (!reviewSplitGroup || !splitApprove1 || !splitApprove2) return;
    const { part1, part2 } = reviewSplitGroup;
    if (!part1.connectionId || !part1.targetIssueKey || !part1.approvalHash || !part2.approvalHash) {
      return;
    }
    setPublishBusy(true);
    setPublishErr("");
    setPublishMsg("");
    try {
      const res = await executeSplitGroup({
        profileId,
        connectionId: part1.connectionId,
        issueKey: part1.targetIssueKey,
        part1LocalId: part1.localId,
        part1ExpectedRevision: part1.revision,
        part1ApprovalHash: part1.approvalHash,
        part2LocalId: part2.localId,
        part2ExpectedRevision: part2.revision,
        part2ApprovalHash: part2.approvalHash,
      });
      setReviewSplitGroup(null);
      if (res.outcome === "confirmed") {
        setPublishMsg(`${res.message} (orig=${res.originalRemoteId}, new=${res.knownNewPartId})`);
      } else {
        setPublishErr(`[${res.outcome}] ${res.message} (op=${res.operationId}, newPart=${res.knownNewPartId ?? "unknown"})`);
      }
      onRefreshWorkspace();
      await refreshConnections();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    } finally {
      setPublishBusy(false);
    }
  };

  const onResolveConflictRevise = async (e: FormEvent) => {
    e.preventDefault();
    if (!lastConflict || !lastConflict.conflict.latestRemote) return;
    setPublishErr("");
    setPublishMsg("");
    try {
      const remote = lastConflict.conflict.latestRemote;
      const updated = await resolveConflictReviseLocal({
        profileId,
        localId: lastConflict.localId,
        expectedRevision: lastConflict.revision,
        remoteWorklogId: remote.remoteWorklogId,
        issueKey: remote.itemKey,
        latestRemoteStartedUtc: remote.startedUtc,
        latestRemoteDurationSecs: remote.durationSecs,
        latestRemoteDescription: remote.description,
        durationInput: conflictReviseDur,
        startLocalIso: "2026-12-26T09:00",
        ianaZone: "UTC",
        description: conflictReviseDesc,
      });
      setLastConflict(null);
      setPublishMsg(`Conflict resolved: refreshed baseline & updated ${updated.localId} (rev ${updated.revision}). Confirm to publish.`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const connById = new Map(connections.map((c) => [c.connectionId, c]));
  const worklogById = new Map(worklogs.map((w) => [w.localId, w]));
  const unknownOps = (receiptsData?.pendingOperations ?? []).filter((o) => o.state === "unknown");
  const unknownLocalIds = new Set(unknownOps.map((o) => o.localId));
  const unresolvedNeedsCheckingSecs = unknownOps.reduce(
    (sum, op) => sum + (worklogById.get(op.localId)?.durationSecs ?? 0),
    0,
  );
  const splitGroupsMap = new Map<string, LocalWorklog[]>();
  for (const w of worklogs) {
    if (w.changeKind === "split" && w.splitGroupId && !unknownLocalIds.has(w.localId)) {
      const arr = splitGroupsMap.get(w.splitGroupId) ?? [];
      arr.push(w);
      arr.sort((a, b) => a.localId.localeCompare(b.localId));
      splitGroupsMap.set(w.splitGroupId, arr);
    }
  }
  const boundDrafts = worklogs.filter(
    (w) => w.connectionId && w.targetIssueKey && !unknownLocalIds.has(w.localId) && w.changeKind !== "split",
  );
  const unboundDrafts = worklogs.filter((w) => !w.connectionId || !w.targetIssueKey);

  return (
    <>
      <section className="settings-row" aria-labelledby="jira-conns-heading">
        <div>
          <h2 id="jira-conns-heading">Connections — Jira accounts (JWD-009)</h2>
          <p id="jira-auth-disclosure">
            {disclosure || "Jira Cloud connections use personal email + API token held in Windows Credential Manager."}
          </p>
        </div>
        <div className="diagnostic-panel">
          <form onSubmit={onConnect}>
            <label htmlFor="jira-site-url">Site URL</label>
            <input id="jira-site-url" type="text" value={siteUrl} onChange={(e) => setSiteUrl(e.target.value)} placeholder="https://your-site.atlassian.net" />
            <label htmlFor="jira-email">Account email</label>
            <input id="jira-email" type="text" value={email} onChange={(e) => setEmail(e.target.value)} placeholder="you@example.com" />
            <label htmlFor="jira-token">API token</label>
            <input id="jira-token" type="password" value={apiToken} onChange={(e) => setApiToken(e.target.value)} placeholder="OS-stored API token" />
            <label htmlFor="jira-safe-name">Display label (optional)</label>
            <input id="jira-safe-name" type="text" value={safeName} onChange={(e) => setSafeName(e.target.value)} placeholder="e.g. Acme Work" />
            <button id="jira-connect-btn" type="submit">Verify &amp; add Jira account</button>
          </form>
          {connMsg && <p id="jira-conn-msg" role="status" className="detail">{connMsg}</p>}
          {connErr && <p id="jira-conn-err" role="alert" className="detail">{connErr}</p>}
          {connections.length > 0 && (
            <ul id="jira-connections-list">
              {connections.map((c) => (
                <li key={c.connectionId}>
                  <button type="button" data-conn-select={c.connectionId} onClick={() => setSelectedConnId(c.connectionId)}>
                    {c.safeName} ({c.resourceId}, gen {c.generation})
                  </button>{" "}
                  <button type="button" data-conn-test={c.connectionId} onClick={() => onTestConn(c.connectionId)}>
                    Test connection
                  </button>
                </li>
              ))}
            </ul>
          )}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="jira-issues-heading">
        <div>
          <h2 id="jira-issues-heading">Issues — Assigned query &amp; Find by key (JWD-010 / JWD-011)</h2>
          <p>Complete cursor-paginated assigned issues in session memory; direct lookup never redefines the assigned list.</p>
        </div>
        <div className="diagnostic-panel">
          <div className="button-row">
            <select id="issues-conn-select" value={selectedConnId} onChange={(e) => setSelectedConnId(e.target.value)}>
              <option value="">Select connection</option>
              {connections.map((c) => (
                <option key={c.connectionId} value={c.connectionId}>{c.safeName}</option>
              ))}
            </select>
            <button id="issues-load-btn" type="button" disabled={!selectedConnId} onClick={onLoadAssigned}>
              Load assigned issues
            </button>
            <select id="issues-sort" value={sortBy} onChange={(e) => setSortBy(e.target.value)}>
              <option value="updated">Sort: Updated</option>
              <option value="key">Sort: Key</option>
              <option value="dueDate">Sort: Due date</option>
              <option value="priority">Sort: Priority</option>
            </select>
            <input
              id="issues-filter"
              type="text"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
              placeholder="Filter assigned issues…"
            />
          </div>
          {issuesErr && <p id="issues-err" role="alert" className="detail">{issuesErr}</p>}
          {assigned && (
            <>
              <p id="issues-meta" className="detail mono">
                assigned={assigned.assignedCount} | complete={String(assigned.complete)} | showing={assigned.items.length}
              </p>
              <ul id="assigned-issues-list">
                {assigned.items.map((it) => (
                  <li key={it.itemKey}>
                    <strong className="mono">{it.itemKey}</strong> — {it.summary} [{it.statusName}]
                    {it.priorityName ? ` (${it.priorityName})` : ""}
                    {it.dueDate ? ` due ${it.dueDate}` : ""}
                  </li>
                ))}
              </ul>
            </>
          )}

          <form onSubmit={onFindByKey} className="button-row">
            <input
              id="find-issue-key"
              type="text"
              value={findKeyInput}
              onChange={(e) => setFindKeyInput(e.target.value)}
              placeholder="Find by key (e.g. PROJ-99)"
            />
            <button id="find-issue-btn" type="submit" disabled={!selectedConnId}>Find by key</button>
          </form>
          {inspectErr && <p id="inspect-err" role="alert" className="detail">{inspectErr}</p>}
          {inspected && (
            <div id="issue-inspector" className="plain-panel">
              <strong className="mono">{inspected.itemKey}</strong>: {inspected.summary} [{inspected.statusName}]
              <p className="detail">
                Assignee: {inspected.assigneeName ?? "Unassigned"} | Priority: {inspected.priorityName ?? "None"}
              </p>
              <div className="button-row">
                <button
                  id="inspect-log-locally-btn"
                  type="button"
                  onClick={() => onPrefillFromIssue(inspected.connectionId, inspected.itemKey)}
                >
                  Log work locally
                </button>
                <button
                  id="inspect-load-worklogs-btn"
                  type="button"
                  onClick={() => onLoadIssueWorklogs(inspected.connectionId, inspected.itemKey)}
                >
                  Load session worklogs (RAM)
                </button>
                <button id="inspect-open-url-btn" type="button" onClick={() => onCheckExternalUrl(inspected.itemKey)}>
                  Validate external HTTPS URL
                </button>
                <button id="inspect-load-transitions-btn" type="button" onClick={onLoadTransitions}>
                  Load transitions (JWD-027)
                </button>
              </div>
              {transitions.length > 0 && (
                <div className="button-row" id="transitions-panel">
                  <select
                    id="inspect-transition-select"
                    value={selectedTransitionId}
                    onChange={(e) => setSelectedTransitionId(e.target.value)}
                  >
                    {transitions.map((t) => (
                      <option key={t.transitionId} value={t.transitionId}>{t.name}</option>
                    ))}
                  </select>
                  <button
                    id="inspect-transition-btn"
                    type="button"
                    onClick={() => setTransitionConfirmOpen(true)}
                  >
                    Transition status…
                  </button>
                </div>
              )}
              {transitionMsg && <p id="inspect-transition-msg" role="status" className="detail">{transitionMsg}</p>}
              {navStatus && <p id="inspect-nav-status" className="detail">{navStatus}</p>}
              {sessionWorklogs && sessionWorklogs.issueKey === inspected.itemKey && (
                <div id="session-worklogs-panel">
                  <p id="session-worklogs-meta" className="detail mono">
                    RAM-only worklogs for {sessionWorklogs.issueKey}: count={sessionWorklogs.items.length} | complete={String(sessionWorklogs.complete)}
                  </p>
                  <ul id="session-worklogs-list">
                    {sessionWorklogs.items.map((w) => (
                      <li key={w.remoteWorklogId}>
                        <strong className="mono">{w.remoteWorklogId}</strong> ({formatSecs(w.durationSecs)}) — {w.description || "(no description)"} |{" "}
                        <span className="mono">
                          {w.authorId === sessionWorklogs.verifiedUserId ? "verified-user" : `other-author:${w.authorId}`}
                        </span>{" "}
                        {w.authorId === sessionWorklogs.verifiedUserId && (
                          <>
                            <button
                              type="button"
                              data-stage-edit={w.remoteWorklogId}
                              onClick={() => {
                                setStagingEditWl(w);
                                setStageEditDur(formatSecs(w.durationSecs));
                                setStageEditDesc(w.description);
                              }}
                            >
                              Stage edit
                            </button>{" "}
                            <button
                              type="button"
                              data-stage-delete={w.remoteWorklogId}
                              onClick={() => void onStageDelete(w)}
                            >
                              Stage delete
                            </button>{" "}
                            <button
                              type="button"
                              data-duplicate-wl={w.remoteWorklogId}
                              onClick={() => {
                                setDuplicatingWl(w);
                                setDupDur(formatSecs(w.durationSecs));
                                setDupDesc(w.description);
                                setDupClearDest(false);
                              }}
                            >
                              Duplicate…
                            </button>{" "}
                            <button
                              type="button"
                              data-split-wl={w.remoteWorklogId}
                              onClick={() => {
                                setSplittingWl(w);
                                const half = Math.max(60, Math.floor(w.durationSecs / 2));
                                const rem = Math.max(60, w.durationSecs - half);
                                setSplitP1Dur(formatSecs(half));
                                setSplitP1Desc(`${w.description} (part 1)`);
                                setSplitP2Dur(formatSecs(rem));
                                setSplitP2Desc(`${w.description} (part 2)`);
                              }}
                            >
                              Split…
                            </button>
                          </>
                        )}
                      </li>
                    ))}
                  </ul>
                </div>
              )}
            </div>
          )}
        </div>
      </section>

      <section className="settings-row" aria-labelledby="pending-publish-heading">
        <div>
          <h2 id="pending-publish-heading">Pending Changes — Review &amp; Publish (JWD-064 / JWD-065 / JWD-091)</h2>
          <p>Each bound draft requires explicit per-entry confirmation. Confirmed writes store minimal receipts only and remove completed draft payloads.</p>
        </div>
        <div className="diagnostic-panel">
          {publishMsg && <p id="publish-msg" role="status" className="detail">{publishMsg}</p>}
          {publishErr && <p id="publish-err" role="alert" className="detail">{publishErr}</p>}
          {lastConflict && (
            <div id="preflight-conflict-panel" className="plain-panel">
              <strong>Preflight conflict ({lastConflict.conflict.kind}) — {connById.get(lastConflict.connectionId)?.safeName ?? lastConflict.connectionId}</strong>
              <p className="detail">{lastConflict.conflict.summary}</p>
              <p className="detail mono">
                base={lastConflict.conflict.base.durationSecs}s | desired={lastConflict.conflict.localDesired.durationSecs}s | remote={lastConflict.conflict.latestRemote ? `${lastConflict.conflict.latestRemote.durationSecs}s` : "deleted"}
              </p>
              <div className="button-row">
                <button
                  id="conflict-keep-remote-btn"
                  type="button"
                  onClick={() => void onUndoStaged(lastConflict.localId, lastConflict.revision)}
                >
                  Keep remote (discard local)
                </button>
              </div>
              {lastConflict.conflict.latestRemote && (
                <form onSubmit={onResolveConflictRevise} className="button-row">
                  <input
                    id="conflict-revise-dur"
                    type="text"
                    value={conflictReviseDur}
                    onChange={(e) => setConflictReviseDur(e.target.value)}
                    aria-label="Revised duration"
                  />
                  <input
                    id="conflict-revise-desc"
                    type="text"
                    value={conflictReviseDesc}
                    onChange={(e) => setConflictReviseDesc(e.target.value)}
                    aria-label="Revised description"
                  />
                  <button id="conflict-revise-btn" type="submit">
                    Revise local &amp; refresh baseline
                  </button>
                </form>
              )}
            </div>
          )}

          {deletedUndo && (
            <div id="deleted-undo-banner" className="plain-panel">
              <p className="detail">
                Deleted {deletedUndo.originalRemoteId} ({formatSecs(deletedUndo.durationSecs)} on {deletedUndo.itemKey}). {deletedUndo.sessionOnlyNotice}
              </p>
              <button id="recreate-deleted-btn" type="button" onClick={() => void onRecreateDeleted()}>
                Recreate as new local draft
              </button>
            </div>
          )}

          {selectedConnId && (
            <form onSubmit={onCreateBulkDrafts}>
              <label htmlFor="bulk-drafts-input">Bulk local drafts (JWD-026, one per line: ISSUE-KEY | duration | description)</label>
              <textarea
                id="bulk-drafts-input"
                rows={2}
                value={bulkInput}
                onChange={(e) => setBulkInput(e.target.value)}
                placeholder="WLS-10 | 30m | First item"
              />
              <button id="bulk-create-btn" type="submit">Create bulk local drafts (0 POSTs)</button>
              {bulkMsg && <p id="bulk-msg" role="status" className="detail">{bulkMsg}</p>}
            </form>
          )}

          {boundDrafts.length === 0 ? (
            <p id="bound-drafts-empty" className="detail">No bound drafts awaiting review.</p>
          ) : (
            <ul id="bound-drafts-list">
              {boundDrafts.map((wl) => {
                const targetConn = wl.connectionId ? connById.get(wl.connectionId) : undefined;
                return (
                  <li key={wl.localId}>
                    <strong className="mono">{wl.targetIssueKey}</strong> ({targetConn?.safeName ?? wl.connectionId}) —{" "}
                    {wl.changeKind === "update" && <span className="mono">[pending-update] </span>}
                    {wl.changeKind === "delete" && <span className="mono">[pending-delete] </span>}
                    {formatSecs(wl.durationSecs)} | {wl.description || "(no description)"} |{" "}
                    <span className="mono">rev={wl.revision}</span>{" "}
                    <button
                      type="button"
                      data-review-publish={wl.localId}
                      onClick={() => setReviewDraft(wl)}
                    >
                      Review &amp; Publish
                    </button>{" "}
                    {(wl.changeKind === "update" || wl.changeKind === "delete") && (
                      <button
                        type="button"
                        data-undo-staged={wl.localId}
                        onClick={() => void onUndoStaged(wl.localId, wl.revision)}
                      >
                        Undo staged
                      </button>
                    )}
                  </li>
                );
              })}
            </ul>
          )}

          {splitGroupsMap.size > 0 && (
            <div id="split-groups-panel">
              <h3>Ordered Split Groups (JWD-024 / JWD-025)</h3>
              <ul id="split-groups-list">
                {Array.from(splitGroupsMap.entries()).map(([gid, parts]) => (
                  <li key={gid}>
                    <span className="mono">{gid}</span> — {parts.map((p) => `${formatSecs(p.durationSecs)}`).join(" + ")}{" "}
                    {parts.length === 2 && (
                      <button
                        type="button"
                        data-review-split={gid}
                        onClick={() => {
                          setSplitApprove1(false);
                          setSplitApprove2(false);
                          setReviewSplitGroup({ groupId: gid, part1: parts[0], part2: parts[1] });
                        }}
                      >
                        Review &amp; Execute Split
                      </button>
                    )}
                  </li>
                ))}
              </ul>
            </div>
          )}

          {unboundDrafts.length > 0 && selectedConnId && (
            <div className="button-row">
              <input
                id="bind-issue-key-input"
                type="text"
                value={bindKeyInput}
                onChange={(e) => setBindKeyInput(e.target.value)}
                placeholder="Target issue key (e.g. PROJ-10)"
              />
              {unboundDrafts.slice(0, 3).map((wl) => (
                <button
                  key={wl.localId}
                  type="button"
                  data-bind-draft={wl.localId}
                  onClick={() => onBindDraft(wl)}
                >
                  Bind {wl.localId}
                </button>
              ))}
            </div>
          )}

          {unknownOps.length > 0 && (
            <div id="needs-checking-panel">
              <h3>Guided Needs checking recovery — Reconcile without replay (JWD-091 / JWD-092)</h3>
              <p id="unresolved-totals-banner" className="detail mono">
                Unresolved — Needs checking (excluded from verified totals): {formatSecs(unresolvedNeedsCheckingSecs)} across {unknownOps.length} operation(s). Automatic resend is disabled.
              </p>
              <ul id="needs-checking-list">
                {unknownOps.map((op) => {
                  const localDraft = worklogById.get(op.localId);
                  const targetConn = connById.get(op.connectionId);
                  return (
                    <li key={op.operationId}>
                      <span className="mono">{op.operationId}</span> | Account: {targetConn?.safeName ?? op.connectionId} ({targetConn?.resourceId ?? ""}) | Target: <strong className="mono">{op.targetIssueKey}</strong> (rev={op.boundRevision})
                      {localDraft && (
                        <> — Local work: <strong>{formatSecs(localDraft.durationSecs)}</strong> ({localDraft.startUtc}) &ldquo;{localDraft.description || "(no description)"}&rdquo;</>
                      )}{" "}
                      <button
                        type="button"
                        data-reconcile-check={op.operationId}
                        onClick={() => onCheckReconcile(op.operationId)}
                      >
                        Inspect recent Jira entries
                      </button>
                    </li>
                  );
                })}
              </ul>
            </div>
          )}

          {reconcileResult && (
            <div id="reconcile-result-panel" className="plain-panel">
              <p className="detail mono">
                Reconciliation for {reconcileResult.operation.operationId}: candidates={reconcileResult.candidateCount} | strongEvidence={reconcileResult.strongEvidenceRemoteId ?? "none"}
              </p>
              {reconcileResult.evidenceReason && (
                <p className="detail">{reconcileResult.evidenceReason}</p>
              )}
              {reconcileResult.candidates.length > 0 && (
                <ul id="reconcile-candidates-list">
                  {reconcileResult.candidates.map((c) => (
                    <li key={c.remoteWorklogId} className="mono">
                      remote={c.remoteWorklogId} | {formatSecs(c.durationSecs)} | {c.startedUtc} | {c.description || "(no comment)"}
                    </li>
                  ))}
                </ul>
              )}
              <div className="button-row">
                {reconcileResult.strongEvidenceRemoteId ? (
                  <button
                    id="reconcile-link-btn"
                    type="button"
                    onClick={() =>
                      onLinkReconciled(
                        reconcileResult.operation.operationId,
                        reconcileResult.strongEvidenceRemoteId!,
                      )
                    }
                  >
                    Confirm link to {reconcileResult.strongEvidenceRemoteId} (no replay)
                  </button>
                ) : (
                  <p className="detail">Insufficient strong evidence; held in Needs checking (never auto-linked by similarity).</p>
                )}
                <button
                  id="reconcile-keep-unresolved-btn"
                  type="button"
                  onClick={() => setReconcileResult(null)}
                >
                  Keep unresolved
                </button>
              </div>
              <label className="detail">
                <input
                  id="reconcile-not-applied-confirm-chk"
                  type="checkbox"
                  checked={notAppliedEvidenceAck}
                  onChange={(e) => setNotAppliedEvidenceAck(e.target.checked)}
                />{" "}
                I inspected recent Jira entries and confirmed this worklog was not applied.
              </label>
              <div>
                <button
                  id="reconcile-not-applied-btn"
                  type="button"
                  disabled={!notAppliedEvidenceAck}
                  onClick={() => onMarkNotApplied(reconcileResult.operation.operationId)}
                >
                  Mark not applied (returns draft for fresh review)
                </button>
              </div>
            </div>
          )}

          {receiptsData && receiptsData.receipts.length > 0 && (
            <div id="receipts-panel">
              <h3>Minimal publication receipts ({receiptsData.receipts.length})</h3>
              <ul id="receipts-list">
                {receiptsData.receipts.map((r) => (
                  <li key={r.operationId} className="mono">
                    {r.operationId} | remote={r.remoteWorklogId} | {r.outcome} | {r.confirmedAtUtc}
                  </li>
                ))}
              </ul>
            </div>
          )}
        </div>
      </section>

      <OverlayDialog
        id="publish-confirm-dialog"
        title="Confirm single-entry Jira publication"
        open={reviewDraft !== null}
        onClose={() => setReviewDraft(null)}
      >
        {reviewDraft && (
          <div id="publish-confirm-body">
            <p>
              <strong>Account:</strong>{" "}
              {reviewDraft.connectionId
                ? `${connById.get(reviewDraft.connectionId)?.safeName ?? reviewDraft.connectionId} (${connById.get(reviewDraft.connectionId)?.resourceId ?? ""})`
                : "Unknown"}
            </p>
            <p>
              <strong>Target issue:</strong> <span className="mono">{reviewDraft.targetIssueKey}</span>
            </p>
            <p>
              <strong>Duration:</strong> {formatSecs(reviewDraft.durationSecs)} | <strong>Start (UTC):</strong>{" "}
              <span className="mono">{reviewDraft.startUtc}</span>
            </p>
            <p>
              <strong>Description:</strong> {reviewDraft.description || "(no description)"}
            </p>
            <p className="detail mono">
              Entry {reviewDraft.localId} | rev={reviewDraft.revision} | approval={reviewDraft.approvalHash}
            </p>
            <div className="button-row">
              <button
                id="publish-cancel-btn"
                type="button"
                disabled={publishBusy}
                onClick={() => setReviewDraft(null)}
              >
                Cancel
              </button>
              <button
                id="publish-confirm-btn"
                type="button"
                disabled={publishBusy}
                onClick={onConfirmPublish}
              >
                {publishBusy ? "Publishing…" : "Confirm & Publish"}
              </button>
            </div>
          </div>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="transition-confirm-dialog"
        title="Confirm explicit Jira status transition (JWD-027)"
        open={transitionConfirmOpen && inspected !== null}
        onClose={() => setTransitionConfirmOpen(false)}
      >
        {inspected && (
          <div>
            <p>
              <strong>Account:</strong> {connById.get(inspected.connectionId)?.safeName ?? inspected.connectionId} |{" "}
              <strong>Issue:</strong> <span className="mono">{inspected.itemKey}</span>
            </p>
            <p>
              <strong>Target transition:</strong>{" "}
              {transitions.find((t) => t.transitionId === selectedTransitionId)?.name ?? selectedTransitionId}
            </p>
            <p className="detail">Separate online status action outside the worklog Publish queue.</p>
            <div className="button-row">
              <button id="transition-cancel-btn" type="button" onClick={() => setTransitionConfirmOpen(false)}>
                Cancel
              </button>
              <button id="transition-confirm-btn" type="button" onClick={onConfirmTransition}>
                Confirm transition
              </button>
            </div>
          </div>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="stage-edit-dialog"
        title="Stage local edit for remote worklog (JWD-021)"
        open={stagingEditWl !== null}
        onClose={() => setStagingEditWl(null)}
      >
        {stagingEditWl && (
          <form onSubmit={onSubmitStageEdit}>
            <p className="detail mono">
              Baseline: {stagingEditWl.remoteWorklogId} on {stagingEditWl.itemKey} ({formatSecs(stagingEditWl.durationSecs)})
            </p>
            <label htmlFor="stage-edit-dur">New duration</label>
            <input
              id="stage-edit-dur"
              type="text"
              value={stageEditDur}
              onChange={(e) => setStageEditDur(e.target.value)}
            />
            <label htmlFor="stage-edit-desc">New description</label>
            <input
              id="stage-edit-desc"
              type="text"
              value={stageEditDesc}
              onChange={(e) => setStageEditDesc(e.target.value)}
            />
            <div className="button-row">
              <button type="button" onClick={() => setStagingEditWl(null)}>Cancel</button>
              <button id="stage-edit-save-btn" type="submit">Stage edit locally (0 provider calls)</button>
            </div>
          </form>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="duplicate-wl-dialog"
        title="Duplicate worklog into new local draft (JWD-023)"
        open={duplicatingWl !== null}
        onClose={() => setDuplicatingWl(null)}
      >
        {duplicatingWl && (
          <form onSubmit={onSubmitDuplicate}>
            <p className="detail">Original {duplicatingWl.remoteWorklogId} remains untouched. Saving creates a new local draft only.</p>
            <label htmlFor="dup-dur">Duration</label>
            <input id="dup-dur" type="text" value={dupDur} onChange={(e) => setDupDur(e.target.value)} />
            <label htmlFor="dup-desc">Description</label>
            <input id="dup-desc" type="text" value={dupDesc} onChange={(e) => setDupDesc(e.target.value)} />
            <label className="detail">
              <input
                id="dup-clear-dest-chk"
                type="checkbox"
                checked={dupClearDest}
                onChange={(e) => setDupClearDest(e.target.checked)}
              />{" "}
              Clear external destination (save as unbound local draft)
            </label>
            <div className="button-row">
              <button type="button" onClick={() => setDuplicatingWl(null)}>Cancel</button>
              <button id="dup-save-btn" type="submit">Save local duplicate</button>
            </div>
          </form>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="stage-split-dialog"
        title="Stage two-part worklog split (JWD-024 / JWD-025)"
        open={splittingWl !== null}
        onClose={() => setSplittingWl(null)}
      >
        {splittingWl && (
          <form onSubmit={onSubmitStageSplit}>
            <p className="detail mono">
              Source: {splittingWl.remoteWorklogId} on {splittingWl.itemKey} ({formatSecs(splittingWl.durationSecs)}). Parts must sum exactly to source.
            </p>
            <label htmlFor="split-p1-dur">Part 1 duration (retains original remote ID)</label>
            <input id="split-p1-dur" type="text" value={splitP1Dur} onChange={(e) => setSplitP1Dur(e.target.value)} />
            <label htmlFor="split-p1-desc">Part 1 description</label>
            <input id="split-p1-desc" type="text" value={splitP1Desc} onChange={(e) => setSplitP1Desc(e.target.value)} />
            <label htmlFor="split-p2-dur">Part 2 duration (new remote worklog)</label>
            <input id="split-p2-dur" type="text" value={splitP2Dur} onChange={(e) => setSplitP2Dur(e.target.value)} />
            <label htmlFor="split-p2-desc">Part 2 description</label>
            <input id="split-p2-desc" type="text" value={splitP2Desc} onChange={(e) => setSplitP2Desc(e.target.value)} />
            <div className="button-row">
              <button type="button" onClick={() => setSplittingWl(null)}>Cancel</button>
              <button id="stage-split-save-btn" type="submit">Stage split locally (0 provider calls)</button>
            </div>
          </form>
        )}
      </OverlayDialog>

      <OverlayDialog
        id="split-confirm-dialog"
        title="Confirm ordered split execution (JWD-024 / JWD-025)"
        open={reviewSplitGroup !== null}
        onClose={() => setReviewSplitGroup(null)}
      >
        {reviewSplitGroup && (
          <div>
            <p className="detail">
              Both parts must be separately confirmed before Step 1 (POST second part, adjustEstimate=leave) and Step 2 (PUT original, adjustEstimate=leave).
            </p>
            <label className="detail">
              <input
                id="split-approve-part1"
                type="checkbox"
                checked={splitApprove1}
                onChange={(e) => setSplitApprove1(e.target.checked)}
              />{" "}
              Confirm Part 1 (update original): {formatSecs(reviewSplitGroup.part1.durationSecs)} — {reviewSplitGroup.part1.description}
            </label>
            <label className="detail">
              <input
                id="split-approve-part2"
                type="checkbox"
                checked={splitApprove2}
                onChange={(e) => setSplitApprove2(e.target.checked)}
              />{" "}
              Confirm Part 2 (create new): {formatSecs(reviewSplitGroup.part2.durationSecs)} — {reviewSplitGroup.part2.description}
            </label>
            <div className="button-row">
              <button id="split-cancel-btn" type="button" onClick={() => setReviewSplitGroup(null)}>
                Cancel (send neither step)
              </button>
              <button
                id="split-execute-btn"
                type="button"
                disabled={publishBusy || !splitApprove1 || !splitApprove2}
                onClick={onConfirmExecuteSplit}
              >
                {publishBusy ? "Executing split…" : "Confirm & Execute Split"}
              </button>
            </div>
          </div>
        )}
      </OverlayDialog>
    </>
  );
}
