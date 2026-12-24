# Diagram requirement coverage matrix

Date: 2026-12-24. Task: JWD-093. Maps all 74 requirements in [TASKS.json](../TASKS.json) to planned diagram groups in [catalog.json](catalog.json). All Windows product views (`DIAG-G01`–`DIAG-G17`) are currently **`planned`** (`TODO`) and become `proposed`/`reviewed` in `JWD-094`–`JWD-111`.

## Active MVP functional requirements (`FR-001`–`FR-045`, excluding retired `FR-036`)

| Requirement | Planned diagram groups | Notes / status |
| --- | --- | --- |
| FR-001 | `DIAG-G02`, `DIAG-G08`, `DIAG-G11` | `planned` (connection verification & OS credential boundary) |
| FR-002 | `DIAG-G02`, `DIAG-G14` | `planned` (assigned-query membership & issue lookup) |
| FR-003 | `DIAG-G02`, `DIAG-G14` | `planned` (bounded read paging & worklog fetch) |
| FR-004 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11` | `planned` (local entry validation & explicit publication) |
| FR-005 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (edit staging, conflict compare & publish) |
| FR-006 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (delete staging & transient Undo) |
| FR-007 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (duplicate worklog as new reviewed draft) |
| FR-008 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (bulk per-entry confirmation & bounded writes) |
| FR-009 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (ordered split preserving original ID & total) |
| FR-010 | `DIAG-G02`, `DIAG-G12` | `planned` (separate per-issue-confirmed transition) |
| FR-011 | `DIAG-G02`, `DIAG-G13` | `planned` (shared Rust timer session across windows) |
| FR-012 | `DIAG-G02`, `DIAG-G13` | `planned` (floating timer & tray controls) |
| FR-013 | `DIAG-G02`, `DIAG-G14` | `planned` (on-demand summary metrics & grid) |
| FR-014 | `DIAG-G02`, `DIAG-G14` | `planned` (independent heatmap window) |
| FR-015 | `DIAG-G02`, `DIAG-G14` | `planned` (Jira-wide estimate report) |
| FR-016 | `DIAG-G02`, `DIAG-G14` | `planned` (CSV export & local-only labelled fallback) |
| FR-017 | `DIAG-G02`, `DIAG-G16` | `planned` (personal notes & safe file exchange) |
| FR-018 | `DIAG-G02`, `DIAG-G16` | `planned` (templates & recents) |
| FR-019 | `DIAG-G02`, `DIAG-G16` | `planned` (command palette & keyboard routes) |
| FR-020 | `DIAG-G02`, `DIAG-G13`, `DIAG-G16` | `planned` (window lifecycle, close-to-tray & focus) |
| FR-021 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G10` | `planned` (single local profile) |
| FR-022 | `DIAG-G02`, `DIAG-G08`, `DIAG-G10` | `planned` (optional OS-backed app lock) |
| FR-023 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10` | `planned` (local projects/tasks & offline entries) |
| FR-024 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10` | `planned` (unassigned local drafts & daily totals) |
| FR-025 | `DIAG-G02`, `DIAG-G04`, `DIAG-G09`, `DIAG-G11` | `planned` (save/stage zero remote writes; per-entry confirmation) |
| FR-026 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11` | `planned` (approval binding & invalidation on edit) |
| FR-027 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G08`, `DIAG-G11` | `planned` (multiple isolated provider connections) |
| FR-028 | `DIAG-G02`, `DIAG-G11` | `planned` (provider-neutral boundary & direct HTTPS) |
| FR-029 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G11` | `planned` (at-most-one destination per entry) |
| FR-030 | `DIAG-G02`, `DIAG-G09`, `DIAG-G12` | `planned` (fresh conflict detection & resolution) |
| FR-031 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `planned` (encrypted automatic backups, Daily/3 default) |
| FR-032 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `planned` (portable encrypted manual export) |
| FR-033 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `planned` (validated restore & held provider-bound drafts) |
| FR-034 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `planned` (disconnect connection & retain labelled local work) |
| FR-035 | `DIAG-G02`, `DIAG-G08`, `DIAG-G15` | `planned` (local erasure & late-generation invalidation) |
| FR-036 | *(Retired — no live diagram scope)* | Explicitly retired per owner-confirmed critique decisions; replaced by FR-037–FR-039 |
| FR-037 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `planned` (minimal receipts & atomic full-payload cleanup) |
| FR-038 | `DIAG-G02`, `DIAG-G04`, `DIAG-G05`, `DIAG-G06`, `DIAG-G08`, `DIAG-G14` | `planned` (RAM-only transient Jira history) |
| FR-039 | `DIAG-G02`, `DIAG-G14` | `planned` (deduplicated combined reports & local-only fallback) |
| FR-040 | `DIAG-G02`, `DIAG-G04`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `planned` (Needs checking & guided identity recovery) |
| FR-041 | `DIAG-G02`, `DIAG-G09`, `DIAG-G11`, `DIAG-G12` | `planned` (no automatic mutation retry; explicit per-entry retry) |
| FR-042 | `DIAG-G02`, `DIAG-G04`, `DIAG-G06`, `DIAG-G07`, `DIAG-G09`, `DIAG-G11` | `planned` (atomic durable send claim & single instance) |
| FR-043 | `DIAG-G02`, `DIAG-G15` | `planned` (configurable backup frequency/retention including Never) |
| FR-044 | `DIAG-G02`, `DIAG-G13` | `planned` (active-timer Quit choices & sleep-gap handling) |
| FR-045 | `DIAG-G02`, `DIAG-G10`, `DIAG-G16` | `planned` (offline-first local save/list/restart milestone) |

## Active MVP non-functional requirements (`NFR-001`–`NFR-020`)

| Requirement | Planned diagram groups | Notes / status |
| --- | --- | --- |
| NFR-001 | `DIAG-G01`, `DIAG-G03`, `DIAG-G04`, `DIAG-G10` | `planned` (portable Rust core boundary) |
| NFR-002 | `DIAG-G01`, `DIAG-G03`, `DIAG-G17` | `planned` (Windows 11 x64 native desktop shell) |
| NFR-003 | `DIAG-G01`, `DIAG-G08` | `planned` (CSP, bundled assets, OS credential isolation) |
| NFR-004 | `DIAG-G11`, `DIAG-G14` | `planned` (complete paging & bounded read concurrency/retries) |
| NFR-005 | `DIAG-G09`, `DIAG-G11`, `DIAG-G12` | `planned` (mutation safety & unknown-outcome journaling) |
| NFR-006 | `DIAG-G13`, `DIAG-G16` | `planned` (keyboard/focus accessibility & overlay stack) |
| NFR-007 | `DIAG-G17`, `TOOL-01`–`TOOL-04` | `planned` (reproducible checks & testability) |
| NFR-008 | `DIAG-G05`, `DIAG-G06`, `DIAG-G07`, `DIAG-G10`, `DIAG-G15` | `planned` (transactional SQLite & schema migration safety) |
| NFR-009 | `DIAG-G01`, `DIAG-G03`, `DIAG-L01`, `DIAG-L02` | `planned` (cross-platform core portability) |
| NFR-010 | `DIAG-G08`, `DIAG-G14` | `planned` (privacy, redaction & bounded diagnostics) |
| NFR-011 | `DIAG-G17` | `planned` (manual Windows installer & release authenticity) |
| NFR-012 | `DIAG-G08`, `DIAG-G15` | `planned` (established encrypted backup format/recovery) |
| NFR-013 | `DIAG-G08`, `DIAG-G09`, `DIAG-G11`, `DIAG-G12`, `DIAG-G16` | `planned` (explicit consent & connection authorization) |
| NFR-014 | `DIAG-G01`, `DIAG-G03` | `planned` (React + TypeScript presentation-only boundary) |
| NFR-015 | `DIAG-G13`, `DIAG-G14` | `planned` (measured resource bounds & non-blocking UI) |
| NFR-016 | `DIAG-G01`–`DIAG-G17`, `DIAG-L01`, `DIAG-L02` | `planned` (diagram architecture & traceability contract) |
| NFR-017 | `DIAG-G08`, `DIAG-G17` | `planned` (security requirements & threat-model traceability) |
| NFR-018 | `DIAG-G17` | `planned` (engineering, secret, source & dependency gates) |
| NFR-019 | `DIAG-G17` | `planned` (release SBOM, provenance & installer verification) |
| NFR-020 | `DIAG-G17` | `planned` (vulnerability triage, disclosure & incident readiness) |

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
