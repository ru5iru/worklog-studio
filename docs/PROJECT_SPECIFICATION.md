# Worklog Studio specification

Purpose: define approved product behavior and acceptance. Update when: the owner changes scope or acceptance. Includes the 2026-12-28 reference-style direction; [CURRENT_STATE.md](CURRENT_STATE.md) distinguishes implemented features from planned work. Begin with the [concise brief](REQUIREMENTS_BRIEF.md).

## Outcome and users

An independently distributed Windows 11 x64 personal worklog tool with a useful offline local workspace and optional multiple Jira connections. It is not planned as a Jira Marketplace app or hosted service collecting credentials. Android/iOS remain later. Public download, full canonical functional parity and native Rust authority remain agreed.

## Current behavior contract

- React + TypeScript product presentation is implemented (JWD-087); Rust remains authoritative. NFR-021 requires reference screen/wireframe and visual adoption under [STYLE_GUIDE.md](STYLE_GUIDE.md); JWD-126 through JWD-131 apply this without reopening accepted features.
- First usable internal milestone: offline entry -> saved list/daily total -> restart. JWD-090 is accepted before Jira integration work. This changes delivery order, not the full public release scope.
- Local-only/unpublished work and active unresolved changes stay in SQLite. After confirmed publication, an atomic local transaction saves a minimal receipt/associations and removes completed worklog, pending and operation payloads.
- Read existing Jira history on demand into bounded session memory. Trigger on report opening, explicit refresh and affected confirmed publication; show last refresh time. No permanent history import or periodic/tray history polling.
- Reports combine local work and temporary verified-user Jira history once. Requested Jira coverage must succeed for complete combined totals. Otherwise show Local entries only; Jira history unavailable and permit a clearly labelled local-only CSV.
- Every entry and retry requires its own final confirmation before send, even in bulk. Approval binds exact revision/changes/connection/destination. For a split approve both affected entries separately before either step. Cancelled or stale approval sends nothing.
- Save/stage, read, reconciliation, backup and restore never silently mutate Jira. Explicit status transitions use a separate per-issue confirmation. No automatic write retries, including a new attempt after known rate limiting.
- Possibly applied but unconfirmed sends retain full necessary payload as Needs checking. Guided comparison can link a supported matching remote record; similarity alone cannot identify it. Unresolved cases never auto-resend and their time stays visibly uncertain.
- Editing a fetched record deliberately stages only that active base/desired payload. Fresh preflight and explicit resolution protect detected conflicts; no atomic remote compare/write guarantee is implied without provider support.
- One Windows instance starts storage/publishers. Duplicate launch focuses it; main close hides to tray. Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel. Failed local save retains the timer.
- Backups use established authenticated encryption, default Daily and three successful automatic copies, and configurable frequency/retention including Never. Manual encrypted export remains available; transient history and secrets are excluded.
- Restore reconnects accounts and holds provider-bound drafts for reconciliation, including old drafts published since the snapshot. It never resumes the timer or publishes automatically. Prior encrypted backups may retain former drafts until rotation.

## Acceptance scenarios

| ID | Real entry-point scenario | Required observation |
| --- | --- | --- |
| S0 | Launch native diagnostics | Real Rust metadata; browser preview cannot prove IPC/native readiness |
| S1 | Local workspace -> add/test two Jira connections -> restart | Independent verified identities and OS token references; failed verification preserves existing connection |
| S2 | Save locally -> per-entry confirmation -> Publish -> temporary refresh | Zero Save writes; exact approved attempt; durable receipt/content cleanup; one counted remote result and no historical SQL row |
| S3 | Timer pause/resume -> review -> cancel/fail/save/switch | Session survives cancel/failure; successful local draft save resolves once without publication |
| S4 | Floating timer -> close to tray -> second launch -> sleep -> Quit/restart | One owner; safe focus/locking; once-only sleep decision; three active-session Quit choices |
| S5 | Edit/delete/undo/duplicate/split/bulk -> per-entry approvals | Correct estimate/ID rules; no blanket batch approval; known partial/unknown steps recover without destructive retry |
| S6 | Period -> list/week/projects/heatmap/report -> CSV, then offline | Native ranges, transient complete coverage, no duplicate totals; explicit local-only offline totals/export; no background polling |
| S7 | Notes/templates/recents/palette/preferences | Durable local tools, shared entry review and keyboard operation |
| S8 | Disconnect/erase with in-flight work | Generation-safe memory clearing; preserve other connections; explain unresolved data; no remote deletion |
| S9 | Timeout/drop/crash/cancel after send -> restart -> Check publication | Retained Needs checking payload, evidence-backed linking, no automatic retry or guessed matching |
| S10 | First launch offline -> local projects/unassigned entry -> list/daily total -> restart/lock | Useful local milestone before Jira; accurate persisted values and measured native baseline |
| S11 | Daily/Never/configurable three-copy backup -> export/restore | Correct settings, last-good retention, no secrets/transient history, old-draft hold and zero automatic sends |

Every phase ends with a real native walkthrough, not merely module tests or renderer mocks. Full [reference parity](REFERENCE_PARITY.md) is required before public Windows release. Visual scenario S12 compares reference-derived components/layouts in both themes and confirms new local/provider/recovery views use the same system, including native resize/DPI/keyboard and main/floating behavior under [STYLE_GUIDE.md](STYLE_GUIDE.md). JWD-131 covers implemented surfaces; later UI tasks extend it.

## Stable requirement history

Original descriptions/releases remain byte-for-byte in the tracker. FR-036 is retired because its imported/published local-ledger model was replaced by FR-037 through FR-039. New requirements record the later owner decisions. Historical snapshots are under docs/history; retirement does not erase history.

## Active MVP requirements

| ID | Requirement |
| --- | --- |
| FR-001 | Connect a personal Jira Cloud account using email and an API token; verify identity before persisting credentials. |
| FR-002 | Load the complete assigned-query result separately from shared issue entities; filter and sort issues. |
| FR-003 | Find an issue by key, inspect it, and open its validated Jira URL in the system browser. |
| FR-004 | Create a worklog from validated local date, time, duration and plain-text description. |
| FR-005 | Edit a worklog while preserving reference estimate-adjustment behavior. |
| FR-006 | Delete a worklog after confirmation and offer explicit recreation as undo. |
| FR-007 | Duplicate a worklog through an editable review form. |
| FR-008 | Split a worklog into two positive parts with the same total, keeping the original ID and requiring reconciliation for uncertain outcomes. |
| FR-009 | Bulk-create worklogs with at most four concurrent writes and an individual confirmed/failed/unknown outcome per issue. |
| FR-010 | Show available Jira transitions and refresh issue state after a confirmed transition. |
| FR-011 | Own one persistent timer in Rust with start, pause, resume, review, discard, cancellation and successful-save resolution. |
| FR-012 | Operate a floating timer window using the same Rust state and recover timer state after restart or system sleep. |
| FR-013 | Calculate selected-period metrics and Monday-to-Sunday grid dates in the configured IANA timezone. |
| FR-014 | Provide Summary list, weekly grid and project views with creation/editing actions. |
| FR-015 | Provide an independent three-month heatmap and a report with explicitly Jira-wide estimate totals. |
| FR-016 | Export the selected-period worklogs to CSV using Rust-generated content and a native save dialog. |
| FR-017 | Keep per-issue notes, support the reference text exchange format, and disclose local file-link behavior. |
| FR-018 | Create, apply and remove templates; reopen recent issues and find issues through the command palette. |
| FR-019 | Persist timezone, daily target, weekend-streak preference and display preferences. |
| FR-020 | Disconnect credentials separately from erasing all local application data, with account-scoped data isolation. |
| NFR-001 | Keep authoritative business rules, secrets, Jira requests, persistence and exports in Rust; the webview is presentation only. |
| NFR-002 | Support Windows 11 x64 first; keep the core portable so later platforms use replaceable OS adapters. |
| NFR-003 | Use typed bounded IPC, least-privilege capabilities, local assets, restrictive CSP and redacted errors/logging. |
| NFR-004 | Keep reads complete and bounded: pagination integrity, four concurrent issue-worklog reads, one month at a time, retryable partial failures and generation-safe invalidation. |
| NFR-005 | Persist mutation intent/outcomes and never automatically replay an ambiguous mutation after timeout, crash or cancellation. |
| NFR-006 | Support keyboard-only operation, visible focus, nested overlay ownership, labelled controls and meaningful loading/empty/error states. |
| NFR-007 | Provide locked dependencies, meaningful automated checks, phase walk-through evidence and reproducible Windows release verification. |
| NFR-008 | Recover local data using versioned migrations and backup/restore; preserve user data during application upgrades. |
| FR-021 | Create one local personal profile per device installation without a hosted application account; providers are optional. |
| FR-022 | Offer an optional OS-backed application lock, enforced at Rust command boundaries while preserving the active timer safely. |
| FR-023 | Manage local projects and optional tasks independently of external services. |
| FR-024 | Create and save local worklog drafts, including entries without a project, task or provider connection, while offline. |
| FR-025 | Review and explicitly publish selected new worklogs; saving locally never makes a provider mutation. |
| FR-026 | Stage edits, splits and deletions locally, review their effects, and explicitly apply them to the connected service. |
| FR-027 | Connect multiple accounts/sites per provider within the same local profile, preserving connection-scoped identities and data. |
| FR-028 | Use a documented capability-aware Rust provider contract with bundled adapters; developers add services through app updates without changing worklog rules. |
| FR-029 | Allow at most one external connection/work-item publication destination per local worklog in MVP. |
| FR-030 | Detect available remote-baseline conflicts before publication and require explicit comparison/resolution for affected edits, splits and deletions. |
| FR-031 | Create encrypted automatic local backups with explicit status, retention and recovery controls. |
| FR-032 | Export an encrypted portable backup protected by a separate user-chosen password, excluding connection tokens and device-held secret keys. |
| FR-033 | Validate and restore encrypted backups without cloud recovery, reconnect provider accounts separately, and never automatically replay restored operations. |
| FR-034 | Hide the Windows main window to the system tray on close, keep its timer running, and provide a separate explicit Quit action. |
| FR-035 | On Windows wake, present a detected sleep interval for an explicit include/exclude decision and persist that decision without double-counting. |
| NFR-009 | Keep the shared Rust business core and provider contracts portable to later Android and iOS builds through replaceable platform adapters. |
| NFR-010 | Keep application data on the user device; only selected provider communication and user-directed file export are allowed, with no application cloud sync or hosted authentication helper in MVP. |
| NFR-011 | Prepare a publicly downloadable individual-user Windows app; provider authentication compatibility, licensing, signing and publication require explicit release evidence. |
| NFR-012 | Use an established authenticated backup format and maintained library, prove password/key handling and failed-restore safety, and never implement custom cryptographic primitives. |
| NFR-013 | Derive authorization from the unlocked local profile and validated connection binding; isolate worker generations, credentials and publication IDs per connection. |
| FR-037 | Retain full worklog content locally only for local-only or unpublished work and unresolved changes; after confirmed publication atomically save a minimal receipt and remove completed worklog, pending and journal payloads. |
| FR-038 | Fetch existing published Jira worklogs on demand into bounded session memory for reporting, inspection and verification, with last-refresh time and no automatic background polling or persistent history import. |
| FR-039 | Combine durable unpublished work with temporarily fetched Jira history without double-counting; when Jira coverage is unavailable show explicitly labelled local-only totals and allow an explicitly labelled local-only CSV export. |
| FR-040 | Retain drafts and affected operation payloads as Needs checking whenever a sent mutation may have applied without confirmation; provide guided reconciliation and never automatically resend an uncertain operation. |
| FR-041 | Require a separate explicit confirmation for every worklog entry and every user-requested retry before Jira publication, including bulk entries and all affected entries of a split; bind approval to the exact revision, changes and destination. |
| FR-042 | Enforce one Windows application instance and one durable publication owner per entry revision before the first Jira publication; a second launch brings the existing app forward. |
| FR-043 | Default automatic encrypted backups to daily with the latest three successful backups, let users change frequency and retention including Never, and keep manual encrypted export available. |
| FR-044 | On explicit Quit with an active timer offer Save locally and quit, Pause and quit, or Cancel; saving never publishes and main-window close still hides to tray. |
| FR-045 | Deliver the first usable internal milestone offline with local entry, a saved-entry list and daily total, and restart/reopen recovery before Jira publishing; retain the full agreed public Windows release scope. |
| NFR-014 | Build product presentation with React and TypeScript on Vite while Rust retains authoritative rules and data; add and lock frontend dependencies only in the dedicated implementation task. |
| NFR-015 | Measure production Windows startup, idle resource use, local-save response and bounded-history rendering with representative synthetic workloads before accepting performance budgets; never present unmeasured size, memory or latency claims as verified. |
| NFR-016 | Maintain version-controlled, locally renderable and reviewed architecture, UML, conceptual EER, relational data, security and interaction diagrams with requirement/task traceability before dependent product work, and reconcile them with implementation and release evidence. |
| NFR-017 | Maintain project security requirements, a risk-based threat model and reviewed mitigation or residual-risk decisions traced to implementation tasks and acceptance evidence. |
| NFR-018 | Protect the engineering pipeline and continuously check source, secrets and direct/transitive dependencies using compatible versioned tools, reviewed findings and time-bound exceptions. |
| NFR-019 | Provide release-specific component inventory, source/build provenance, retained integrity evidence and owner-reviewed authenticity verification for distributed Windows artifacts. |
| NFR-020 | Maintain vulnerability reporting and supported-version policy, severity-based triage/remediation and rehearsed incident/manual-security-update procedures without adding application telemetry or an automatic update service. |
| NFR-021 | Adopt the canonical Jira Time Tracker React UI as the reusable-screen wireframe and visual baseline, preserving its coordinated dark/light colors, typography, component styles and interaction states while adapting layouts for Worklog Studio features and retaining Rust business authority. |
| NFR-022 | Before further product development, review the complete Windows MVP screen/state inventory through a locally runnable HTML prototype and obtain explicit owner approval of a versioned design baseline; preserve completed task history and the existing Rust/native authority. |

## Active later requirements

| ID | Requirement |
| --- | --- |
| LFR-002 | Add OAuth and/or scoped-token gateway support after provider and distribution requirements are agreed. |
| LFR-003 | Import owner-selected exports of browser local tools without reading browser profiles or automatically migrating credentials. |
| LFR-004 | Deliver independently verified macOS/Linux packages with platform credential adapters. |
| LFR-006 | Deliver an independently verified Android application using the shared Rust worklog core, native platform adapters and mobile interactions. |
| LFR-007 | Deliver an independently verified iOS application using the shared Rust worklog core, native platform adapters and mobile interactions. |
| LFR-008 | Consider automatic publication or retry scheduling only after a separate owner-approved design; ambiguous mutations are never automatically replayed. |
| LFR-009 | Add optional global shortcuts and launch-at-login settings behind platform adapters after owner selection. |

## Retired historical requirements

| ID | Original requirement | Retirement reason |
| --- | --- | --- |
| LFR-001 | Consider an offline write queue only after an approved idempotency and reconciliation design. | Owner selected local drafts and explicit publication for MVP (FR-024 through FR-026). Automatic publication/replay remains unapproved; see LFR-008. |
| LFR-005 | Add opt-in tray behavior, global shortcuts and launch-at-login controls. | Owner promoted tray close/quit behavior to MVP in FR-034; global shortcuts and launch-at-login remain LATER in LFR-009. |
| FR-036 | Report local and imported/published worklogs without counting a published local entry again when it is fetched from a provider; expose draft, pending, stale and incomplete scopes. | Owner replaced the permanently imported/published local ledger with durable unpublished work, minimal receipts and on-demand memory-only Jira history during the 2026-12-23 critique decisions; see FR-037 through FR-039. |

## Gates and non-goals

JWD-001 owns real Windows prerequisites, Cargo.lock and automatic locked native checks. Owner-approved ADR-0011 uses Windows CI as the actual MSVC/SDK build host and this standard-user PC as the verified-artifact runtime client; both exact-candidate workflows and actual local WebView2/IPC evidence remain mandatory (see NATIVE_READINESS.md). Missing client MSVC is not relabelled PASS. JWD-005 owns native/credential/window/backup feasibility. JWD-073 has no native prerequisite and is a public-release authentication applicability check: retain token mode, distinguish Marketplace requirements from broader REST guidance, and do not infer either vendor approval or a proven desktop prohibition. If release applicability remains unresolved or unsupported, return to the owner before public distribution. No silent OAuth/hosted-helper substitution.

Product license, final identity/signing and publication remain owner release decisions. No cloud sync, hosted signup/helper, telemetry upload, runtime connector plugins, generic no-code mapper, automatic Jira publication/retry scheduling or mobile release is added.

Preserve reference range/date/estimate/query behavior except the explicit storage/workflow/retry adaptations in [reference rules](REFERENCE_BUSINESS_RULES.md). Four global reads/writes and one month at a time remain provisional ceilings, not per-account multipliers. Performance thresholds require actual native measurements with recorded hardware, build mode and datasets; do not invent them.

See [architecture](ARCHITECTURE.md), [data lifecycle](DATA_MODEL.md), [provider API](PROVIDER_API.md), [IPC](INTERFACE_CONTRACTS.md), [backup](BACKUP_RECOVERY.md) and [decisions](DECISIONS.md).

## Diagram deliverables

The [diagram plan](DIAGRAM_PLAN.md) defines required G01-G17 views, notations, scenarios, outputs, conditional views and maintenance. JWD-093 through JWD-111 establish and review the pre-product Windows design pack. JWD-058 requires that baseline; native feasibility JWD-001 and authentication research JWD-073 remain independent. JWD-112 reconciles diagrams against implemented Windows evidence before JWD-049; later Android/iOS designs are JWD-113/JWD-114. This revision plans diagrams; none is claimed created or accepted.

## Secure lifecycle deliverables

[SSDLC_PLAN.md](SSDLC_PLAN.md) assigns JWD-115 through JWD-125 and additive NFR-017 through NFR-020. Security requirements/threat decisions inform design; source/secret/dependency checks and native abuse testing start during foundation work and are extended by later features. Release component/provenance evidence follows actual candidate creation, while disclosure/triage and a synthetic incident/manual-patch rehearsal precede public readiness. No paid service, live response action, application telemetry, automatic updater or new provider/authentication scope is added.

## Corrective UI acceptance - 2026-12-29

The owner requested fixes for the review findings and an oversized floating timer without reopening completed tasks. JWD-132..138 refine the existing requirements rather than replacing their descriptions: stable editing focus; native current date/timezone and report-to-entry context; explicit dirty-note protection; keyboard issue/drawer access; accessible theme pairings; compact restricted floating presentation; and a focused Today/template/timer hierarchy. [STYLE_GUIDE.md](STYLE_GUIDE.md) owns visual targets, [DESIGN.md](DESIGN.md) adaptations and [TEST_STRATEGY.md](TEST_STRATEGY.md) the interaction matrix.

Preserve local-only Save, exact-entry confirmation, connection identity, Needs checking, main-close-to-tray and timer Quit safety. JWD-045/046/050 require actual native corrective/regression evidence. This amendment plans behavior; it does not claim the fixes implemented or reinterpret historical DONE acceptance.

## Prototype-first design gate - 2026-12-29

The owner selected standalone HTML wireframes/clickable prototypes and explicit finalization before further development. [PROTOTYPE_PLAN.md](PROTOTYPE_PLAN.md) is the complete Windows MVP screen/state inventory and review contract. JWD-139..150 produce the isolated synthetic artifact; all 43 previously pending tasks depend on JWD-150 without changing any status or completed object. Native/mobile/release gates remain distinct.

S13: screen inventory -> low-fidelity flow review -> styled clickable states -> independent browser/coverage review -> explicit owner approval of the exact version -> implementation-plan alignment. No product work resumes until JWD-150 is DONE and accepted/integrated. The current request authorizes this plan, not an unbuilt prototype or its later approval. No HTML artifact is implemented by this revision.
