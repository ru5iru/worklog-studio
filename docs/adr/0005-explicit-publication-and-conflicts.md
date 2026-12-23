# ADR-0005: Explicit publication of local desired state

Date: 2026-12-23. Status: accepted owner direction; implementation pending. Supersedes Jira-only authority/immediate-save assumptions in ADR-0002 while retaining its SQLite/journal/unknown-outcome safety.

## Decision
Save new work and edits/splits/deletions locally, then explicitly publish selected revisions to zero or one external destination per worklog. Keep baseline, local desired and latest remote representations. Match confirmed publication receipts during import so reports count one entry once. Detected conflicts require user comparison/resolution.

## Alternatives and consequences
Immediate writes and automatic background publication were rejected by the owner. A local transaction cannot make a remote split atomic. Provider conditional writes are used where supported; otherwise comparison is best effort and residual races remain. Unknown outcomes are not confirmed rejection and cannot be replayed blindly.

Timer Save now means successful local draft persistence; it resolves the timer independently of later publication. Undo before published deletion cancels the pending deletion; after confirmed deletion it creates a new draft recreation and later remote ID. Issue status transitions remain separate explicit online actions.

## Verification
Record zero external writes for save/stage/import/restore; selected-only sends, conflict resolution, lost acknowledgements, partial splits, and receipt deduplication through real native surfaces. JWD-013/JWD-065/JWD-067/JWD-068 and maintenance tasks own acceptance.
