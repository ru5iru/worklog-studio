# ADR-0001 — Native Rust business core with Tauri presentation

Status: Accepted direction; runtime feasibility pending JWD-001–JWD-005.
Date: 2026-12-23.
Owner approval: the owner requested Rust, then instructed use of the proposed stack and preparation of a new repository.

## Context

The reference application's authoritative rules live in browser JavaScript. The owner wants a new Windows-first desktop app preserving business behavior, with a fresh implementation and possible later platform expansion.

## Options

Reuse-first Electron keeps more code but does not meet the chosen independent-rebuild direction. C#/.NET/Avalonia is viable but the owner prefers Rust. Rust/Iced removes the webview but has a different grid/report UI feasibility profile. Rust/Tauri lets the new webview render while the Rust process owns business rules and native state.

## Decision and rationale

Use Rust core modules independent of Tauri, with narrow native commands/events and a newly built presentation layer. No generic relays or frontend business/storage/network implementations. Vanilla TypeScript/Vite is a reversible starter default, not a mandate to reproduce the old React UI.

## Consequences

Rules are testable without a UI and OS adapters can change later. There are two language/tooling boundaries and IPC/capability tests are mandatory. A webview remains for rendering; that does not put business authority in it. Reconsider the UI shell through an ADR if Windows feasibility fails.

## Verification and review

Only registry/docs research and baseline checks are available at generation time. Real compilation, native IPC, credentials and two-window/lifecycle gates precede product development. No product behavior is accepted by this ADR alone.


## 2026-12-23 requirements amendment

Read ADR-0004 through ADR-0006 and the current REQUIREMENTS_BRIEF/DECISIONS under docs. The owner confirmed a local provider-independent workspace, explicit pending publication, encrypted backups, tray/sleep decisions and later Android/iOS. Earlier Jira-only/immediate-save/sleep assumptions are superseded explicitly; native Rust, SQLite, unknown-outcome safety and actual per-platform verification remain.

## 2026-12-23 critique amendment

Product frontend choice is now React + TypeScript, implemented later by JWD-087. See ADR-0008. This docs revision leaves the actual vanilla diagnostic and all dependency pins unchanged.
