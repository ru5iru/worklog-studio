# Critique-driven planning revision

Date: 2026-12-23. Accepted input: b29f7f92e982e92640c2dcd34800dbc5b14714e7. Owner authorization: update the plan and documents after the critique decision interview. Branch: docs/plan-critique-decisions. Scope: plans/contracts/instructions, historical snapshots, roadmap renderer and focused planning-tool verification. No application implementation, dependency installation, commit/push/merge or publication.

## Before and after

| Earlier plan | Owner-approved revision |
| --- | --- |
| Vanilla UI provisional | React + TypeScript selected; future JWD-087 owns conversion/dependency locks |
| One combined local/Jira first milestone; basic Summary later | Offline save/list/daily-total/restart accepted first, then Jira |
| Permanent imported/published local ledger | Durable unpublished/active unresolved content, minimal receipts and session-only published history |
| Match known receipt IDs during historical import | Atomic receipt/cleanup plus read-only verification; no-ID unknown creates use guided reconciliation |
| Selected Publish potentially read as batch approval | Separate confirmation for every entry/retry, including bulk and both split results before any step |
| Automatic 429 write retry inherited | Fresh per-entry confirmation before every later write attempt; bounded read retries remain |
| Duplicate launch deferred to timer phase | Single-instance startup before storage/publication and durable atomic publication claim |
| Daily/seven backups proposed | Daily default, frequency configurable including Never, three successful copies with configurable retention |
| Active-timer Quit detail proposed | Save locally and quit, Pause and quit, or Cancel confirmed |
| Public token applicability blocked the first product phase | Standalone desktop deployment clarified; JWD-073 independently gates public release |
| State docs said no remote/uncommitted prior branch | Current base/main/origin distinguished from frozen historical evidence |

## Task and requirement history

Preserve JWD-001 through JWD-086 and all their TODO states. New tasks are JWD-087 React foundation, JWD-088 local list/daily total, JWD-089 startup ownership, JWD-090 offline walkthrough, JWD-091 unknown-outcome service and JWD-092 guided recovery UI. All 92 tasks are TODO: 74 MVP, 18 later.

FR-036 retains its original text/release with an explicit retirement reason. FR-037 through FR-045 and NFR-014/NFR-015 capture new storage/read/recovery/confirmation/lifecycle/milestone/performance contracts. Existing retired LFR-001/LFR-005 remain untouched. No historical requirement is silently rewritten.

Pre-critique TASKS/specification/decisions are archived byte-for-byte as docs/history/2026-12-23-pre-critique-*. Earlier initial snapshots and all prior evidence remain unchanged. No accepted task is reopened, renumbered or retrospectively completed.

## Dependency changes

- Native phase 0 still ends at JWD-005; remove JWD-073 from its dependencies.
- Phase 1 adds React and single-instance startup before storage, moves shared range rules earlier, and ends with JWD-090 offline list/total/restart evidence.
- Jira contract/transport now depend on the accepted offline milestone. Transient reader JWD-066 precedes JWD-065; guided recovery JWD-091/092 precedes JWD-015.
- Remaining MVP phases become 3 timer, 4 maintenance/conflicts, 5 on-demand Summary/export, 6 local tools/backups and 7 public release.
- JWD-073 has no native dependency and directly gates JWD-049 public candidate. Later phases become 8 optional expansion, 9 Android and 10 iOS.
- The generated diagram derives cross-phase edges from actual task dependencies; it no longer assumes the old 0-9 phase layout.

## Explicit derived contracts

Confirmation/content cleanup is atomic locally, not atomically shared with Jira. Active staged remote payloads are a necessary deliberate durable exception; passive history is never persisted. Needs checking remains for possible commits and restored older provider-bound drafts. Unknown amounts are not silently doubled in verified reports.

Per-entry split confirmations are obtained before either ordered step; unfinished groups preserve recovery data. Post-delete Undo content is transient/session limited, so full recreation after restart is not promised by a minimal receipt. Older encrypted snapshots may retain former drafts until rotation. Never is not silently overridden; a risky restore/migration requires an explicitly approved recovery point or safe cancellation.

These are implementation consequences/defaults identified in DECISIONS.md, not additional invented owner confirmations. Performance budgets, exact backup interval menu, library/keys, app-lock availability, license/signing and release applicability still require task evidence.

## Review and next action

See [verification](evidence/CRITIQUE_REVISION_VERIFICATION.md). Review/integrate the exact documentation candidate before starting implementation. The next eligible product task remains JWD-001; no feature task has been executed. No ZIP or remote change is part of this revision.
