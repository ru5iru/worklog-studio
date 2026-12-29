# Decision ledger

Date: 2026-12-23. The original recap was followed by the critique decision interview and explicit authorization to update plan/documents. Current amendments below take precedence where specified. Original ledgers remain in [initial history](history/INITIAL_DECISIONS.md) and [pre-critique history](history/2026-12-23-pre-critique-DECISIONS.md).

## Current product decisions

| ID | Decision | Status / source |
| --- | --- | --- |
| D-023 | Public download for individual users; no teams/managers/approvals initially | Confirmed, owner |
| D-024 | One local profile, optional application lock; local projects, optional tasks and unassigned entries | Confirmed, owner |
| D-025 | Multiple accounts/sites per provider within the profile; future provider types | Confirmed, owner; supersedes single-account assumptions |
| D-026 | New entries, edits, splits and deletions save/stage locally; explicitly publish selected changes | Confirmed, owner; supersedes immediate external Save |
| D-027 | Zero or one external destination per worklog in MVP | Confirmed, owner |
| D-028 | Bundled developer-built Rust adapters with a documented capability-aware provider contract | Confirmed, owner |
| D-029 | Show local/latest external versions on detected conflict; user resolves before sending | Confirmed, owner |
| D-030 | Jira email/API-token mode first; browser Sign in with Jira later; no hosted auth helper initially | Confirmed, owner; public compatibility is separately open |
| D-031 | Local application data only; no app cloud sync; selected provider reads and explicit publication | Confirmed, owner |
| D-032 | Automatic encrypted local backups plus portable encrypted export/restore | Confirmed, owner |
| D-033 | Separate user-chosen password for portable exports; exclude connection tokens; no cloud recovery | Confirmed, owner |
| D-034 | Windows main close hides to tray, timing continues, Quit is separate | Confirmed, owner |
| D-035 | On wake ask whether to include/exclude a detected sleep interval | Confirmed, owner; supersedes inherited sleep inclusion |
| D-036 | Windows first; Android and iOS later; shared native rules and replaceable platform adapters | Confirmed, owner |
| D-037 | Worklog Studio; folder worklog-studio | Confirmed, owner; supersedes D-007 |
| D-038 | All canonical React reference functional workflows are required in initial Windows release | Confirmed, owner |
| D-039 | Timer Save resolves on local persistence; Publish stays separate. The former permanently counted published ledger is superseded by D-050/D-052 | Timer rule retained; storage/reporting amended explicitly |
| D-040 | OS-protected automatic-backup key remains the proposed implementation direction; daily/7-copy proposal superseded by D-056/D-057 | Key feasibility remains JWD-069; owner selected daily/configurable frequency and three-copy default |
| D-041 | Active-session Quit proposal accepted in D-058; lock/sleep/idle remain distinct events | Confirmed during critique interview; native implementation pending |
| D-042 | Provisional identifier cc.rusiru.worklogstudio and existing ledger glyph | Reversible local metadata default; owner finalizes before distribution |
| D-043 | Established authenticated backup format/library; age ecosystem is a candidate only | Open JWD-069 dependency/key/recovery proof; no custom primitives |
| D-044 | Authentication guidance applicability to the standalone local desktop tool | Unresolved public-release check, refined by D-060; neither Marketplace listing nor a proven desktop prohibition is assumed |
| D-045 | Native application IPC and provider API are separate contracts; no local HTTP server | Derived architecture; explicit typed use cases |
| D-046 | Use existing configured Git author/committer identity, without agent overrides | Confirmed, owner correction request |
| D-047 | Profile-wide reporting timezone/target/weekend rule; preserve verified-user filtering and separately labelled all-author inspector/provider totals | Derived reference-preservation default for unified reporting; JWD-030/JWD-043 |

## Initial decisions retained and superseded explicitly

The following retain their original IDs. Original wording/status is archived; current disposition is shown here so superseded assumptions cannot be read as active instructions.

| ID | Current disposition |
| --- | --- |
| D-001 | Independent application; old repo is read-only behavioral reference — confirmed and retained |
| D-002 | Windows first — retained; later Android/iOS added by D-036 |
| D-003 | Native Rust business logic — confirmed and retained |
| D-004 | Tauri 2 presentation shell — confirmed and retained |
| D-005 | SQLite/rusqlite and Tokio/reqwest direction, OS-backed credentials — retained; exact product dependency gates remain |
| D-006 | Pre-development starter only; all product tasks TODO — retained |
| D-007 | Initial jira-worklog-desktop name/path — superseded by D-037 |
| D-008 | Actual starter remains vanilla TypeScript/Vite diagnostics; product frontend choice superseded by React + TypeScript in D-049 |
| D-009 | Existing exact pins — retained; no new latest-version claim; real native compatibility still pending |
| D-010 | Codex .agents/skills discoverability and identical root skill — retained with worklog-studio-task name |
| D-011 | Accepted main, short task branches, owner integration — retained; current revision is a planning branch |
| D-012 | Quiet framed-sheet diagnostic design — retained; no claim of implemented product UI |
| D-013 | Reference Jira email/token assumption — refined/confirmed by D-030; compatibility open in D-044 |
| D-014 | Account-scoped local data assumption — refined: local tools belong to profile/local items, external references/credentials to connections |
| D-015 | Read cache/timer only offline assumption — superseded by D-026 local drafts and pending changes; automatic external publication remains excluded |
| D-016 | IANA zones and explicit invalid/ambiguous local-time resolution — retained implementation refinement |
| D-017 | Implicit sleep inclusion — superseded by D-035; timestamp-based persistence retained |
| D-018 | NSIS first, bundling disabled in starter — retained proposed release default |
| D-019 | Initial provisional Jira-specific identifier — superseded by D-042 |
| D-020 | Product license unselected — open owner release gate |
| D-021 | Actions configuration retained; the inspected checkout has an origin remote. Hosted CI state was not verified here; earlier no-remote evidence is historical |
| D-022 | No native toolchain installation performed — retained environment limitation, JWD-001 |

## Critique decisions and derived contracts

| ID | Decision | Status / source |
| --- | --- | --- |
| D-048 | First internal milestone is offline entry, saved list/daily total and restart; Jira follows, while full public Windows parity remains | Confirmed, owner; JWD-088/JWD-090 |
| D-049 | React + TypeScript product UI, with Rust authority and Vite/Bun retained | Confirmed, owner; replaces provisional product choice D-008; implementation JWD-087 |
| D-050 | After confirmed publication and durable receipt, remove full local published content/completed pending payloads; retain minimal IDs/outcomes/local associations | Confirmed, owner; replaces the earlier suggestion to retain a full published local row |
| D-051 | Existing Jira history is read temporarily, not imported into the database or automatic backups | Confirmed, owner; no historical-import product feature |
| D-052 | Combined reports/CSV use local work plus fetched history once; unavailable coverage gives explicitly labelled local-only results/export | Confirmed, owner; local scope contains unpublished/local-only work after D-050 |
| D-053 | Possibly applied unconfirmed sends retain the draft as Needs checking across timeout/drop/crash/cancellation; guided reconciliation, no automatic resend | Confirmed, owner |
| D-054 | Separate final confirmation for every entry, including bulk entries and retries | Confirmed, owner; supersedes any blanket batch-approval interpretation |
| D-055 | One app instance; second launch brings the existing app forward | Confirmed, owner; startup enforcement precedes storage/publication |
| D-056 | Automatic backup default Daily; user chooses frequency including Never; manual encrypted export remains available | Confirmed, owner |
| D-057 | Latest three successful automatic backups by default, configurable retention; manual exports not automatically removed | Confirmed, owner; supersedes seven-copy proposal |
| D-058 | Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel; saving never publishes | Confirmed, owner |
| D-059 | Fetch history on report opening, explicit refresh and affected publication; display last-refresh time; no periodic/tray polling | Confirmed, owner |
| D-060 | Standalone personal tool, no Marketplace distribution planned; API-token mode retained and JWD-073 is a public-release applicability check, not a product-development prerequisite | Owner clarified deployment and authorized the consolidated plan update; guidance applicability remains unverified |
| D-061 | Obtain separate approvals for both affected split entries before either ordered request; each later write retry needs new entry approval | Derived implementation contract from D-054 and original split safety; no unapproved half-split |
| D-062 | Atomically claim entry/revision before send; persist receipt and remove completed payloads in one transaction. Active unresolved edits keep only necessary base/desired content | Derived safety contract from D-050/D-053/D-055; JWD-007/JWD-013/JWD-091 |
| D-063 | Never must not be silently overridden. A risky restore/migration offers an explicitly approved one-off recovery copy or cancels safely if no approved recovery point exists | Safety implementation default for JWD-072/JWD-048, not a new owner-confirmed schedule |
| D-064 | Set performance budgets from recorded native hardware/build/workload measurements; no invented memory/size/latency guarantees | Engineering acceptance default; JWD-090/JWD-037/JWD-050 |
| D-065 | Restore holds provider-bound drafts for reconciliation because an older snapshot can predate later successful publication; previous backups may retain former draft content until rotation | Derived consequence of D-050/D-053 and existing no-replay restore requirement |

## Replanning and review

Retain JWD task IDs and original requirement descriptions/releases. FR-036, LFR-001 and LFR-005 retain explicit retirement reasons; new IDs record changed behavior. All tasks remain TODO. [Replanning changes](REPLANNING_CHANGES.md) records the old/new scope and [historical TASKS](history/2026-12-23-initial-TASKS.json) permits comparison with an explicit approved-name exception only.

The critique revision has 92 TODO tasks (74 MVP, 18 later) across 11 phases. New task IDs JWD-087 through JWD-092 are React foundation, local list/daily total, single-instance ownership, offline walkthrough and guided unknown-outcome service/UI. FR-036 is retired; FR-037 through FR-045 and NFR-014/NFR-015 carry new contracts. Compare with both historical tracker snapshots; no historical requirement text or product task completion was rewritten.

ADRs: [native core](adr/0001-native-rust-core.md), [initial local/journal assumptions](adr/0002-local-data-and-unknown-writes.md), [Windows/readiness](adr/0003-windows-first-and-verification.md), [neutral providers](adr/0004-neutral-workspace-and-providers.md), [explicit publication](adr/0005-explicit-publication-and-conflicts.md), [encrypted backups](adr/0006-encrypted-local-and-portable-backups.md), [lean storage](adr/0007-drafts-receipts-and-transient-history.md), [React and offline milestone](adr/0008-react-and-offline-first-milestone.md).

JWD-005 is the native/backup readiness stop-go; JWD-090 is the first offline milestone. JWD-073 is a public-release applicability check and is not a prerequisite of product work. Real surface acceptance and owner integration precede dependent work. Provider registration/communications, global installs, signing, remote Git and publication require separate authorization. Routine reversible choices inside an accepted task do not require repeated approval.

## 2026-12-24 - Diagram planning

| ID | Decision | Status / source |
| --- | --- | --- |
| D-066 | Identify the complete useful design diagram set and add creation/review tasks before dependent development | Confirmed, owner request on 2026-12-24; [diagram plan](DIAGRAM_PLAN.md) |
| D-067 | Separate conceptual EER, logical ERD and proposed physical ERD; version text sources/SVG with semantic traceability and local rendering | Engineering planning default for JWD-093/098/099/100; exact free toolchain/license compatibility verified in JWD-093, no install now |
| D-068 | Design baseline JWD-111 precedes product modeling; JWD-001 native feasibility and JWD-073 authentication research have no diagram prerequisite. Reconcile real behavior throughout implementation and before release | Dependency/maintenance plan derived from the requested pre-development design work; JWD-112 precedes JWD-049 |
| D-069 | Later Android/iOS platform diagrams precede their spikes and do not block Windows; redundant/scope-inapplicable diagram types are conditional with explicit triggers | Planning default, JWD-113/JWD-114 and DIAGRAM_PLAN.md |

The diagram revision had 114 TODO tasks (94 MVP, 20 later) across the unchanged 11 phase numbers. JWD-093 through JWD-114 add 22 diagram authoring/design/review tasks; all 92 prior IDs/statuses and all prior requirement objects remain. NFR-016 is additive. The pre-diagram tracker is [archived](history/2026-12-24-pre-diagrams-TASKS.json). No diagram completion or product acceptance is claimed.

## 2026-12-24 - SSDLC planning

| ID | Decision | Status / source |
| --- | --- | --- |
| D-070 | Add the eleven proposed SSDLC tasks JWD-115 through JWD-125 and extend existing design/security/release acceptance | Confirmed, owner: sure, add them |
| D-071 | Establish security requirements/finding policy early, trace threats to mitigations, start compatible engineering/source/secret/dependency checks and extend real native security testing during implementation | Approved task direction; exact tools, severity targets/cadence and risk decisions remain task evidence/owner-reviewed policy |
| D-072 | Bind component/SBOM/provenance evidence to the actual installer after JWD-049, and prepare disclosure/support plus a synthetic incident/manual-patch rehearsal before public readiness | Approved task direction; no actual signing, reporting contact, public communication or release action performed |
| D-073 | Continue using device-local application data/manual downloads; maintain later vulnerability/advisory/incident work separately after initial setup acceptance | Existing product scope retained; SSDLC adds no telemetry, automatic updater, paid service or cryptographic primitive analysis |

At SSDLC planning time the tracker had 125 TODO tasks (105 MVP, 20 later), 74 requirements and the same eleven phase numbers. All 114 prior task IDs/statuses and 70 requirement objects remain; NFR-017 through NFR-020 are additive. [SSDLC_PLAN.md](SSDLC_PLAN.md) records placement/ongoing responsibilities, and the exact pre-SSDLC tracker is [archived](history/2026-12-24-pre-ssdlc-TASKS.json). That planning revision was stacked on diagram commit 2040a62; the owner subsequently integrated both revisions into main at c66c6c4 before starting JWD-115. Current task execution state is in TASKS.json and task evidence.

## 2026-12-25 - Native development host decision

| ID | Decision | Status / source |
| --- | --- | --- |
| D-074 | Use GitHub Windows CI for actual MSVC build/tests, then verify and run its exact private starter artifact on the standard-user client; require both exact-candidate workflows | Explicitly approved by owner; [ADR-0011](adr/0011-ci-build-and-local-runtime.md). No administrator access; no compiler PASS claimed locally. One-day bounded artifact exception, no release/signing/settings change; existing integration approval dates unchanged. |
| D-075 | Parallelize `native-readiness.yml` into three read-only jobs (`windows-native-test`, `windows-native-clippy`, `windows-native-build`) with zero shared caches, and add ordered `--tasks ID1,ID2,...` batch mode to `tools/check_integration.py` | Explicitly approved by owner on 2026-12-26; preserves per-task Conventional Commits, per-task `docs/evidence/<ID>.md` records, exact-tip hosted CI, and `contents:read` least privilege while reducing multi-task CI wall-clock time. |
| D-076 | Review history/logs/artifacts and prepare a public integration policy; keep private approval active while disclosure, public-artifact and hosted-protection decisions are pending | Preparation requested by owner on 2026-12-27; [ADR-0013](adr/0013-public-repository-transition.md) and [review](evidence/PUBLIC_VISIBILITY_REVIEW.md). Visibility/settings changes, public binary transfer and history cleanup are not authorized by preparation. |


## 2026-12-28 - Reference visual and wireframe adoption

| ID | Decision | Status / source |
| --- | --- | --- |
| D-077 | Treat canonical Jira Time Tracker React at bc99b2b as functional reference and reusable-screen wireframe/visual baseline; preserve colors/themes, typography and components while adapting local/multiple-connection flows | Confirmed owner request to assess both apps, document the guide and revise the plan; NFR-021, [STYLE_GUIDE.md](STYLE_GUIDE.md). Extends D-001 and supersedes D-012's framed-sheet direction for future product UI. |
| D-078 | Preserve every existing status and non-TODO object; add JWD-126 through JWD-131 before JWD-030 and require future UI style acceptance | Confirmed owner constraint; [change inventory](REPLANNING_CHANGES.md). No task is reopened, superseded or completed by planning. |
| D-079 | Bundle type/icons and migrate presentation incrementally on existing Rust services; verify with deterministic comparisons and actual native theme/keyboard/DPI evidence | Engineering plan under owner visual direction; versions/compatibility reviewed in JWD-126/127, not installed/invented now. Accessibility/native OS affordances may adapt geometry. |

STYLE_GUIDE is the single home for visual tokens/components; DESIGN owns screen adaptations. No new ADR is needed because runtime/data/provider architecture is unchanged. Preserve snapshots and acceptance records; see CURRENT_STATE and REPOSITORY_ANALYSIS for present findings.

## 2026-12-29 - Corrective UI and compact floating timer

| ID | Decision | Status / source |
| --- | --- | --- |
| D-080 | Add corrective JWD-132..138 for the UI review findings and owner-reported oversized floating timer; preserve all existing statuses and completed task objects | Owner-directed docs/task revision; no product implementation, commit or remote operation authorized by this request |
| D-081 | Preserve the adopted reference style while fixing focus, keyboard access, unsaved-note loss, calendar context and insufficient contrast; existing color values are provenance rather than a mandate for inaccessible pairings | Confirmed direction to fix the reported findings; requirements remain NFR-006/021 and the existing functional requirements |
| D-082 | Propose a 320x96 logical-client floating timer (minimum 280x88), minimal context/time/state and one Pause/Resume control; remove product diagnostics and retain restricted child permissions | Engineering working target responding to owner size feedback, pending measured native scaling/clipping evidence and visual review; STYLE_GUIDE owns the dimensions. No new timer/publication/window authority |
| D-083 | Use native current date/zone defaults and explicit Summary-to-entry zone context; protect dirty notes with Save/Discard/Cancel; keep template management and secondary timer actions on demand | Engineering plan for the accepted findings. Existing Rust services remain authoritative; JWD-043 still owns durable preferences. No autosend/autosync or published-history storage added |

JWD-045/046 and release JWD-050 consolidate actual regression evidence; do not add a duplicate acceptance milestone or rewrite historical DONE evidence. No new ADR is needed because runtime/provider/data authority is unchanged; any implementing task that actually changes a public/IPC/data contract documents and reviews that change in-task.

## 2026-12-29 - HTML prototype before further development

| ID | Decision | Status / source |
| --- | --- | --- |
| D-084 | Inventory the complete Windows MVP and plan standalone HTML wireframes/clickable prototypes before further development | Confirmed owner request; NFR-022 and PROTOTYPE_PLAN. This authorizes planning, not artifact creation or final design approval |
| D-085 | Keep synthetic offline HTML review assets separate from application entry/build, native bridge and Rust business authority; show OS behavior as labelled simulations | Engineering plan implementing the selected format; no new runtime stack, service or dependency selected |
| D-086 | Add JWD-139..150 before all existing TODO work, with explicit exact-artifact owner approval at JWD-150; preserve all 138 statuses and 95 completed objects | Confirmed sequencing direction. All 43 prior TODOs gain the gate; optional/later tasks retain their release scope |
| D-087 | Review wireframes then styled flows one workflow at a time, resolve open interaction choices, and align the implementation delta before closing the gate | Engineering review protocol; merging HTML or passing checks is not owner approval. New follow-ups use IDs above 150 and do not reopen DONE work |

No prototype or accepted screen layout exists as a result of this planning revision. PROTOTYPE_PLAN owns inventory/future artifact and review scope, STYLE_GUIDE the visual language, and TASKS.json status/dependencies. Native/platform/provider/security acceptance remains with implementing tasks; later mobile/OAuth/provider scope is not approved by the Windows prototype.
