# Prototype review ledger

Artifact revision: 1.0, complete JWD-139..149 Windows HTML prototype (all 54 surfaces UI-001..054). Final design approval: pending explicit owner sign-off under JWD-150.

## Owner feedback

2026-12-29: owner selected Keep this layout and proceed after reviewing the recommended compact top navigation/status bar with Quick Entry/saved work primary and timer/shortcuts secondary. This confirms the shell arrangement and permits styling. It does not approve future screens or the whole design.

UI-001..019 and UI-054 have low-fidelity evidence and styled draft states. coverage.json maps all 54 surfaces; UI-020..053 stay planned. UI-054 feedback selector covers normal, empty, loading, success, validation, error, offline, incomplete, unsaved and Needs checking. OS/credential/provider-specific states are inapplicable to this shell and remain owned by later workflow tasks.

## Proposed accessible pairings

Reference canvas, panel, main/secondary text and primary blue are retained. Dark primary uses ink instead of failing white text; metadata uses secondary text and control boundaries use stronger neutral tones. These prototype proposals do not implement JWD-136 in the product.

| Role | Foreground / background | Contrast |
| --- | --- | --- |
| dark body | #e6ebf4 / #111722 | 15.01:1 |
| dark secondary | #a3afc2 / #111722 | 8.10:1 |
| dark primary | #071323 / #4c8dff | 5.82:1 |
| dark control | #63748e / #111722 | 3.78:1 |
| light body | #141a26 / #ffffff | 17.42:1 |
| light secondary | #4a5568 / #ffffff | 7.53:1 |
| light primary | #ffffff / #2563eb | 5.17:1 |
| light control | #738198 / #ffffff | 3.95:1 |

Ratios use WCAG sRGB luminance on opaque reference backgrounds. Disabled controls are exempt and explicitly unavailable. Final composed-state contrast/native scaling needs its later acceptance evidence.

## Review findings and decisions

- Fresh independent review accepted the grayscale shell/component arrangement for owner review only, inspecting all six wireframe captures. No material structural issue found.
- Impeccable detector reported small metadata and compact type-hierarchy warnings, not a clean PASS. The pinned STYLE_GUIDE mandates 13px body and compact metadata/headings; status text has been raised to 12px. Final readability remains reviewable.
- Slash versus Ctrl+K remains an explicit JWD-148 owner decision.
- Floating composition is reviewed under JWD-142 in logical browser frames; native sizing/scaling remains with JWD-137 and later native acceptance.
- Final baseline artifact hashes and complete owner approval are created only under JWD-150.

## Styled review follow-up

Independent review of all twelve styled captures found selected Light catalogue/navigation text below normal-text contrast: primary #2563eb on the 14-percent blue selection wash is approximately 4.25:1. The opaque-background table above does not cover this composed state. Correct the selected-text semantic role and reverify the composed states before JWD-139 is DONE. No complete styled-review PASS is claimed.

## JWD-139 contrast resolution - 2026-12-30

The selected Light text role is now #1d4ed8; the reference blue and selection wash are retained. Actual browser-composited ratio is5.498735:1, above4.5:1. All ten feedback fixtures and the theme/density/size/keyboard/navigation matrix passed with zero HTTP requests/runtime errors. Independent re-review inspected six regenerated Light captures and marked the selected-text finding resolved, with no visual regression. This supersedes the open finding above, not final JWD-150 design approval.

## JWD-140 wireframe review - 2026-12-30

UI-002/003/004 supply21 explicitly named startup/profile/OS-lock scenarios. They remain grayscale pending owner flow feedback. Proposed sequence: create one local workspace with optional first project, use local work immediately, manage Jira later; recover storage without automatic replacement; verify Windows before unlocking or changing app lock. Locked content stays hidden, active timer retained. Pre-workspace navigation is hidden. Scenario selector and catalogue are review tools outside the app. No actual storage or OS verification occurs.

Owner confirmed JWD-140 flow on2026-12-30: Keep this flow and proceed. Styling inherits the reference system. Enable/disable lock outcomes now state resulting or unchanged preference explicitly; cancellation/failure does not silently change lock settings or close an already-open workspace. Final design approval remains pending.

JWD-140 styled review: initial21 wireframe scenarios expanded to30, including8 intent-specific lock-setting outcomes and neutral return-to-open-workspace. Owner flow confirmation preceded styling. Independent review resolved preference/body/chrome contradictions; minor copy/traceability labels reconciled. Real browser30-state verification and final repository checks are recorded in JWD-140 evidence. Full bun quality gate passed; native/design acceptance remains separate.

## JWD-141 flow feedback - 2026-12-30

Owner selected Keep this local-work flow and proceed after the six wireframes: Quick Entry beside saved work (stacking narrow), focused destination/project/removal dialogs, templates/publication secondary. Styling follows this layout. Normal/year-boundary/repeated-hour/edit-start data and all totals are precomputed; no business clock/conversion/aggregation engine is introduced. Typed presentation drafts remain ephemeral through navigation/failures. No final design approval.

JWD-141 styled review: all 59 scenarios passed actual Edge narrow overflow/unique-ID checks, with 36 normal captures across both themes and three sizes. Expanded journeys verified all three selected-row Details/Edit/Remove paths and exact trigger restoration, Planning/Design task prefills, second repeated-hour UTC-05:00, bound destination close/cancel, removed/failed/expired Undo persistence, explicit restoration, project filtering and task edit/archive/unarchive. Fresh independent review findings were corrected, including selected Personal/Website archive/unarchive prepared results; final focused verdict PASS. UI detector retains the two known compact-reference metadata/type-hierarchy warnings, not a clean PASS. Full Bun quality gate and applicable source/secret/project checks passed; evidence is in JWD-141. No native or complete-design approval.

## JWD-142 flow and styled review - 2026-12-30

Owner confirmed the six wireframes before styling: Keep this timer flow and proceed. Compact 320x96/280x88 floating composition, main review before save/switch/discard, sleep include/exclude, close-to-tray retention and dirty-note guard before three timer Quit choices are confirmed for styled review. Actual Edge47-state matrix and end-to-end journeys passed; 36 normal captures at three sizes in both themes reset each surface to the original sample, plus12 floating variants. Independent findings in shared fresh-session values, failure state, idle lifecycle, note guard and purpose-aware saving were corrected; focused final review PASS. Sleep include/exclude show prepared65m/45m once-only consequences. Full Bun and final repository/security checks passed. Detector retains two compact-reference typography warnings, not a clean PASS. No native, runtime clock or complete-design approval.

## JWD-143 flow and styled review - 2026-12-30

Owner confirmed three wireframes before styling: Keep this connections flow and proceed. Actual Edge36-state verification and18 styled captures across both themes/three sizes (Reset per surface) passed. Journeys verified selected identity, retained labels through errors, fixed credential placeholder, isolated identity outcomes, adding from empty or disconnected states, selected disconnect/reconnect and exact trigger restoration. Review findings in add/duplicate result membership/status were corrected with prepared transition snapshots; final focused independent review PASS. Full Bun and applicable repository checks passed; detector retains two known compact-reference typography warnings. Capabilities and credential removal remain simulated; no native/provider/security or complete-design approval.

## JWD-144..149 completion and owner decisions - 2026-12-30

- **Owner shortcut decision (`JWD-148`, 2026-12-30):** Owner selected **`Ctrl+K`** as the single approved Command Palette shortcut (resolving the `/` vs `Ctrl+K` discrepancy). `Ctrl+K` is disabled whenever focus is inside an `input`, `textarea`, `select`, or open modal `dialog`; `/` does not open the palette.
- **Owner workflow direction (2026-12-30):** Owner directed completing `JWD-144`..`JWD-149` directly as styled clickable drafts and stopping at `JWD-150` for explicit final approval of the complete HTML design baseline.
- **Verification (2026-12-30):** Headless Microsoft Edge verified all **54** review surfaces (`0` unbuilt/planned surfaces remaining) and **195** scenarios across `UI-020`..`UI-053` directly from `file://` with `0` HTTP requests, `0` console/page errors, `0` duplicate DOM IDs, and `0` horizontal page/dialog overflow at `720x540` (plus `1440x900` styled captures in Dark and Light). Confirmed `/` does not open `UI-029` and `Ctrl+K` opens `UI-029`.
- **JWD-150 approval gate:** `baseline.json` records exact SHA-256 hashes of all prototype files and the `S1`..`S12` journey coverage manifest with `approvalStatus: "pending_owner_approval"`. Explicit owner approval of this exact artifact is required before `JWD-150` can be marked `DONE`.


## 2026-12-30: reference structure correction (JWD-150, revision 1.1)

The owner rejected the overall tool feel of revision 1.0. Earlier workflow feedback remains historical; it did not approve the finished visual composition. Completed JWD-139..149 task statuses are unchanged. JWD-150 remains IN_PROGRESS pending review of the corrected artifact.

Root cause: palette/type adoption and individual scenario coverage were treated as sufficient visual parity. The permanent 258px catalogue, review headings, scenario panel and rounded inset workspace consumed the real application viewport. Several screens were composed as isolated forms/cards instead of the reference's toolbar/list/inspector working surface. The default shell still showed placeholder blocks despite finished workflows. Wide/narrow decisions used browser width while the review wrapper removed hundreds of pixels. The review harness became the apparent product.

Reference authority: canonical Jira Time Tracker React `components/layout/Navbar.tsx`, `WorkspaceChrome.tsx`, `styles/workspace.css`, `components/issues/IssueInspector.tsx` and Summary compositions; never the frozen standalone HTML.

Corrections: Today opens by default; UI-001 renders the working Today composition. A full-window workspace uses a 48px top bar and a compact 30px status/review bar (26px reference adapted for accessible review controls), internal content scrolling and persistent global actions. Catalogue/scenario metadata is opt-in via Review screens. Quick Entry occupies a compact left pane and saved rows use the remaining width. Issues has compact account/filter controls, aligned issue/status/due/logged rows and a 320px inspector from 1100px; smaller windows retain a focus-managed overlay. Summary combines a flat metric strip and dated worklog rows. Settings uses section navigation, including from Connections. Global search returns to the invoking route and control on cancellation. Themes, fonts, local/provider distinction, protected notes and publication confirmations remain intact.

Future acceptance must compare full application viewports with the reference at equal sizes, not merely swatches or individual components. Review-mode captures are supplementary. New local/Pending/backup flows adapt the same structure without copying browser business logic.

This revision is a proposed prototype only. No runtime/native or diagram implementation status advances, and no previous approval applies to its changed composition.



## Windows desktop baseline 2.0 (2026-12-30)

The owner required a full desktop reassessment after the 1.1 proposal. [Desktop UX reassessment](../../docs/DESKTOP_UX_REDESIGN.md) is the current structure/inventory contract: six workspaces, owned dialogs, Windows menus/commands, keyboard navigation, window/tray previews and 55 review surfaces including UI-055 keyboard help. Revision 2.0 uses Windows Segoe typography with the reference semantic palette and compact components. Earlier top-link / Quick Entry-left compositions are superseded proposals; completed task statuses and evidence are retained. JWD-150 remains IN_PROGRESS pending exact-artifact approval.

### Summary UI reference parity update (2026-12-30)

Aligned `UI-040`..`UI-046` with canonical `jira-time-tracker` (`SummaryPage.tsx`, `SummaryViews.tsx`, `summary.css`) inside the Windows desktop shell: single command row (period preset chips, `< >` date stepper, view tabs, inline account scope, `Export CSV`, `Refresh`), 4-column KPI strip (`This Week total`, `Average / logged day`, `Top issue`, `Target completion` + explicit `Needs checking` exclusion line), Monday–Sunday `week-table` with daily target progress bars and Day Details dialog, date-grouped 2-row List entries, expandable Projects allocation drilldown, 3-month side-by-side Heatmap calendar grid with 8-level legend, and filterable Estimate Report table contrasting Period hours against Jira-wide Estimate/Logged/Remaining/Variance. Verified all 28 Summary scenarios in headless Edge (`0` errors, `0` HTTP requests, `0` duplicate IDs, `0` overflow at `720x540`).

### Other screens reference parity update (2026-12-30)

Aligned remaining prototype screens with canonical `jira-time-tracker` (`IssuesPage.tsx`, `FilterBar.tsx`, `IssueInspector.tsx`, `TemplatesDrawer.tsx`, `SplitWorklogModal.tsx`, `CommandPalette.tsx`):
- **Issues & Inspector (`UI-020`, `UI-022`):** Added status filter chips with live counts (`All`, `In Progress`, `To Do`, `Done`), `Bulk log` / `Find by key` / `Refresh` toolbar actions, sort direction toggle, status category dots, and rich `IssueInspector` with identity header, Details KV, inline Quick Log (local draft), and Recent Worklogs list.
- **Templates (`UI-027`):** On-demand `+ New template` toggle keeping `.wl-entry` template cards compact and unobstructed during Apply.
- **Split Worklog (`UI-032`):** Added live `.split-sum` total validation indicator (`1h + 30m = 1h 30m ✓` / mismatch error bar).
- **Command Palette (`UI-029`):** Added `Esc` badge, grouped sections, `ArrowUp`/`ArrowDown` keyboard highlight, and direct issue-key lookup (`EX-99`).
Verified all 55 surfaces / 371 scenarios at `720x540` in headless Edge (`0` errors, `0` HTTP requests, `0` duplicate IDs, `0` overflow).

### Button, icon and TimerChip redesign (2026-12-30)

- **Inline SVG icon kit (`workflow-kit.js`):** Added 30 crisp Lucide-style inline SVG icons (`14px`, `stroke-width: 1.8`, zero external/CDN assets) across sidebar navigation, command bar, status bar, Issues/Inspector, Summary, Templates, and Timer controls.
- **Redesigned button system (`prototype.css`):** Unified `inline-flex` icon+label alignment, subtle neutral borders, smooth hover/active states, and semantic variants (`primary`, `btn-ghost`, `btn-danger`, `btn-icon`, circular `tc-pause`).
- **Canonical `jira-time-tracker` TimerChip & FloatingTimer (`timer.js`, `desktop.js`):** Added a live-ticking `TimerChip` pill in the command bar with circular Play/Pause toggle, issue key badge, live `HH:MM:SS` readout, `Pop out` (PiP) icon button, and red `Stop` icon button; upgraded `UI-011` and `UI-013` to match `TimerChip.tsx` / `timer.css`. Verified all 55 surfaces / 371 scenarios in headless Edge (`0` errors, `0` HTTP requests, `0` duplicate IDs, `0` overflow at `720x540`).

### UI QA polish round (2026-12-30)

Completed an 18-screen visual + DOM geometry QA tour (`output/playwright/qa-tour/qa-findings.json`) and resolved all 21 findings (`0` remaining):
- **Select chevron spacing:** Added local CSP-safe `assets/chevron-down.svg` (`img-src 'self'`) with `appearance: none`, `right 10px center` alignment, and `30px` right padding across all `<select>` controls.
- **Left alignment for row/card/menu/palette controls:** Explicitly left-aligned `.issue-open`, `.palette-item`, `.nav-secondary button`, `.proj-row`, and `.desktop-menu button`.
- **Icon centering:** Unified `28px` `.btn-icon` centering, `24px` circular `.bar-timer-chip .btn-icon` capsule alignment, optical `+1px` horizontal centering for `play` inside `.tc-pause`, and centered caption buttons.
- **Inspector & owned dialogs:** Added balanced padding to `.inspector-panel`, hid duplicate inner `h2` headings inside `.desktop-owned-dialog`, and prevented `dialog.close('reset')` from firing origin-redirect `onClose` handlers.
Re-verified all 55 surfaces / 371 scenarios at `720x540` (`0` errors, `0` HTTP requests, `0` duplicate IDs, `0` overflow).

### Phased component-by-component review & polish (Phases 1–9, 2026-12-30 / 2026-12-31)

Completed the 9-phase screen-wise component audit and owner-approved polish pass across all 55 surfaces (`UI-001`..`UI-055`):
- **Phase 1 (Approved):** Title bar app icon & Maximize/Restore icon toggle, menu bar dividers + `Projects` (`Ctrl+5`) / `Settings` (`Ctrl+,`) + `Review screens` in `Help`, icon-only sidebar toggle, short desktop titles, smart `+ New entry`, Pending count badge (`5`), Fluent sidebar `Settings` footer, status dot + active theme label, and grouped `<kbd>` keycap help (`UI-055`).
- **Phase 2 (Approved):** Compact Today header, bordered `.wl-entry` saved cards with inline `▶` Play / `Bind Jira` / `Edit` / `.btn-danger` `Remove`, `15m/30m/1h/2h` Quick Entry presets, `×` dialog close buttons, and `UI-007`/`UI-010` polish.
- **Phase 3 (Approved):** Live counts on `Active`/`Archived` chips, collapsible Local Project cards, quick `+ Log` alongside `▶` Start timer, and `UI-009` icons/placeholders/linked-worklogs note.
- **Phase 4 (Approved):** Owned-dialog `UI-011` Main Timer with direct `Switch` & `Discard`, `-5m/+5m/+15m` rounding chips in `UI-012`, `Return to main` icon in `UI-013`, vertical Windows Tray menu card in `UI-015`, and `.btn-danger` discard in `UI-016`.
- **Phase 5 (Approved):** Compact `Sort + Desc/Asc`, 2-button (`+` Log & `▶` Play) issue row actions, Inspector top-right `×` close + `15m/30m/1h` Quick log chips, bordered `UI-023` worklog cards, and cleaned `UI-025` Notes actions + `.btn-danger` dirty guard.
- **Phase 6 (Approved):** Maintenance icons across `UI-030`..`UI-032`, live-recalculating `.split-sum` bar in `UI-032`, and owned-dialog card-based Bulk Local Creation (`UI-033`).
- **Phase 7 (Approved):** Status filter chips & color-coded status pills on bordered Pending cards (`UI-034`), 3-column Base/Local/Latest Conflict Comparison (`UI-037`), and icons across `UI-035`..`UI-039`.
- **Phase 8 (Approved):** Sortable Estimate Report (`UI-045`) column headers (`▲/▼/↕`), Projects drilldown & CSV icons, and 1-click `Today` stepper shortcut when viewing `Last Week`.
- **Phase 9 (Pending final sign-off):** Cleaned owned Templates/Recents dialogs, bordered Connections cards with status pills & `.btn-danger` Disconnect, Settings/Backup/Erase icons, and centered branded desktop gate cards for Startup/First Launch/App Lock (`UI-002`..`UI-004`).

## Explicit Owner Approval — JWD-150 (2026-12-31)

- **Owner decision:** Explicitly approved **Revision 2.0** (`prototypes/windows/index.html`, all 55 surfaces `UI-001`..`UI-055`, Phases 1–9 complete, reviewed `treeSha256: ffb60b3fba123e030f6bd0331f8baacdc7b8b5ae760995d3c048ac3e71f482ca`) as the canonical Windows HTML design baseline under **`JWD-150`** on `2026-12-31`.
- **Shortcuts & navigation contract:** `Ctrl+K` is the single approved Command Palette shortcut (`/` excluded); desktop accelerators (`Ctrl+N`, `Ctrl+1..5`, `Ctrl+,`, `F6`, `F1`, `Alt+F/V/T/H`, `Shift+F10`, `Escape`) are approved. `JWD-042` is aligned to `Ctrl+K`.
- **Implementation delta & boundaries:** Existing TODO tasks (`JWD-132`..`JWD-138`, `JWD-042`..`JWD-051`, `JWD-070`..`JWD-072`, `JWD-112`, `JWD-122`, `JWD-125`) consume this approved baseline; no DONE task was reopened and no product code was modified. Native WebView2/DPI/provider/crypto/release acceptance remains with those product tasks.
