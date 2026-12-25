# G16 — Product Navigation Map and User Activity Paths (`DIAG-G16`)

- **Status:** `proposed` (authored by JWD-109; awaiting semantic baseline review in JWD-111 and React/accessibility reconciliation in JWD-087 and JWD-045).
- **Owner task:** `JWD-109` | **First consumers:** `JWD-087`, `JWD-045`, product UI tasks
- **Requirements:** `FR-014`, `FR-017`–`FR-020`, `FR-045`, `NFR-006`, `NFR-013`, `NFR-014`, `NFR-016`
- **ADRs:** [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

*Note: This is a behavioral navigation, keyboard/focus, and state-visibility map — not a visual mockup or UI redesign.*

## Diagram

- Editable source: [g16-navigation-map.mmd](g16-navigation-map.mmd)
- Rendered SVG: [g16-navigation-map.svg](g16-navigation-map.svg)

![G16 Product Navigation Map and Topmost-Overlay Stack](g16-navigation-map.svg)

## Text alternative, states, and keyboard/overlay contract

- **Entry & lock gate:** Launch or duplicate-launch focus enters the lock check (`G10`); when locked, sensitive views and IPC are blocked until OS verification succeeds.
- **Primary workspace routes:**
  - **Today / Entries & Projects/Tasks (`G10`):** Default offline-first view with empty, loading, error, and saved-list/daily-total states.
  - **Optional Jira Issues & Inspector (`G11`/`G12`/`G14`):** Shows assigned list separately from searched/shared entities; per-issue status transitions open a separate confirmation dialog.
  - **Pending Changes, Needs Checking & Conflicts (`G09`/`G11`/`G12`):** Surfaces staged drafts, conflict comparisons, and `Needs checking` / `RestoredHeld` entries; every publication or retry requires the per-entry confirmation dialog.
  - **Summary & Reports (`G14`):** Selected-period Grid/Metrics/CSV, independent Heatmap, and Jira-wide Estimate report; offline/incomplete coverage displays `Local entries only; Jira history unavailable` and labelled local-only CSV.
  - **Personal Tools:** Notes (with explicit linked-file path/write-outcome disclosure via purpose-bound OS file handles), Templates, and Recents; never implicitly publishes.
  - **Settings & Lifecycle (`G15`):** Connections, preferences, automatic/manual encrypted backups, validated restore, disconnect, and local erasure.
- **Global entry points:** Command Palette (`Ctrl+K`), Floating Timer Window (`G13`, timer-scoped IPC, locked-safe), and Windows System Tray (main close hides here; explicit Quit with active timer opens `Save locally and quit` / `Pause and quit` / `Cancel`).
- **Topmost-overlay focus stack (`NFR-006`, `JWD-045`):** Nested modals and drawers (Confirmation Dialog, Guided Recovery/Conflict Drawer, Active-Timer Quit Dialog) push onto a single focus stack; `Escape` dismisses only the topmost overlay and restores focus to its triggering control; `Cancel` / Back never trigger remote mutations.
