# Current state

Purpose: distinguish observed implementation, recorded acceptance and remaining work for planning.
Update when: an integrated phase or approved roadmap revision changes this inventory; TASKS.json owns live status.

## Inspection baseline: 2026-12-28

Worklog Studio: clean `main` at `c055428640fdb96fedd5ba07ffc5b44ec9e077d8`, including phase-4 completion. Reference: clean canonical Jira Time Tracker React `main` at `bc99b2b13779082dd39c276c3737d266677c5f9d`. This authorized revision is on `docs/plan-reference-ui-style`, not yet committed/integrated. No hosted/live provider state was queried.

| Capability | Observed state at inspected base |
| --- | --- |
| React/native foundation | Implemented: `frontend/src/main.tsx`, `App.tsx`, typed bridge/contracts, overlay stack, Rust core/Tauri adapters and real Cargo.lock. Recorded native evidence includes JWD-001/087/089. |
| Local work | Implemented: profile/optional app lock, projects/tasks/unassigned drafts, native validation/storage, saved list/daily total. See `PersonalWorkspace.tsx`, core/storage and JWD-090 evidence. |
| Jira/publication | Implemented: multiple connections, assigned query/find/inspector, transient reads, staging/exact-entry publish, receipts/cleanup and guided unknown recovery. See `JiraWorkspace.tsx`, native services and JWD-015. |
| Timer/maintenance | Shared main/floating timer/lifecycle and phase-4 edit/delete/undo/duplicate/split/bulk/conflicts/transitions are recorded through JWD-028. Its native synthetic walkthrough is historical, not rerun by this audit. |
| Presentation | Reference-aligned Dark/Light/System HSL tokens, locally bundled `IBM Plex Sans` + `JetBrains Mono` + `lucide-react`, reusable controls (`Controls.tsx`), 48px navbar + 26px status bar shell, restyled local/Issues/Pending/timer views, and verified live Windows EXE captures (`JWD-126`..`JWD-131`). Session-only theme/density stand-ins remain until `JWD-043`. |
| Reporting/tools | Phase 5 is 100% DONE (`JWD-030`..`JWD-037`: on-demand history cache, Summary metrics/List/Week/Projects/Heatmap/Report, Rust CSV export with formula neutralization, and native walkthrough). Phase 6 personal tools `JWD-038`..`JWD-041` (per-issue notes, native file exchange, reusable worklog templates, and bounded recents on SQLite `v4`) are implemented and verified on Windows EXE `f95ace1`. Command palette (`JWD-042`) and durable display preferences (`JWD-043`) remain TODO. |
| Backups/release/platforms | Backup-format feasibility JWD-069 is DONE; automatic/export/restore UI remains TODO. Installer/release and later desktop/mobile acceptance remain pending. |
| Security/design | Setup/control and diagram tasks have records; ongoing security, implementation consistency and release readiness require their actual evidence. Consult maintained findings and current integration policy. |

## Preserved tracker and next work

Before: 125 tasks, 77 DONE/48 TODO, 105 MVP/20 LATER, 74 requirements. Add six TODO tasks JWD-126 through JWD-131 and NFR-021: 131 tasks, 77 DONE/54 TODO, 111 MVP/20 LATER, 75 requirements. Every old status and every non-TODO task object stays unchanged. No task is reopened, superseded or completed.

After owner acceptance/integration of this plan, JWD-126 is first eligible. JWD-030 consumes JWD-131 so Summary follows checked reference-style adoption. [Change inventory](REPLANNING_CHANGES.md) records scope; [verification](evidence/UI_STYLE_PLANNING_VERIFICATION.md) distinguishes structural/history checks from native/visual acceptance. No roadmap task is implemented by this revision.
