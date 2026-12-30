# Worklog Studio style guide

Purpose: define the visual contract for new UI and incremental restyling of existing screens.
Update when: an owner-approved visual decision or an implementation task changes tokens, components, screen adaptations or verified evidence.

## Authority and limits

Owner direction, 2026-12-28: use Jira Time Tracker as the wireframe for reusable screens and preserve its colors, typography and component treatments. Worklog Studio may change navigation/content to support local work, multiple connections and explicit publication. It is not a pixel-for-pixel clone. This guide is the canonical visual contract under NFR-021; [DESIGN.md](DESIGN.md) explains adoption and screen ownership.

Source of truth inspected: canonical React `src/` in `ru5iru/jira-time-tracker`, commit `bc99b2b13779082dd39c276c3737d266677c5f9d`. The frozen standalone HTML is excluded. Resolve original styling in load order: `src/index.css` semantic HSL channels; then globals/page styles; finally `src/styles/workspace.css` semantic aliases and component overrides, as imported by `src/main.tsx`. The older hex declarations in globals.css are overridden and must not be copied as the effective palette. See the [pinned reference source](https://github.com/ru5iru/jira-time-tracker/tree/bc99b2b13779082dd39c276c3737d266677c5f9d/src).

At the 2026-12-29 inspection (`7bcdf16`), JWD-126..131 are DONE and all 28 reference HSL values match; shared controls, bundled fonts/icons and native captures show adoption. This establishes the source style baseline, not complete interaction/accessibility acceptance. The follow-up findings and evidence limits are in [REPOSITORY_ANALYSIS.md](REPOSITORY_ANALYSIS.md); JWD-132..138 correct them without reopening DONE tasks. Original screens remain design references, never a runtime dependency.

## Color tokens

The source HSL values are authoritative; these hex values are rounded sRGB equivalents for review. Implement semantic CSS custom properties rather than embedding per-component literals. The table records reference values, not permission to use every pair for text. White on the dark primary measures about 3.2:1 and light hint on card about 3.69:1; JWD-136 must supply accessible semantic pairings. Preserve the coordinated palette while documenting any role-specific adjustment; do not mandate white primary text when it fails contrast.

| Role / reference token | Dark | Light |
| --- | --- | --- |
| Canvas (`background`) | `#0b0f17` | `#f3f5f9` |
| Main text (`foreground`) | `#e6ebf4` | `#141a26` |
| Panel/overlay (`card`) | `#111722` | `#ffffff` |
| Secondary surface (`secondary`) | `#171e2b` | `#f6f8fb` |
| Raised/pressed surface (`surface-3`) | `#1e2735` | `#eceff5` |
| Hover (`hover`) | `#1a2230` | `#f0f3f9` |
| Dividers (`border`) | `#232d3d` | `#dfe4ec` |
| Control outline (`border-strong`) | `#31405a` | `#c5cddb` |
| Secondary text (`muted-foreground`) | `#a3afc2` | `#4a5568` |
| Metadata (`hint`) | `#6f7d93` | `#7a8699` |
| Primary action/selection (`primary`) | `#4c8dff` | `#2563eb` |
| Success (`success`) | `#3fb97c` | `#15874f` |
| Attention (`warning`) | `#e5a63a` | `#b26a00` |
| Destructive/error (`destructive`) | `#ef5b5b` | `#c93434` |

Derive accent/selected, success, attention and error washes at 14% opacity; accent borders at 45%. Use the primary token for links, selected tabs and timer emphasis. Use the corresponding foreground/surface tokens for text and backgrounds. Theme changes apply to main, dialogs, inspector and floating window together; `color-scheme` and native form controls follow the chosen theme. Support explicit Dark/Light and a system-following choice. JWD-126 implements application/window theme rendering; JWD-043 owns durable preference storage and restart behavior.

States must also have text/icons: green does not imply remote publication, and local save says Saved locally. Needs checking uses an attention treatment and explicit unresolved text, never a success badge or ordinary automatic Retry. Local-only/unpublished, confirmed, known rejected, conflict, unknown and incomplete history remain distinguishable. Preserve source/range/account labels.

## Type, geometry and icons

| Element | Target |
| --- | --- |
| Body / controls | IBM Plex Sans, 400/500/600; default 13px / 1.45 |
| Keys, durations, figures | JetBrains Mono with tabular numbers; usually 11-12px; large KPI 20px / 1.2 at 600 |
| Labels / metadata | 11-12px, normally 11.5px; secondary/hint tokens, readable contrast |
| Section / dialog headings | About 15px at 600; larger headings only where the screen needs hierarchy |
| Spacing | 4, 8, 12, 16, 24px; shared variables rather than unrelated values |
| Corners | 4px small/key/cell, 6px control, 10px panel/dialog; pills only for chips/counts |
| Borders / shadows | 1px semantic dividers; flat ordinary panels; overlay shadow only for elevated UI |
| Desktop controls | Compact 28px baseline; icon control 28px with a 16px icon; 26/32px contextual variants |
| Motion | Purposeful short state transitions; honor reduced motion; no decorative loading choreography |

Bundle fonts and Lucide-family outline icons locally, with a consistent stroke/size vocabulary (usually 14-16px, larger only when purposeful). Reuse existing IBM Plex Sans; JWD-126 reviews/pins JetBrains Mono and migrates IBM Plex Mono usages; JWD-127 reviews/pins a suitable Lucide package or licensed bundled subset. Record exact versions, licenses, notices, lockfile and security checks in those tasks. This document adds no package, remote font stylesheet or icon CDN. Do not copy the reference's Google Fonts transport. Do not substitute platform emoji for action icons.

Compact measurements are the desktop baseline, not a reason to truncate text or reduce accessible targets. Provide a roomier density where needed; touch targets are at least 44px on later mobile. Preserve visible focus, meaningful contrast and high-DPI scaling. Accessibility corrections may adapt the source's spacing/colors with a documented rationale; do not perpetuate a reference defect merely to match pixels.

## Component contract

| Component | Reference treatment and required states |
| --- | --- |
| Button | Neutral secondary-surface/outlined default, blue primary with a contrast-verified foreground, quiet ghost/icon, red destructive. Same geometry across screens; explicit hover/focus/pressed/disabled/loading. Destructive styling is reserved for destructive actions. |
| Field / select / textarea | Canvas background, strong border, 6px corner, consistent label/help/error; blue focus border with soft ring. Textareas grow; validation text is adjacent and announced. |
| Tabs / segmented filters | Connected or aligned compact controls; selected uses soft blue fill/blue text or blue indicator. Counts use restrained monospace badges. |
| List / table / key badge | Aligned compact rows, quiet horizontal dividers, row hover and selected state, right-aligned durations, small outlined key badges. Offer usable density; no diagnostic IDs as primary product copy. |
| Panel / settings section | Surface background, 1px border, 10px corner, 14-16px heading area and 12-16px internal spacing; avoid wrapping every field in another card. |
| Inspector / drawer | Roughly 320px desktop inspector, semantic section dividers, identity/status, details, quick entry and worklogs. When space is insufficient, use an accessible reachable drawer rather than silently hiding details. |
| Dialog | Surface, 10px corner, bounded scrollable body, clear header/close and separated action footer; normally up to about 520px wide. Topmost overlay owns Escape, traps focus and restores the trigger. |
| Toast / banner / tooltip | Semantic status tone plus text/icon; app-managed destructive confirmation; transient feedback does not block normal input. Keep focusable recovery actions reachable. |
| Progress / loading / empty | Thin meaningful progress bars, matching row skeletons, honest zero/empty states and labelled incomplete/error coverage. Never invent worklogs or totals for visual richness. |
| Summary / charts | Compact KPI strip, period controls, outlined week grid and day groups, understated project bars and source-derived heatmap levels/legend. Rust supplies totals/ranges; styling never recomputes business values. |
| Timer | Blue-accented tabular elapsed value, compact shared controls and clear paused/review states; main/floating views consume one Rust session and the same theme tokens. Native tray menus follow OS conventions. |

Reusable components must accept presentation props and typed callbacks; they must not grow provider HTTP, credential storage, SQL, arbitrary file access, timer arithmetic or business validation. New screens use these same primitives. Any rendering test gallery contains synthetic data and is development/test-only.

## Screen wireframes and adaptations

[DESIGN.md](DESIGN.md) maps source screens to Studio tasks. Preserve useful structure: navigation/toolbars, filtering/sorting/density, issue rows and inspector, shared entry/review dialogs, Summary tabs and controls, settings sections and floating timer. Adapt content and route organization to the local-first workflows; a global single Jira account is never assumed.

Desktop shell reference: 48px navigation, flexible content and 26px status bar, with bounded scrolling and a right inspector when space permits. The former 228px diagnostic sidebar and white inset sheet are historical, superseded by the implemented compact workspace shell. Keep developer diagnostics separate from daily-use routes. New local project/task, connection chooser, Pending changes, recovery/conflict and backup screens use the same palette/primitives even when the reference has no equivalent screen. Worklog Studio keeps its own name and provisional mark; final branding remains JWD-049.

## Acceptance and maintenance

JWD-131 establishes reference/Studio comparisons for the implemented surfaces; each later UI task extends them, with JWD-037/JWD-045/JWD-050 consolidating the full Windows flow. Use deterministic synthetic data and record exact reference/candidate commits, theme, viewport and scale. Compare layout/components and computed token/font values, not only full-page pixel diffs of different products. Changes to intended goldens need review; never auto-bless a mismatch.

Check both themes at 1440x900, the current default 1120x760 and minimum native client size 720x540; exercise 100%, 125%, 150% and 200% Windows display scaling, keyboard, reduced motion, overflow and main/floating theme propagation. Reconfirm configured window limits when implementing. Browser-only 390px previews may inform later mobile adaptation but prove no native mobile acceptance. Verify real WebView2 focus/resize/window behavior using an exact-candidate built artifact as required by the native workflow.

Cover default, hover, focus, selected, disabled, loading, empty, error, validation, conflict, Needs checking and partial/offline coverage. Verify named controls, topmost focus containment/restoration, contrast and readable truncation/detail access. Use the reference appearance as the baseline while preserving every local-save/publish/connection/timer safety invariant. Existing DONE tasks remain accepted history; this new visual requirement is completed only by the new tasks and later UI acceptance evidence.

## Follow-up interaction and compact timer contract (2026-12-29)

These are planned corrections owned by JWD-132..138, not implementation acceptance. Preserve the reference identity and use accessible adaptations where exact copying retains a defect.

- Modal focus initialization/restoration follows open/close lifetime, not controlled-field or callback-identity changes. Ordinary typing, caret editing, async validation and timer events retain focus/selection. Hidden/disabled background controls do not enter the topmost modal tab sequence.
- Issue rows support keyboard selection; the responsive inspector drawer uses shared topmost focus/Escape/restoration. Every icon action has a meaningful name, including template Delete. Do not duplicate active inspector/editor IDs.
- Dirty notes require Save/Discard/Cancel before context replacement; failure or Cancel retains text and the original profile/connection/issue. Routine metadata refresh never clears an editor.
- Date/time defaults come from the native clock/validated timezone. Summary-to-entry handoff carries its zone explicitly. Edit/split/conflict revision preserves intended source instants; duplicate/bulk forms expose a valid reviewable date/time/zone instead of a fixture. Prefer readable local timestamps and an explicit zone/offset; precise UTC detail remains available on demand.
- Verify normal text at 4.5:1, large text at 3:1 and applicable focus/control indicators at 3:1 on actual composited surfaces. JWD-136 records resolved colors, ratios and intentional visual-golden updates. Keep the reference table as provenance.

### Floating timer sizing and content

The owner reports the current floating timer is too large. Source at the inspection sets a 360x220 client default and 300x180 minimum. JWD-137 must change native bounds and content together.

| Item | Working implementation target / acceptance |
| --- | --- |
| Default / minimum | 320x96 / 280x88 logical client pixels at normal text size, excluding the OS frame; proposed engineering targets pending actual native clipping/accessibility evidence and owner visual review |
| Visible content | Compact identity/context, tabular elapsed time, running/paused state and one state-appropriate Pause/Resume action; useful content fills the widget without large blank regions |
| Secondary/detail content | Long context remains accessible in the main app; bounded truncation is labelled. Diagnostics, raw pause counters, theme labels and Verify child ACL are absent from the normal widget |
| State and error handling | Running, paused, no-session, long-duration and concise error states remain legible; no permanently reserved empty error/status area |
| Native proof | Record logical client, physical capture and outer-frame dimensions separately at 100/125/150/200 percent Windows scaling; fit work area, retain visible focus and avoid clipping |
| Preserved behavior | Shared Rust session/revisions, restricted floating capabilities, always-on-top, cross-window theme, pause accounting, close/reopen, main/tray review and local-save-only semantics |

If font/text scaling or a supported state requires more room, record the measured reason and obtain visual review; do not silently return to a large minimum or shrink text/targets to force the target. Default size is a proposal, not a verified performance or accessibility claim.

Today & Entries keeps Quick Entry and daily saved entries ahead of expanded template creation. Compact Apply/recent shortcuts may remain; Manage templates reveals creation/editing. Main timer shows state-appropriate primary actions, with secondary controls grouped and sleep-gap decisions only when pending. JWD-138 owns this composition; JWD-045/046/050 consolidate actual native regression evidence.

## HTML prototype authority and approval

JWD-139..150 applies this visual language to the [complete prototype inventory](PROTOTYPE_PLAN.md) before any existing TODO development resumes. Prototype wireframes are reviewed before styled clickable states, including the contrast and compact floating proposals above. Inventory does not force a new page for each dialog/state.

Prototype files remain isolated under `prototypes/windows/`, locally runnable with bundled assets/notices, no runtime application bridge, provider calls, credentials, real files or durable browser storage. Show synthetic scenario labels and use precomputed data. Do not copy business validation/timer/report/backup logic into mock JavaScript. Native dialogs/tray/installer are explicitly labelled simulations.

The owner-approved exact artifact under JWD-150 becomes the visual/interaction baseline; document deviations for review and update affected design references in-task. Keep reference token provenance; approve accessibility adaptations deliberately. HTML size/zoom/keyboard findings do not replace actual native DPI/window/lifecycle evidence. The original planning revision claimed no artifact approval. Subsequent shell-layout feedback is recorded in the prototype ledger; complete-design approval remains pending JWD-150.


## 2026-12-30: reference structure correction (JWD-150, revision 1.1)

The owner rejected the overall tool feel of revision 1.0. Earlier workflow feedback remains historical; it did not approve the finished visual composition. Completed JWD-139..149 task statuses are unchanged. JWD-150 remains IN_PROGRESS pending review of the corrected artifact.

Root cause: palette/type adoption and individual scenario coverage were treated as sufficient visual parity. The permanent 258px catalogue, review headings, scenario panel and rounded inset workspace consumed the real application viewport. Several screens were composed as isolated forms/cards instead of the reference's toolbar/list/inspector working surface. The default shell still showed placeholder blocks despite finished workflows. Wide/narrow decisions used browser width while the review wrapper removed hundreds of pixels. The review harness became the apparent product.

Reference authority: canonical Jira Time Tracker React `components/layout/Navbar.tsx`, `WorkspaceChrome.tsx`, `styles/workspace.css`, `components/issues/IssueInspector.tsx` and Summary compositions; never the frozen standalone HTML.

Corrections: Today opens by default; UI-001 renders the working Today composition. A full-window workspace uses a 48px top bar and a compact 30px status/review bar (26px reference adapted for accessible review controls), internal content scrolling and persistent global actions. Catalogue/scenario metadata is opt-in via Review screens. Quick Entry occupies a compact left pane and saved rows use the remaining width. Issues has compact account/filter controls, aligned issue/status/due/logged rows and a 320px inspector from 1100px; smaller windows retain a focus-managed overlay. Summary combines a flat metric strip and dated worklog rows. Settings uses section navigation, including from Connections. Global search returns to the invoking route and control on cancellation. Themes, fonts, local/provider distinction, protected notes and publication confirmations remain intact.

Future acceptance must compare full application viewports with the reference at equal sizes, not merely swatches or individual components. Review-mode captures are supplementary. New local/Pending/backup flows adapt the same structure without copying browser business logic.

This revision is a proposed prototype only. No runtime/native or diagram implementation status advances, and no previous approval applies to its changed composition.



## Windows desktop baseline 2.0 (2026-12-30)

The owner required a full desktop reassessment after the 1.1 proposal. [Desktop UX reassessment](DESKTOP_UX_REDESIGN.md) is the current structure/inventory contract: six workspaces, owned dialogs, Windows menus/commands, keyboard navigation, window/tray previews and 55 review surfaces including UI-055 keyboard help. Revision 2.0 uses Windows Segoe typography with the reference semantic palette and compact components. Earlier top-link / Quick Entry-left compositions are superseded proposals; completed task statuses and evidence are retained. JWD-150 remains IN_PROGRESS pending exact-artifact approval.
