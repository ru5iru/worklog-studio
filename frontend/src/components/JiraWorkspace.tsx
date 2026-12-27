import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  bindDraftDestination,
  browseAssignedJiraIssues,
  connectJiraAccount,
  fetchJiraIssueWorklogs,
  findJiraIssueByKey,
  listJiraConnections,
  listJiraReceiptsAndPending,
  loadAssignedJiraIssues,
  publishJiraDraft,
  reconcileCheckCandidates,
  reconcileLinkConfirmed,
  reconcileMarkNotApplied,
  testJiraConnection,
  validateExternalJiraIssueUrl,
} from "../bridge";
import type {
  AssignedIssuesList,
  ExternalIssue,
  IssueWorklogs,
  JiraConnection,
  LocalWorklog,
  ReceiptsAndPending,
  ReconciliationCheck,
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
      setReviewDraft(null);
      if (res.outcome === "confirmed") {
        setPublishMsg(res.message);
        try {
          const refreshedWl = await fetchJiraIssueWorklogs(profileId, publishedConn, publishedKey);
          setSessionWorklogs(refreshedWl);
        } catch {
          // Best-effort refresh of session worklogs after confirmed publish
        }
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

  const connById = new Map(connections.map((c) => [c.connectionId, c]));
  const worklogById = new Map(worklogs.map((w) => [w.localId, w]));
  const unknownOps = (receiptsData?.pendingOperations ?? []).filter((o) => o.state === "unknown");
  const unknownLocalIds = new Set(unknownOps.map((o) => o.localId));
  const unresolvedNeedsCheckingSecs = unknownOps.reduce(
    (sum, op) => sum + (worklogById.get(op.localId)?.durationSecs ?? 0),
    0,
  );
  const boundDrafts = worklogs.filter((w) => w.connectionId && w.targetIssueKey && !unknownLocalIds.has(w.localId));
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
              </div>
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
                        </span>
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

          {boundDrafts.length === 0 ? (
            <p id="bound-drafts-empty" className="detail">No bound drafts awaiting review.</p>
          ) : (
            <ul id="bound-drafts-list">
              {boundDrafts.map((wl) => {
                const targetConn = wl.connectionId ? connById.get(wl.connectionId) : undefined;
                return (
                  <li key={wl.localId}>
                    <strong className="mono">{wl.targetIssueKey}</strong> ({targetConn?.safeName ?? wl.connectionId}) —{" "}
                    {formatSecs(wl.durationSecs)} | {wl.description || "(no description)"} |{" "}
                    <span className="mono">rev={wl.revision}</span>{" "}
                    <button
                      type="button"
                      data-review-publish={wl.localId}
                      onClick={() => setReviewDraft(wl)}
                    >
                      Review &amp; Publish
                    </button>
                  </li>
                );
              })}
            </ul>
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
    </>
  );
}
