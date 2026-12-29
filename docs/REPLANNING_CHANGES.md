# Replanning changes

Purpose: retain dated planning changes and identify the latest approved direction. Update when: an owner-authorized plan revision changes scope/dependencies.

## Historical SSDLC revision (2026-12-24)

The following SSDLC section retains its capture-time TODO counts, next-task references and limits. Current state is in CURRENT_STATE.md; the later reference-style section below records the 2026-12-28 revision.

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


## 2026-12-28 - Reference visual and wireframe adoption

Owner request: assess both applications, document the style guide first, update the plan/related docs and preserve completed task status. Inspected accepted Studio main c055428 and canonical reference bc99b2b. The guide was written before changing TASKS.json.

- Add NFR-021 without changing any of the 74 existing requirement objects.
- Add six TODO tasks in phase 5 before JWD-030: JWD-126 tokens/themes/type; JWD-127 primitives/icons; JWD-128 shell/local screens; JWD-129 issue/publication/conflict/recovery views; JWD-130 main/floating timer and lifecycle UI; JWD-131 reference-style/native regression acceptance.
- Add JWD-131 as a prerequisite of TODO JWD-030. No completed dependency is changed; old Summary dependencies remain and the graph stays sequential/topological.
- Add style acceptance/verification to 37 existing TODO UI/phase/release/mobile tasks. JWD-043 explicitly owns durable theme/density and removes session-only JWD-126 stand-ins; JWD-045 consolidates full-MVP visual/accessibility consistency. No implementation, asset download or package choice is performed.
- Preserve all 125 old IDs/statuses and all 77 non-TODO task objects exactly; all six additions remain TODO. Totals: 131 tasks, 77 DONE/54 TODO, 111 MVP/20 LATER, 75 requirements. No task is reopened, superseded, deleted or completed.
- STYLE_GUIDE owns reference tokens/components/acceptance; DESIGN owns exact source-screen adaptations. Update active requirements/architecture/parity/testing/agent/start/status/gap docs and README, preserving historical task evidence. Archive exact pre-style tracker and DESIGN. The documentation renderer receives only a stale all-TODO prose correction; rendering logic and application behavior stay unchanged.

[Pre-style tracker](history/2026-12-28-pre-ui-style-TASKS.json), [pre-style design](history/2026-12-28-pre-ui-style-DESIGN.md) and [verification](evidence/UI_STYLE_PLANNING_VERIFICATION.md) establish the boundary. No new diagrams are required because domain/data/interaction contracts are unchanged. Future actual routing changes update their diagram sources/renders in-task. No remote Git/settings, credentials/provider writes, signing or release work is authorized/performed by this update. JWD-126 is next only after owner acceptance/integration.

## 2026-12-29 - Corrective UI and compact floating timer

Owner request: add tasks/reference-document corrections for the review findings and an oversized floating timer; preserve completed status. Inspected clean main 7bcdf16 and reference bc99b2b. The preceding audit found substantial visual adoption, while source-backed interaction/contrast issues and owner timer-size feedback remain. This branch changes documentation/planning only.

- Add seven MVP maintenance TODOs JWD-132..138 in phase 6 before JWD-042: stable modal focus; current native date/zone context and readable timestamps; dirty-note protection; keyboard list/drawer; accessible contrast; compact native floating timer; focused Today/templates/timer composition.
- Extend TODO JWD-042 with JWD-132/133/134/135 prerequisites, TODO JWD-043 with JWD-133/137, and TODO JWD-045 with all seven corrections. Add acceptance/verification to those plus TODO JWD-046/050. Preserve every original dependency/criterion as well as all 131 original statuses and 95 DONE task objects.
- Reuse JWD-045/046/050 for consolidated acceptance rather than inventing another walkthrough. New working compact dimensions are engineering targets pending native measurement and visual review, not an owner-selected pixel-perfect design or an implemented fix.
- Keep all 75 existing requirement objects unchanged. Totals: 138 tasks, 95 DONE/43 TODO, 118 MVP/20 LATER. First eligible in file order after owner integration: JWD-132.
- Update STYLE_GUIDE/DESIGN, current inventory/findings/gaps, specification/architecture/interface-coverage note, test strategy/parity, decisions/instructions and README; regenerate IMPLEMENTATION_ROADMAP. No product source/test/tool/CI/dependency/diagram implementation change. Actual flow changes update affected diagrams in the implementing task.

The [pre-correction tracker](history/2026-12-29-pre-ui-ux-TASKS.json) is byte-equal the accepted base and independently captured temporary baseline. [Verification](evidence/UI_UX_REPLANNING_VERIFICATION.md) records history/scope/structural results and native limits. Preserve every earlier history/evidence record. No commit, push, merge, live account action, dependency installation or hosted setting change is part of this request.

## 2026-12-29 - Separate Windows HTML prototype task set

Owner selected HTML prototypes and requested all screens identified/planned before any further development. Input is accepted clean main fd11b91, including the prior corrective plan merged through PR #9. This new branch is docs/plan-windows-html-prototype and changes planning/documents only.

- Add NFR-022 without changing any of the 75 old requirement objects.
- Add 12 TODO tasks JWD-139..150: offline shell/catalogue; launch/lock; Today/projects/entries; timer/floating/lifecycle; connections; Issues/notes; maintenance staging; Pending/recovery; Summary/CSV; tools; settings/backups/OS proxies; independent review and explicit exact-artifact owner approval.
- PROTOTYPE_PLAN inventories 54 review surfaces (not separate pages), all 44 active MVP FRs, applicable state/keyboard/viewport coverage and S1..S12 journeys. No HTML/prototype/source asset is created now.
- Insert the prototype task set before the first pending product task. All 43 old TODOs gain JWD-150 as a prerequisite; statuses, old prerequisites and all other fields remain identical. All 95 DONE objects remain exact. Keep existing phase labels; optional/later scope remains later.
- JWD-150 requires explicit owner approval and implementation-delta alignment. Any needed future implementation follow-ups use new IDs above 150 and stay gated; a green build, merge or planning approval is not design approval. Product/native/security/release gates remain in force.
- Totals: 150 tasks, 95 DONE/55 TODO, 130 MVP/20 LATER and 76 requirements. First eligible after plan acceptance/integration: JWD-139. Update relevant specification/requirements, design/style/architecture, state/gaps/analysis, testing/parity, decisions/agent prompts/README and generated roadmap.

The [pre-prototype tracker](history/2026-12-29-pre-html-prototype-TASKS.json) preserves the accepted input and independent temporary snapshot. [Verification](evidence/HTML_PROTOTYPE_PLANNING_VERIFICATION.md) records checks and limits. No task execution, commit/push/merge, provider operation, dependency/tool/CI change, actual diagram-status advancement or prototype/design/native acceptance is part of this planning request.
