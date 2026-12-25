# ADR-0003 — Windows-first build gates with portable OS adapters

Status: Proposed engineering design implementing the confirmed Windows-first scope.
Date: 2026-12-23.
Owner approval: Windows first, possible later migration; deployment details remain reviewable.

## Context

Windows tooling needs Rust/MSVC/WebView2. The generation machine lacks Rust/Cargo and has no verified MSVC workload. A successful web build cannot establish native compatibility. Other operating systems need distinct credentials/dialogs/packaging verification.

## Options

Claim native readiness from source inspection, silently resolve native dependencies in CI, or explicitly gate native work. The first is false evidence; the second loses reproducibility. A real Cargo-generated lockfile plus a clean locked Windows build is the appropriate gate.

## Decision and rationale

Pin researched direct/tool versions and generate bun.lock now. Do not fabricate Cargo.lock; JWD-001 generates/reviews it with a real toolchain and moves native CI from a separate manual readiness workflow into automatic required checks. Preserve Rust core portability and isolate OS adapters. Use NSIS as a proposed first installer after release review.

## Consequences

The starter is structurally verifiable and its frontend can build, but cannot be labelled a verified executable yet. The first task may require owner-authorized prerequisite installation. Cross-platform support remains LATER with actual per-platform artifacts/tests.

## Verification and review

STARTER_VERIFICATION.md records exact actual results. JWD-005 is owner stop/go on native feasibility. No remote CI, signing, publication or native acceptance is inferred from supplied configuration.


## 2026-12-23 requirements amendment

Read ADR-0004 through ADR-0006 and the current REQUIREMENTS_BRIEF/DECISIONS under docs. The owner confirmed a local provider-independent workspace, explicit pending publication, encrypted backups, tray/sleep decisions and later Android/iOS. Earlier Jira-only/immediate-save/sleep assumptions are superseded explicitly; native Rust, SQLite, unknown-outcome safety and actual per-platform verification remain.

## 2026-12-23 critique amendment

Single-instance ownership is enforced by JWD-089 before storage/publication. Main close hides to tray. Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel. JWD-073 is a public-release applicability check, not a native/offline readiness dependency.

## 2026-12-25 development environment amendment

The owner approved [ADR-0011](0011-ci-build-and-local-runtime.md): Windows CI supplies actual MSVC/SDK compilation and locked native checks, while the standard-user client verifies and runs the exact private development artifact for WebView2/IPC evidence. The client has Rust but no administrator access or local MSVC; that prerequisite check still fails honestly. [NATIVE_READINESS.md](../NATIVE_READINESS.md) defines the required host/client evidence and narrow one-day artifact exception. The original generation-machine observation above remains historical; no browser substitution, signing or public release is approved by this amendment.
