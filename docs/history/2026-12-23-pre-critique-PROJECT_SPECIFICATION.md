# Worklog Studio specification

Status: owner-confirmed product requirements from the interactive session on 2026-12-23; implementation defaults remain labelled. This is a plan, not an implemented product. Start with [the concise brief](REQUIREMENTS_BRIEF.md).

## Outcome and users

Give individual users a local personal worklog workspace that works without any provider, preserves the canonical reference app's functional workflows and optionally publishes to multiple connected accounts. Anyone may download the released app; each installation has its own data. First release is Windows 11 x64. Android and iOS are later releases sharing the Rust core.

## Authoritative behavior

- One local profile; optional OS-backed app lock; no hosted application signup. Create local projects, optional tasks and unassigned entries with zero connections.
- Local SQLite owns local drafts and pending desired changes. Provider snapshots retain external authority for externally published state; do not overwrite dirty local content on refresh.
- Multiple accounts/sites per provider. A local entry has zero or one external target in MVP. Connect Jira through email/API token first; browser sign-in is later.
- Save locally, review, then explicitly Publish selected new entries/edits/splits/deletions. Timer Save means successful local draft persistence, which resolves that session. Publishing is separate.
- Remote conflicts compare the captured baseline, local desired state and latest available provider representation. A detected conflict pauses the affected mutation until user resolution. No atomic compare-and-write guarantee is implied when the API provides none.
- Import existing provider records and match publication receipts so reports count each worklog once. Expose local/pending/imported, stale and incomplete scopes. Jira-wide estimates remain explicitly Jira-wide.
- Automatic local backups and portable exports are encrypted. Portable exports use a separate user-chosen password and exclude tokens/device keys. Restore reconnects accounts and does not replay operations.
- Main-window close hides to Windows tray; Quit is separate. On wake, users choose whether to include a detected sleep interval. One timer exists per local device/profile, not across unsynchronized devices.

## First-release acceptance scenarios

| ID | Real entry-point scenario | Observation |
| --- | --- | --- |
| S0 | Launch diagnostic Windows artifact | Genuine Rust metadata response; browser preview cannot claim native verification |
| S1 | Local workspace -> Connections -> add/test two Jira accounts -> restart | Independent verified identities/OS token references; failed verification does not replace working accounts |
| S2 | Find issue -> Save locally -> Pending changes -> Publish selected | No mutation on local save; exactly the selected intent is attempted; confirmed receipt matches the original local entry |
| S3 | Timer -> pause/resume -> stop review -> cancel/fail/save/switch | Cancel/local save failure retains timer; successful local draft save resolves it; no implicit provider write |
| S4 | Floating timer -> close main to tray -> sleep/wake -> Quit/restart | One state owner; persisted sleep-gap decision, pause accounting and truthful recovery |
| S5 | Edit/delete/undo/duplicate/split/bulk -> review -> publish; explicit issue transition | Worklog staging is local; per-step outcomes/IDs and Jira estimates are preserved; transitions are separate explicit online actions |
| S6 | Select period -> list/week/projects/heatmap/report -> CSV | Local/imported time counted once, scope filters and incomplete data visible; range rules and provider-wide estimate labels explicit |
| S7 | Notes/templates/recents/palette/preferences | Durable local tools and connection-scoped references; shared draft review; keyboard operation |
| S8 | Disconnect one account; erase selected local data with in-flight work | Other connections/local work survive as documented; generation-safe cancellation; no remote deletion |
| S9 | Network/credential/storage/permission failure; crash during publication | Distinct rejection/unknown states, no lost local edit, token exposure or blind replay |
| S10 | First launch offline -> local project/task/unassigned entries -> restart -> optional lock | Useful local app without Jira, durable drafts and enforced lock boundaries |
| S11 | Automatic backup -> encrypted export -> wrong password/corrupt restore -> clean-device restore | Last good data preserved; password required, tokens excluded, connections disconnected, no automatic publication |

Every phase walk-through uses its real declared surface and records observations. Synthetic adapter tests and renderer mocks are not native acceptance. [Reference parity](REFERENCE_PARITY.md) is mandatory for the initial Windows release.

## Stable requirements

Original requirement descriptions/IDs are preserved for history. New behavior uses new IDs; context above and new FR-021 onward define the owner-approved local-first adaptation. MVP is the complete initial Windows release, delivered through phases rather than a reduced-feature public release.

## MVP requirements

| ID | Requirement |
| --- | --- |
| FR-001 | Connect a personal Jira Cloud account using email and an API token; verify identity before persisting credentials. |
| FR-002 | Load the complete assigned-query result separately from shared issue entities; filter and sort issues. |
| FR-003 | Find an issue by key, inspect it, and open its validated Jira URL in the system browser. |
| FR-004 | Create a worklog from validated local date, time, duration and plain-text description. |
| FR-005 | Edit a worklog while preserving reference estimate-adjustment behavior. |
| FR-006 | Delete a worklog after confirmation and offer explicit recreation as undo. |
| FR-007 | Duplicate a worklog through an editable review form. |
| FR-008 | Split a worklog into two positive parts with the same total, keeping the original ID and requiring reconciliation for uncertain outcomes. |
| FR-009 | Bulk-create worklogs with at most four concurrent writes and an individual confirmed/failed/unknown outcome per issue. |
| FR-010 | Show available Jira transitions and refresh issue state after a confirmed transition. |
| FR-011 | Own one persistent timer in Rust with start, pause, resume, review, discard, cancellation and successful-save resolution. |
| FR-012 | Operate a floating timer window using the same Rust state and recover timer state after restart or system sleep. |
| FR-013 | Calculate selected-period metrics and Monday-to-Sunday grid dates in the configured IANA timezone. |
| FR-014 | Provide Summary list, weekly grid and project views with creation/editing actions. |
| FR-015 | Provide an independent three-month heatmap and a report with explicitly Jira-wide estimate totals. |
| FR-016 | Export the selected-period worklogs to CSV using Rust-generated content and a native save dialog. |
| FR-017 | Keep per-issue notes, support the reference text exchange format, and disclose local file-link behavior. |
| FR-018 | Create, apply and remove templates; reopen recent issues and find issues through the command palette. |
| FR-019 | Persist timezone, daily target, weekend-streak preference and display preferences. |
| FR-020 | Disconnect credentials separately from erasing all local application data, with account-scoped data isolation. |
| NFR-001 | Keep authoritative business rules, secrets, Jira requests, persistence and exports in Rust; the webview is presentation only. |
| NFR-002 | Support Windows 11 x64 first; keep the core portable so later platforms use replaceable OS adapters. |
| NFR-003 | Use typed bounded IPC, least-privilege capabilities, local assets, restrictive CSP and redacted errors/logging. |
| NFR-004 | Keep reads complete and bounded: pagination integrity, four concurrent issue-worklog reads, one month at a time, retryable partial failures and generation-safe invalidation. |
| NFR-005 | Persist mutation intent/outcomes and never automatically replay an ambiguous mutation after timeout, crash or cancellation. |
| NFR-006 | Support keyboard-only operation, visible focus, nested overlay ownership, labelled controls and meaningful loading/empty/error states. |
| NFR-007 | Provide locked dependencies, meaningful automated checks, phase walk-through evidence and reproducible Windows release verification. |
| NFR-008 | Recover local data using versioned migrations and backup/restore; preserve user data during application upgrades. |
| FR-021 | Create one local personal profile per device installation without a hosted application account; providers are optional. |
| FR-022 | Offer an optional OS-backed application lock, enforced at Rust command boundaries while preserving the active timer safely. |
| FR-023 | Manage local projects and optional tasks independently of external services. |
| FR-024 | Create and save local worklog drafts, including entries without a project, task or provider connection, while offline. |
| FR-025 | Review and explicitly publish selected new worklogs; saving locally never makes a provider mutation. |
| FR-026 | Stage edits, splits and deletions locally, review their effects, and explicitly apply them to the connected service. |
| FR-027 | Connect multiple accounts/sites per provider within the same local profile, preserving connection-scoped identities and data. |
| FR-028 | Use a documented capability-aware Rust provider contract with bundled adapters; developers add services through app updates without changing worklog rules. |
| FR-029 | Allow at most one external connection/work-item publication destination per local worklog in MVP. |
| FR-030 | Detect available remote-baseline conflicts before publication and require explicit comparison/resolution for affected edits, splits and deletions. |
| FR-031 | Create encrypted automatic local backups with explicit status, retention and recovery controls. |
| FR-032 | Export an encrypted portable backup protected by a separate user-chosen password, excluding connection tokens and device-held secret keys. |
| FR-033 | Validate and restore encrypted backups without cloud recovery, reconnect provider accounts separately, and never automatically replay restored operations. |
| FR-034 | Hide the Windows main window to the system tray on close, keep its timer running, and provide a separate explicit Quit action. |
| FR-035 | On Windows wake, present a detected sleep interval for an explicit include/exclude decision and persist that decision without double-counting. |
| FR-036 | Report local and imported/published worklogs without counting a published local entry again when it is fetched from a provider; expose draft, pending, stale and incomplete scopes. |
| NFR-009 | Keep the shared Rust business core and provider contracts portable to later Android and iOS builds through replaceable platform adapters. |
| NFR-010 | Keep application data on the user device; only selected provider communication and user-directed file export are allowed, with no application cloud sync or hosted authentication helper in MVP. |
| NFR-011 | Prepare a publicly downloadable individual-user Windows app; provider authentication compatibility, licensing, signing and publication require explicit release evidence. |
| NFR-012 | Use an established authenticated backup format and maintained library, prove password/key handling and failed-restore safety, and never implement custom cryptographic primitives. |
| NFR-013 | Derive authorization from the unlocked local profile and validated connection binding; isolate worker generations, credentials and publication IDs per connection. |

## Later requirements

| ID | Requirement |
| --- | --- |
| LFR-002 | Add OAuth and/or scoped-token gateway support after provider and distribution requirements are agreed. |
| LFR-003 | Import owner-selected exports of browser local tools without reading browser profiles or automatically migrating credentials. |
| LFR-004 | Deliver independently verified macOS/Linux packages with platform credential adapters. |
| LFR-006 | Deliver an independently verified Android application using the shared Rust worklog core, native platform adapters and mobile interactions. |
| LFR-007 | Deliver an independently verified iOS application using the shared Rust worklog core, native platform adapters and mobile interactions. |
| LFR-008 | Consider automatic publication or retry scheduling only after a separate owner-approved design; ambiguous mutations are never automatically replayed. |
| LFR-009 | Add optional global shortcuts and launch-at-login settings behind platform adapters after owner selection. |

## Retired historical requirements

| ID | Original requirement | Retirement reason |
| --- | --- | --- |
| LFR-001 | Consider an offline write queue only after an approved idempotency and reconciliation design. | Owner selected local drafts and explicit publication for MVP (FR-024 through FR-026). Automatic publication/replay remains unapproved; see LFR-008. |
| LFR-005 | Add opt-in tray behavior, global shortcuts and launch-at-login controls. | Owner promoted tray close/quit behavior to MVP in FR-034; global shortcuts and launch-at-login remain LATER in LFR-009. |

## Non-goals and gates

No team administration/approvals, application cloud sync, hosted auth helper, automatic worklog publication, runtime connector plugins, no-code arbitrary API mapper or mobile release in MVP. OAuth, other provider adapters, browser-export import and optional global shortcuts/auto-start are later work. No provider password collection, browser-profile extraction or exactly-once external mutation claim.

JWD-001 owns actual native readiness and Cargo.lock; JWD-069 owns encrypted format/library/key feasibility; JWD-073 owns the public Jira API-token compatibility decision. Public token support is not yet approved by research. If that gate cannot pass, return to the owner rather than quietly changing authentication or weakening the local-only boundary. Licensing, final identity/signing and publication remain owner gates.

Preserve timezone/range/estimate/retry/concurrency semantics in REFERENCE_BUSINESS_RULES.md unless this specification explicitly changes their workflow context. Four concurrent reads/bulk writes is a provisional global ceiling, not four per connected account; serialize conflicting same-issue mutations. Exact performance budgets remain hypotheses until measured.
