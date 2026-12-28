# Current gaps and requirement traceability

Purpose: identify work still needed after the observed phase-4 implementation.
Update when: an accepted task or owner decision changes the gaps; canonical task state remains TASKS.json.

Assessment baseline: c055428 on 2026-12-28; source and historical evidence reviewed, no fresh native/live Jira execution. [Current state](CURRENT_STATE.md) records implemented scope.

| Gap / observation | Requirement | Disposition / owning tasks |
| --- | --- | --- |
| Teal/light diagnostic styling diverges from the reference palette, themes, mono font and compact controls | NFR-021, NFR-006 | JWD-126/127; STYLE_GUIDE tokens/components |
| Working local/Jira/timer workflows still use diagnostic sections instead of reusable source wireframes | NFR-021 | JWD-128/129/130; DESIGN screen map; existing DONE behaviors remain preserved |
| No reviewed reference-vs-Studio visual contract or comparison gate | NFR-021 | Guide now documented; JWD-131 implements/verifies comparisons before JWD-030. Later UI tasks extend them |
| Active docs describe an obsolete metadata-only starter | NFR-014; planning consistency | Current revision updates active state/design/instructions; historical evidence remains unchanged |
| Full on-demand Summary and selected-scope export remain pending | FR-013 through FR-016, FR-038/039 | JWD-030 through JWD-037; existing local daily totals/readback do not satisfy this scope |
| Personal tools, display persistence and user-facing encrypted recovery remain pending | FR-017 through FR-020, FR-031 through FR-033, FR-043 | JWD-038 through JWD-046 and JWD-070 through JWD-072; use shared style system |
| Release-wide security/license/native/upgrade/install and later platform gates remain | NFR-007 through NFR-012, NFR-019/020 and later requirements | Existing release/expansion tasks remain unchanged except applicable visual acceptance; no new release or remote approval implied |

Local workspace, React/native foundation, multiple connections, exact-entry publish/unknown recovery, timer and maintenance have completed task records; they are not absent features. The remaining visual obligation is additive. Preserve all original statuses/non-TODO task objects. See [repository analysis](REPOSITORY_ANALYSIS.md), [reference parity](REFERENCE_PARITY.md), [SSDLC plan](SSDLC_PLAN.md) and the [exact pre-style tracker](history/2026-12-28-pre-ui-style-TASKS.json).

Older diagram/SSDLC inventories described planning at their capture time; current diagram/security status is in TASKS.json and actual evidence. Neither a rendered diagram nor scanner setup certifies later implementation/release acceptance.
