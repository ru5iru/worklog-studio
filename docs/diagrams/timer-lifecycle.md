# G13 — UML Timer State Machine and Windows Lifecycle Sequences (`DIAG-G13`)

- **Status:** `proposed` (authored by JWD-106; awaiting semantic baseline review in JWD-111 and native walkthrough reconciliation in JWD-016–JWD-020 and JWD-074).
- **Owner task:** `JWD-106` | **First consumers:** `JWD-016`–`JWD-020`, `JWD-074`
- **Requirements:** `FR-011`, `FR-012`, `FR-020`, `FR-034`, `FR-035`, `FR-044`, `NFR-006`, `NFR-015`, `NFR-016`
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## 1. UML timer state machine

- Editable source: [g13-timer-states.puml](g13-timer-states.puml) | Rendered SVG: [g13-timer-states.svg](g13-timer-states.svg)
- Text alternative: Transitions between `Idle`, `Running`, `Paused`, `SleepGapPending` (once-only include/exclude decision distinct from pause or lock), and `Review`. Successful local save atomically inserts `local_worklogs` and removes `active_timer` with zero provider writes; failed save remains in `Review` keeping the app and session usable.

![G13 UML Timer State Machine](g13-timer-states.svg)

## 2. Shared timer synchronization across main, floating, tray, and lock

- Editable source: [g13-seq-shared-windows.puml](g13-seq-shared-windows.puml) | Rendered SVG: [g13-seq-shared-windows.svg](g13-seq-shared-windows.svg)
- Text alternative: One Rust timer service persists revisioned state and broadcasts snapshots to Main Window, Floating Timer, and Windows Tray. UI intervals only render derived elapsed time (zero tick-driven history reloads). Stale commands (`expected_rev < current_rev`) are rejected with `STALE_REVISION`. App lock suppresses sensitive details on floating/tray surfaces without discarding timer accounting.

![G13 Sequence — Shared Timer Synchronization Across Windows and Lock](g13-seq-shared-windows.svg)

## 3. Close-to-tray, sleep/wake, restart recovery, and explicit Quit

- Editable source: [g13-seq-sleep-quit.puml](g13-seq-sleep-quit.puml) | Rendered SVG: [g13-seq-sleep-quit.svg](g13-seq-sleep-quit.svg)
- Text alternative: Main window close hides to tray while keeping the timer active. OS wake prompts once to include or exclude the sleep gap. Explicit Quit with an active timer offers `Save locally and quit` (zero publication; failed save cancels quit and preserves session), `Pause and quit` (persists paused state for restart; restored backup timers are never auto-resumed), or `Cancel`.

![G13 Sequence — Close-to-Tray, Sleep/Wake and Explicit Active-Timer Quit](g13-seq-sleep-quit.svg)
