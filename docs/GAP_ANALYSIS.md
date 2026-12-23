# Requirements gap and traceability

All product gaps below are planned; no implementation acceptance is claimed.

| Gap | Requirements | Tasks / user surface |
| --- | --- | --- |
| Local identity/optional lock | FR-021, FR-022 | JWD-060/JWD-061 first launch/settings |
| Local projects/tasks/unassigned drafts | FR-023, FR-024 | JWD-058/JWD-062/JWD-063 and shared entry JWD-014 |
| Multiple connections/provider extension contract | FR-027, FR-028, NFR-013 | JWD-059/JWD-009; Connections and typed adapter tests |
| Explicit create publication/one target | FR-025, FR-029 | JWD-064/JWD-013/JWD-065; Pending changes |
| Stage maintenance and resolve conflicts | FR-026, FR-030 | JWD-021 through JWD-026, JWD-067/JWD-068; shared publishing review |
| Unified imported/local reporting | FR-036 | JWD-066/JWD-030/JWD-031 through JWD-037 |
| Encrypted local/portable backups and restore | FR-031 through FR-033, NFR-012 | JWD-069 through JWD-072, JWD-048; Settings -> Backups |
| Tray and sleep decisions | FR-034, FR-035 | JWD-074/JWD-019; main/floating/tray surfaces |
| Public token compatibility | NFR-011 | JWD-073 gate, JWD-049/JWD-051 release evidence |
| Android/iOS | LFR-006, LFR-007, NFR-009 | JWD-075 through JWD-086 later target phases |
| Complete reference behavior | FR-001 through FR-020 | REFERENCE_PARITY.md and retained owning tasks |

Historical IDs/requirement descriptions are retained. LFR-001's earlier deferred offline queue is superseded by required local drafts/manual publishing; automatic publication is a separately gated optional topic. LFR-005's tray part moves to MVP while global shortcuts/auto-start stay later. See [revision changes](REPLANNING_CHANGES.md).
