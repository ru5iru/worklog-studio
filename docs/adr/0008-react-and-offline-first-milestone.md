# ADR-0008: React presentation and the first offline milestone

Date: 2026-12-23. Status: owner-confirmed direction; implementation pending.
Refines ADR-0001's provisional vanilla frontend choice; Rust/Tauri authority remains accepted.

## Context

The planned forms, inspectors, nested overlays, reporting grids and shared timer surfaces need a coherent component/presentation-state model. The owner chose React + TypeScript after considering frontend overhead versus maintainability, and chose an offline usable milestone before Jira.

## Decision

Use React + TypeScript on Vite for product presentation, with Bun and its text lockfile. JWD-087 resolves reviewed exact dependencies; planning does not install React or edit the starter. Rust still owns validation, aggregation, credentials, networking, persistence and exports.

Deliver local save -> saved list/daily total -> restart as phase 1 with JWD-090 real native acceptance. Then expand to per-entry Jira publication, cleanup and guided recovery. Full public-release scope remains required.

## Alternatives and consequences

Vanilla TypeScript has lower minimum framework overhead but requires more manual UI coordination for this scope. React adds runtime/bundle/rendering costs; neither approach changes the planned SQLite data model or removes Tauri's WebView. No quantitative performance advantage is claimed. Keep UI state local, bound DTOs/history and isolate timer rendering; establish native measurements and justified budgets.

## Verification

JWD-087 proves React/native bridge and dependency locking. JWD-088/JWD-090 prove the offline milestone and record actual production Windows startup, idle resource and local-save/list measurements. JWD-037/JWD-050 widen workload/target evidence.
