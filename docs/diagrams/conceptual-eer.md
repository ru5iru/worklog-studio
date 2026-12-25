# G05 — Conceptual Enhanced Entity-Relationship Model (`DIAG-G05`)

- **Status:** `proposed` (authored by JWD-098; awaiting semantic baseline review in JWD-111 and logical/physical normalization in JWD-099/JWD-100).
- **Owner task:** `JWD-098` | **First consumers:** `JWD-099`, `JWD-058`
- **Requirements:** `FR-021`, `FR-023`, `FR-024`, `FR-027`, `FR-029`, `FR-037`, `FR-038`, `NFR-008`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## Notation legend (Chen / EER)

Rendered via PlantUML `@startchen` (`plantuml-chen-eer`):
- **Rectangles** = strong entities; **double-bordered / `<<weak>>` rectangles** = weak entities whose existence and partial key depend on an identifying owner (`<<identifying>>` diamond).
- **Ovals** = attributes; **underlined `<<key>>`** = primary/partial key.
- **Diamonds** = relationships; **double line (`=`)** = mandatory (total) participation; **single line (`-`)** = optional (partial) participation; `1`/`N` = cardinality.
- **`d` circle** = disjoint specialization.

## 1. Profile, workspace, connections, timer, and tools

- Editable source: [g05-eer-workspace.puml](g05-eer-workspace.puml) | Rendered SVG: [g05-eer-workspace.svg](g05-eer-workspace.svg)
- Text alternative: `LOCAL_PROFILE` owns `LOCAL_PROJECT` (grouping `LOCAL_TASK`), isolated `CONNECTION`, at most one `ACTIVE_TIMER` (identifying weak entity `PAUSE_SEGMENT`), `LOCAL_TOOL_ITEM` (disjoint specialization into `NOTE_ITEM` and `TEMPLATE_ITEM`), and `BACKUP_RECORD`.

![G05 Conceptual EER — Workspace, Connections, Timer and Tools](g05-eer-workspace.svg)

## 2. Drafts, active changes, operations, and minimal receipts

- Editable source: [g05-eer-publication.puml](g05-eer-publication.puml) | Rendered SVG: [g05-eer-publication.svg](g05-eer-publication.svg)
- Text alternative: `LOCAL_WORKLOG` optionally targets at most one `CONNECTION` and optionally stages a `PENDING_CHANGE`, which owns `PUBLICATION_OPERATION` attempts (identifying weak entity `OPERATION_STEP`) and optional unresolved `CONFLICT_RECORD`. Separately, `CONNECTION` scopes `EXTERNAL_WORK_ITEM`, `PUBLICATION_RECEIPT` (retaining `original_local_id` as an attribute value rather than a relationship to `LOCAL_WORKLOG`), and `EXTERNAL_ASSOCIATION`.

![G05 Conceptual EER — Drafts, Active Changes, Operations and Minimal Receipts](g05-eer-publication.svg)

## EER extension assessment (specialization, weak entities, categories)

| EER Construct | Decision & Rationale |
| --- | --- |
| **Weak entities (`PAUSE_SEGMENT`, `OPERATION_STEP`)** | **Used:** Neither has standalone identity without its owner (`ACTIVE_TIMER` / `PUBLICATION_OPERATION`); total participation (`=N=`) through an `<<identifying>>` relationship cleanly captures cascade cleanup. |
| **Disjoint specialization (`LOCAL_TOOL_ITEM` → `d` `{ NOTE_ITEM, TEMPLATE_ITEM }`)** | **Used (disjoint, partial):** Both share profile ownership and titles, while notes carry purpose-bound `linked_file_ref` and templates carry `default_duration` (recents remain a lightweight preference/reference list). |
| **Publication / draft lifecycle states** | **Deliberately NOT modeled as EER subtypes:** A draft moving from `Draft` → `PendingReview` → `Sending` → `Confirmed` is a **state transition** (modeled in `G09 / JWD-102`), not static EER inheritance. Modeling published worklogs as a durable subtype would violate `FR-037` minimal-receipt cleanup. |
| **Categories (union types)** | **Unnecessary:** Every durable entity has a single clear owner (`LOCAL_PROFILE` or `CONNECTION`); inventing union categories would add artificial complexity. |
| **Remote worklog history & report coverage** | **Explicitly excluded from durable EER:** Per `FR-038` and `DATA_MODEL.md`, fetched Jira worklogs and coverage metadata live only in bounded session memory (`G04` `RemoteWorklogSnapshot` / `RangeCoverage`). |

## Mapping to G04 domain glossary and business rules

- `LOCAL_PROFILE`, `LOCAL_PROJECT`, `LOCAL_TASK`, `CONNECTION`, `ACTIVE_TIMER` map directly to `G04` workspace entities; `LOCAL_WORKLOG` corresponds to `LocalWorklogDraft` (at most one `CONNECTION` target per `FR-029`).
- `PUBLICATION_RECEIPT` and `EXTERNAL_ASSOCIATION` are scoped to `CONNECTION` and carry `original_local_id` / `local_project_ref` as values so confirmed full-row cleanup (`FR-037`) leaves zero dangling relationships.
