# Diagram requirement coverage matrix

Date: 2026-12-25. Updated by `JWD-111` (originally authored in `JWD-093`). Maps all 74 requirements in [TASKS.json](../TASKS.json) to diagram groups in [catalog.json](catalog.json). All 17 Windows MVP design groups (`DIAG-G01`–`DIAG-G17`) are now **`reviewed`** per [DESIGN_BASELINE_REVIEW.md](DESIGN_BASELINE_REVIEW.md); all product tasks remain unimplemented (`implementation-verified` is deferred to code/migration reconciliation).

## Active MVP functional requirements (`FR-001`–`FR-045`, excluding retired `FR-036`)

| Requirement | Planned diagram groups | Notes / status |
| --- | --- | --- |
| FR-001 | `DIAG-G02`, `DIAG-G08`, `DIAG-G11` | `reviewed` (connection verification & OS credential boundary) |
| FR-002 | `DIAG-G02`, `DIAG-G14` | `reviewed` (assigned-query membership & issue lookup) |
| FR-003 | `DIAG-G02`, `DIAG-G14` | `reviewed` (bounded read paging & worklog fetch) |
| FR-004 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11` | `reviewed` (local entry validation & explicit publication) |
| FR-005 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (edit staging, conflict compare & publish) |
| FR-006 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (delete staging & transient Undo) |
| FR-007 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (duplicate worklog as new reviewed draft) |
| FR-008 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (bulk per-entry confirmation & bounded writes) |
| FR-009 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (ordered split preserving original ID & total) |
| FR-010 | `DIAG-G02`, `DIAG-G12` | `reviewed` (separate per-issue-confirmed transition) |
| FR-011 | `DIAG-G02`, `DIAG-G13` | `reviewed` (shared Rust timer session across windows) |
| FR-012 | `DIAG-G02`, `DIAG-G13` | `reviewed` (floating timer & tray controls) |
| FR-013 | `DIAG-G02`, `DIAG-G14` | `reviewed` (on-demand summary metrics & grid) |
| FR-014 | `DIAG-G02`, `DIAG-G14` | `reviewed` (independent heatmap window) |
| FR-015 | `DIAG-G02`, `DIAG-G14` | `reviewed` (Jira-wide estimate report) |
| FR-016 | `DIAG-G02`, `DIAG-G14` | `reviewed` (CSV export & local-only labelled fallback) |
| FR-017 | `DIAG-G02`, `DIAG-G16` | `reviewed` (personal notes & safe file exchange) |
| FR-018 | `DIAG-G02`, `DIAG-G16` | `reviewed` (templates & recents) |
| FR-019 | `DIAG-G02`, `DIAG-G16` | `reviewed` (command palette & keyboard routes) |
| FR-020 | `DIAG-G02`, `DIAG-G13`, `DIAG-G16` | `reviewed` (window lifecycle, close-to-tray & focus) |
| FR-021 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G10` | `reviewed` (single local profile) |
| FR-022 | `DIAG-G02`, `DIAG-G08`, `DIAG-G10` | `reviewed` (optional OS-backed app lock) |
| FR-023 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10` | `reviewed` (local projects/tasks & offline entries) |
| FR-024 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10` | `reviewed` (unassigned local drafts & daily totals) |
| FR-025 | `DIAG-G02`, `DIAG-G04`, `DIAG-G09`, `DIAG-G11` | `reviewed` (save/stage zero remote writes; per-entry confirmation) |
| FR-026 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11` | `reviewed` (approval binding & invalidation on edit) |
| FR-027 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G08`, `DIAG-G11` | `reviewed` (multiple isolated provider connections) |
| FR-028 | `DIAG-G02`, `DIAG-G11` | `reviewed` (provider-neutral boundary & direct HTTPS) |
| FR-029 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G11` | `reviewed` (at-most-one destination per entry) |
| FR-030 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `reviewed` (fresh conflict detection & resolution) |
| FR-031 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `reviewed` (encrypted automatic backups, Daily/3 default) |
| FR-032 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `reviewed` (portable encrypted manual export) |
| FR-033 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `reviewed` (validated restore & held provider-bound drafts) |
| FR-034 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `reviewed` (disconnect connection & retain labelled local work) |
| FR-035 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `reviewed` (local erasure & late-generation invalidation) |
| FR-036 | *(Retired — no live diagram scope)* | Explicitly retired per owner-confirmed critique decisions; replaced by FR-037–FR-039 |
| FR-037 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `reviewed` (minimal receipts & atomic full-payload cleanup) |
| FR-038 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G08`, `DIAG-G14` | `reviewed` (RAM-only transient Jira history) |
| FR-039 | `DIAG-G02`, `DIAG-G14` | `reviewed` (deduplicated combined reports & local-only fallback) |
| FR-040 | `DIAG-G02`, `DIAG-G04`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `reviewed` (Needs checking & guided identity recovery) |
| FR-041 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11`, `DIAG-G12` | `reviewed` (no automatic mutation retry; explicit per-entry retry) |
| FR-042 | `DIAG-G02`, `DIAG-G04`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `reviewed` (atomic durable send claim & single instance) |
| FR-043 | `DIAG-G02`, `DIAG-G15` | `reviewed` (configurable backup frequency/retention including Never) |
| FR-044 | `DIAG-G02`, `DIAG-G13` | `reviewed` (active-timer Quit choices & sleep-gap handling) |
| FR-045 | `DIAG-G02`, `DIAG-G10`, `DIAG-G16` | `reviewed` (offline-first local save/list/restart milestone) |

## Active MVP non-functional requirements (`NFR-001`–`NFR-020`)

| Requirement | Planned diagram groups | Notes / status |
| --- | --- | --- |
| NFR-001 | `DIAG-G01`, `DIAG-G03`, `DIAG-G04`, `DIAG-G10` | `reviewed` (portable Rust core boundary) |
| NFR-002 | `DIAG-G01`, `DIAG-G03`, `DIAG-G17` | `reviewed` (Windows 11 x64 native desktop shell) |
| NFR-003 | `DIAG-G01`, `DIAG-G08` | `reviewed` (CSP, bundled assets, OS credential isolation) |
| NFR-004 | `DIAG-G11`, `DIAG-G14` | `reviewed` (complete paging & bounded read concurrency/retries) |
| NFR-005 | `DIAG-G09`, `DIAG-G11`, `DIAG-G12` | `reviewed` (mutation safety & unknown-outcome journaling) |
| NFR-006 | `DIAG-G13`, `DIAG-G16` | `reviewed` (keyboard/focus accessibility & overlay stack) |
| NFR-007 | `DIAG-G17`, `TOOL-01`–`TOOL-04` | `reviewed` (reproducible checks & testability) |
| NFR-008 | `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10`, `DIAG-G15` | `reviewed` (transactional SQLite & schema migration safety) |
| NFR-009 | `DIAG-G01`, `DIAG-G03`, `DIAG-L01`, `DIAG-L02` | `reviewed` (cross-platform core portability) |
| NFR-010 | `DIAG-G08`, `DIAG-G14` | `reviewed` (privacy, redaction & bounded diagnostics) |
| NFR-011 | `DIAG-G17` | `reviewed` (manual Windows installer & release authenticity) |
| NFR-012 | `DIAG-G08`, `DIAG-G15` | `reviewed` (established encrypted backup format/recovery) |
| NFR-013 | `DIAG-G08`, `DIAG-G09`, `DIAG-G11`, `DIAG-G12`, `DIAG-G16` | `reviewed` (explicit consent & connection authorization) |
| NFR-014 | `DIAG-G01`, `DIAG-G03` | `reviewed` (React + TypeScript presentation-only boundary) |
| NFR-015 | `DIAG-G13`, `DIAG-G14` | `reviewed` (measured resource bounds & non-blocking UI) |
| NFR-016 | `DIAG-G01`–`DIAG-G17`, `DIAG-L01`, `DIAG-L02` | `reviewed` (diagram architecture & traceability contract) |
| NFR-017 | `DIAG-G08`, `DIAG-G17` | `reviewed` (security requirements & threat-model traceability) |
| NFR-018 | `DIAG-G17` | `reviewed` (engineering, secret, source & dependency gates) |
| NFR-019 | `DIAG-G17` | `reviewed` (release SBOM, provenance & installer verification) |
| NFR-020 | `DIAG-G17` | `reviewed` (vulnerability triage, disclosure & incident readiness) |

## Later requirements (`LFR-001`–`LFR-009`)

| Requirement | Planned diagram groups | Notes / status |
| --- | --- | --- |
| LFR-001 | *(Conditional — deferred)* | Later queue/automation; diagrammed only if owner-selected in `JWD-053` |
| LFR-002 | *(Conditional — deferred)* | Later browser OAuth; diagrammed only if owner-selected in `JWD-052` |
| LFR-003 | *(Conditional — deferred)* | Later selected browser exports; deferred to later platform scope |
| LFR-004 | *(Conditional — deferred)* | Later macOS/Linux desktop targets (`JWD-055`) |
| LFR-005 | *(Conditional — deferred)* | Later optional OS controls; deferred to later scope |
| LFR-006 | `DIAG-L01` (`JWD-113`) | `later` (Android platform design) |
| LFR-007 | `DIAG-L02` (`JWD-114`) | `later` (iOS platform design) |
| LFR-008 | *(Conditional — deferred)* | Later automation extensions; deferred to later scope |
| LFR-009 | *(Conditional — deferred)* | Later optional OS integrations; deferred to later scope |
