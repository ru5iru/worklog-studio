# Replanning changes

Date: 2026-12-24. Accepted input: 87cf482608b454a344b55043ed07bc2d1dc3c79f. Owner request: identify all relevant design diagrams, plan them and add tasks. Branch: docs/plan-design-diagrams. Scope: diagram inventory, canonical backlog/roadmap, documentation/instructions and planning verification. No application implementation, diagram creation, dependency/tool installation, commit/push/merge or publication.

## Additions

| Work | New tasks | Release / placement |
| --- | --- | --- |
| Diagram conventions, catalog, local rendering and freshness checks | JWD-093 | MVP, phase 0 |
| Context/container, use cases, components/packages and domain model | JWD-094 through JWD-097 | MVP, phase 0 |
| Conceptual EER, logical ERD and proposed physical SQLite ERD | JWD-098 through JWD-100 | MVP, phase 0 |
| Security data flows and publication state models | JWD-101/JWD-102 | MVP, phase 0 |
| Offline/startup/lock, Jira/recovery, maintenance, timer, reporting and backup interactions | JWD-103 through JWD-108 | MVP, phase 0 |
| Navigation/activity and deployment/delivery views | JWD-109/JWD-110 | MVP, phase 0 |
| Cross-view semantic/traceability baseline walkthrough | JWD-111 | MVP, phase 0, before product modeling |
| Implemented Windows consistency review | JWD-112 | MVP, phase 7, before installer candidate |
| Platform-specific Android and iOS views | JWD-113/JWD-114 | LATER, existing phases 9/10, before platform spikes |

[DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) is the view/scenario/output inventory; TASKS.json is canonical for task acceptance, dependencies and status. Additive NFR-016 captures the maintained/traceable diagram requirement. No product feature or scope was added.

## Dependency changes

- JWD-001 keeps zero prerequisites: native feasibility does not rely on diagram or product acceptance. JWD-073 remains independent release applicability research with zero prerequisites.
- JWD-003 reads the trust/data-flow design; JWD-004 reads Windows deployment; the backup feasibility spike JWD-069 reads the proposed backup/recovery flow. These remain feasibility proofs, not confirmations of an already working design.
- JWD-058 requires JWD-111 design baseline and existing JWD-005 native feasibility. Every product implementation descendant therefore has an accepted diagram baseline.
- Add explicit first-consumer edges for ports, storage, React/navigation, startup, publication, read coverage, timer, maintenance and backups; all existing dependency edges remain intact.
- JWD-007 reconciles ERD/constraint design with actual migration DDL; existing real phase walkthroughs reconcile their diagrams and observed evidence.
- JWD-112 depends on real Windows tools/security/upgrade evidence and the design baseline; JWD-049 depends on it. Installer/release tasks JWD-049/050/051 update final observed artifact status without a circular dependency.
- JWD-075/JWD-081 require their later platform design task, without making Windows depend on later work.

Phase 0 is renamed Design baseline and native readiness. All other phase labels/numbers remain. Stable dependency/file order places JWD-093 first, followed by the diagram pack/review and native feasibility; native prerequisites are not installed or inferred by planning.

## Preserved history and verification

All JWD-001 through JWD-092 retain TODO status, titles, deliverables, requirement mappings, prior acceptance and verification items, and all original dependency edges. Additions are dependency/acceptance requirements for diagrams; no task was superseded, reopened or marked complete. All 69 previous requirement objects, including retired FR-036/LFR-001/LFR-005, remain identical. New NFR-016 is the 70th requirement.

The exact pre-change tracker is [archived](history/2026-12-24-pre-diagrams-TASKS.json); an independent temporary snapshot/source-hash set was captured before edits. The current tracker has 114 TODO tasks: 94 MVP and 20 later across the existing 11 phase numbers. New IDs exceed JWD-092; subsequent new IDs must exceed JWD-114. The generated roadmap remains derived from JSON. No new planning tools/tests, product source, manifests, locks, fixtures or CI are modified.

See [verification](evidence/DIAGRAM_PLANNING_VERIFICATION.md). Earlier [critique evidence](evidence/CRITIQUE_REVISION_VERIFICATION.md) and history remain frozen. Next eligible task after owner integration is JWD-093; diagrams and toolchain selection/rendering remain TODO.
