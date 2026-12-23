# First-release reference parity checklist

Canonical reference: React `src/` in jira-time-tracker at bc99b2b13779082dd39c276c3737d266677c5f9d. Source-level inventory, not live verification. Every row is required for the initial Windows release and remains **planned**. The initial release is not a timer-only subset.

| Workflow | Worklog Studio adaptation | Task owners |
| --- | --- | --- |
| Setup/settings, verify/test connection | Local workspace opens first; optional multi-account Jira Connections; API token native storage | JWD-009, JWD-060, JWD-061 |
| Assigned issues, status/text filters, sorting, density | Preserve reference query scope, complete paging, warnings and interaction behavior per connection | JWD-010 |
| Direct key lookup, inspector and quick logging | Resolve known/unassigned issues without redefining assigned-query membership; common local draft form | JWD-011, JWD-014, JWD-064 |
| Due/urgency and estimate cues; logged-time inspection | Preserve Jira semantics where supported and label external totals | JWD-010, JWD-011, JWD-035, JWD-066 |
| Start/pause/resume/stop/review/switch timer | Same review/cancel/failure protection; successful local save resolves session | JWD-016, JWD-017 |
| Floating timer | Same Rust session as main/tray; revisioned events | JWD-018, JWD-019, JWD-074 |
| Add/edit/delete/undo | Save/stage locally first; explicit publication; undo semantics depend on remote acknowledgement | JWD-013, JWD-014, JWD-021, JWD-022, JWD-065 |
| Duplicate/split/bulk | Editable local drafts/operation groups; explicit publishing with reference ID/estimate safety and bounded per-item outcomes | JWD-023 through JWD-026 |
| Jira status transitions | Separate explicit online action for selected connection, preserving current workflow options | JWD-027 |
| Summary presets/custom range; list/week/projects | Configured-zone rules; local plus imported ledger, pending state and incomplete provider scopes | JWD-029 through JWD-033 |
| Independent heatmap; estimate report | Preserve separate window and clearly provider-wide totals; unsupported local/provider capabilities remain honest | JWD-034, JWD-035 |
| CSV export | Selected-period native-generated content; preserve original fields and add explicit local/source identity fields as needed | JWD-036 |
| Notes and native file exchange | Local task/project and connection-scoped external-item notes; explicit file selection/error states | JWD-038, JWD-039 |
| Templates, recent items, command palette | Local and external references; shared draft review, keyboard interactions and no implicit publication | JWD-040 through JWD-042 |
| Timezone, daily target, weekend streak, theme/density | Preserve meaningful preferences with explicit profile/connection scope | JWD-043 |
| Disconnect/erase; focus-managed confirmations, errors and keyboard flows | Preserve local data boundaries and other connections; app-managed overlays and visible outcomes | JWD-044, JWD-045 |

Additional agreed first-release behavior: local projects/tasks/unassigned drafts; multiple accounts; explicit publishing/conflicts; encrypted automatic and portable backups; Windows tray and sleep-gap review. See [the brief](REQUIREMENTS_BRIEF.md).

Historical standalone HTML has drag-to-reschedule and inline grid duration editing that the canonical React app does not implement. These are not part of this parity baseline. Preserve intentional behavior, not accidental browser/parser/cache bugs. Existing tests/fixtures are references; native implementations need their own acceptance evidence.
