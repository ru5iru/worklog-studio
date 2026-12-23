# ADR-0004: Local workspace and bundled provider adapters

Date: 2026-12-23. Status: accepted owner direction; implementation pending.

## Context
The owner requires a publicly downloadable personal worklog manager independent of Jira, multiple service accounts, and later Android/iOS. The old plan made Jira identity/worklogs central.

## Decision
Use one local profile with provider-neutral local projects/tasks/worklogs and connection-scoped external references. Keep application IPC distinct from a capability-aware Rust provider interface. Bundle adapters in app updates; Jira is first. Keep OS functions behind adapters and core free of Tauri/OS/provider JSON.

## Alternatives
A Jira-shaped core would force new services to mimic Jira. A universal no-code API mapper or runtime plugins would add configuration/trust/distribution machinery that the owner did not select. Retain the selected Rust/Tauri stack; mobile targets need real artifacts and separate platform behavior.

## Consequences and verification
Local use needs no provider or hosted account. No multi-device app sync is added. A synthetic non-Jira contract adapter must prove model independence without appearing as a real integration. JWD-058/JWD-059/JWD-015 own native wiring and local-first walkthrough; later target gates own Android/iOS evidence.

## 2026-12-23 critique amendment

Core IDs/ports remain provider neutral. JWD-090 proves the local milestone before Jira. Provider worklog reads are transient; active staged changes and minimal associations are durable. See ADR-0007/ADR-0008.
