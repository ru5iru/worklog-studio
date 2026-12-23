# Reference business rules and evidence map

The table records historical browser behavior. Worklog Studio preserves the canonical workflows but applies the owner-confirmed adaptations in PROJECT_SPECIFICATION.md and REFERENCE_PARITY.md: Save/stage is local, Publish is explicit, timer save resolves on local persistence, multiple connections are isolated, conflicts require review, and sleep gaps require an include/exclude decision. Historical immediate-Jira-save or automatic-sleep-inclusion wording is not the current native contract.

Reference: local repository `jira-time-tracker`, commit `bc99b2b13779082dd39c276c3737d266677c5f9d`, inspected on 2026-12-23. Source paths below identify historical evidence, not generated-repository links or runtime dependencies. No source/history/user data from that repository is bundled here.

The canonical reference is React under `src/`. `public/worklog.html` and extracted `src/worklog` are frozen historical material; do not infer required features from them. Preserve intentional workflows, not accidental implementation defects.

| Rule | Reference evidence | Native implementation owner |
| --- | --- | --- |
| Email/token verifies `/myself` before credentials/account metadata persist; Settings can test existing credentials | `src/pages/SetupForm.tsx`, `src/lib/configStore.ts` | JWD-009 |
| Assigned JQL is `assignee = currentUser() AND duedate >= -45d ORDER BY updated DESC`; excludes missing/older due dates and does not exclude Done | `src/hooks/useIssues.ts:26` | JWD-010 |
| Assigned membership/completion is tenant/account-scoped and separate from shared issue entities; direct/Summary lookups cannot redefine the list | `src/lib/issueCache.ts` | JWD-010/JWD-011 |
| Assigned list filtering includes key/summary and status categories; sorting supports numeric key, updated time, due date and priority | `src/hooks/useIssues.ts` | JWD-010 |
| Search consumes cursor pages, detects repeated/missing cursor; worklogs consume offset pages and reject an incomplete empty page | `src/lib/jiraApi.ts:60`, `:77` | JWD-008/JWD-010/JWD-030 |
| Up to three attempts; 429 may retry any method; 5xx retries GET only; Retry-After above 30 seconds or invalid stops; network/timeout writes are never blindly replayed | `src/lib/jiraApi.ts:15` | JWD-008 |
| Native transport should retain validated tenant/path, HTTPS, redirect rejection, time/body/response bounds from the proxy; a native relay/listener is unnecessary | `public/proxy.js` | JWD-008 |
| Bare duration numbers mean minutes; `30`, `45m`, `1.5h`, `1h 30m` work; `1d` is unsupported; zero/negative durations are invalid at submission | `src/lib/utils.ts`, `src/components/modals/LogWorkModal.tsx` | JWD-012/JWD-014 |
| Default start date/time rounds to the nearest quarter hour with date rollover; configured zone controls Jira start offset | `src/lib/utils.ts`, `LogWorkModal.tsx` | JWD-012 |
| Create normally uses `adjustEstimate=auto`; leave mode is used by split | `src/lib/jiraApi.ts` | JWD-013/JWD-024 |
| For edit with positive original estimate, new remaining is `max(0, original - (currentSpent - oldDuration + newDuration))`; otherwise Jira auto adjustment | `src/lib/jiraApi.ts:100` | JWD-021 |
| Delete with positive original estimate uses `newSpent=max(0,currentSpent-duration)`, `remaining=max(0,original-newSpent)`; otherwise Jira auto | `src/lib/jiraApi.ts:114` | JWD-022 |
| A confirmed save remains successful even when follow-up issue refresh fails; cancellation never creates work | `LogWorkModal.tsx:110` | JWD-014/JWD-017 |
| Delete undo recreates the deleted content with a new Jira ID; it is not restoration of the original ID | `src/pages/SummaryPage.tsx` | JWD-022 |
| Split validates two positive parts summing to original; second starts after first; create second before updating original; leave estimates unchanged; keep original ID; ambiguous outcomes require checking both | `src/lib/splitWorklog.ts`, `SplitWorklogModal.tsx` | JWD-024/JWD-025 |
| Bulk uses a maximum of four simultaneous writes and per-item results; never replay confirmed successes | `BulkLogModal.tsx`, `src/lib/concurrency.ts` | JWD-026 |
| One timer persists start, pausedAt and accumulated pausedSeconds; elapsed derives from timestamps; pause/resume repeated calls are harmless | `src/lib/timerStore.ts` | JWD-016 |
| Stop opens review without clearing the timer; cancel or failed save retains it; confirmed save clears or switches; discard requires confirmation | `src/AppRoot.tsx`, `LogWorkModal.tsx:64`, `:120` | JWD-017 |
| Timer review prefills original local date/time, with at least 60 seconds before conversion to minute input; retain this behavior or explicitly approve precision changes | `src/AppRoot.tsx`, `src/lib/utils.ts` | JWD-017 |
| Floating timer shares one session; browser implementation uses a React portal and copied theme values; native implementation replaces the window mechanism, preserving behavior | `src/components/layout/TimerChip.tsx` | JWD-018 |
| Reference elapsed includes unpaused time across reload/sleep; native sleep/clock policy must be explicit and owner reviewed | `src/lib/timerStore.ts:39` | JWD-019 |
| Range presets use Monday-Sunday weeks, full local months and normalized custom dates; local start/end boundaries handle DST | `src/lib/summaryModel.ts` | JWD-029 |
| Selected total sums worklogs whose start instant falls in range; average divides by days containing worklogs; target denominator includes all selected weekdays, including future dates | `summaryModel.ts:32`, `:36` | JWD-029 |
| On-target threshold is 90 percent of daily target; zero target yields zero on-target days; top issue sums selected worklogs | `summaryModel.ts:47` | JWD-029 |
| Current streak uses loaded logged dates, optionally skips weekends, starts today or yesterday, and is bounded by loaded history/reference iteration limit | `summaryModel.ts:52` | JWD-029/JWD-031 |
| Month query finds issues containing current user's worklogs, then loads complete worklog pages and filters author; four issue reads and one month at a time | `src/lib/worklogCache.ts` | JWD-030 |
| A month completes only after every request succeeds; failed months remain retryable; invalidation generation blocks late repopulation | `src/lib/worklogCache.ts` | JWD-030 |
| Summary metrics, weekly dates and CSV share selected range; heatmap retains an independent three-month window; report uses Jira-wide estimate/spent totals with explicit scope | `SummaryPage.tsx`, `SummaryViews.tsx`, `summaryModel.ts` | JWD-031–JWD-037 |
| Heatmap hours thresholds are 0.25/0.5/0.8/1.1/1.3/1.6 times target; issue thresholds are 1/2/3/4/5/7, using distinct issue counts | `summaryModel.ts:67`, `SummaryViews.tsx` | JWD-034 |
| CSV columns are Date, Start Time, End Time, Duration (h), Issue Key, Issue Summary, Project, Description; times use configured zone and text is quoted/escaped | `SummaryPage.tsx:104` | JWD-036 |
| Notes are per issue, plaintext, with update time; import/export use `=== KEY ===`, `Last updated:` and `---` section separators | `src/lib/notesStore.ts` | JWD-038/JWD-039 |
| Linked notes file writes follow explicit user selection and can fail; native app must expose failure rather than imply every write succeeded | `notesStore.ts` | JWD-039 |
| Templates prefill shared logging review; recent issues resolve missing entities; neither bypasses timer review or directly logs without confirmation | `templateStore.ts`, `recentStore.ts`, `src/AppRoot.tsx` | JWD-040–JWD-042 |
| Default daily target is 8 hours; zone is detected/selected; weekend streak preference is independent from weekday target denominator | `SetupForm.tsx`, `SummaryPage.tsx` | JWD-043 |
| Disconnect clears credentials/account fields while retaining local tools; erase removes owned local application data, never Jira records or downloaded files | `configStore.ts`, `SetupForm.tsx` | JWD-044 |
| Modal/drawer stack assigns Escape to the topmost overlay and restores focus; destructive confirmations are app-managed; failures remain visible | `src/hooks/useOverlayFocus.ts`, `src/context/ToastContext.tsx` | JWD-045 |

## Current critique adaptations take precedence

The historical table below records browser behavior, not permission to override the current owner decisions. Product UI is planned React + TypeScript. Local Save resolves timer review without publication. Every entry and retry needs its own confirmation; both split results are separately approved before either step. The historical 429 write-retry rule is superseded: reads may retry within budget, but mutations never automatically retry.

Confirmed publication atomically saves minimal receipts/associations and removes completed full content. Existing Jira worklogs are read on demand into bounded session memory, not imported into SQL/backups. Reports merge local unpublished overlays and remote data once; unavailable coverage gives labelled local-only totals/CSV. No periodic/tray polling. Guided Needs checking retains uncertain payloads without automatic fuzzy matching or replay.

The first usable local list/daily-total/restart milestone precedes Jira. Single-instance startup is enforced before storage/publishing. Quit offers local save/pause/cancel; backup settings default Daily/three and are configurable including Never. These explicit workflow/storage adaptations preserve the canonical functional entry points rather than the browser mechanisms.

## Native refinements, not claimed reference behavior

- Durable mutation journal and separate unknown outcomes for bulk/delete/transition are a safety refinement. The reference only has partial durable recovery. Review task-specific contracts and never promise exactly-once semantics.
- Local notes/templates/recents use explicit profile/local-item or connection-scoped references in SQLite; there is no ambient account. Passive Jira worklog history is not persisted.
- Reject zero/overflow/invalid dates at native boundaries even where the old parser returns an unusable value that a form later rejects.
- Ask for DST ambiguity resolution and report linked-file failures explicitly. Do not copy silent normalization/file-write failure.
- Keep ADF/plain-text limitations visible. Full rich-text preservation is not implied by flattening reference comments.

Synthetic examples in fixtures/reference-scenarios.json are input/expected-result contracts for later Rust tests, not evidence that those features already work. Existing browser tests are useful scenario references, not tests that can be counted as native acceptance.
