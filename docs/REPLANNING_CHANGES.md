# Replanning changes

Date: 2026-12-24. Input: 2040a628bc368780a39b3b676c46eb8b49793370 on the pushed diagram-plan branch; local main is 87cf482. Owner approved the eleven proposed SSDLC tasks and extensions to existing design/security/release tasks. Branch: docs/plan-ssdlc, stacked on docs/plan-design-diagrams; no integration is claimed. Scope: lifecycle/task/documentation revision and verification only.

## New tasks

| Scope | IDs | Placement |
| --- | --- | --- |
| Security requirements and finding policy | JWD-115/JWD-124 | Phase 0; before design/security findings rely on them |
| Threat model/abuse cases | JWD-116 | Phase 0, after G08/JWD-101 and before JWD-111 |
| Engineering hardening and secret detection | JWD-117/JWD-118 | Phase 0, before product expansion |
| Actual-lockfile dependency checks | JWD-120 | Phase 0, after JWD-001 and before JWD-002 |
| Security-focused native/React source analysis | JWD-119 | Phase 1, after actual JWD-087 and before JWD-089 |
| Initial native abuse/bounded fuzz input harness | JWD-121 | Phase 1, before JWD-090; later features extend real coverage |
| Disclosure and supported-version policy | JWD-123 | Phase 7, before JWD-049 candidate readiness |
| Exact candidate SBOM/provenance/retained evidence | JWD-122 | Phase 7, after actual installer JWD-049 and before JWD-050 |
| Synthetic incident/manual patch rehearsal | JWD-125 | Phase 7, after artifact/support/triage readiness and before JWD-050 |

[SSDLC_PLAN.md](SSDLC_PLAN.md) gives outputs, control/standards mapping, risk/tool limits and continuing responsibility. TASKS.json remains canonical for state/acceptance/dependencies; IMPLEMENTATION_ROADMAP.md is regenerated. No additional product feature, security tool, paid service, app telemetry or automatic updater is implemented/selected.

## Existing task extensions

- JWD-095/JWD-101 consume security requirements; JWD-111 requires JWD-116 threat mitigation/residual decisions as well as diagram consistency.
- JWD-001 retains its original content and zero prerequisites; JWD-120 uses the resulting real lockfile and gates JWD-002. JWD-073 retains zero prerequisites and its existing release-only authentication role.
- JWD-089 requires source analysis setup after real React/native setup. JWD-090 requires initial native security evidence, keeping the agreed offline milestone ahead of Jira.
- Later transport/inspection/publication/read, note files, backup/restore and erase consumers extend the initial security corpus and threat evidence in the same feature. Native spikes/React setup record applicable dependency/engineering review without inventing later coverage.
- JWD-047 consolidates source/secret/dependency/security-test findings, threat mitigation and exceptions; no duplicate final audit task is added.
- JWD-049 requires support/triage readiness and checks integrity/authenticity under the owner-selected signing/trust decision. JWD-122 follows real artifact creation to avoid a cycle.
- JWD-050 requires candidate component/provenance evidence and response rehearsal; JWD-051 confirms exact final identity and maintained security/support readiness. Public contact, signing keys, remote administration and live external actions retain owner authorization.

Existing eleven phase numbers/labels and real phase-ending walkthroughs remain. JWD-115 is now first eligible after integration. Continuous checks/triage/advisory/incident work are ongoing practices after initial setup; this plan creates no recurring automation and no fabricated completed incident.

## History and verification

All 114 prior IDs/statuses, 70 requirement objects and previous dependency/acceptance/verification content remain. Task edits are additive dependency/acceptance criteria; no task is superseded, reopened or completed. Add NFR-017 through NFR-020 for design/risk traceability, engineering/continuous checks, artifact evidence and maintenance readiness. New totals: 125 TODO tasks, 105 MVP and 20 later, 74 requirements. Future task IDs exceed JWD-125.

Archive: [pre-SSDLC tracker](history/2026-12-24-pre-ssdlc-TASKS.json), independently captured before edits and compared with 2040a62. Application/tool/configuration hashes are checked against a separate temporary baseline. Prior [diagram evidence](evidence/DIAGRAM_PLANNING_VERIFICATION.md) and all historical records remain unchanged.

See [current verification](evidence/SSDLC_PLANNING_VERIFICATION.md). No application, tool/test, workflow, manifest, lockfile, fixture or CI change is part of this revision. No commit/push/merge, remote settings change, live provider/security test, tool installation, signing or publication is performed. Next task after owner integration: JWD-115; stop at this reviewable plan.
