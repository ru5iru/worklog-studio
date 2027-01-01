import {
  AlertTriangle,
  ArrowRightLeft,
  CheckCircle2,
  Copy,
  Download,
  Edit3,
  ExternalLink,
  History,
  Link2,
  PanelRightOpen,
  Plus,
  RefreshCw,
  Save,
  Scissors,
  Search,
  Send,
  Trash2,
  Undo2,
  Upload,
  X,
} from "lucide-react";
import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  bindDraftDestination,
  browseAssignedJiraIssues,
  connectJiraAccount,
  createBulkLocalWorklogs,
  createLocalWorklog,
  executeJiraIssueTransition,
  executeSplitGroup,
  exportNotesFile,
  fetchJiraIssueWorklogs,
  findJiraIssueByKey,
  getDeletedUndoBuffer,
  getNote,
  importNotesFile,
  listJiraConnections,
  listJiraIssueTransitions,
  listJiraReceiptsAndPending,
  listRecentItems,
  loadAssignedJiraIssues,
  publishJiraDraft,
  reconcileCheckCandidates,
  reconcileLinkConfirmed,
  reconcileMarkNotApplied,
  recreateFromDeletedUndoBuffer,
  resolveConflictReviseLocal,
  saveNote,
  stageRemoteWorklogDelete,
  stageRemoteWorklogEdit,
  stageRemoteWorklogSplit,
  testJiraConnection,
  undoStagedPendingChange,
  validateExternalJiraIssueUrl,
  readClockNow,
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
  RecentItem,
  ReconciliationCheck,
  RemoteWorklog,
} from "../contracts";
import { OverlayDialog } from "./OverlayDialog";
import {
  Banner,
  Button,
  EmptyState,
  Field,
  KeyBadge,
  Panel,
  SegmentedControl,
  StatusBadge,
} from "./ui/Controls";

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
  /** Zone reported by the native clock. */
  deviceZone: string;
  onRefreshWorkspace: () => void;
  onPrefillFromIssue: (connectionId: string, issueKey: string) => void;
}

export function JiraWorkspace({
  profileId,
  worklogs,
  mode = "issues",
  deviceZone,
  onRefreshWorkspace,
  onPrefillFromIssue,
}: JiraWorkspaceProps) {
  const [disclosure, setDisclosure] = useState("");
  const [connections, setConnections] = useState<JiraConnection[]>([]);
  const [selectedConnId, setSelectedConnId] = useState("");
  const [showConnectionsPanel, setShowConnectionsPanel] = useState(false);

  const [siteUrl, setSiteUrl] = useState("");
  const [email, setEmail] = useState("");
  const [apiToken, setApiToken] = useState("");
  const [safeName, setSafeName] = useState("");
  const [connMsg, setConnMsg] = useState("");
  const [connErr, setConnErr] = useState("");

  const [assigned, setAssigned] = useState<AssignedIssuesList | null>(null);
  const [sortBy, setSortBy] = useState("updated");
  const [filterText, setFilterText] = useState("");
  const [density, setDensity] = useState<"comfortable" | "compact">("comfortable");
  const [issuesErr, setIssuesErr] = useState("");

  const [findKeyInput, setFindKeyInput] = useState("");
  const [inspected, setInspected] = useState<ExternalIssue | null>(null);
  const [inspectorDrawerOpen, setInspectorDrawerOpen] = useState(false);
  const [inspectErr, setInspectErr] = useState("");
  const [navStatus, setNavStatus] = useState("");
  const [sessionWorklogs, setSessionWorklogs] = useState<IssueWorklogs | null>(null);
  const [recentExternal, setRecentExternal] = useState<RecentItem[]>([]);
  const [noteBody, setNoteBody] = useState("");
  const [noteSavedBody, setNoteSavedBody] = useState("");
  const [noteStatus, setNoteStatus] = useState("");
  const [noteErr, setNoteErr] = useState("");
  const [noteBusy, setNoteBusy] = useState(false);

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
  const [bulkStart, setBulkStart] = useState("");
  const [bulkZone, setBulkZone] = useState(deviceZone);

  useEffect(() => {
    void readClockNow().then((now) => {
      setBulkStart((current) => current || now.localIso);
      setBulkZone(now.ianaZone);
    });
  }, []);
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
    const [res, rec, recents] = await Promise.all([
      listJiraConnections(profileId),
      listJiraReceiptsAndPending(profileId),
      listRecentItems(profileId),
    ]);
    setDisclosure(res.authModeDisclosure);
    setConnections(res.connections);
    setReceiptsData(rec);
    setRecentExternal(recents.filter((r) => r.scopeKind === "external_item"));
    if (!selectedConnId && res.connections.length > 0) {
      setSelectedConnId(res.connections[0].connectionId);
    }
  }, [profileId, selectedConnId]);

  useEffect(() => {
    if (!inspected) {
      setNoteBody("");
      setNoteSavedBody("");
      setNoteStatus("");
      setNoteErr("");
      return;
    }
    let active = true;
    setNoteStatus("");
    setNoteErr("");
    void getNote({
      profileId,
      scopeKind: "external_item",
      scopeId: inspected.itemKey,
      connectionId: inspected.connectionId,
    })
      .then((rec) => {
        if (!active) return;
        const text = rec?.body ?? "";
        setNoteBody(text);
        setNoteSavedBody(text);
      })
      .catch((e: unknown) => {
        if (active) setNoteErr(e instanceof Error ? e.message : String(e));
      });
    return () => {
      active = false;
    };
  }, [profileId, inspected]);

  const onSaveIssueNote = async () => {
    if (!inspected) return;
    setNoteBusy(true);
    setNoteErr("");
    setNoteStatus("");
    try {
      const saved = await saveNote({
        profileId,
        scopeKind: "external_item",
        scopeId: inspected.itemKey,
        connectionId: inspected.connectionId,
        body: noteBody,
      });
      setNoteSavedBody(saved.body);
      setNoteStatus(`Saved note locally (${saved.updatedAtUtc}).`);
    } catch (e: unknown) {
      // Preserve typed text on save error
      setNoteErr(e instanceof Error ? e.message : String(e));
    } finally {
      setNoteBusy(false);
    }
  };

  const onImportNotes = async () => {
    if (!selectedConnId) return;
    setNoteErr("");
    setNoteStatus("");
    try {
      const res = await importNotesFile(profileId, selectedConnId);
      if (res.outcome === "cancelled") {
        setNoteStatus("Notes import cancelled — no file read.");
      } else {
        setNoteStatus(
          `Imported ${res.count} note section(s) from ${res.filePath ?? "selected file"} into this connection.`,
        );
        if (inspected && inspected.connectionId === selectedConnId) {
          const refreshed = await getNote({
            profileId,
            scopeKind: "external_item",
            scopeId: inspected.itemKey,
            connectionId: inspected.connectionId,
          });
          const text = refreshed?.body ?? "";
          setNoteBody(text);
          setNoteSavedBody(text);
        }
      }
    } catch (e: unknown) {
      setNoteErr(e instanceof Error ? e.message : String(e));
    }
  };

  const onExportNotes = async () => {
    if (!selectedConnId) return;
    setNoteErr("");
    setNoteStatus("");
    try {
      const res = await exportNotesFile(profileId, selectedConnId);
      if (res.outcome === "cancelled") {
        setNoteStatus("Notes export cancelled — no file written.");
      } else {
        setNoteStatus(
          `Exported ${res.count} note section(s) for this connection to ${res.filePath ?? "selected file"}.`,
        );
      }
    } catch (e: unknown) {
      setNoteErr(e instanceof Error ? e.message : String(e));
    }
  };

  const onReopenRecent = async (item: RecentItem) => {
    if (!item.connectionId) return;
    setSelectedConnId(item.connectionId);
    setInspectErr("");
    try {
      const found = await findJiraIssueByKey(profileId, item.connectionId, item.scopeId);
      setInspected(found);
      setTransitions([]);
    } catch (e: unknown) {
      setInspectErr(e instanceof Error ? e.message : String(e));
    }
  };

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
          ? `Updated existing connection "${res.connection.safeName}".`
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
      setConnMsg(`Verified ${res.verifiedDisplayName} at ${res.siteUrl}.`);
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
      setTransitions([]);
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
      setPublishMsg(`Bound local draft to ${updated.targetIssueKey ?? "none"}.`);
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmPublish = async () => {
    if (
      !reviewDraft ||
      !reviewDraft.connectionId ||
      !reviewDraft.targetIssueKey ||
      !reviewDraft.approvalHash
    ) {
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
        setPublishErr(`[conflict] ${res.message}`);
      } else {
        setPublishErr(`[${res.outcome}] ${res.message}`);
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
      setPublishMsg(
        `Reconciled without replay: linked remote worklog ${receipt.remoteWorklogId}.`,
      );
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
      setPublishMsg("Marked as not applied; draft returned for fresh review.");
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
          startLocalIso: bulkStart,
          ianaZone: bulkZone,
          description: descParts.join(" | "),
        };
      });
      const created = await createBulkLocalWorklogs({ profileId, items });
      setBulkInput("");
      setBulkMsg(
        `Saved ${created.length} local draft(s) offline (zero remote requests). Confirm each individually to publish.`,
      );
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onLoadTransitions = async () => {
    if (!inspected) return;
    setTransitionMsg("");
    try {
      const list = await listJiraIssueTransitions(
        profileId,
        inspected.connectionId,
        inspected.itemKey,
      );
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
      await stageRemoteWorklogEdit({
        profileId,
        connectionId: sessionWorklogs.connectionId,
        issueKey: stagingEditWl.itemKey,
        remoteWorklogId: stagingEditWl.remoteWorklogId,
        baseStartedUtc: stagingEditWl.startedUtc,
        baseDurationSecs: stagingEditWl.durationSecs,
        baseDescription: stagingEditWl.description,
        durationInput: stageEditDur,
        startLocalIso: stagingEditWl.startedUtc,
        ianaZone: deviceZone,
        description: stageEditDesc,
      });
      setStagingEditWl(null);
      setPublishMsg(
        `Staged local edit for ${stagingEditWl.remoteWorklogId} (zero remote calls). Review in Pending to publish.`,
      );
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
      await stageRemoteWorklogDelete({
        profileId,
        connectionId: sessionWorklogs.connectionId,
        issueKey: w.itemKey,
        remoteWorklogId: w.remoteWorklogId,
        baseStartedUtc: w.startedUtc,
        baseDurationSecs: w.durationSecs,
        baseDescription: w.description,
      });
      setPublishMsg(
        `Staged local delete for ${w.remoteWorklogId} (zero remote calls). Review in Pending to publish.`,
      );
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
      setPublishMsg("Undid staged change locally (zero remote calls).");
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onRecreateDeleted = async () => {
    setPublishErr("");
    setPublishMsg("");
    try {
      await recreateFromDeletedUndoBuffer(profileId);
      setDeletedUndo(null);
      setPublishMsg("Recreated local draft from session Undo buffer (requires explicit Publish).");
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
      await createLocalWorklog({
        profileId,
        projectId: null,
        taskId: null,
        connectionId: dupClearDest ? null : sessionWorklogs.connectionId,
        targetIssueKey: dupClearDest ? null : duplicatingWl.itemKey,
        durationInput: dupDur,
        startLocalIso: duplicatingWl.startedUtc,
        ianaZone: deviceZone,
        description: dupDesc,
      });
      setDuplicatingWl(null);
      setPublishMsg("Saved local duplicate (original untouched; zero remote calls).");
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
      await stageRemoteWorklogSplit({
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
        startLocalIso: splittingWl.startedUtc,
        ianaZone: deviceZone,
      });
      setSplittingWl(null);
      setPublishMsg("Staged split locally (zero remote calls). Confirm both parts in Pending.");
      onRefreshWorkspace();
    } catch (error: unknown) {
      setPublishErr(error instanceof Error ? error.message : String(error));
    }
  };

  const onConfirmExecuteSplit = async () => {
    if (!reviewSplitGroup || !splitApprove1 || !splitApprove2) return;
    const { part1, part2 } = reviewSplitGroup;
    if (
      !part1.connectionId ||
      !part1.targetIssueKey ||
      !part1.approvalHash ||
      !part2.approvalHash
    ) {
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
        setPublishErr(
          `[${res.outcome}] ${res.message} (newPart=${res.knownNewPartId ?? "unknown"})`,
        );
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
      await resolveConflictReviseLocal({
        profileId,
        localId: lastConflict.localId,
        expectedRevision: lastConflict.revision,
        remoteWorklogId: remote.remoteWorklogId,
        issueKey: remote.itemKey,
        latestRemoteStartedUtc: remote.startedUtc,
        latestRemoteDurationSecs: remote.durationSecs,
        latestRemoteDescription: remote.description,
        durationInput: conflictReviseDur,
        startLocalIso: worklogById.get(lastConflict.localId)?.startUtc ?? remote.startedUtc,
        ianaZone: worklogById.get(lastConflict.localId)?.ianaZone ?? deviceZone,
        description: conflictReviseDesc,
      });
      setLastConflict(null);
      setPublishMsg("Conflict resolved and baseline refreshed. Review and confirm to publish.");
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
    (w) =>
      w.connectionId &&
      w.targetIssueKey &&
      !unknownLocalIds.has(w.localId) &&
      w.changeKind !== "split",
  );
  const unboundDrafts = worklogs.filter((w) => !w.connectionId || !w.targetIssueKey);

  const renderInspectorBody = () => {
    if (!inspected) {
      return (
        <EmptyState
          title="Select an issue to inspect"
          description="Choose a row from your assigned list or use Find by key to inspect details, status transitions, and session worklogs."
        />
      );
    }
    const conn = connById.get(inspected.connectionId);
    return (
      <div id="issue-inspector">
        <div className="inspector-section">
          <div className="btn-row">
            <KeyBadge>{inspected.itemKey}</KeyBadge>
            <StatusBadge tone="accent">{inspected.statusName}</StatusBadge>
          </div>
          <h2>{inspected.summary}</h2>
          <dl className="kv-grid">
            <dt>Account</dt>
            <dd>{conn?.safeName ?? inspected.connectionId}</dd>
            <dt>Assignee</dt>
            <dd>{inspected.assigneeName ?? "Unassigned"}</dd>
            <dt>Priority</dt>
            <dd>{inspected.priorityName ?? "None"}</dd>
            {inspected.dueDate && (
              <>
                <dt>Due date</dt>
                <dd className="mono">{inspected.dueDate}</dd>
              </>
            )}
          </dl>
          <div className="btn-row">
            <Button
              id="inspect-log-locally-btn"
              variant="primary"
              size="sm"
              onClick={() => onPrefillFromIssue(inspected.connectionId, inspected.itemKey)}
            >
              <Plus aria-hidden="true" />
              <span>Log work locally</span>
            </Button>
            <Button
              id="inspect-load-worklogs-btn"
              size="sm"
              onClick={() => onLoadIssueWorklogs(inspected.connectionId, inspected.itemKey)}
            >
              <RefreshCw aria-hidden="true" />
              <span>Load worklogs</span>
            </Button>
            <Button
              id="inspect-open-url-btn"
              size="sm"
              variant="ghost"
              onClick={() => onCheckExternalUrl(inspected.itemKey)}
            >
              <ExternalLink aria-hidden="true" />
              <span>Validate URL</span>
            </Button>
          </div>
          {navStatus && (
            <p id="inspect-nav-status" className="detail-text mono">
              {navStatus}
            </p>
          )}
        </div>

        <div className="inspector-section">
          <h3>Status transition</h3>
          <div className="btn-row">
            <Button id="inspect-load-transitions-btn" size="sm" onClick={onLoadTransitions}>
              <ArrowRightLeft aria-hidden="true" />
              <span>Load transitions</span>
            </Button>
          </div>
          {transitions.length > 0 && (
            <div className="btn-row" id="transitions-panel">
              <select
                id="inspect-transition-select"
                value={selectedTransitionId}
                onChange={(e) => setSelectedTransitionId(e.target.value)}
                aria-label="Select status transition"
              >
                {transitions.map((t) => (
                  <option key={t.transitionId} value={t.transitionId}>
                    {t.name}
                  </option>
                ))}
              </select>
              <Button
                id="inspect-transition-btn"
                size="sm"
                variant="primary"
                onClick={() => setTransitionConfirmOpen(true)}
              >
                Transition…
              </Button>
            </div>
          )}
          {transitionMsg && (
            <Banner id="inspect-transition-msg" tone="info">
              {transitionMsg}
            </Banner>
          )}
        </div>

        <div className="inspector-section" id="inspector-notes-section">
          <h3>
            Notes ({conn?.safeName ?? inspected.connectionId})
          </h3>
          <textarea
            id="issue-note-input"
            rows={4}
            value={noteBody}
            onChange={(e) => setNoteBody(e.target.value)}
            placeholder="Personal notes for this issue (stored locally, scoped to this connection)…"
            aria-label="Issue note"
          />
          <div className="btn-row">
            <Button
              id="issue-note-save-btn"
              size="sm"
              variant="primary"
              loading={noteBusy}
              onClick={() => void onSaveIssueNote()}
            >
              <Save aria-hidden="true" />
              <span>Save note</span>
            </Button>
            {noteBody !== noteSavedBody && (
              <StatusBadge tone="warn">Unsaved changes</StatusBadge>
            )}
          </div>
          <div className="btn-row">
            <Button
              id="notes-import-btn"
              size="sm"
              variant="ghost"
              disabled={!selectedConnId}
              onClick={() => void onImportNotes()}
            >
              <Upload aria-hidden="true" />
              <span>Import file…</span>
            </Button>
            <Button
              id="notes-export-btn"
              size="sm"
              variant="ghost"
              disabled={!selectedConnId}
              onClick={() => void onExportNotes()}
            >
              <Download aria-hidden="true" />
              <span>Export file…</span>
            </Button>
          </div>
          {noteStatus && (
            <Banner id="issue-note-status" tone="ok">
              {noteStatus}
            </Banner>
          )}
          {noteErr && (
            <Banner id="issue-note-err" tone="err">
              {noteErr}
            </Banner>
          )}
        </div>

        {sessionWorklogs && sessionWorklogs.issueKey === inspected.itemKey && (
          <div className="inspector-section" id="session-worklogs-panel">
            <h3>
              Session worklogs (in memory · {sessionWorklogs.items.length})
            </h3>
            <p id="session-worklogs-meta" className="detail-text mono">
              Coverage: {sessionWorklogs.complete ? "complete" : "incomplete"} · account verified
            </p>
            <ul id="session-worklogs-list" className="list-rows">
              {sessionWorklogs.items.map((w) => {
                const isOwn = w.authorId === sessionWorklogs.verifiedUserId;
                return (
                  <li key={w.remoteWorklogId} className="list-row">
                    <div className="list-row-main">
                      <span className="list-row-title">
                        <strong className="mono">{formatSecs(w.durationSecs)}</strong> —{" "}
                        {w.description || "(no description)"}
                      </span>
                      <div className="list-row-meta">
                        <KeyBadge>{w.remoteWorklogId}</KeyBadge>
                        <StatusBadge tone={isOwn ? "ok" : "neutral"}>
                          {isOwn ? "Your worklog" : "Other author"}
                        </StatusBadge>
                      </div>
                      {isOwn && (
                        <div className="btn-row">
                          <Button
                            size="sm"
                            variant="ghost"
                            data-stage-edit={w.remoteWorklogId}
                            onClick={() => {
                              setStagingEditWl(w);
                              setStageEditDur(formatSecs(w.durationSecs));
                              setStageEditDesc(w.description);
                            }}
                          >
                            <Edit3 aria-hidden="true" />
                            <span>Edit</span>
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
                            data-stage-delete={w.remoteWorklogId}
                            onClick={() => void onStageDelete(w)}
                          >
                            <Trash2 aria-hidden="true" />
                            <span>Delete</span>
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
                            data-duplicate-wl={w.remoteWorklogId}
                            onClick={() => {
                              setDuplicatingWl(w);
                              setDupDur(formatSecs(w.durationSecs));
                              setDupDesc(w.description);
                              setDupClearDest(false);
                            }}
                          >
                            <Copy aria-hidden="true" />
                            <span>Duplicate</span>
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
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
                            <Scissors aria-hidden="true" />
                            <span>Split</span>
                          </Button>
                        </div>
                      )}
                    </div>
                  </li>
                );
              })}
            </ul>
          </div>
        )}
      </div>
    );
  };

  return (
    <>
      {mode === "issues" && (
        <>
          {/* Issues Toolbar */}
          <div className="toolbar" role="toolbar" aria-label="Issues controls">
            <select
              id="issues-conn-select"
              value={selectedConnId}
              onChange={(e) => setSelectedConnId(e.target.value)}
              aria-label="Jira account"
            >
              <option value="">Select Jira account</option>
              {connections.map((c) => (
                <option key={c.connectionId} value={c.connectionId}>
                  {c.safeName} ({c.resourceId})
                </option>
              ))}
            </select>

            <Button
              id="issues-load-btn"
              variant="primary"
              size="sm"
              disabled={!selectedConnId}
              onClick={onLoadAssigned}
            >
              <RefreshCw aria-hidden="true" />
              <span>Load assigned</span>
            </Button>

            <input
              id="issues-filter"
              type="text"
              value={filterText}
              onChange={(e) => setFilterText(e.target.value)}
              placeholder="Filter assigned issues…"
              aria-label="Filter assigned issues"
            />

            <select
              id="issues-sort"
              value={sortBy}
              onChange={(e) => setSortBy(e.target.value)}
              aria-label="Sort issues"
            >
              <option value="updated">Sort: Updated</option>
              <option value="key">Sort: Key</option>
              <option value="dueDate">Sort: Due date</option>
              <option value="priority">Sort: Priority</option>
            </select>

            <SegmentedControl
              ariaLabel="List density"
              value={density}
              options={[
                { value: "comfortable", label: "Comfortable" },
                { value: "compact", label: "Compact" },
              ]}
              onChange={setDensity}
            />

            <form onSubmit={onFindByKey} className="btn-row">
              <input
                id="find-issue-key"
                type="text"
                className="mono"
                value={findKeyInput}
                onChange={(e) => setFindKeyInput(e.target.value)}
                placeholder="Find key (PROJ-99)"
                aria-label="Find issue by key"
              />
              <Button id="find-issue-btn" type="submit" size="sm" disabled={!selectedConnId}>
                <Search aria-hidden="true" />
                <span>Find</span>
              </Button>
            </form>

            <Button
              id="toggle-connections-btn"
              size="sm"
              variant={showConnectionsPanel || connections.length === 0 ? "primary" : "default"}
              onClick={() => setShowConnectionsPanel((v) => !v)}
            >
              <Link2 aria-hidden="true" />
              <span>Connections ({connections.length})</span>
            </Button>

            {inspected && (
              <Button
                id="open-inspector-drawer-btn"
                size="sm"
                variant="ghost"
                onClick={() => setInspectorDrawerOpen(true)}
                title="Open issue inspector drawer"
              >
                <PanelRightOpen aria-hidden="true" />
                <span>Inspector</span>
              </Button>
            )}
          </div>

          {(showConnectionsPanel || connections.length === 0) && (
            <div className="page-pad">
              <Panel
                title="Jira Connections"
                subtitle={
                  disclosure ||
                  "Jira Cloud connections use personal email and an API token stored in Windows Credential Manager."
                }
              >
                <form onSubmit={onConnect} className="form-grid-2">
                  <Field label="Site URL" htmlFor="jira-site-url">
                    <input
                      id="jira-site-url"
                      type="text"
                      value={siteUrl}
                      onChange={(e) => setSiteUrl(e.target.value)}
                      placeholder="https://your-site.atlassian.net"
                    />
                  </Field>
                  <Field label="Account email" htmlFor="jira-email">
                    <input
                      id="jira-email"
                      type="text"
                      value={email}
                      onChange={(e) => setEmail(e.target.value)}
                      placeholder="you@example.com"
                    />
                  </Field>
                  <Field label="API token" htmlFor="jira-token">
                    <input
                      id="jira-token"
                      type="password"
                      value={apiToken}
                      onChange={(e) => setApiToken(e.target.value)}
                      placeholder="OS-stored API token"
                    />
                  </Field>
                  <Field label="Display label (optional)" htmlFor="jira-safe-name">
                    <input
                      id="jira-safe-name"
                      type="text"
                      value={safeName}
                      onChange={(e) => setSafeName(e.target.value)}
                      placeholder="e.g. Acme Work"
                    />
                  </Field>
                  <div className="btn-row">
                    <Button id="jira-connect-btn" type="submit" variant="primary">
                      Verify &amp; add Jira account
                    </Button>
                  </div>
                </form>
                {connMsg && (
                  <Banner id="jira-conn-msg" tone="ok">
                    {connMsg}
                  </Banner>
                )}
                {connErr && (
                  <Banner id="jira-conn-err" tone="err">
                    {connErr}
                  </Banner>
                )}
                {connections.length > 0 && (
                  <ul id="jira-connections-list" className="list-rows">
                    {connections.map((c) => (
                      <li
                        key={c.connectionId}
                        className={`list-row ${selectedConnId === c.connectionId ? "selected" : ""}`}
                      >
                        <div className="list-row-main">
                          <span className="list-row-title">{c.safeName}</span>
                          <span className="list-row-meta mono">{c.resourceId}</span>
                        </div>
                        <div className="btn-row">
                          <Button
                            size="sm"
                            variant={selectedConnId === c.connectionId ? "primary" : "default"}
                            data-conn-select={c.connectionId}
                            onClick={() => setSelectedConnId(c.connectionId)}
                          >
                            Select
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
                            data-conn-test={c.connectionId}
                            onClick={() => onTestConn(c.connectionId)}
                          >
                            Test
                          </Button>
                        </div>
                      </li>
                    ))}
                  </ul>
                )}
              </Panel>
            </div>
          )}

          {issuesErr && (
            <div className="page-pad">
              <Banner id="issues-err" tone="err">
                {issuesErr}
              </Banner>
            </div>
          )}
          {inspectErr && (
            <div className="page-pad">
              <Banner id="inspect-err" tone="err">
                {inspectErr}
              </Banner>
            </div>
          )}

          <div className="issues-split">
            <div className="issues-pane">
              {recentExternal.length > 0 && (
                <div className="toolbar" id="recent-issues-strip">
                  <History size={14} aria-hidden="true" />
                  <span className="detail-text">Recent:</span>
                  {recentExternal.map((r) => (
                    <Button
                      key={r.recentId}
                      size="sm"
                      variant="ghost"
                      data-recent-issue={r.scopeId}
                      onClick={() => void onReopenRecent(r)}
                    >
                      <KeyBadge>{r.label}</KeyBadge>
                    </Button>
                  ))}
                </div>
              )}
              {assigned ? (
                <>
                  <div className="toolbar">
                    <span id="issues-meta" className="detail-text mono">
                      Assigned: {assigned.assignedCount} · Showing: {assigned.items.length} ·
                      Coverage: {assigned.complete ? "complete" : "incomplete"}
                    </span>
                  </div>
                  <ul id="assigned-issues-list" className="list-rows">
                    {assigned.items.map((it) => {
                      const isSel =
                        inspected?.itemKey === it.itemKey &&
                        inspected?.connectionId === it.connectionId;
                      return (
                        <li
                          key={it.itemKey}
                          className={`issue-row ${density === "compact" ? "dense" : ""} ${isSel ? "selected" : ""}`}
                          onClick={() => {
                            setInspected(it);
                            setTransitions([]);
                          }}
                        >
                          <KeyBadge>{it.itemKey}</KeyBadge>
                          <div className="list-row-main">
                            <span className="list-row-title">{it.summary}</span>
                            {density === "comfortable" && (
                              <span className="list-row-meta">
                                {it.priorityName ? `Priority: ${it.priorityName}` : "Standard"}
                                {it.dueDate ? ` · Due ${it.dueDate}` : ""}
                              </span>
                            )}
                          </div>
                          <span className="issue-status-col">
                            <StatusBadge tone="accent">{it.statusName}</StatusBadge>
                          </span>
                          <div className="btn-row">
                            <Button
                              size="sm"
                              variant="primary"
                              onClick={(e) => {
                                e.stopPropagation();
                                onPrefillFromIssue(it.connectionId, it.itemKey);
                              }}
                            >
                              Log local
                            </Button>
                          </div>
                        </li>
                      );
                    })}
                  </ul>
                </>
              ) : (
                <EmptyState
                  title="No assigned issues loaded yet"
                  description="Select a connected Jira account and click Load assigned to fetch your complete assigned list into session memory."
                />
              )}
            </div>

            <aside className="inspector-pane" aria-label="Issue inspector">
              {renderInspectorBody()}
            </aside>
          </div>

          {inspectorDrawerOpen && (
            <div
              className="drawer-backdrop"
              role="presentation"
              onClick={() => setInspectorDrawerOpen(false)}
            >
              <div
                className="drawer-panel"
                role="dialog"
                aria-modal="true"
                aria-label="Issue inspector drawer"
                onClick={(e) => e.stopPropagation()}
              >
                <div className="overlay-header">
                  <h2>Issue inspector</h2>
                  <Button
                    variant="ghost"
                    size="sm"
                    iconOnly
                    aria-label="Close inspector"
                    onClick={() => setInspectorDrawerOpen(false)}
                  >
                    <X aria-hidden="true" />
                  </Button>
                </div>
                <div className="issues-pane">{renderInspectorBody()}</div>
              </div>
            </div>
          )}
        </>
      )}

      {mode === "pending" && (
        <div className="page-pad">
          {publishMsg && (
            <Banner id="publish-msg" tone="ok">
              {publishMsg}
            </Banner>
          )}
          {publishErr && (
            <Banner id="publish-err" tone="err">
              {publishErr}
            </Banner>
          )}

          {lastConflict && (
            <Panel
              id="preflight-conflict-panel"
              title={`Preflight conflict (${lastConflict.conflict.kind})`}
              subtitle={`Account: ${connById.get(lastConflict.connectionId)?.safeName ?? lastConflict.connectionId}`}
            >
              <Banner tone="warn">{lastConflict.conflict.summary}</Banner>
              <div className="conflict-cols">
                <div className="conflict-box">
                  <strong>Base snapshot</strong>
                  <span className="mono">
                    {formatSecs(lastConflict.conflict.base.durationSecs)}
                  </span>
                  <span className="detail-text">
                    {lastConflict.conflict.base.description || "(no description)"}
                  </span>
                </div>
                <div className="conflict-box">
                  <strong>Your local change</strong>
                  <span className="mono">
                    {formatSecs(lastConflict.conflict.localDesired.durationSecs)}
                  </span>
                  <span className="detail-text">
                    {lastConflict.conflict.localDesired.description || "(no description)"}
                  </span>
                </div>
                <div className="conflict-box">
                  <strong>Latest remote</strong>
                  <span className="mono">
                    {lastConflict.conflict.latestRemote
                      ? formatSecs(lastConflict.conflict.latestRemote.durationSecs)
                      : "Deleted remotely"}
                  </span>
                  <span className="detail-text">
                    {lastConflict.conflict.latestRemote?.description || "No longer present"}
                  </span>
                </div>
              </div>
              <div className="btn-row">
                <Button
                  id="conflict-keep-remote-btn"
                  variant="danger"
                  onClick={() => void onUndoStaged(lastConflict.localId, lastConflict.revision)}
                >
                  Keep remote (discard local)
                </Button>
              </div>
              {lastConflict.conflict.latestRemote && (
                <form onSubmit={onResolveConflictRevise} className="btn-row">
                  <input
                    id="conflict-revise-dur"
                    type="text"
                    className="mono"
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
                  <Button id="conflict-revise-btn" type="submit" variant="primary">
                    Revise local &amp; refresh baseline
                  </Button>
                </form>
              )}
            </Panel>
          )}

          {deletedUndo && (
            <div id="deleted-undo-banner">
              <Banner tone="info">
                <span>
                  Deleted <KeyBadge>{deletedUndo.originalRemoteId}</KeyBadge> (
                  {formatSecs(deletedUndo.durationSecs)} on {deletedUndo.itemKey}).{" "}
                  {deletedUndo.sessionOnlyNotice}
                </span>{" "}
                <Button
                  id="recreate-deleted-btn"
                  size="sm"
                  onClick={() => void onRecreateDeleted()}
                >
                  <Undo2 aria-hidden="true" />
                  <span>Recreate as new local draft</span>
                </Button>
              </Banner>
            </div>
          )}

          {/* Pending Drafts */}
          <Panel
            title={`Pending changes (${boundDrafts.length})`}
            subtitle="Each entry requires its own explicit confirmation before sending to Jira."
            noBodyPad
          >
            {boundDrafts.length === 0 ? (
              <EmptyState
                icon={<CheckCircle2 size={24} aria-hidden="true" />}
                title="No bound drafts awaiting review"
                description="Save local work for an issue or stage an edit/delete to review changes here."
              />
            ) : (
              <ul id="bound-drafts-list" className="list-rows">
                {boundDrafts.map((wl) => {
                  const targetConn = wl.connectionId ? connById.get(wl.connectionId) : undefined;
                  return (
                    <li key={wl.localId} className="list-row">
                      <div className="list-row-main">
                        <span className="list-row-title">
                          {wl.description || "(no description)"}
                        </span>
                        <div className="list-row-meta">
                          <KeyBadge>{wl.targetIssueKey}</KeyBadge>
                          <span>{targetConn?.safeName ?? wl.connectionId}</span>
                          <StatusBadge
                            tone={
                              wl.changeKind === "delete"
                                ? "err"
                                : wl.changeKind === "update"
                                  ? "warn"
                                  : "accent"
                            }
                          >
                            {wl.changeKind === "delete"
                              ? "Pending delete"
                              : wl.changeKind === "update"
                                ? "Pending update"
                                : "New local draft"}
                          </StatusBadge>
                        </div>
                      </div>
                      <div className="btn-row">
                        <span className="mono">
                          <strong>{formatSecs(wl.durationSecs)}</strong>
                        </span>
                        <Button
                          size="sm"
                          variant="primary"
                          data-review-publish={wl.localId}
                          onClick={() => setReviewDraft(wl)}
                        >
                          <Send aria-hidden="true" />
                          <span>Review &amp; Publish</span>
                        </Button>
                        {(wl.changeKind === "update" || wl.changeKind === "delete") && (
                          <Button
                            size="sm"
                            variant="ghost"
                            data-undo-staged={wl.localId}
                            onClick={() => void onUndoStaged(wl.localId, wl.revision)}
                          >
                            <Undo2 aria-hidden="true" />
                            <span>Undo</span>
                          </Button>
                        )}
                      </div>
                    </li>
                  );
                })}
              </ul>
            )}
          </Panel>

          {/* Split Groups */}
          {splitGroupsMap.size > 0 && (
            <Panel
              id="split-groups-panel"
              title="Ordered split groups"
              subtitle="Both affected parts must be separately approved before either request is sent."
              noBodyPad
            >
              <ul id="split-groups-list" className="list-rows">
                {Array.from(splitGroupsMap.entries()).map(([gid, parts]) => (
                  <li key={gid} className="list-row">
                    <div className="list-row-main">
                      <span className="list-row-title mono">
                        {parts.map((p) => formatSecs(p.durationSecs)).join(" + ")}
                      </span>
                      <span className="list-row-meta mono">
                        {parts[0]?.targetIssueKey} · {parts.length} parts
                      </span>
                    </div>
                    {parts.length === 2 && (
                      <Button
                        size="sm"
                        variant="primary"
                        data-review-split={gid}
                        onClick={() => {
                          setSplitApprove1(false);
                          setSplitApprove2(false);
                          setReviewSplitGroup({ groupId: gid, part1: parts[0], part2: parts[1] });
                        }}
                      >
                        <Scissors aria-hidden="true" />
                        <span>Review &amp; Execute Split</span>
                      </Button>
                    )}
                  </li>
                ))}
              </ul>
            </Panel>
          )}

          {/* Needs Checking (Unknown outcomes) */}
          {unknownOps.length > 0 && (
            <Panel
              id="needs-checking-panel"
              title="Needs checking — unresolved outcomes"
              subtitle="Automatic resend is disabled. Inspect recent Jira entries to link or mark not applied."
            >
              <Banner id="unresolved-totals-banner" tone="warn">
                <AlertTriangle size={15} aria-hidden="true" /> Unresolved — excluded from verified
                totals: <strong className="mono">{formatSecs(unresolvedNeedsCheckingSecs)}</strong>{" "}
                across {unknownOps.length} operation(s).
              </Banner>
              <ul id="needs-checking-list" className="list-rows">
                {unknownOps.map((op) => {
                  const localDraft = worklogById.get(op.localId);
                  const targetConn = connById.get(op.connectionId);
                  return (
                    <li key={op.operationId} className="list-row">
                      <div className="list-row-main">
                        <span className="list-row-title">
                          <KeyBadge>{op.targetIssueKey}</KeyBadge>{" "}
                          {targetConn?.safeName ?? op.connectionId}
                        </span>
                        <span className="list-row-meta">
                          <StatusBadge tone="warn">Needs checking</StatusBadge>
                          {localDraft && (
                            <span className="mono">
                              {formatSecs(localDraft.durationSecs)} · {localDraft.description || "(no description)"}
                            </span>
                          )}
                        </span>
                      </div>
                      <Button
                        size="sm"
                        data-reconcile-check={op.operationId}
                        onClick={() => onCheckReconcile(op.operationId)}
                      >
                        Inspect recent Jira entries
                      </Button>
                    </li>
                  );
                })}
              </ul>
            </Panel>
          )}

          {reconcileResult && (
            <Panel
              id="reconcile-result-panel"
              title="Guided reconciliation"
              subtitle="Read-only candidate inspection; never auto-links by similarity."
            >
              <p className="detail-text mono">
                Candidates: {reconcileResult.candidateCount} · Strong evidence:{" "}
                {reconcileResult.strongEvidenceRemoteId ?? "none"}
              </p>
              {reconcileResult.evidenceReason && (
                <Banner tone="info">{reconcileResult.evidenceReason}</Banner>
              )}
              {reconcileResult.candidates.length > 0 && (
                <ul id="reconcile-candidates-list" className="list-rows">
                  {reconcileResult.candidates.map((c) => (
                    <li key={c.remoteWorklogId} className="list-row mono">
                      <span>
                        {c.remoteWorklogId} · {formatSecs(c.durationSecs)} · {c.startedUtc} ·{" "}
                        {c.description || "(no comment)"}
                      </span>
                    </li>
                  ))}
                </ul>
              )}
              <div className="btn-row">
                {reconcileResult.strongEvidenceRemoteId ? (
                  <Button
                    id="reconcile-link-btn"
                    variant="primary"
                    onClick={() =>
                      onLinkReconciled(
                        reconcileResult.operation.operationId,
                        reconcileResult.strongEvidenceRemoteId!,
                      )
                    }
                  >
                    Confirm link to {reconcileResult.strongEvidenceRemoteId} (no replay)
                  </Button>
                ) : (
                  <Banner tone="warn">
                    Insufficient strong evidence; held in Needs checking.
                  </Banner>
                )}
                <Button
                  id="reconcile-keep-unresolved-btn"
                  onClick={() => setReconcileResult(null)}
                >
                  Keep unresolved
                </Button>
              </div>
              <label className="detail-text">
                <input
                  id="reconcile-not-applied-confirm-chk"
                  type="checkbox"
                  checked={notAppliedEvidenceAck}
                  onChange={(e) => setNotAppliedEvidenceAck(e.target.checked)}
                />{" "}
                I inspected recent Jira entries and confirmed this worklog was not applied.
              </label>
              <div>
                <Button
                  id="reconcile-not-applied-btn"
                  disabled={!notAppliedEvidenceAck}
                  onClick={() => onMarkNotApplied(reconcileResult.operation.operationId)}
                >
                  Mark not applied (returns draft for fresh review)
                </Button>
              </div>
            </Panel>
          )}

          {/* Bulk Local Drafts & Destination Binding */}
          {selectedConnId && (
            <Panel
              title="Bulk local drafts"
              subtitle="Creates local unpublished drafts only (zero remote requests). Confirm each entry individually to publish."
            >
              <form onSubmit={onCreateBulkDrafts} className="panel-body">
                <Field
                  label="One entry per line: ISSUE-KEY | duration | description"
                  htmlFor="bulk-drafts-input"
                >
                  <textarea
                    id="bulk-drafts-input"
                    rows={2}
                    value={bulkInput}
                    onChange={(e) => setBulkInput(e.target.value)}
                    placeholder="WLS-10 | 30m | First item"
                  />
                </Field>
                <div className="form-grid-2">
                  <Field label="Start for these drafts (YYYY-MM-DDTHH:MM)" htmlFor="bulk-start">
                    <input
                      id="bulk-start"
                      type="text"
                      className="mono"
                      value={bulkStart}
                      onChange={(e) => setBulkStart(e.target.value)}
                    />
                  </Field>
                  <Field label="IANA timezone" htmlFor="bulk-zone">
                    <input
                      id="bulk-zone"
                      type="text"
                      className="mono"
                      value={bulkZone}
                      onChange={(e) => setBulkZone(e.target.value)}
                    />
                  </Field>
                </div>
                <div className="btn-row">
                  <Button id="bulk-create-btn" type="submit" variant="primary">
                    Create bulk local drafts (0 POSTs)
                  </Button>
                </div>
                {bulkMsg && (
                  <Banner id="bulk-msg" tone="ok">
                    {bulkMsg}
                  </Banner>
                )}
              </form>
            </Panel>
          )}

          {unboundDrafts.length > 0 && selectedConnId && (
            <Panel
              title="Bind local drafts to an issue"
              subtitle="Links an existing local draft to a Jira issue without publishing."
            >
              <div className="btn-row">
                <input
                  id="bind-issue-key-input"
                  type="text"
                  className="mono"
                  value={bindKeyInput}
                  onChange={(e) => setBindKeyInput(e.target.value)}
                  placeholder="Target issue key (e.g. PROJ-10)"
                />
                {unboundDrafts.slice(0, 3).map((wl) => (
                  <Button
                    key={wl.localId}
                    size="sm"
                    data-bind-draft={wl.localId}
                    onClick={() => onBindDraft(wl)}
                  >
                    Bind ({formatSecs(wl.durationSecs)})
                  </Button>
                ))}
              </div>
            </Panel>
          )}

          {/* Confirmed Receipts */}
          {receiptsData && receiptsData.receipts.length > 0 && (
            <Panel
              id="receipts-panel"
              title={`Confirmed publication receipts (${receiptsData.receipts.length})`}
              subtitle="Minimal confirmation records only; completed draft payloads are removed."
              noBodyPad
            >
              <ul id="receipts-list" className="list-rows">
                {receiptsData.receipts.map((r) => (
                  <li key={r.operationId} className="list-row mono">
                    <span>
                      <KeyBadge>{r.remoteWorklogId}</KeyBadge> · {r.outcome}
                    </span>
                    <span className="detail-text">{r.confirmedAtUtc}</span>
                  </li>
                ))}
              </ul>
            </Panel>
          )}
        </div>
      )}

      {/* Single-Entry Publish Confirmation */}
      <OverlayDialog
        id="publish-confirm-dialog"
        title="Confirm single-entry Jira publication"
        open={reviewDraft !== null}
        onClose={() => setReviewDraft(null)}
        footer={
          <>
            <Button
              id="publish-cancel-btn"
              disabled={publishBusy}
              onClick={() => setReviewDraft(null)}
            >
              Cancel
            </Button>
            <Button
              id="publish-confirm-btn"
              variant="primary"
              loading={publishBusy}
              onClick={onConfirmPublish}
            >
              {publishBusy ? "Publishing…" : "Confirm & Publish"}
            </Button>
          </>
        }
      >
        {reviewDraft && (
          <div id="publish-confirm-body">
            <dl className="kv-grid">
              <dt>Account</dt>
              <dd>
                {reviewDraft.connectionId
                  ? `${connById.get(reviewDraft.connectionId)?.safeName ?? reviewDraft.connectionId} (${connById.get(reviewDraft.connectionId)?.resourceId ?? ""})`
                  : "Unknown"}
              </dd>
              <dt>Target issue</dt>
              <dd>
                <KeyBadge>{reviewDraft.targetIssueKey}</KeyBadge>
              </dd>
              <dt>Duration</dt>
              <dd className="mono">{formatSecs(reviewDraft.durationSecs)}</dd>
              <dt>Start (UTC)</dt>
              <dd className="mono">{reviewDraft.startUtc}</dd>
              <dt>Description</dt>
              <dd>{reviewDraft.description || "(no description)"}</dd>
            </dl>
            <p className="detail-text mono">
              Approval digest: {reviewDraft.approvalHash}
            </p>
          </div>
        )}
      </OverlayDialog>

      {/* Explicit Status Transition Confirmation */}
      <OverlayDialog
        id="transition-confirm-dialog"
        title="Confirm Jira status transition"
        open={transitionConfirmOpen && inspected !== null}
        onClose={() => setTransitionConfirmOpen(false)}
        footer={
          <>
            <Button
              id="transition-cancel-btn"
              onClick={() => setTransitionConfirmOpen(false)}
            >
              Cancel
            </Button>
            <Button id="transition-confirm-btn" variant="primary" onClick={onConfirmTransition}>
              Confirm transition
            </Button>
          </>
        }
      >
        {inspected && (
          <>
            <dl className="kv-grid">
              <dt>Account</dt>
              <dd>{connById.get(inspected.connectionId)?.safeName ?? inspected.connectionId}</dd>
              <dt>Issue</dt>
              <dd>
                <KeyBadge>{inspected.itemKey}</KeyBadge>
              </dd>
              <dt>Transition</dt>
              <dd>
                {transitions.find((t) => t.transitionId === selectedTransitionId)?.name ??
                  selectedTransitionId}
              </dd>
            </dl>
            <Banner tone="info">
              Separate online status action outside the worklog Publish queue.
            </Banner>
          </>
        )}
      </OverlayDialog>

      {/* Stage Remote Edit Dialog */}
      <OverlayDialog
        id="stage-edit-dialog"
        title="Stage local edit for remote worklog"
        open={stagingEditWl !== null}
        onClose={() => setStagingEditWl(null)}
        footer={
          <>
            <Button onClick={() => setStagingEditWl(null)}>Cancel</Button>
            <Button id="stage-edit-save-btn" type="submit" form="stage-edit-form" variant="primary">
              Stage edit locally (0 calls)
            </Button>
          </>
        }
      >
        {stagingEditWl && (
          <form id="stage-edit-form" onSubmit={onSubmitStageEdit} className="panel-body">
            <Banner tone="info">
              Baseline: <KeyBadge>{stagingEditWl.remoteWorklogId}</KeyBadge> on{" "}
              <KeyBadge>{stagingEditWl.itemKey}</KeyBadge> ({formatSecs(stagingEditWl.durationSecs)})
            </Banner>
            <Field label="New duration" htmlFor="stage-edit-dur">
              <input
                id="stage-edit-dur"
                type="text"
                className="mono"
                value={stageEditDur}
                onChange={(e) => setStageEditDur(e.target.value)}
              />
            </Field>
            <Field label="New description" htmlFor="stage-edit-desc">
              <input
                id="stage-edit-desc"
                type="text"
                value={stageEditDesc}
                onChange={(e) => setStageEditDesc(e.target.value)}
              />
            </Field>
          </form>
        )}
      </OverlayDialog>

      {/* Duplicate Worklog Dialog */}
      <OverlayDialog
        id="duplicate-wl-dialog"
        title="Duplicate worklog into new local draft"
        open={duplicatingWl !== null}
        onClose={() => setDuplicatingWl(null)}
        footer={
          <>
            <Button onClick={() => setDuplicatingWl(null)}>Cancel</Button>
            <Button id="dup-save-btn" type="submit" form="dup-wl-form" variant="primary">
              Save local duplicate
            </Button>
          </>
        }
      >
        {duplicatingWl && (
          <form id="dup-wl-form" onSubmit={onSubmitDuplicate} className="panel-body">
            <Banner tone="info">
              Original <KeyBadge>{duplicatingWl.remoteWorklogId}</KeyBadge> remains untouched.
              Saving creates a new local draft only.
            </Banner>
            <p className="mono">Keeps the source start: {duplicatingWl?.startedUtc}</p>
          <Field label="Duration" htmlFor="dup-dur">
              <input
                id="dup-dur"
                type="text"
                className="mono"
                value={dupDur}
                onChange={(e) => setDupDur(e.target.value)}
              />
            </Field>
            <Field label="Description" htmlFor="dup-desc">
              <input
                id="dup-desc"
                type="text"
                value={dupDesc}
                onChange={(e) => setDupDesc(e.target.value)}
              />
            </Field>
            <label className="detail-text">
              <input
                id="dup-clear-dest-chk"
                type="checkbox"
                checked={dupClearDest}
                onChange={(e) => setDupClearDest(e.target.checked)}
              />{" "}
              Clear external destination (save as unbound local draft)
            </label>
          </form>
        )}
      </OverlayDialog>

      {/* Stage Split Dialog */}
      <OverlayDialog
        id="stage-split-dialog"
        title="Stage two-part worklog split"
        open={splittingWl !== null}
        onClose={() => setSplittingWl(null)}
        footer={
          <>
            <Button onClick={() => setSplittingWl(null)}>Cancel</Button>
            <Button
              id="stage-split-save-btn"
              type="submit"
              form="stage-split-form"
              variant="primary"
            >
              Stage split locally (0 calls)
            </Button>
          </>
        }
      >
        {splittingWl && (
          <form id="stage-split-form" onSubmit={onSubmitStageSplit} className="panel-body">
            <Banner tone="info">
              Source: <KeyBadge>{splittingWl.remoteWorklogId}</KeyBadge> on{" "}
              <KeyBadge>{splittingWl.itemKey}</KeyBadge> ({formatSecs(splittingWl.durationSecs)}).
              Parts must sum exactly to source.
            </Banner>
            <div className="form-grid-2">
              <Field label="Part 1 duration (retains original ID)" htmlFor="split-p1-dur">
                <input
                  id="split-p1-dur"
                  type="text"
                  className="mono"
                  value={splitP1Dur}
                  onChange={(e) => setSplitP1Dur(e.target.value)}
                />
              </Field>
              <Field label="Part 1 description" htmlFor="split-p1-desc">
                <input
                  id="split-p1-desc"
                  type="text"
                  value={splitP1Desc}
                  onChange={(e) => setSplitP1Desc(e.target.value)}
                />
              </Field>
              <Field label="Part 2 duration (new remote entry)" htmlFor="split-p2-dur">
                <input
                  id="split-p2-dur"
                  type="text"
                  className="mono"
                  value={splitP2Dur}
                  onChange={(e) => setSplitP2Dur(e.target.value)}
                />
              </Field>
              <Field label="Part 2 description" htmlFor="split-p2-desc">
                <input
                  id="split-p2-desc"
                  type="text"
                  value={splitP2Desc}
                  onChange={(e) => setSplitP2Desc(e.target.value)}
                />
              </Field>
            </div>
          </form>
        )}
      </OverlayDialog>

      {/* Dual-Checkbox Ordered Split Confirmation */}
      <OverlayDialog
        id="split-confirm-dialog"
        title="Confirm ordered split execution"
        open={reviewSplitGroup !== null}
        onClose={() => setReviewSplitGroup(null)}
        footer={
          <>
            <Button id="split-cancel-btn" onClick={() => setReviewSplitGroup(null)}>
              Cancel (send neither step)
            </Button>
            <Button
              id="split-execute-btn"
              variant="primary"
              loading={publishBusy}
              disabled={!splitApprove1 || !splitApprove2}
              onClick={onConfirmExecuteSplit}
            >
              {publishBusy ? "Executing split…" : "Confirm & Execute Split"}
            </Button>
          </>
        }
      >
        {reviewSplitGroup && (
          <>
            <Banner tone="warn">
              Both parts must be separately confirmed before Step 1 (create second part,
              adjustEstimate=leave) and Step 2 (update original, adjustEstimate=leave).
            </Banner>
            <label className="detail-text">
              <input
                id="split-approve-part1"
                type="checkbox"
                checked={splitApprove1}
                onChange={(e) => setSplitApprove1(e.target.checked)}
              />{" "}
              Confirm Part 1 (update original):{" "}
              <strong className="mono">{formatSecs(reviewSplitGroup.part1.durationSecs)}</strong> —{" "}
              {reviewSplitGroup.part1.description}
            </label>
            <label className="detail-text">
              <input
                id="split-approve-part2"
                type="checkbox"
                checked={splitApprove2}
                onChange={(e) => setSplitApprove2(e.target.checked)}
              />{" "}
              Confirm Part 2 (create new):{" "}
              <strong className="mono">{formatSecs(reviewSplitGroup.part2.durationSecs)}</strong> —{" "}
              {reviewSplitGroup.part2.description}
            </label>
          </>
        )}
      </OverlayDialog>
    </>
  );
}
