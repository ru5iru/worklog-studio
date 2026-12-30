# Windows HTML prototype plan and screen inventory

Purpose: identify the complete Windows MVP review surfaces and the separate prototype task set that gates further development.
Update when: an owner-approved screen/flow decision, prototype review or scope change affects this inventory or handoff.

## Scope and current boundary

Owner direction, 2026-12-29: plan a standalone HTML prototype and finalize screens/flows before further development. The original planning revision inventoried and scheduled the work; it created no prototype or design approval. Subsequent execution is recorded in JWD-139 and JWD-140 evidence. Input: accepted main fd11b91, with 95 DONE/43 TODO and the corrective plan integrated through PR #9.

Cover the entire agreed Windows MVP, implemented and planned workflows. Canonical Jira Time Tracker React at bc99b2b remains the reusable-screen/style reference under [STYLE_GUIDE.md](STYLE_GUIDE.md). Preserve local-first/multiple-account/Rust-owned contracts; frozen historical HTML is excluded. Do not add hosted login, multiple local profiles, teams, extra providers, OAuth, cloud sync or automatic publishing/updating. Later desktop/mobile/provider/authentication expansion retains its own owner-selected scope/design.

## Future artifact and authoring contract

- Entry: `prototypes/windows/index.html`, with local CSS/classic JavaScript/assets and a linked scenario catalogue. It opens without a build, installation or Tauri server. No CDN, live network, native bridge, real credentials/files, durable browser storage or actual provider/OS operations. Reused local font/icon assets retain notices. Prototype assets stay outside the production entry/build/release.
- Use precomputed fixture snapshots and presentation-only navigation, not a second worklog/timer/aggregation/export/backup engine. Always show a prototype/synthetic-data marker and scenario name. Reset is ephemeral; simulated Save/Publish/Encrypt never claims actual persistence or provider success.
- Each workflow presents low-fidelity layout/flow wireframes first, then styled clickable variants. Record owner feedback and compare practical alternatives only where a consequential choice is open. Show one workflow at a time; individual prototype task completion is not whole-design approval.
- Main frames: 1440x900, 1120x760 default, 720x540 minimum; Dark/Light/System simulation, density, keyboard, text/overflow and browser zoom. Floating sizing follows STYLE_GUIDE working logical-client targets, with content/frame measurements separated. Browser previews do not prove native DPI/minimums/always-on-top/OS behavior.
- Future review ledger/manifest under `prototypes/windows/` records screen ID, fixture/state, review location, feedback, artifact revision and approval. Final `review.md` and `baseline.json` identify exact accepted tree/artifact hashes, owner decision and remaining nonblocking limits. Planned/unbuilt is not reviewed or approved.

## Complete review-surface inventory

54 surfaces are not 54 top-level pages: this includes embedded forms, tabs, dialog families, separate windows, component states and labelled OS handoffs. The shell arrangement is reviewed during prototyping; not every item becomes a navigation tab. Requirement IDs express visible/functional constraints, not proof of Rust/native correctness.

| ID | Surface | Form | Prototype task | Requirements | Required contents and state variants |
| --- | --- | --- | --- | --- | --- |
| UI-001 | Prototype catalogue and workspace shell | Review entry / shared shell | JWD-139 | NFR-006, NFR-021, NFR-022 | Linked screen/scenario index, navigation/status bar, route/back/close rules, synthetic-data marker; unbuilt surfaces labelled planned. |
| UI-002 | Startup and storage recovery | Screen | JWD-140 | FR-042, FR-045, NFR-008 | Starting/ready, interrupted or unsupported migration, unavailable/corrupt storage, recovery guidance and duplicate-launch focus storyboard. |
| UI-003 | First launch and local profile | Screen | JWD-140 | FR-021, FR-024, FR-045 | One profile offline, useful local destination, optional later Jira setup, validation/create failure; no hosted signup or profile picker. |
| UI-004 | Lock and OS verification | Screen / OS proxy | JWD-140 | FR-022, FR-011 | Locked-safe content, verification/cancel/failed/unavailable, enable/disable lock; active timer preserved. |
| UI-005 | Today and Entries | Screen | JWD-141 | FR-024, FR-045, FR-039 | Current day/zone, totals, local/source status, saved entries; empty/populated/filter/no-results/offline/error/long text. |
| UI-006 | Quick Entry and local edit | Inline form / dialog | JWD-141 | FR-004, FR-005, FR-024 | Duration, current date/time/zone, project/task/unassigned, description; validation/saving/failure/success; Save locally never publishes. |
| UI-007 | Saved draft and destination binding | Drawer / selector | JWD-141 | FR-029, FR-025, FR-037 | Unpublished detail, one account/issue destination or unbound, exact connection identity, bind/unbind and review handoff. |
| UI-008 | Local projects and tasks | Screen | JWD-141 | FR-023 | Projects, optional tasks, active/archived/filter/empty/error; usable without a provider. |
| UI-009 | Project/task management | Dialog family | JWD-141 | FR-023 | Create/edit labels, archive/unarchive, appropriate confirmation; existing worklog relationships retained. |
| UI-010 | Local draft removal and Undo | Dialog / feedback | JWD-141 | FR-006, FR-024 | Explicit local removal scope, cancel/failure and bounded undo/recreation; remote records untouched. |
| UI-011 | Main timer and start context | Embedded panel | JWD-142 | FR-011 | Idle/running/paused, local/issue context, one Pause/Resume, Stop and Review, secondary actions on demand. |
| UI-012 | Timer review, switch and discard | Dialog family | JWD-142 | FR-011 | Editable duration/description, local save/failure/cancel, switch after review and explicit discard; sustained typing focus. |
| UI-013 | Compact floating timer | Separate window preview | JWD-142 | FR-012, NFR-021 | STYLE_GUIDE working client-size targets, running/paused/no-session/error, long context and 24+/100+ hours; one Pause/Resume, no developer diagnostics. |
| UI-014 | Detected sleep interval | Dialog | JWD-142 | FR-035 | Explicit include/exclude, pending/resolved/repeated-wake snapshots; absent when no unresolved gap exists. |
| UI-015 | Tray, main close and second launch | OS storyboard / proxy | JWD-142 | FR-034, FR-042 | Show main, close hides to tray, menu states, second launch focuses existing instance; no actual native tray/instance ownership. |
| UI-016 | Quit and unsaved-work decisions | Dialog family | JWD-142 | FR-044, FR-011, FR-017 | Save locally and quit/Pause and quit/Cancel; failed save retains session; dirty-note guard composes with Quit; close-to-tray retains editor. |
| UI-017 | Connections list and detail | Settings screen | JWD-143 | FR-027, FR-028 | Multiple Jira sites/accounts, identity/labels/capabilities, connected/disconnected/unavailable; no pretend future-provider integrations. |
| UI-018 | Jira API-token verification | Form / dialog | JWD-143 | FR-001, FR-027 | Site/email/sample masked token/label, verifying/verified/invalid/timeout, reverify identity and test failure; OAuth later. |
| UI-019 | Disconnect selected account | Dialog | JWD-143 | FR-020, FR-027 | Account identified, retain unpublished/unknown work and other accounts, cancel/error/success; no remote deletion or retarget. |
| UI-020 | Assigned Issues | Screen | JWD-144 | FR-002, FR-027 | Account, load/refresh, text/status filters, sort/density, selection, priority/due/time cues; complete/incomplete/empty/error. |
| UI-021 | Find by key | Inline search / result | JWD-144 | FR-003 | Loading/not-found/error/result, explicit account, keyboard; direct lookup does not redefine assigned membership; result opens inspector actions. |
| UI-022 | Inspector and responsive drawer | Pane / drawer | JWD-144 | FR-003, FR-004, FR-011, FR-029 | Identity/details, Log locally to UI-006 and Start/Switch timer to UI-011/012 with selected issue/account context; narrow drawer, unique active fields and topmost focus/restore. Open in Jira uses an account-specific validated destination and labelled system-browser handoff simulation: invalid/unavailable destination, cancel and launch failure; no real external navigation/network. |
| UI-023 | Issue worklogs and estimates | Inspector panel | JWD-144 | FR-005, FR-038 | On-demand transient history, estimate/spent, last refresh, loading/incomplete/offline/error and maintenance entry points. |
| UI-024 | Issue status transition | Menu / confirmation | JWD-144 | FR-010 | Available/unsupported/empty, separate issue/account approval, cancelled/rejected/unknown; separate from worklog publication. |
| UI-025 | Notes and dirty-change guard | Editor / drawer / dialog | JWD-144 | FR-017 | Scoped local notes, saved/dirty/save-error, Save/Discard/Cancel, late read/same-issue refresh and same key in two accounts. |
| UI-026 | Notes files and linked-file disclosure | Dialog / OS proxy | JWD-144 | FR-017 | Sample import/export picker, format/size/validation/cancel/write errors, dirty overwrite guard, explicit linked path/write-outcome disclosure. |
| UI-027 | Templates and Apply | Drawer / dialogs | JWD-148 | FR-018 | Compact Apply and on-demand create/remove, optional account/issue context, empty/invalid/save/delete errors; Apply prefills only. |
| UI-028 | Recent local/external items | Inline list / palette | JWD-148 | FR-018 | Bounded/deduplicated, local tasks and account-qualified issues, reopen/missing/disconnected/empty; no wrong-account lookup. |
| UI-029 | Command palette | Overlay | JWD-148 | FR-018, NFR-006 | Search/recent/actions, selected/empty/loading/error, shortcut/editor exclusions, nested focus and shared entry/review. |
| UI-030 | Remote edit/delete and Undo | Dialog family | JWD-145 | FR-005, FR-006, FR-026 | Preserve intended start/zone/estimate rules, local staging, deletion/cancel/failure and explicit recreation disclosure. |
| UI-031 | Duplicate worklog | Dialog | JWD-145 | FR-007, FR-029 | Editable source-prefill, valid visible date/time/zone, keep/clear destination, local save only, original untouched. |
| UI-032 | Split staging | Dialog | JWD-145 | FR-008, FR-026 | Two positive parts, unchanged total, original ID/timing semantics, validation/cancel; zero provider mutations. |
| UI-033 | Bulk local creation | Drawer / form | JWD-145 | FR-009, FR-041 | Issues with reviewed date/time/zone/account, per-row validation and local outcomes; no blanket publication approval. |
| UI-034 | Pending changes | Screen | JWD-146 | FR-025, FR-026, FR-037 | New/edit/delete/split, account/source context, ready/conflict/Needs checking/restored-held, empty/error; no full published ledger. |
| UI-035 | Exact-entry publication/retry | Confirmation dialog | JWD-146 | FR-025, FR-041, FR-042 | Exact destination/revision/change/start/zone/estimate effect, stale/changed and claimed/busy; separate entry/retry approval. |
| UI-036 | Split/bulk publication outcomes | Queue detail / review | JWD-146 | FR-008, FR-009, FR-041 | Both split entries approved before ordered send, original retained, partial/failed/unknown; per-entry bulk outcomes, no blind resend. |
| UI-037 | Conflict comparison/resolution | Drawer / review | JWD-146 | FR-030 | Base/local/latest, resolve/revise/discard/cancel, fresh preflight/approval; changes invalidate previous approval. |
| UI-038 | Needs checking reconciliation | Wizard / drawer | JWD-146 | FR-040 | After-send timeout/drop/crash/cancel, read-only candidates, supported identity/manual evidence, link/not-applied/unresolved; no fuzzy match or automatic retry. |
| UI-039 | Result and minimal receipt | Detail / feedback | JWD-146 | FR-037, FR-040 | Confirmed receipt/cleanup, known rejection/conflict/cleanup failure/unknown retention; no fabricated full published-history payload. |
| UI-040 | Summary range and scope | Screen shell | JWD-147 | FR-013, FR-038, FR-039 | Week/month/custom, current anchor/zone/account, KPIs/coverage/last refresh, loading/complete/offline/incomplete; unknown totals separate. |
| UI-041 | Summary List | Tab | JWD-147 | FR-004, FR-005, FR-014, FR-026, FR-039 | Date groups, source/account, filter/no-results, readable local start/zone, combined/local-only totals. Create via UI-006; local row edits via UI-006 and fetched row stages edits via UI-030/Pending. Save/stage, cancel and failure return preserves period, zone, account, filter and source context; unavailable/read-only action reasons. |
| UI-042 | Summary Week | Tab | JWD-147 | FR-013, FR-014 | Monday-Sunday, navigation, project/issue rows/totals, keyboard cells; same date/zone handed to Quick Entry. |
| UI-043 | Summary Projects | Tab | JWD-147 | FR-004, FR-005, FR-014, FR-026, FR-039 | Restrained distribution, local/unassigned/provider identity, detail, empty/partial source labels. Project-detail creation/local editing via UI-006 and fetched-entry staging via UI-030/Pending; save/stage, cancel and failure return preserves selected scope/context and explains unavailable/read-only actions. |
| UI-044 | Independent Heatmap/day detail | Tab / detail | JWD-147 | FR-015 | Independent three-month anchor, hours/distinct-issues, legend/day detail; navigation does not change Summary period. |
| UI-045 | Estimate Report | Tab | JWD-147 | FR-015 | Jira-wide estimate/spent versus selected-period hours, variance/missing/unsupported metadata and offline. |
| UI-046 | CSV scope/save/outcome | Dialog / OS proxy | JWD-147 | FR-016, FR-039 | Selected period and combined/local-only filename/scope, sample picker/cancel/failure/success; no actual filesystem export. |
| UI-047 | Reporting/display preferences | Settings screen | JWD-149 | FR-019 | Timezone/target/weekend, Dark/Light/System/density, invalid/dirty/save-error/restart snapshots; profile calendar shared. |
| UI-048 | Automatic backup settings/status | Settings screen | JWD-149 | FR-031, FR-043 | Daily/Never/frequency, default three successful copies/configurable retention, last success/disabled/error/missed due; manual exports never pruned. |
| UI-049 | Portable backup export | Wizard / OS proxy | JWD-149 | FR-032, FR-043 | Separate password/confirmation, exclusions/recovery limits, sample picker/progress/cancel/error/success; no real encryption or secret storage. |
| UI-050 | Restore preview/recovery | Wizard / OS proxy | JWD-149 | FR-033, FR-031 | Mock choose/unlock/validate/counts/replace, wrong password/corrupt/unsupported/interrupted, recovery copy with Never consent or Cancel; reconnect/held drafts/no resumed timer or sends. |
| UI-051 | Privacy and local erase | Settings / confirmation | JWD-149 | FR-020, NFR-010 | Disconnect versus erasure, owned data/backups/keys versus preserved exports, pending/timer implications, partial cleanup/cancel/error; no provider deletion. |
| UI-052 | About/licenses/help/manual update | Informational settings | JWD-149 | NFR-011, NFR-019, NFR-020 | Version/licenses/privacy/help/recovery/manual update, pending contact/signing honestly labelled; no endorsement, telemetry or auto-updater. |
| UI-053 | Install and upgrade OS handoffs | OS storyboard / proxy | JWD-149 | NFR-002, NFR-008, NFR-011 | Install/uninstall/manual upgrade, Windows trust/OS verification/file pickers and upgrade failure/recovery; simulated, not native acceptance. |
| UI-054 | Shared components/feedback | Review gallery | JWD-139 | NFR-006, NFR-021, NFR-022 | Buttons/fields/tabs/badges/table/dialog/toast/banner; hover/focus/pressed/disabled/loading/errors, non-color meaning, nested overlays/overflow. |

## Shared states and interaction obligations

For every applicable surface, the future manifest records normal, empty/no-results, loading, success, validation, error, offline/incomplete, disabled/busy, unsaved/confirmation and long-content states. Explain genuinely inapplicable states. Exercise hover/focus/pressed, named controls, readable contrast, narrow layout, topmost Tab/Shift+Tab/Escape, trigger restoration and sustained typing; do not require an unnecessary Cartesian product of fixtures.

Account/source context stays visible across lookup, entry, history, reports, notes, templates and publication. Notes Save/Discard/Cancel, current date/zone handoff, source-instant preservation, exact-entry approvals, Needs checking and compact floating layout address RA-020..026. Preserve applicable provider estimate-adjustment mode/value and approved ID/timing rules when reviewing logging/maintenance controls. Do not weaken safety behavior for a cleaner mock-up.

## Cross-flow review journeys

| Existing scenario | Primary review surfaces | Required outcome |
| --- | --- | --- |
| S10 offline first use/lock | UI-002..010 | Useful one-profile local entry/projects without Jira; validation/reopen/lock failures preserve intent |
| S1 optional multiple Jira accounts | UI-017..026 | Independent sample identities and correct account context; failed verification does not replace another identity |
| S2 Save locally then publish | UI-006/007, UI-034..039 | Local save, exact approval, confirmed receipt/cleanup versus retained uncertainty |
| S3 timer review/switch | UI-011..013 | Safe running/paused/review/cancel/failure/success with stable editing focus |
| S4 tray/second launch/sleep/Quit | UI-002/004, UI-013..016 | Labelled native simulations and safe timer/lock/dirty-note decisions |
| S5 maintenance and approvals | UI-023, UI-030..039 | Source time/zone/estimate/ID rules and per-entry approvals, including partial/unknown outcomes |
| S6 Summary/export | UI-040..046, UI-006, UI-030, UI-034 | Shared selected scope, independent Heatmap/Jira-wide report, labelled local-only fallback/CSV; Summary create/local-edit/fetched-entry-stage journeys and save/stage, cancel/failure returns retain period/zone/account/filter/source context |
| S7 personal tools/preferences | UI-025..029, UI-047 | Dirty-note protection, contextual tools, keyboard palette and coherent preference snapshots |
| S8 disconnect/erase | UI-019/034/038/051 | Retain scoped drafts/unknowns and other accounts, explain erasure and no provider deletion |
| S9 unknown-send recovery | UI-034..039, UI-050 | Evidence-directed checks, safe explicit retry review, no guessed match or automatic resend |
| S11 encrypted backup/restore | UI-048..051 | Daily/Never/retention, explicit export, safe recovery-copy/reconnect/held-draft choices |
| S12 visual/accessibility | UI-001..054 | Reference styles, contrast-safe pairings, keyboard/reflow and specifically reviewed compact timer |
| S0 native diagnostics/installation | UI-002/004/052/053 | Explain development/OS boundaries only; native metadata/security/install acceptance remains in implementation/release tasks |

## Separate task set and hard development gate

At the original planning baseline, twelve TODO tasks JWD-139..150 appeared before the first pending product task. They stay in phase 6 to preserve existing phase numbering and avoid an aggregate dependency cycle; this is a distinct prototype deliverable set, not application feature implementation. TASKS.json and the generated roadmap own detailed acceptance/dependencies.

| Task | Prototype increment | Surfaces |
| --- | --- | --- |
| JWD-139 | Build the offline HTML prototype shell and review catalogue | UI-001, UI-054 |
| JWD-140 | Prototype first launch, lock and startup recovery | UI-002, UI-003, UI-004 |
| JWD-141 | Prototype Today, projects and saved local entries | UI-005, UI-006, UI-007, UI-008, UI-009, UI-010 |
| JWD-142 | Prototype timer lifecycle and compact floating window | UI-011, UI-012, UI-013, UI-014, UI-015, UI-016 |
| JWD-143 | Prototype multiple Jira connections and disconnect | UI-017, UI-018, UI-019 |
| JWD-144 | Prototype Issues, inspector and protected notes | UI-020, UI-021, UI-022, UI-023, UI-024, UI-025, UI-026 |
| JWD-145 | Prototype edit, duplicate, split and bulk staging | UI-030, UI-031, UI-032, UI-033 |
| JWD-146 | Prototype Pending, exact approvals and recovery | UI-034, UI-035, UI-036, UI-037, UI-038, UI-039 |
| JWD-147 | Prototype all Summary views and CSV scopes | UI-040, UI-041, UI-042, UI-043, UI-044, UI-045, UI-046 |
| JWD-148 | Prototype templates, recents and command palette | UI-027, UI-028, UI-029 |
| JWD-149 | Prototype settings, backups, privacy and OS handoffs | UI-047, UI-048, UI-049, UI-050, UI-051, UI-052, UI-053 |
| JWD-150 | Review and obtain owner approval of the HTML design baseline | Complete inventory and cross-flow approval |

All 43 pre-existing TODO tasks, including JWD-132..138 and later work, gain JWD-150 as a prerequisite. Their statuses/prior dependencies/acceptance remain; all 95 DONE task objects remain identical. Prototype tasks depend only on accepted DONE foundations or prior prototype tasks, never on blocked implementation. No existing development task becomes eligible while approval is pending. Prototype authoring and ordinary quality/security verification continue under the existing one-task workflow.

JWD-150 requires independent browser/coverage review and explicit owner approval of the exact artifact revision. Silence, elapsed time, successful checks, merging HTML files or approving this planning request is insufficient. Resolve every blocking choice before completion. After accepted integration, development resumes in normal dependency order using approved screen/state references; proposed deviations need explicit review. Prototype approval does not satisfy native/provider/storage/security/performance/release gates.

## Decisions to settle in prototype review

- Final shell/navigation and drawers versus pages, keeping the reference style and avoiding a separate route for every inventory item.
- Compact floating composition and working dimensions reviewed in logical-content frames; JWD-137 retains actual native sizing/scaling acceptance.
- Palette shortcut: JWD-042 specifies slash while G16 text specifies Ctrl+K. JWD-148 records the owner's choice and aligns the design contract rather than silently introducing both.
- OS/file/installer handoff copy and release contact/signing values stay honestly pending until decided; the prototype grants no provider, cryptographic or platform approval.

## Functional coverage index

All 44 active MVP FRs are represented below. FR-036 remains retired. Technical NFR enforcement remains with existing implementation/test tasks; the prototype expresses visible constraints only.

| Requirement | Review surfaces |
| --- | --- |
| FR-001 | UI-018 |
| FR-002 | UI-020, UI-053 |
| FR-003 | UI-021, UI-022 |
| FR-004 | UI-006, UI-022, UI-041, UI-043 |
| FR-005 | UI-006, UI-023, UI-030, UI-041, UI-043 |
| FR-006 | UI-001, UI-010, UI-029, UI-030, UI-054 |
| FR-007 | UI-031 |
| FR-008 | UI-002, UI-032, UI-036, UI-053 |
| FR-009 | UI-033, UI-036 |
| FR-010 | UI-024, UI-051 |
| FR-011 | UI-004, UI-011, UI-012, UI-016, UI-022, UI-052, UI-053 |
| FR-012 | UI-013 |
| FR-013 | UI-040, UI-042 |
| FR-014 | UI-041, UI-042, UI-043 |
| FR-015 | UI-044, UI-045 |
| FR-016 | UI-046 |
| FR-017 | UI-016, UI-025, UI-026 |
| FR-018 | UI-027, UI-028, UI-029 |
| FR-019 | UI-047, UI-052 |
| FR-020 | UI-019, UI-051, UI-052 |
| FR-021 | UI-001, UI-003, UI-013, UI-054 |
| FR-022 | UI-001, UI-004, UI-054 |
| FR-023 | UI-008, UI-009 |
| FR-024 | UI-003, UI-005, UI-006, UI-010 |
| FR-025 | UI-007, UI-034, UI-035 |
| FR-026 | UI-030, UI-032, UI-034, UI-041, UI-043 |
| FR-027 | UI-017, UI-018, UI-019, UI-020 |
| FR-028 | UI-017 |
| FR-029 | UI-007, UI-022, UI-031 |
| FR-030 | UI-037 |
| FR-031 | UI-048, UI-050 |
| FR-032 | UI-049 |
| FR-033 | UI-050 |
| FR-034 | UI-015 |
| FR-035 | UI-014 |
| FR-037 | UI-007, UI-034, UI-039 |
| FR-038 | UI-023, UI-040 |
| FR-039 | UI-005, UI-040, UI-041, UI-043, UI-046 |
| FR-040 | UI-038, UI-039 |
| FR-041 | UI-033, UI-035, UI-036 |
| FR-042 | UI-002, UI-015, UI-035 |
| FR-043 | UI-048, UI-049 |
| FR-044 | UI-016 |
| FR-045 | UI-002, UI-003, UI-005 |

[DESIGN.md](DESIGN.md) owns the implementation handoff and [TEST_STRATEGY.md](TEST_STRATEGY.md) separates HTML review from native acceptance. See [current state](CURRENT_STATE.md), [decisions](DECISIONS.md) and [change inventory](REPLANNING_CHANGES.md) for the planning boundary.


## Whole-workspace review correction

JWD-150 now includes the owner's rejection of revision 1.0's website-like framing. Revision 1.1 must demonstrate the reference's full-window working structure in default application mode; the catalogue and scenario controls are optional review tools. Compare Today, Issues/Inspector, Summary and Settings in equal-sized windows and both themes, then exercise linked routes and focus restoration. Existing DONE statuses remain historical. The exact artifact requires fresh approval before development resumes.


## Windows desktop baseline 2.0 (2026-12-30)

The owner required a full desktop reassessment after the 1.1 proposal. [Desktop UX reassessment](DESKTOP_UX_REDESIGN.md) is the current structure/inventory contract: six workspaces, owned dialogs, Windows menus/commands, keyboard navigation, window/tray previews and 55 review surfaces including UI-055 keyboard help. Revision 2.0 uses Windows Segoe typography with the reference semantic palette and compact components. Earlier top-link / Quick Entry-left compositions are superseded proposals; completed task statuses and evidence are retained. JWD-150 remains IN_PROGRESS pending exact-artifact approval.
