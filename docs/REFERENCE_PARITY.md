# First-release reference parity checklist

Canonical reference: React src/ in jira-time-tracker at bc99b2b13779082dd39c276c3737d266677c5f9d. This is source-level inventory, not new live verification. All rows remain required for the full public Windows release; TASKS.json/CURRENT_STATE.md distinguish completed and pending functional work. The 2026-12-28 visual requirement is additive and does not reopen DONE tasks. Storage/publication adaptations below are owner-approved.

| Workflow | Worklog Studio adaptation | Task owners |
| --- | --- | --- |
| Setup/settings/connections | Useful offline workspace first; optional multiple native-token accounts and lock | JWD-060/061/009, JWD-087/090 |
| Assigned issues/filter/sort/density | Complete connection-specific query membership separate from shared entities | JWD-010 |
| Direct lookup/inspector/quick entry | Common local draft form and safe target; read-only transient worklog inspection | JWD-011/014/064/066 |
| Estimates/due/urgency cues | Preserve Jira semantics and explicit provider-wide totals | JWD-010/011/035 |
| Start/pause/resume/stop/review/switch | Rust-owned persistence; local-save success resolves, failure/cancel retains | JWD-016/017 |
| Floating timer/tray/sleep | Same owner; one app instance; main close-to-tray and explicit sleep decision/Quit choices | JWD-089/018/019/074 |
| Add/edit/delete/undo | Durable unpublished change; per-entry confirmation; after confirmation minimal receipt/content cleanup. Post-delete Undo uses a disclosed transient buffer, not permanent deleted history | JWD-013/014/021/022/065 |
| Duplicate/split/bulk | Explicit local staging and individual approvals; both split result entries approved before send; reference ID/estimate rules and per-item outcomes | JWD-023 through JWD-026 |
| Unknown-send recovery | Retained Needs checking draft and guided temporary-candidate comparison; no auto-retry | JWD-091/092/015 |
| Jira transitions | Separate per-issue confirmed online action | JWD-027 |
| Summary presets/list/week/projects | Shared native ranges and transient history merge; local-only fallback when Jira unavailable | JWD-029 through JWD-033, JWD-088 |
| Independent heatmap/estimate report | Separate requested range and explicitly Jira-wide totals; no background polling/history import | JWD-034/035 |
| CSV | Selected-period Rust generation; source/state/scope labels, explicit local-only export and user-directed persistence of selected fetched history | JWD-036 |
| Notes/native file exchange | Durable user tools with profile/local/connection scope, explicit file outcomes | JWD-038/039 |
| Templates/recents/command palette | Shared local draft review and keyboard behavior, never implicit publication | JWD-040 through JWD-042 |
| Preferences | Timezone/target/weekend/theme/density; configurable Daily/Never backup schedule and three-copy retention default | JWD-043/070 |
| Disconnect/erase/focus/errors | Clear affected session history, preserve unrelated local data and pending uncertainty; focus-managed confirmations | JWD-044/045 |

Additional first-release behavior remains local projects/tasks/unassigned work, multiple connections, explicit conflict review, encrypted portable recovery and measured native milestones. Functional parity does not require a permanently imported/published local ledger: FR-036 is retired in favor of FR-037 through FR-039.

Frozen standalone-only drag rescheduling and inline grid duration editing are not part of this baseline. Preserve intentional behaviors, not parser/cache bugs. Existing fixtures/browser tests are references; native implementations need their own evidence.


## Visual and wireframe parity

NFR-021 adds source colors/themes, typography, components and reusable screen structures. [STYLE_GUIDE.md](STYLE_GUIDE.md) owns the visual contract; [DESIGN.md](DESIGN.md) maps source screens to tasks. JWD-126 through JWD-131 established the styles, now used by implemented Summary and notes/templates/recents. Remaining palette/preferences/settings/backups and corrective JWD-132..138 use that system and extend comparisons. New local/multiple-account/pending/conflict/recovery views need no identical source screen. Retain Rust authority and approved workflow differences. Source inspection is not a new screenshot/native PASS.

## Additive corrective owners (2026-12-29)

The initial visual adoption and Summary/tools task records remain unchanged. JWD-132..138 address current findings: stable review editing, native calendar/zone handoff, dirty-note protection, keyboard inspector access, accessible color pairings, compact floating timer and focused daily/template workflows. See DESIGN/STYLE_GUIDE for the targets and REPOSITORY_ANALYSIS for evidence. The reference is a style/wireframe baseline; incidental focus/contrast defects and developer diagnostics are not parity requirements. JWD-045/046/050 verify the corrections through the actual Windows surfaces before release.

## Prototype-first coverage

NFR-022/JWD-139..150 adds the complete Windows screen/state/flow review before remaining development. PROTOTYPE_PLAN maps all 44 active MVP FRs and scenarios to HTML review surfaces; FR-036 stays retired. The reference remains the visual/behavioral basis, while account/local/publication adaptations and native limits remain explicit. Prototype approval cannot replace actual native parity evidence or reopen DONE tasks.
