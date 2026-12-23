# Provider integration API

Planned Rust contract, implemented by JWD-059 and adapter tasks. Adapters ship in application updates. No runtime plugin loader, generic HTTP mapper or application HTTP server is planned.

## Separate application and provider interfaces

Typed IPC invokes native use cases; provider traits translate those use cases into real service operations. Neutral core rules never construct Jira URLs/JQL/ADF or inspect raw provider JSON. Rust resolves trusted profile/connection ownership and retrieves native OS-held credentials.

| Provider operation | Contract |
| --- | --- |
| Capabilities | Stable provider/version and supported identity, read/write, estimates/transitions/query/conditional revision/correlation features |
| Verify connection | Transient input credentials -> verified safe remote identity/resource/capabilities; persistence is separate |
| Find/search items | Connection-scoped neutral references, validated queries and complete or explicitly incomplete paging |
| Read worklogs / current record | Bounded complete requested scope or typed incomplete result; remote ID, author and supported version; session memory only |
| Preflight change | Fresh remote representation compared with the deliberately staged base; unsupported conditional write is explicit |
| Execute confirmed mutation | Exactly the authorized entry/attempt/target; confirmed receipt, known rejection or unknown outcome with known IDs |
| Reconciliation evidence | Known-ID lookup or supported operation marker when available; bounded candidate inspection with uncertainty represented explicitly |
| Optional estimate/transition | Real provider capabilities; Jira-specific estimate/workflow policies remain inside the adapter |

A second non-Jira fake tests neutral contracts but is not exposed as a working product connector. Do not claim a real provider offers idempotency, searchable operation properties or conditional writes without verified support. Lack of correlation support must remain usable through explicit guided/manual reconciliation, not fabricated matching.

## Identity, writes and recovery

Use ProfileId, ConnectionId, LocalWorklogId, entry revision, operation/attempt IDs and opaque connection-scoped remote IDs. A display key or renderer-selected account never grants token access. Enforce one target per entry and duplicate-connection detection for the same verified resource/user.

Each entry/retry needs its own final confirmation. The application atomically claims the entry/revision and journals the exact request before send. No automatic mutation replay, including known rate-limit rejection. Read retries retain bounded policy. A timeout, drop, crash or cancellation after send can leave Needs checking; preserve necessary payload/IDs. Readback failure does not revoke durable confirmed success.

After confirmation, the application owns the atomic minimal-receipt/associations plus completed-payload cleanup transaction. Provider adapters return normalized outcomes; they never maintain an independent durable history cache.

Application split orchestration requires both affected entry approvals before the first ordered request, creates the second part then updates the original, and retains known IDs/unfinished recovery payloads. No remote atomicity or automatic compensating deletion is claimed. Same-connection/issue estimate-changing writes are serialized within global concurrency limits.

Only verified-user worklogs contribute to personal totals; other authors in issue inspection remain read-only memory data. Reconciliation never automatically identifies entries by description/duration/time similarity or equates permission failure with absence.

## Read and persistence policy

Read existing history only for report opening, explicit refresh, affected confirmed publication or user-directed reconciliation. No periodic/tray polling. Bound body/pages/concurrency/memory, preserve last-refresh time and source/range completeness. Clear memory on lock/disconnect/erase/quit and reject late-generation results.

Passive history fetches create no durable historical worklog/snapshot/month-cache rows or automatic backup content. Explicit staging may preserve only a selected active base/desired change until resolution. User-directed CSV can export fetched content intentionally.

## Adding a connector

1. Record official operations, authentication/distribution applicability, permissions, IDs, pagination, limits and outcomes in an ADR/source inventory.
2. Implement the neutral contract and native endpoint/secret policy in a cohesive adapter. Add shared core fields only for demonstrated shared requirements.
3. Pass synthetic contract cases: colliding IDs, incomplete pages, unsupported capabilities/correlation, known rejection, commit-before-disconnect, remote edits/deletions and rotation.
4. Register capability-aware UI through a named task. Exercise local Save, separate per-entry Publish, receipt cleanup/readback and guided recovery through native entry points.
5. Update security, THIRD_PARTY, compatibility and evidence before an approved application update.

## Jira deployment

Jira is optional in the local app and uses email/API tokens initially. This independent desktop tool is not planned for Marketplace distribution. JWD-073 independently assesses broader token-guidance applicability and endpoint/expiry behavior before public release; it does not block native/offline development or silently mandate OAuth/hosting. No provider approval/prohibition is inferred without evidence. See [research](RESEARCH_NOTES.md) and [release](RELEASE.md).
