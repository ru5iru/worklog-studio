# Requirements gaps and traceability

All product gaps remain planned. No feature or roadmap acceptance is claimed by this revision.

| Gap / decision | Requirements | Owning tasks / surface |
| --- | --- | --- |
| React presentation with native authority | NFR-001, NFR-014 | JWD-087 diagnostics -> product UI |
| Offline profile/project/task/unassigned work | FR-021 through FR-024, FR-045 | JWD-058/060/061/062/063/088/090; local save/list/daily total/restart |
| Startup and durable publication ownership | FR-042 | JWD-089 before JWD-007; JWD-013 atomic claim |
| Multiple connections and neutral provider ports | FR-027, FR-028, NFR-013 | JWD-059/009/064; Connections and target selection |
| Individual confirmation and confirmed cleanup | FR-025, FR-029, FR-037, FR-041 | JWD-013/065/015; each entry and retry, including bulk/split |
| Unknown-send identity reconciliation | FR-040 | JWD-091/092/015; Needs checking -> read-only guided recovery |
| Active edits/deletions/splits and conflicts | FR-026, FR-030 | JWD-067/068 and JWD-021 through JWD-028 |
| Memory-only on-demand reads | FR-038 | JWD-066 before JWD-065; JWD-030 for requested report ranges |
| Combined/local-only scopes and exports | FR-039 | JWD-031 through JWD-037; temporary history plus local unpublished overlays |
| Configurable encrypted recovery | FR-031 through FR-033, FR-043, NFR-012 | JWD-069 through JWD-072/JWD-048; Daily/Never/three-copy defaults |
| Tray/sleep/Quit behavior | FR-034, FR-035, FR-044 | JWD-074/019/020; main/floating/tray |
| Measured performance budgets | NFR-015 | JWD-090 local baseline, JWD-037 reporting workloads, JWD-050 production acceptance |
| Standalone token applicability before public release | NFR-011 | JWD-073 independent research; JWD-049 public candidate gate |
| Mobile and other optional expansion | Active later requirements | Phases 8-10 only after owner selection and Windows release gates |

FR-036 is retired, not silently rewritten: FR-037 through FR-039 replace the permanently imported/published local ledger. All old requirement descriptions/task IDs/statuses and earlier retirements remain. The earlier historical-importer dependency gap is replaced with a transient reader JWD-066 that precedes its first caller. JWD-073 is no longer an ancestor of product development. Full reference functionality remains required before public Windows release.

## Diagram gap

NFR-016 adds a maintainable design/model documentation requirement. Only the architecture sketch and generated task dependency graph currently exist. [DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) G01-G17 maps the missing views to JWD-094 through JWD-110, with JWD-093 authoring, JWD-111 baseline review and JWD-112 implemented consistency review. JWD-113/JWD-114 map later platform design to LFR-006/LFR-007. Each diagram task has explicit outputs/acceptance/verification; existing product task IDs/statuses and product scope are preserved.

## SSDLC gaps

The approved [SSDLC plan](SSDLC_PLAN.md) adds security traceability/threat modeling (NFR-017; JWD-115/116), engineering and continuous checks (NFR-018; JWD-117 through JWD-121), artifact-specific component/provenance evidence (NFR-019; JWD-122) and disclosure/support/triage/response readiness (NFR-020; JWD-123 through JWD-125). Existing JWD-111/047/049/050/051 gain corresponding review/acceptance criteria; later feature tasks extend the initial security corpus. This closes planning gaps only: all 125 tasks remain TODO and no implemented security capability is inferred.
