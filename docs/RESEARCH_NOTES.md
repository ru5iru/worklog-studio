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

## Highest-risk open question

The owner requires public download, direct/local data and Jira API tokens initially. Current vendor guidance raises a compatibility question for distributed integrations. Do not claim that a token technically needing no server resolves this policy question. JWD-073 must obtain an authoritative supported path or return a blocked/no-go result to the owner. Do not contact vendor support or send messages without separate owner instruction.

Backup format/library and OS verification are additional feasibility gates. Cross-platform source organization is not proof of Android/iOS compilation. All real credentials, provider setup, native toolchain installation and remote publication remain outside this planning exercise.
