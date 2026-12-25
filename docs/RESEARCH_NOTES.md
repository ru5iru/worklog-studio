# Feasibility research for the requirements revision

Access date: 2026-12-23. These are primary-source documentation observations, not native build, provider approval or live compatibility evidence. Existing pinned dependencies were retained; no product encryption/network/mobile dependency was installed by this revision.

| Source | Observation and planning consequence |
| --- | --- |
| [Tauri 2](https://v2.tauri.app/) | Lists Windows, Android and iOS support. Keep the selected stack and portable Rust core; no claim of mobile readiness. |
| [Mobile plugin development](https://v2.tauri.app/develop/plugins/develop-mobile/) | Native mobile integration can use Kotlin/Swift and shared Rust code. Keep OS functionality behind adapters. |
| [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) | Android has its own SDK/NDK toolchain; iOS development requires macOS/Xcode. Later target tasks must produce real artifacts. |
| [Apple background execution](https://developer.apple.com/documentation/uikit/extending-your-app-s-background-execution-time) | Background apps can be suspended. Persist timer state and verify lifecycle recovery rather than assuming continuous execution. |
| [Android background tasks](https://developer.android.com/develop/background-work/background-tasks) | Background work is constrained and requires suitable platform APIs. Mobile notifications/background behavior need separate acceptance. |
| [Windows user verification](https://learn.microsoft.com/en-us/uwp/api/windows.security.credentials.ui.userconsentverifier) | Verification availability and desktop-specific invocation must be checked for the optional app lock; this does not prove file encryption. |
| [Jira API-token authentication](https://developer.atlassian.com/cloud/jira/platform/basic-auth-for-rest-apis/) | Documents email/API-token REST calls, and includes restrictions on apps collecting user tokens. Direct technical connectivity does not establish supported public distribution. |
| [Atlassian third-party guidance](https://www.atlassian.com/blog/developers/building-secure-and-scalable-integrations-our-guidance-for-third-party-apps) | Directs distributable integrations toward a vendor-owned registered OAuth app. Exact applicability/approved path for this local desktop deployment needs JWD-073 evidence. |
| [Jira OAuth](https://developer.atlassian.com/cloud/jira/platform/oauth-2-3lo-apps/) | Documented token exchange and refresh require a client secret. A supported fully on-device browser-sign-in flow was not confirmed. Owner explicitly deferred browser sign-in; no helper is assumed. |
| [Rust age library](https://docs.rs/age/latest/age/) | Provides an existing file-encryption implementation including human-passphrase mode. Candidate only; release suitability, exact version/provenance/license and target compatibility require JWD-069. No custom format or primitives are planned. |

## Critique clarification: deployment and evidence limits

Rechecked primary documentation on 2026-12-23. The owner clarified that Worklog Studio is an independent local desktop tool, not a planned Marketplace listing. The Marketplace security page explicitly addresses Marketplace cloud apps. The general REST authentication page also contains broader token-collection guidance without resolving this exact device-local desktop scenario. Together these establish an applicability question, not a verified approval or proven desktop prohibition.

Sources: [Marketplace security requirements](https://developer.atlassian.com/platform/marketplace/security-requirements/), [REST authentication guidance](https://developer.atlassian.com/cloud/jira/platform/basic-auth-for-rest-apis/), [third-party integration guidance](https://www.atlassian.com/blog/developers/building-secure-and-scalable-integrations-our-guidance-for-third-party-apps).

JWD-073 has no native prerequisite and records the standalone desktop assessment before public release in [AUTH_APPLICABILITY.md](AUTH_APPLICABILITY.md) (evidence: [JWD-073.md](evidence/JWD-073.md)). It is not an ancestor of native/offline product work. Keep the selected API-token approach; do not infer Marketplace registration, mandate OAuth/hosting, claim approval or contact a provider without authorization. If applicability is unresolved or unsupported, owner disposition is required before public distribution.

## Frontend choice and resource verification

[Tauri's process model](https://v2.tauri.app/concept/process-model/) separates native core/global state from the platform WebView. [Frontend guidance](https://v2.tauri.app/start/frontend/) supports framework choice. The owner selected React + TypeScript for interface maintainability while Rust remains authoritative.

[React's performance guidance](https://react.dev/learn/react-compiler/introduction) describes rerender optimization and profiling. This is not an application benchmark or a decision to add a compiler/plugin now. Vanilla has less minimum framework code; actual installed size, idle memory and interaction cost depend on the production application and assets. JWD-087 selects/locks actual versions; JWD-090/JWD-037/JWD-050 establish measured evidence and budgets.

The owner rejected permanent historical worklog import to limit storage, then selected on-demand memory history for broader reports and confirmed removal of full published local content. These are product choices from the interview, not claims that SQLite capacity or a measured dataset forced them.

Backup format/key and optional OS verification remain technical feasibility gates. Portable core organization is not evidence of Android/iOS compilation. No native installation, real credentials, provider contact, external app registration or publication was performed by this research/docs revision.

## SQLite cleanup and storage expectations

The [official SQLite VACUUM documentation](https://sqlite.org/lang_vacuum.html), checked on 2026-12-23, explains that deletion commonly leaves reusable free pages and that compaction can reduce file size with I/O/free-space trade-offs. Removing completed rows therefore does not promise an immediate file-size reduction or forensic erasure. JWD-013 measures repeated cleanup/database/WAL behavior and records an evidence-based reuse/checkpoint/compaction policy. Backup payloads serialize allowed logical records from a consistent snapshot, excluding unreachable remnants; no unencrypted backup artifact or custom cryptography is introduced.
