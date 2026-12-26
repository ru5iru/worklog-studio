# Provider Adapter Guide (`JWD-059`)

Date: 2026-12-26. Requirements: `FR-028`, `NFR-009`, `NFR-013`.

## Architecture Boundary

- `crates/worklog-core/src/provider.rs` defines the capability-aware `WorklogProvider` trait, `ProviderCapabilities`, `ProviderRegistry`, and provider-neutral DTOs (`VerifiedAccountIdentity`, `ExternalWorkItem`, `AssignedIssuesPage`, `RemoteWorklogItem`, `WriteAuthorizationToken`, `ProviderMutationOutcome`).
- The React frontend **never** dispatches arbitrary HTTP requests or calls provider APIs directly (`check_security_source.py` `SEC-TS-004` forbids `fetch`/`XMLHttpRequest`/`WebSocket` in `frontend/src`). Every IPC command invokes a typed Rust use case bound to a trusted `connection_id`.

## Implementing a New Provider Adapter

1. Implement `worklog_core::provider::WorklogProvider` in a native adapter module under `src-tauri/src/`.
2. Advertise truthful `ProviderCapabilities`. Any unsupported capability (such as `list_transitions` when `supports_transitions == false`) MUST return `Err(AppErrorCode::UnsupportedCapability)` rather than exposing inert UI controls.
3. Require a validated `WriteAuthorizationToken` (`local_id`, `expected_revision >= 1`, `approval_hash`, `attempt_id`) on every mutating method (`create_worklog`, `update_worklog`, `delete_worklog`). Never automatically replay a write after timeout or disconnect; return `ProviderMutationOutcome::NeedsChecking`.
4. Never persist remote worklog history in SQLite; return remote worklogs to bounded session memory only.
5. Register the provider descriptor in `ProviderRegistry` and verify it passes the shared contract suite (`crates/worklog-core/tests/provider_contract.rs`).
