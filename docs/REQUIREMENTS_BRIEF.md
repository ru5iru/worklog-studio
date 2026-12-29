# Worklog Studio - agreed requirements

Owner-confirmed requirements, amended by the one-question-at-a-time critique decisions on 2026-12-23. The owner authorized updating the plan/documents after the consolidated recap. This describes intended behavior; [CURRENT_STATE.md](CURRENT_STATE.md) distinguishes implemented and pending capabilities. The owner added visual/wireframe adoption on 2026-12-28.

| Topic | Agreed requirement |
| --- | --- |
| Audience | Independently distributed desktop worklog tool for individuals managing their own work. No Jira Marketplace listing, hosted application account, teams or approval workflow is planned. |
| Platforms | Windows 11 x64 first; Android/iOS later, using the portable Rust core and replaceable OS adapters. |
| Local workspace | One local profile, optional OS-backed app lock, local projects/optional tasks and unassigned entries usable with zero providers. |
| First internal milestone | Offline entry -> saved list and daily total -> restart/reopen. Jira publishing follows. All agreed reference workflows still belong to the public Windows release. |
| Frontend | React + TypeScript on Vite. Rust owns business rules, credentials, HTTP, timer accounting, storage, reporting and export content. React is implemented in JWD-087; reference-style adoption is planned in JWD-126 through JWD-131. |
| Connections | Multiple accounts/sites, connection-scoped IDs and one destination per worklog. Jira email/API-token mode first; OAuth is later. Bundled capability-aware adapters ship in app updates. |
| Saving and publishing | Save/stage is local. Each entry needs its own final confirmation before publication, including bulk entries and retries. Approval identifies exact changes/revision/account; a batch approval is insufficient. |
| Published content | After confirmed publication and an atomic durable receipt, delete completed local worklog/pending/journal content. Keep only minimal receipt IDs/outcomes and required local associations. Local-only work remains local. |
| Existing Jira history | Fetch on demand into bounded session memory when opening reports, refreshing manually or after affected publication. Show last refresh time. No persistent history import, automatic backup of fetched history, or periodic/tray Jira polling. |
| Reports and CSV | Combine local unpublished work and temporary verified-user Jira history once. If requested Jira coverage is unavailable, show Local entries only; Jira history unavailable and offer a clearly labelled local-only export. User-directed CSV may intentionally contain fetched history. |
| Uncertainty | A sent write that may have applied without confirmation retains its draft and necessary payload as Needs checking: dropped connection, timeout, crash or cancellation after send. Guided recovery compares temporary Jira candidates; no automatic resend or guessed identity match. |
| Conflicts | An explicitly staged remote edit keeps the necessary base/desired payload while unresolved. Compare with fresh remote state and require resolution of detected conflicts before a new confirmed write. |
| Backups | Encrypted automatic backups default to Daily; frequency is configurable including Never. Keep the latest three successful automatic backups by default with configurable retention. Manual encrypted export remains available and is not automatically deleted. |
| Portable recovery | Separate user-chosen backup password; no tokens/device keys/unlock material. Restore reconnects accounts, holds provider-bound drafts for reconciliation and never publishes automatically. |
| Windows lifecycle | One app instance; a second launch shows the existing app. Main close hides to tray. Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel. Sleep-gap inclusion/exclusion is an explicit once-only decision. |
| Visual baseline | Canonical Jira Time Tracker React screens are reusable wireframes; preserve colors, typography and component styles while adapting new workflows. [Style guide](STYLE_GUIDE.md), NFR-021. |
| Initial release | Reference timer/manual entry, floating timer, maintenance, issue tools, Summary/report/export and personal tools, adapted to the storage/publication rules above. |

## Limits and open matters

- Published history needs successful Jira connectivity; offline reports contain durable local-only/unpublished work, not a saved published history.
- Explicit staging/duplication may turn selected remote content into a durable unpublished draft. Passive report/history reads never do.
- Losing a publication response remains uncertain even though confirmed content is deleted. Never remove the only recovery data before receipt/cleanup commits.
- Earlier backups may contain work that was still unpublished when captured. Active-database cleanup does not rewrite prior encrypted backups or user exports; restore must check for publication since the snapshot.
- App data has no application cloud sync or hosted authentication helper. Local drafts/notes/timers remain device-local; backup transfer is replacement, not automatic merge.
- Functional parity uses canonical React reference behavior; frozen standalone-only features and accidental bugs are excluded.
- Standalone distribution does not require assuming Marketplace approval. Broader Atlassian authentication guidance still has an applicability question. JWD-073 is a public-release check with no native/offline development dependency; do not claim vendor approval or silently add OAuth/hosting.
- Product license, final identity/signing and publication authorization remain release gates. Backup library/keys, OS verification and measured performance budgets still need technical evidence.

See [specification](PROJECT_SPECIFICATION.md), [decisions](DECISIONS.md), [architecture](ARCHITECTURE.md), [data lifecycle](DATA_MODEL.md) and [revision changes](REPLANNING_CHANGES.md).

## Planned design diagrams

The owner requested the complete relevant diagram inventory and creation tasks on 2026-12-24. See [DIAGRAM_PLAN.md](DIAGRAM_PLAN.md): C4 context/container, UML use case/component/package/class/state/activity/sequence/deployment, conceptual EER, logical/physical ERD, security DFD, navigation and delivery flow. JWD-093 through JWD-111 create/review the Windows design baseline before product modeling; JWD-112 checks implementation consistency, with mobile designs later. This adds documentation work, not product features or a completed diagram pack.

## Secure development lifecycle

On 2026-12-24 the owner approved the proposed eleven SSDLC tasks JWD-115 through JWD-125 and extensions to existing design/security/release gates. [SSDLC_PLAN.md](SSDLC_PLAN.md) defines scope, outputs, lifecycle placement, ongoing responsibilities and actual-evidence limits. This adds security engineering and readiness work, preserving all approved product workflows and the manual-download/local-device model. Exact support contacts, response targets, signing/trust choices and maintenance cadence remain owner-reviewed task decisions.

## Prototype-first amendment - 2026-12-29

Before further development, the owner selected locally runnable HTML wireframes/prototypes covering the complete Windows MVP, followed by explicit screen/flow approval. [PROTOTYPE_PLAN.md](PROTOTYPE_PLAN.md) owns inventory and review. JWD-139..150 precede all existing TODO work; completed task status/history remains unchanged. This plans the prototype work and does not implement or approve any screens. Existing business scope, reference styling and Rust/native boundaries remain.
