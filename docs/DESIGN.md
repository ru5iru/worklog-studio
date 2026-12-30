# Product presentation and reference adoption

Purpose: define which screen structures are reused and how the existing product adopts the visual contract.
Update when: a UI task changes a screen, adaptation, shared component or verified visual evidence.

## Approved direction

Owner direction, 2026-12-28: canonical Jira Time Tracker React at `bc99b2b13779082dd39c276c3737d266677c5f9d` is both behavioral reference and reusable-screen wireframe/visual baseline. [STYLE_GUIDE.md](STYLE_GUIDE.md) owns colors, typography, geometry, icons, components, states and acceptance. Keep Worklog Studio identity and local-first/multiple-connection/publication behavior; no exact whole-screen clone is required. Frozen standalone HTML is excluded.

This supersedes the starter-only light teal framed-sheet direction for future product UI. The [prior design document](history/2026-12-28-pre-ui-style-DESIGN.md) and historical screenshots remain capture-time evidence. `JWD-126` through `JWD-131` implemented the reference HSL tokens, bundled `JetBrains Mono` and `lucide-react`, reusable controls, 48px/26px workspace shell, and restyled local, Issues/Inspector, Pending, and main/floating timer surfaces, verified on Windows EXE `cfd786c` (`docs/evidence/JWD-131.md`). See [CURRENT_STATE.md](CURRENT_STATE.md) for current scope.

## Wireframe reuse and task ownership

Reference paths are relative to pinned React `src/`. Final `styles/workspace.css` overrides earlier page/global styling.

| Reference screen/component | Studio adaptation | Adoption / future owners |
| --- | --- | --- |
| `components/layout/Navbar.tsx`, `WorkspaceChrome.tsx` | Product navigation, global timer/actions and status bar; add local/Pending routes without a global Jira account | JWD-128 |
| `pages/IssuesPage.tsx`, `components/issues/FilterBar.tsx`, `IssueCard.tsx`, `StatusChips.tsx`, `ui/DensityToggle.tsx` | Account-qualified filters/sort/density, compact rows and selection; preserve complete query membership | JWD-129; JWD-010/011 stay DONE |
| `components/issues/IssueInspector.tsx`, `FindByKeyForm.tsx` | Right inspector/drawer, direct lookup and shared quick local draft entry; publishing stays separate | JWD-129 |
| `components/modals/LogWorkModal.tsx`, `SplitWorklogModal.tsx`, `BulkLogModal.tsx`, `ConfirmDialog.tsx`, `Modal.tsx` | Shared entry/review/delete/duplicate/split/bulk dialogs; separate exact-entry approvals and explicit partial/unknown outcomes | JWD-127/129 |
| `pages/SummaryPage.tsx`, `components/summary/SummaryViews.tsx` | Period controls, KPI strip, List/Week/Projects; add local/source/connection and completeness labels | JWD-031/032/033 after JWD-131 |
| Summary heatmap/report compositions and `styles/summary.css` | Independent three-month heatmap and explicitly Jira-wide estimates | JWD-034/035 |
| `pages/SetupPage.tsx`, `SetupForm.tsx`, `SettingsPage.tsx` | Familiar settings sections; local-first onboarding, optional multiple Connections, Privacy and Backup/Restore | JWD-128/129 for existing flows; JWD-043/070/071/072/044 for remaining UI |
| `components/layout/TimerChip.tsx`, floating timer presentation and `styles/timer.css` | Main/floating timer, review, sleep and Quit; native tray follows OS conventions | JWD-130 |
| `components/drawers/NotesDrawer.tsx`, `TemplatesDrawer.tsx`, `issues/RecentIssues.tsx`, `palette/CommandPalette.tsx` | Compact panels/lists and keyboard affordances, qualified for local objects and provider connections | JWD-038 through JWD-042 |
| No exact counterpart: local projects/tasks, pending/conflicts/recovery, encrypted backups | Compose the same primitives and explain local Save, exact-entry Publish, source/scope and recovery clearly | JWD-128/129; later JWD-070 through JWD-072 |

No reference browser credential/store implementation, CDN font loader or business calculation enters the webview. React primitives render typed DTOs and callbacks; existing Rust services/commands remain authoritative. Developer task IDs, revisions and diagnostics do not belong in everyday product copy.

## Rollout and compatibility

The initial reference rollout JWD-126..131 and Summary JWD-030..037 are now DONE. The corrective sequence below is additive; TASKS.json file/dependency order is authoritative. New tasks start TODO and accepted functional tasks are not reopened for a later visual or interaction correction.

Migrate real working paths with their actions. Retain prior executable/commit evidence until replacements pass. Visual rollback reverts presentation; it neither erases data nor undoes provider writes. No schema migration or remote mutation is needed for appearance. Any actually necessary native preference command stays narrow and task-owned; durable display preferences remain JWD-043.

[Navigation G16](diagrams/navigation.md) remains the behavior/focus map; this document and STYLE_GUIDE supply its visual contract. Diagram sources/renders are unchanged because the plan adds presentation acceptance rather than domain/data transitions. Actual route/interaction changes update affected diagrams in their implementing task. Per-entry approvals, timer persistence, locking, author filtering and unresolved operations survive restyling.

## Verification

Use STYLE_GUIDE's synthetic comparison and native window/theme/DPI matrix. JWD-131 covers implemented surfaces; later UI tasks extend the comparisons and phase walkthroughs. Summary and notes/templates/recents now have recorded native evidence through JWD-041; backups/mobile and the corrective follow-ups below still require their own actual acceptance. Existing screenshots and DONE statuses do not prove every later interaction defect absent. Full acceptance continues through JWD-037/JWD-045/JWD-050 and owner review.

## 2026-12-29 corrective UI plan

The current style is adopted; these source-backed interaction gaps and the owner-observed oversized timer are additive follow-ups. [REPOSITORY_ANALYSIS.md](REPOSITORY_ANALYSIS.md) owns findings/evidence, [STYLE_GUIDE.md](STYLE_GUIDE.md) owns visual/compact sizing targets, and TASKS.json owns acceptance/status.

| Correction | Implementation owner | Remaining consumers |
| --- | --- | --- |
| Modal focus remains stable during typing/rerenders | JWD-132 | JWD-042 palette; JWD-045 keyboard walkthrough |
| Current native date/zone defaults, Summary-to-entry context, maintenance source instants and readable timestamps | JWD-133 | JWD-043 durable preferences; JWD-045/046 |
| Dirty note Save/Discard/Cancel and async/context safety | JWD-134 | JWD-045/046 personal tools |
| Keyboard issue selection, accessible inspector drawer, named icon actions/tabs | JWD-135 | JWD-042 and JWD-045 |
| Accessible semantic color pairings in both themes | JWD-136 | All future UI; JWD-045 |
| Compact native floating timer and removal of product diagnostics | JWD-137 | JWD-043 cross-window preferences; JWD-045/050 |
| Focused Today layout, on-demand template manager and contextual timer actions | JWD-138 | JWD-045/046 |

The proposed floating target is a small single widget, not a second dashboard. Reuse the reference timer vocabulary within the existing native permission boundary. Preserve notes/data when collapsing or navigating; do not rely on unmounting to discard edits. Rust retains date/time conversion, validation, persistence and all timer rules.

Implementation updates affected G16 (navigation/focus), G13 timer/lifecycle or other actual diagram groups where the flow changes, including sources/renders/catalog. This planning revision changes no diagram implementation status or runtime flow. Completed JWD-126..131 and JWD-030..041 evidence remains historical acceptance; the new corrections need their own evidence.

## Prototype task set before further development

The owner selected HTML and requires screen/flow finalization first. [PROTOTYPE_PLAN.md](PROTOTYPE_PLAN.md) owns all 54 review-surface IDs, state coverage and cross-flow review. JWD-139..150 is a separate, dependency-ordered prototype task set within phase 6; it precedes every existing TODO, including the corrections above. Completed tasks retain their exact objects/evidence.

Prototype assets live under `prototypes/windows/`, separate from application entry points and business services. They use the established reference style and precomputed fixtures, with explicit OS simulations and proposed accessibility corrections. Review wireframes before styled flows; record decisions one workflow at a time. No new palette/stack/provider/account model is selected here.

| Prototype workflow | Existing implementation consumers after JWD-150 approval |
| --- | --- |
| Shell, startup/local work and timer (JWD-139..142) | Corrective JWD-132/133/135/136/137/138; new additive layout follow-ups only if approved baseline needs them |
| Connections, Issues/notes, maintenance and Pending (JWD-143..146) | JWD-132/133/134/135/136/044/045; previously DONE behavior remains the safety contract |
| Summary and tools (JWD-147/148) | JWD-133/135/136/138/042/043/045 |
| Settings/backups/privacy/OS handoffs (JWD-149) | JWD-043/070/071/072/044/045/046/048/049/050 |
| Whole-design review and implementation delta (JWD-150) | All existing 43 TODO tasks; update future mappings, with new IDs above 150 for any uncovered approved changes |

Only explicit owner approval of an exact reviewed artifact closes the design gate. Merge/CI or this planning request does not approve its screens. Before closing JWD-150, reconcile the implementation delta rather than assuming every new layout fits an old correction. Approved interaction changes update affected design diagrams; native verification status never advances because an HTML mock-up works.

JWD-139 execution increment: UI-001/UI-054 have isolated styled drafts following owner-confirmed shell grouping. The [prototype ledger](../prototypes/windows/review.md) records feedback and the selected-Light-text contrast finding and its2026-12-30 resolution. JWD-139 is locally DONE at2a42d46; this is not product implementation or JWD-150 design approval.

JWD-140 adds owner-confirmed startup/profile/lock drafts with30 synthetic scenarios. [Task evidence](evidence/JWD-140.md) records intent-specific lock outcomes, browser and independent review, and quality checks. No runtime flow/diagram implementation status changes.

JWD-141 extends the confirmed shell with Today, local entry, destination, project/task and local removal/Undo prototypes (UI-005..010), inheriting the reference visual system. Owner flow review preceded styling; prepared date/zone/offset snapshots preserve selected context without business calculations. See [JWD-141 evidence](evidence/JWD-141.md); final exact-artifact approval remains JWD-150.

JWD-142 extends the reference system with owner-confirmed timer/lifecycle prototypes UI-011..016, including compact logical floating frames and composed note/Quit decisions. See [JWD-142 evidence](evidence/JWD-142.md); native geometry and exact-artifact approval remain separate gates.

JWD-143 adds owner-confirmed connection prototypes UI-017..019 in the reference style, with selected identity and preserved account membership/status through prepared outcomes. See [JWD-143 evidence](evidence/JWD-143.md); real provider/native behavior and final design approval remain separate.


## JWD-150 structural correction, 2026-12-30

Revision 1.1 corrects the owner-rejected review-site composition. The canonical React reference remains visual authority. Default to a full-window workspace with compact navigation/toolbars, aligned data rows, bounded inspector and fixed status; keep prototype review chrome opt-in. Today remains local-first. Summary presents metrics and working rows together. See prototypes/windows/review.md for the cause, detailed mapping and evidence. This proposed revision awaits owner review; previous completed task objects and native evidence remain unchanged.


## Windows desktop baseline 2.0 (2026-12-30)

The owner required a full desktop reassessment after the 1.1 proposal. [Desktop UX reassessment](DESKTOP_UX_REDESIGN.md) is the current structure/inventory contract: six workspaces, owned dialogs, Windows menus/commands, keyboard navigation, window/tray previews and 55 review surfaces including UI-055 keyboard help. Revision 2.0 uses Windows Segoe typography with the reference semantic palette and compact components. Earlier top-link / Quick Entry-left compositions are superseded proposals; completed task statuses and evidence are retained. JWD-150 remains IN_PROGRESS pending exact-artifact approval.
