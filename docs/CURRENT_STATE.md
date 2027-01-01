# Current state

Purpose: distinguish observed implementation, recorded acceptance and remaining work for planning.
Update when: an integrated phase or approved roadmap revision changes this inventory; TASKS.json owns live status.

## Resume here (2027-01-01)

1. Stage 1 (JWD-151..155) is merged (PR #12) with both CI workflows passing. It is not DONE: the native walkthrough is outstanding. Check app lock across a restart, a duration-only edit, tray Quit, and split recovery against a sandbox Jira; then update the five records and statuses. JWD-151 is the active task until then.
2. Then follow TASKS.json file order: JWD-156..160, 132, 134 (other app bugs); JWD-161..167 (prototype revision 2.1 and owner re-approval); JWD-133, 135..138, 043, 168..171, 070..072, 044, 042, 045, 046 (build what the design assumes); then the release tasks. One task at a time unless the owner approves a batch.
3. Rust tests need Windows (CI or a Windows host): the app lock adapter and file dialog do not build on Linux as configured.

Owner decisions still open, with the default to use until answered:

- Add duplicate and split for local drafts? Default: leave out; it needs a new requirement.
- FR-009 four concurrent writes or one at a time? Default: one at a time, matching per-entry approval.
- Keep UTC start and approval digest in publish review? Default: keep.
- If Windows Hello stops working while app lock is on there is no way in. Default: keep failing closed.

Known gaps not covered by a separate task: saved split and conflict records are not displayed anywhere; drafts saved with the old fixed date (28 December 09:00) must be corrected by hand. Split large files by feature as you touch them.

## Inspection baseline: 2026-12-29

Input is clean Worklog Studio main `fd11b91c9d298f2dcfb134067ee851b715fda003`, including the corrective plan merged through PR #9. Canonical Jira Time Tracker React reference remains `bc99b2b13779082dd39c276c3737d266677c5f9d`. The new HTML prototype planning revision is on `docs/plan-windows-html-prototype`, not committed/integrated. No provider or hosted-state call is part of this revision.

| Capability | Observed state at inspected base |
| --- | --- |
| React/native foundation | React/TypeScript presentation, typed bridge/contracts, Rust core/Tauri adapters, SQLite and a real Cargo.lock are implemented. See source and JWD-001/087/089 evidence |
| Local work | Profile/optional app lock, projects/tasks/unassigned drafts, validation/storage and saved list/daily total are implemented |
| Jira/publication | Multiple connections, complete assigned-query/find/inspector, transient reads, staging/exact-entry publication, minimal receipts/cleanup and guided unknown recovery are implemented |
| Timer/maintenance | Shared main/floating timer/lifecycle and edit/delete/undo/duplicate/split/bulk/conflicts/transitions have task evidence through JWD-028. The owner reports the floating timer is oversized; source configures 360x220 client default/300x180 minimum |
| Presentation | JWD-126..131 are DONE: all 28 reference Dark/Light HSL values match; bundled IBM Plex Sans/JetBrains Mono/Lucide, shared controls and compact shell are present. Historical native evidence is recorded in JWD-131. Source review still finds focus, keyboard, contrast and layout defects; style adoption is not proof of complete accessibility |
| Reporting/tools | JWD-030..037 Summary/export and JWD-038..041 notes/file exchange/templates/recents are DONE with native evidence recorded against f95ace1. No frontend source changes separate that candidate from the inspected base. Palette JWD-042 and durable display/reporting preferences JWD-043 remain TODO; theme/density are session-only until then |
| Corrective UX | Existing TODO JWD-132..138 address RA-020..026 and remain unimplemented; they now wait for the owner-approved complete HTML design baseline |
| Prototype design | New TODO JWD-139..150 plans the full Windows MVP: 54 review surfaces and all 44 active functional requirements. No HTML existed at the original planning baseline; see the execution increment below. JWD-150 requires explicit owner approval of the exact artifact and implementation-delta review before development resumes |
| Backup/release/platforms | Backup-format feasibility JWD-069 is DONE. User-facing automatic/export/restore, installer/release and later platform acceptance remain pending |
| Security/design | Existing records retain their actual scope. This audit does not refresh hosted policy, dependency advisories, security/release acceptance or diagram implementation status |

## Tracker and next work

Before this revision: 138 tasks, 95 DONE/43 TODO, 118 MVP/20 LATER and 75 requirements. Add NFR-022 and 12 TODO prototype tasks JWD-139..150: 150 tasks, 95 DONE/55 TODO, 130 MVP/20 LATER, 76 requirements. All 138 old statuses, all 95 DONE objects and all 75 prior requirements remain identical. All 43 old TODO tasks gain only the JWD-150 prerequisite; none is reopened, superseded, deleted or completed.

After plan acceptance/integration, JWD-139 is the first eligible task. Existing development waits for the exact-design approval gate JWD-150 and accepted integration. [PROTOTYPE_PLAN.md](PROTOTYPE_PLAN.md) owns screen/state inventory, journeys and future artifact scope. [Change inventory](REPLANNING_CHANGES.md) and [planning verification](evidence/HTML_PROTOTYPE_PLANNING_VERIFICATION.md) record this docs-only revision. No prototype or roadmap task is implemented here; JWD-045/046/050 still require real native acceptance later.

## Evidence limits

The preceding audit ran 34 frontend tests and TypeScript checks successfully, compared source tokens and reviewed saved native captures. The Impeccable source detector reported no pattern findings. These checks did not repeat the live native interaction, performance, minimum-size or DPI walkthrough. Reviewed PNGs are 1920x1013; do not infer 720x540 or floating-window acceptance from them. Source-backed defects and the owner floating-size observation require fresh exact-candidate native evidence in their implementing tasks. Historical evidence and DONE status remain intact.

## Historical JWD-139 checkpoint (2026-12-29)

The prototype plan was integrated through PR #10 at 45cbb22. The owner requested the first three prototype tasks (JWD-139..141) as a consecutive batch. The isolated shell and shared-component prototype draft now exists at `prototypes/windows/index.html` on `task/jwd-139-prototype-shell`. JWD-139 is IN_PROGRESS: the owner confirmed shell grouping before styling; styled browser checks passed. Independent review found selected Light navigation text contrast below target; correction and final local acceptance remain pending. UI-002..053 are explicitly planned, not implemented; JWD-140/141 remain TODO. No full-design approval, production/native change or completed-task status change is claimed. See [JWD-139 evidence](evidence/JWD-139.md) and [prototype instructions](../prototypes/windows/README.md).

## Prototype batch progress - 2026-12-30

JWD-139 is locally DONE after selected-Light-text contrast correction (rendered5.50:1), repeated browser interactions/theme/density/size coverage, independent fix review and fresh complete bun quality gate. The owner authorized completion of the prototype task set as a consecutive same-phase batch. Each next workflow retains wireframe review before styling and its own record/checks/commit. UI-002..053 are still planned at this increment; JWD-150 exact-artifact approval and integration remain mandatory before existing development resumes.

JWD-140 is locally DONE on2026-12-30: UI-002/003/004 are owner-confirmed styled drafts with30 explicit scenarios, separate lock/unlock and preference-change outcomes, retained local setup inputs and labelled OS/storage simulations. Browser and full quality gates passed; independent findings resolved. UI-005..053 remain planned. JWD-141 is next in the authorized batch. No production behavior or JWD-150 approval is claimed.

JWD-141 locally DONE on 2026-12-30: UI-005..010 are owner-confirmed styled local-work drafts, 59 scenarios and selected-row/DST/Undo/project/task regressions passed actual Edge. Independent findings resolved; full Bun and applicable repository checks passed. UI-011..053 remain planned; JWD-142 is next in the batch. Prepared fixture outcomes do not prove storage or provider behavior.

JWD-142 locally DONE on2026-12-30: UI-011..016 owner-confirmed styled timer/lifecycle drafts,47-state browser and linked-journey checks PASS; independent findings resolved, full quality gate passed. Compact320x96/280x88 previews are logical content only, with native sizing/scaling still pending. UI-017..053 remain planned; JWD-143 is next.

JWD-143 locally DONE on2026-12-30: UI-017..019 owner-confirmed styled connection drafts,36-state Edge journeys and full quality gate PASS; independent findings resolved. UI-020..053 remain planned; JWD-144 next. No actual token/provider/credential operation or complete-design approval.


## 2026-12-30: prototype structure revision

The owner rejected revision 1.0's overall composition. JWD-150 remains IN_PROGRESS. Revision 1.1 replaces the permanent review-site frame with a default full-window application workspace, compact rows/toolbars and optional review controls. All completed task statuses remain unchanged. Product development and native acceptance remain gated on final prototype approval; no merge or publication is implied.


## Windows desktop baseline 2.0 (2026-12-30)

The owner required a full desktop reassessment after the 1.1 proposal. [Desktop UX reassessment](DESKTOP_UX_REDESIGN.md) is the current structure/inventory contract: six workspaces, owned dialogs, Windows menus/commands, keyboard navigation, window/tray previews and 55 review surfaces including UI-055 keyboard help. Revision 2.0 uses Windows Segoe typography with the reference semantic palette and compact components. Earlier top-link / Quick Entry-left compositions are superseded proposals; completed task statuses and evidence are retained. JWD-150 remains IN_PROGRESS pending exact-artifact approval.
