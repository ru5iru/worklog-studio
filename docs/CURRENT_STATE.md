# Current state

Purpose: distinguish observed implementation, recorded acceptance and remaining work for planning.
Update when: an integrated phase or approved roadmap revision changes this inventory; TASKS.json owns live status.

## Inspection baseline: 2026-12-29

Inspected clean Worklog Studio main `7bcdf16b7db79bfb4bc846cdfa81e639ae21428c` and clean canonical Jira Time Tracker React main `bc99b2b13779082dd39c276c3737d266677c5f9d`. The authorized corrective plan is on `docs/plan-ui-ux-corrections`; it is not committed/integrated. No provider or hosted-state call is part of this revision.

| Capability | Observed state at inspected base |
| --- | --- |
| React/native foundation | React/TypeScript presentation, typed bridge/contracts, Rust core/Tauri adapters, SQLite and a real Cargo.lock are implemented. See source and JWD-001/087/089 evidence |
| Local work | Profile/optional app lock, projects/tasks/unassigned drafts, validation/storage and saved list/daily total are implemented |
| Jira/publication | Multiple connections, complete assigned-query/find/inspector, transient reads, staging/exact-entry publication, minimal receipts/cleanup and guided unknown recovery are implemented |
| Timer/maintenance | Shared main/floating timer/lifecycle and edit/delete/undo/duplicate/split/bulk/conflicts/transitions have task evidence through JWD-028. The owner reports the floating timer is oversized; source configures 360x220 client default/300x180 minimum |
| Presentation | JWD-126..131 are DONE: all 28 reference Dark/Light HSL values match; bundled IBM Plex Sans/JetBrains Mono/Lucide, shared controls and compact shell are present. Historical native evidence is recorded in JWD-131. Source review still finds focus, keyboard, contrast and layout defects; style adoption is not proof of complete accessibility |
| Reporting/tools | JWD-030..037 Summary/export and JWD-038..041 notes/file exchange/templates/recents are DONE with native evidence recorded against f95ace1. No frontend source changes separate that candidate from the inspected base. Palette JWD-042 and durable display/reporting preferences JWD-043 remain TODO; theme/density are session-only until then |
| Corrective UX | New TODO JWD-132..138 address findings RA-020..026: modal focus, current date/zone and readable timestamps, dirty notes, keyboard/drawer, contrast, compact floating timer and Today hierarchy. These are planned, not implemented fixes |
| Backup/release/platforms | Backup-format feasibility JWD-069 is DONE. User-facing automatic/export/restore, installer/release and later platform acceptance remain pending |
| Security/design | Existing records retain their actual scope. This audit does not refresh hosted policy, dependency advisories, security/release acceptance or diagram implementation status |

## Tracker and next work

Before this revision: 131 tasks, 95 DONE/36 TODO, 111 MVP/20 LATER, 75 requirements. Add seven TODO tasks JWD-132..138: 138 tasks, 95 DONE/43 TODO, 118 MVP/20 LATER; all requirement objects remain unchanged. All 131 original statuses and all 95 completed task objects are preserved exactly. Existing TODO JWD-042/043/045/046/050 receive additive dependencies/acceptance.

After owner acceptance/integration of this plan, JWD-132 is the first eligible MVP task in file order. JWD-045 consolidates the corrective native matrix, JWD-046 the personal-tools journey and JWD-050 final-artifact regression. [Change inventory](REPLANNING_CHANGES.md) and [planning verification](evidence/UI_UX_REPLANNING_VERIFICATION.md) record this revision; no roadmap task is implemented here.

## Evidence limits

The preceding audit ran 34 frontend tests and TypeScript checks successfully, compared source tokens and reviewed saved native captures. The Impeccable source detector reported no pattern findings. These checks did not repeat the live native interaction, performance, minimum-size or DPI walkthrough. Reviewed PNGs are 1920x1013; do not infer 720x540 or floating-window acceptance from them. Source-backed defects and the owner floating-size observation require fresh exact-candidate native evidence in their implementing tasks. Historical evidence and DONE status remain intact.
