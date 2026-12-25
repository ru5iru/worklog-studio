# G14 — Read-Coverage State, Aggregation Activity, and Reporting Sequences (`DIAG-G14`)

- **Status:** `proposed` (authored by JWD-107; awaiting semantic baseline review in JWD-111 and native reconciliation in JWD-029–JWD-037 and JWD-066).
- **Owner task:** `JWD-107` | **First consumers:** `JWD-066`, `JWD-029`–`JWD-037`
- **Requirements:** `FR-002`, `FR-003`, `FR-013`–`FR-016`, `FR-038`, `FR-039`, `NFR-004`, `NFR-010`, `NFR-015`, `NFR-016`
- **ADRs:** [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## 1. On-demand bounded reads, pagination, and generation invalidation

- Editable source: [g14-seq-reads-coverage.puml](g14-seq-reads-coverage.puml) | Rendered SVG: [g14-seq-reads-coverage.svg](g14-seq-reads-coverage.svg)
- Text alternative: History reads trigger strictly on report open, manual refresh, or affected confirmed publication (zero background or tray polling). Reads run one month at a time with provisional max 4 concurrent requests and up to 3 read retries, validating pagination cursors and keeping assigned-query membership separate from shared issue entities. Results are stored in bounded Session RAM only if `connection.generation` is still current (late workers after lock/disconnect/erase are discarded); any partial/failed/cancelled range marks coverage incomplete rather than silently truncating.

![G14 Sequence — On-Demand Bounded Reads, Pagination and Generation Invalidation](g14-seq-reads-coverage.svg)

## 2. Report scopes, trusted-identity deduplication, and user-directed CSV

- Editable source: [g14-act-aggregation-csv.puml](g14-act-aggregation-csv.puml) | Rendered SVG: [g14-act-aggregation-csv.svg](g14-act-aggregation-csv.svg)
- Text alternative: Selected-period grid, metrics, and CSV share timezone-aware range calculations, while Heatmap keeps an independent window and Estimate reports keep Jira-wide scope labels. Complete coverage deduplicates verified-user RAM history and local overlays once by `(connection_id, remote_worklog_id)` (receipts contribute zero minutes; `Needs checking` amounts stay separate). Unavailable/incomplete coverage displays `Local entries only; Jira history unavailable` and produces a clearly labelled local-only CSV; all CSV exports use purpose-bound native file handles and neutralize formula-leading cells.

![G14 Activity — Report Scopes, Deduplication and User-Directed CSV](g14-act-aggregation-csv.svg)
