# Synthetic tooling verification examples

**Status: `tooling-verified` (JWD-093).** These five small diagrams are **synthetic notation examples** proving that Worklog Studio's pinned local PlantUML MIT `1.2026.10` (Smetana) and Mermaid `13.0.0` (headless Edge/Chrome) renderers produce legible SVGs offline without public uploads or remote includes. **They are tooling evidence only, not Worklog Studio application design.** Actual Windows design views live in `DIAG-G01`–`DIAG-G17` (`JWD-094`–`JWD-110`).

## TOOL-01 — Synthetic UML Use Case (`plantuml-uml`)

- Source: [synthetic-use-case.puml](synthetic-use-case.puml) | Rendered SVG: [synthetic-use-case.svg](synthetic-use-case.svg)
- Text alternative: A primary user invokes `Create Local Item`, `Export Summary`, and `Sync Optional Copy` inside a synthetic system boundary. `Create Local Item` and `Sync Optional Copy` both `<<include>>` `Validate Input`. `Sync Optional Copy` `<<extend>>`s `Export Summary` and interacts with a supporting `External Service` actor.

![Synthetic UML Use Case](synthetic-use-case.svg)

## TOOL-02 — Synthetic Chen / EER (`plantuml-chen-eer`)

- Source: [synthetic-chen-eer.puml](synthetic-chen-eer.puml) | Rendered SVG: [synthetic-chen-eer.svg](synthetic-chen-eer.svg)
- Text alternative: Entity `ITEM` (`item_id` key, `title`, `duration_sec`) has an N-to-N relationship `TAGGED` with entity `TAG` (`tag_id` key, `label`). `ITEM` has a disjoint (`d`) specialization into `LOCAL_ITEM` (`local_note`) and `REMOTE_ITEM` (`remote_ref`).

![Synthetic Chen / EER](synthetic-chen-eer.svg)

## TOOL-03A — Synthetic UML Sequence (`plantuml-uml`)

- Source: [synthetic-sequence.puml](synthetic-sequence.puml) | Rendered SVG: [synthetic-sequence.svg](synthetic-sequence.svg)
- Text alternative: `User` submits a local entry to `UI Shell`, which calls `save_entry(dto)` on `Core Service`. `Core Service` validates bounds; in the `valid input` branch it commits to `Local Store` and returns `Ok(saved_id)`; in the `invalid input` branch it returns `Err(ValidationError)` and preserves the draft.

![Synthetic UML Sequence](synthetic-sequence.svg)

## TOOL-03B — Synthetic UML State Machine (`plantuml-uml`)

- Source: [synthetic-state.puml](synthetic-state.puml) | Rendered SVG: [synthetic-state.svg](synthetic-state.svg)
- Text alternative: Starts in `Draft`, transitions via `stage_change` to `PendingReview`, which can return to `Draft` on `cancel_or_edit` or enter `Sending` on `confirm_exact [revision matches]`. `Sending` transitions to `Confirmed` on `remote_ack [atomic cleanup]` or `NeedsChecking` on `timeout_or_drop [unknown outcome]`. `NeedsChecking` resolves to `Confirmed` or returns to `PendingReview`.

![Synthetic UML State Machine](synthetic-state.svg)

## TOOL-04 — Synthetic Mermaid Crow's-Foot ERD (`mermaid-erd`)

- Source: [synthetic-erd.mmd](synthetic-erd.mmd) | Rendered SVG: [synthetic-erd.svg](synthetic-erd.svg)
- Text alternative: `PROFILE` (`profile_id` PK, `display_name`) owns zero-or-more `PROJECT` (`project_id` PK, `profile_id` FK, `name`), which groups zero-or-more `WORK_ITEM` (`item_id` PK, `project_id` FK, `duration_seconds`), which confirms zero-or-one `RECEIPT` (`receipt_id` PK, `item_id` FK, `confirmed_at_utc`).

![Synthetic Mermaid Crow's-Foot ERD](synthetic-erd.svg)
