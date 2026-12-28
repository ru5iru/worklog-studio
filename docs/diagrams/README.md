# Worklog Studio Diagrams

Date: 2026-12-25. Established by JWD-093 under [DIAGRAM_PLAN.md](../DIAGRAM_PLAN.md); baseline-reviewed by `JWD-111` ([DESIGN_BASELINE_REVIEW.md](DESIGN_BASELINE_REVIEW.md)).

**Current state:** Conventions, machine-readable [catalog](catalog.json), [requirement coverage matrix](COVERAGE_MATRIX.md), local rendering toolchain, and synthetic [tooling examples](examples/README.md) are established (JWD-093). All seventeen Windows MVP design groups (`DIAG-G01` through `DIAG-G17`) are now **`reviewed`** under `JWD-111` ([DESIGN_BASELINE_REVIEW.md](DESIGN_BASELINE_REVIEW.md)); the diagram review is not product acceptance. Several product phases are now implemented: see [CURRENT_STATE.md](../CURRENT_STATE.md) and actual task records; unexercised release/backup/mobile scope remains pending. Later mobile groups (`DIAG-L01`, `DIAG-L02`) remain **`later`**. No fake completed application views exist.

## Stable IDs and status lifecycle

- **Windows MVP design groups:** `DIAG-G01` through `DIAG-G17` (owned by `JWD-094` through `JWD-110`).
- **Later mobile design groups:** `DIAG-L01` (Android, `JWD-113`) and `DIAG-L02` (iOS, `JWD-114`).
- **Synthetic renderer proofs:** `TOOL-01`, `TOOL-02`, `TOOL-03A`, `TOOL-03B`, `TOOL-04` (owned by `JWD-093`; tooling evidence only, never product design).

| Status | Meaning |
| --- | --- |
| `planned` | Scheduled in `catalog.json`; no source or SVG artifact is claimed yet. |
| `proposed` | Editable source, rendered SVG, and Markdown explanation exist, awaiting semantic baseline review (`JWD-111`). |
| `reviewed` | Semantically reviewed against requirements and ADRs; not yet reconciled against implemented code. |
| `implementation-verified` | Reconciled against actual implemented code, migrations, capabilities, or phase-walkthrough evidence. |
| `later` | Post-MVP platform scope; not a Windows release prerequisite. |
| `tooling-verified` | Synthetic notation example verifying local renderer compatibility only; not application design. |

## Notation conventions and legends

Use the right notation for each question; do not relabel a C4, ER, EER, DFD, or navigation flowchart as a formal UML diagram:

| Notation ID | Renderer | Used for | Legend / rules |
| --- | --- | --- | --- |
| `plantuml-uml` | PlantUML MIT `1.2026.10` (`-Playout=smetana`) | UML 2.5.1 use-case, component, package, class, state, sequence, activity, deployment | Explicit `<<include>>` / `<<extend>>` stereotypes, explicit guards `[condition]`, transaction boundaries, and error/cancel alt blocks. |
| `plantuml-chen-eer` | PlantUML MIT `1.2026.10` (`@startchen`, `-Playout=smetana`) | Conceptual Enhanced ER (G05) | Entities, `<<key>>` attributes, cardinality (`1`, `N`), specialization disjointness (`d`/`o`) and completeness. |
| `mermaid-c4` | Mermaid `13.0.0` (local headless) | C4 context/container (G01) | Person, software system, container, external system; explicitly note absent cloud/helper boundaries. |
| `mermaid-erd` | Mermaid `13.0.0` (local headless) | Logical/physical crow's-foot ERD (G06, G07) | `PK`/`FK`/`UK` attributes, cardinality crow's feet, explicit separation of RAM-only vs durable tables. |
| `mermaid-dfd` | Mermaid `13.0.0` (local headless) | Security/privacy DFD (G08) | Trust boundaries, external entities, processes, data stores, and data-classification labels. |
| `mermaid-flow` | Mermaid `13.0.0` (local headless) | UI navigation & release artifact flows (G16, G17) | Entry points, cancel/error/locked branches, and explicit pre-release vs implemented states. |

Every authored diagram Markdown file must include:
1. Status banner (`proposed` / `reviewed` / `implementation-verified`), owner task, and linked requirements/ADRs.
2. Links to both the editable source (`.puml` / `.mmd`) and the generated `.svg` (so standard repository viewers render formal UML without plugins).
3. A plain-text alternative/summary, notation legend, assumptions, and expected invariants (never rely on color alone).

## Local rendering and verification commands

Pinned free official renderers are recorded in [tools/diagram-renderers.json](../../tools/diagram-renderers.json) (PlantUML MIT `1.2026.10` with pure-Java Smetana layout + Mermaid `13.0.0` via local headless Edge/Chrome with `securityLevel: 'strict'`). Zero paid services, zero hosted uploads, zero remote `!include` directives, and zero `bun.lock` runtime dependencies.

~~~powershell
# Render all authored diagrams in catalog.json to SVG and refresh sourceSha256
bun run diagrams:render

# Validate catalog, requirement/task/ADR links, forbidden remote includes, and SVG freshness
bun run check:diagrams

# Validate catalog + re-verify syntax of all authored sources with local renderers
python tools/check_diagrams.py --mode check --verify-syntax
~~~

## Planned design inventory

| ID | Group | Owner | Planned output | Notation | Status |
| --- | --- | --- | --- | --- | --- |
| `DIAG-G01` | G01 | JWD-094 | [context.md](context.md), [containers.md](containers.md) | `mermaid-c4` | `reviewed` |
| `DIAG-G02` | G02 | JWD-095 | [use-cases.md](use-cases.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G03` | G03 | JWD-096 | [components.md](components.md), [packages.md](packages.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G04` | G04 | JWD-097 | [domain.md](domain.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G05` | G05 | JWD-098 | [conceptual-eer.md](conceptual-eer.md) | `plantuml-chen-eer` | `reviewed` |
| `DIAG-G06` | G06 | JWD-099 | [logical-erd.md](logical-erd.md) | `mermaid-erd` | `reviewed` |
| `DIAG-G07` | G07 | JWD-100 | [physical-erd.md](physical-erd.md) | `mermaid-erd` | `reviewed` |
| `DIAG-G08` | G08 | JWD-101 | [security-data-flows.md](security-data-flows.md) | `mermaid-dfd` | `reviewed` |
| `DIAG-G09` | G09 | JWD-102 | [publication-states.md](publication-states.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G10` | G10 | JWD-103 | [offline-sequences.md](offline-sequences.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G11` | G11 | JWD-104 | [jira-sequences.md](jira-sequences.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G12` | G12 | JWD-105 | [maintenance-sequences.md](maintenance-sequences.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G13` | G13 | JWD-106 | [timer-lifecycle.md](timer-lifecycle.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G14` | G14 | JWD-107 | [reporting-sequences.md](reporting-sequences.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G15` | G15 | JWD-108 | [recovery-sequences.md](recovery-sequences.md) | `plantuml-uml` | `reviewed` |
| `DIAG-G16` | G16 | JWD-109 | [navigation.md](navigation.md) | `mermaid-flow` | `reviewed` |
| `DIAG-G17` | G17 | JWD-110 | [windows-deployment.md](windows-deployment.md), [delivery-flow.md](delivery-flow.md) | `plantuml-uml` | `reviewed` |
| `DIAG-L01` | Later-Android | JWD-113 | `android-design.md` | `plantuml-uml` | `later` |
| `DIAG-L02` | Later-iOS | JWD-114 | `ios-design.md` | `plantuml-uml` | `later` |

## Synthetic tooling verification examples

See [docs/diagrams/examples/README.md](examples/README.md) for the rendered synthetic notation examples (`TOOL-01` use case, `TOOL-02` Chen/EER, `TOOL-03A` sequence, `TOOL-03B` state, `TOOL-04` Mermaid ERD) proving local PlantUML and Mermaid SVG rendering.
