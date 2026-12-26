import { useCallback, useEffect, useState, type FormEvent } from "react";
import {
  browseAssignedJiraIssues,
  connectJiraAccount,
  findJiraIssueByKey,
  listJiraConnections,
  loadAssignedJiraIssues,
  testJiraConnection,
  validateExternalJiraIssueUrl,
} from "../bridge";
import type { AssignedIssuesList, ExternalIssue, JiraConnection } from "../contracts";

export function JiraWorkspace({ profileId }: { profileId: string }) {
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

  const refreshConnections = useCallback(async () => {
    const res = await listJiraConnections(profileId);
    setDisclosure(res.authModeDisclosure);
    setConnections(res.connections);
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
              <button id="inspect-open-url-btn" type="button" onClick={() => onCheckExternalUrl(inspected.itemKey)}>
                Validate external HTTPS URL
              </button>
              {navStatus && <p id="inspect-nav-status" className="detail">{navStatus}</p>}
            </div>
          )}
        </div>
      </section>
    </>
  );
}
