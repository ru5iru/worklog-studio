# Project specification

Date: 2026-12-23. Status: owner-confirmed direction with explicit implementation assumptions. This document specifies planned product behavior; it does not claim implementation.

## Problem, user and outcome

A personal Jira Cloud user needs to find issues, track one work session, log/maintain worklogs and review time in an installed Windows application. The reference app currently runs its rules in browser JavaScript and requires a local proxy. The owner wants a fresh stack using the same business behavior, with authoritative logic in Rust.

## Confirmed scope

- Independent new repository; reference application untouched and not a dependency.
- Rust with Tauri, Tokio/reqwest and rusqlite/SQLite; a new presentation-only webview.
- Windows first; keep native core boundaries portable for later platforms.
- Initial deliverable is planning plus a verified-as-far-as-possible starter, not implementation of the roadmap.

## Initial product and non-goals

The MVP reaches reference-workflow parity in phases: connect/find/manual log; timer; maintenance; Summary/export; personal tools/account lifecycle; release verification. It is single-user/local-first with Jira as the remote authority. Read caching and a persistent timer do not imply offline Jira writes.

Non-goals for MVP: a hosted backend, application accounts/team administration, AI, browser-profile extraction, automatic mutation replay, guaranteed exactly-once Jira writes, a Node proxy, mobile builds, automatic publishing/updating and immediate macOS/Linux support.

## Acceptance scenarios

| ID | Real entry-point scenario | Required observation |
| --- | --- | --- |
| S0 | Launch Windows diagnostic artifact from Explorer | Genuine Rust IPC succeeds; browser preview reports unavailable; no fake Jira connection |
| S1 | Setup → verify identity → restart | Only verified account metadata persists; token remains in OS store; bad credentials do not replace a working connection |
| S2 | Issues → find key → review → log work | Complete results, explicit validation, one confirmed worklog and persisted operation outcome |
| S3 | Start → pause/resume → stop review → cancel/fail/save/switch | One session; paused time excluded; cancel/failure retains it; only confirmation or explicit discard resolves it |
| S4 | Pop out → pause → close/reopen child → sleep/restart app | Windows share Rust state; no forked timer or duplicate writes; recovery follows documented elapsed policy |
| S5 | Edit/delete/undo/duplicate/split/bulk/transition | Correct estimate/ID behavior and explicit per-operation failures/unknown outcomes; no destructive retries |
| S6 | Select periods → switch Summary views → save CSV | Metrics/grid/CSV share range; heatmap/report disclose independent scope; saved file matches selected records |
| S7 | Notes exchange → template → recent issue → palette → preferences | Real persistence and reusable shared logging workflow, including keyboard operation |
| S8 | Disconnect versus erase with pending requests | Distinct retention, OS-secret cleanup and generation-safe invalidation; no other-account repopulation |
| S9 | Permission/storage/network failure → recover | Honest error/unknown states; no token exposure, data reset or blind replay |

Every phase walk-through must use a built artifact and record actual observations. Unit or service integration tests alone do not satisfy these scenarios.

## Functional and nonfunctional requirements

The IDs below are canonical with docs/TASKS.json. Each MVP requirement maps to at least one user-facing task and acceptance check. Proposed engineering targets are acceptance hypotheses until measured; no benchmark is claimed.

### MVP requirements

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

### LATER requirements

| ID | Requirement |
| --- | --- |
| LFR-001 | Consider an offline write queue only after an approved idempotency and reconciliation design. |
| LFR-002 | Add OAuth and/or scoped-token gateway support after provider and distribution requirements are agreed. |
| LFR-003 | Import owner-selected exports of browser local tools without reading browser profiles or automatically migrating credentials. |
| LFR-004 | Deliver independently verified macOS/Linux packages with platform credential adapters. |
| LFR-005 | Add opt-in tray behavior, global shortcuts and launch-at-login controls. |

## Measurable engineering acceptance

- Native HTTP requests: reference 30-second upstream budget, bounded response/request sizes, at most three status-based attempts, no blind replay after mutation uncertainty. Final tuning needs measured evidence.
- Read/bulk concurrency: no more than four issue requests/writes concurrently; Summary months sequential. A month is complete only after every required request succeeds.
- Local data: an interrupted migration preserves recoverable prior data; a restart recovers committed timer state; application erasure touches only owned namespaces and cancels invalid generations.
- IPC/security: each command validates types, length/range and account scope in Rust; production webview has local assets and window-specific capabilities. A static code checker is a guardrail, not proof of this boundary.
- Accessibility: keyboard-only S1-S8, visible focus, named inputs/actions, topmost overlay Escape ownership, high-DPI/resizing checks. Proposed standard: WCAG 2.2 AA where applicable to webview content; no certification is claimed.

## Explicit differences requiring review

Fresh implementation keeps reference behavior but improves durable mutation recovery and account-scoped local data. Nonexistent/ambiguous DST input will require explicit resolution instead of silent normalization. These changes are labelled assumptions in DECISIONS.md and must be reviewed in their task gates. Do not reproduce accidental parser/cache/security bugs as requirements.
