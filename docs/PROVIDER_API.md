# Provider integration API

Status: planned Rust contract, implemented by JWD-059 and the Jira tasks. There is no working adapter registry/client yet. New integrations ship as bundled Rust code in app updates. No runtime plugin loader or generic user-configured HTTP mapper is planned.

## Two interfaces

The application API is typed IPC from the presentation layer into Rust use cases. The provider API is a Rust interface used by those use cases to communicate with external services. An API layer does not imply an HTTP server. Core worklog rules operate on neutral entities and never construct Jira URLs/JQL/ADF or inspect raw provider JSON.

## Neutral contract

| Operation | Contract |
| --- | --- |
| describe capabilities | Stable provider key and version; identity, read, create/update/delete worklog support; optional estimates, transitions, query/search and conditional revisions |
| verify connection | Input credentials transiently, verify remote identity/resource, return safe account metadata and supported capabilities; secret persistence is separate |
| search/find work items | Typed provider-independent references, paging/completeness and query validation; missing capability is explicit |
| list worklogs / refresh record | Complete collection or typed incomplete result; stable connection-scoped IDs, authors, normalized content and provider version when available |
| preflight change | Fetch latest supported state, compare to baseline and optional conditional version; report conflict or missing conditional-write support |
| publish create/update/delete | Execute only reviewed native intents; return confirmed receipt, known rejection or outcome unknown, including known IDs |
| optional transition/estimate | Expose real provider capabilities; preserve Jira-specific policies inside its adapter rather than requiring every provider to mimic Jira |

Application-owned split orchestration uses supported provider mutations and journals each step; providers can explicitly reject unsupported operations. Transport pagination/retry bounds remain centrally reviewed. A provider without a worklog write API may be read-only or unsupported for publishing; do not simulate successful writes. Transport status alone does not prove mutation outcome.

## Required identity and safety

Keep remote-author identity and distinguish personal-user collections from all-author inspection. Only verified-user worklogs enter personal totals. Detect duplicate connections for the same profile/provider/resource/verified user.

Use `ProfileId`, `ConnectionId`, `LocalWorklogId`, `ExternalWorkItemRef` and opaque external worklog IDs. Display keys are never global IDs. A connection selects a registered provider and a reviewed endpoint/auth mode; the renderer cannot supply an arbitrary URL, header, request body or credential lookup key.

Verify ownership and local revision, enforce the one-target constraint and check connection generation. Credentials are retrieved in native code per connection and redacted from errors/events. Bound response size, pagination, retries and global concurrency; serialize same-connection/issue estimate writes. Cancellation after send can still yield an unknown outcome. There is no exactly-once guarantee.

## Adding a connector

1. Record the real provider's supported operations, official API/authentication terms, permissions, ID formats, pagination, limits and error semantics in an ADR/source inventory.
2. Implement the contract in a separate adapter module/crate, plus native credential/endpoint policy. Add no provider-specific fields to core entities unless a demonstrated shared requirement warrants it.
3. Pass the shared synthetic contract suite and provider tests: colliding IDs, incomplete pages, permission/rate-limit failures, commit-before-disconnect, unsupported capability, remote edit/deletion and credential rotation.
4. Register the bundled adapter and capability-driven connection/selection UI through a named task. Exercise it through the actual local-save/review/publish surface; do not claim integration from unit tests alone.
5. Update contracts, security/privacy, THIRD_PARTY, release compatibility and evidence. Ship only after owner review in an app update.

JWD-059 uses a second non-Jira fake provider in tests to demonstrate core independence; that fake is not offered as a working product integration.

## First provider

Jira Cloud preserves the reference email/API-token connection and worklog/query/estimate/transition semantics. Validate direct tenant versus scoped-token gateway modes in JWD-073; no arbitrary proxy or generic gateway fallback. Browser OAuth is LATER. Current public-distribution compatibility is unresolved; see [release gates](RELEASE.md) and [research](RESEARCH_NOTES.md).
