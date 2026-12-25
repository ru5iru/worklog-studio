# Standalone Desktop Authentication Applicability Assessment (`JWD-073`)

Date: 2026-12-25. Task: `JWD-073`. Base: accepted `main` (`5c03b05`).

**Assessment status: `UNRESOLVED` for public third-party distribution; `SUPPORTED` technically for direct personal REST access.** This document provides a dated primary-source assessment of Atlassian Jira API-token and Personal Access Token (PAT) authentication guidance for Worklog Studio's independently distributed Windows desktop model (zero Atlassian Marketplace listing, zero third-party backend/relay, user-owned tokens stored locally in Windows Credential Manager, direct HTTPS from device to user's Jira instance).

> **Scope and honesty boundary:** This assessment declares **neither vendor approval nor a proven prohibition** for an independently distributed local-credential desktop client. API-token / PAT authentication remains the planned MVP path (`D-060`). Unresolved applicability is a **public-release owner decision** (`JWD-049`/`JWD-051`), **not** a claim that Rust/Tauri or local/offline development is blocked. No OAuth 2.0 (3LO) implementation, hosted helper service, Marketplace registration, or provider contact is performed here.

## 1. Policy Boundaries vs. Standalone Local-Credential Desktop Model

Primary Atlassian documentation checked on **2026-12-25** draws distinct boundaries across three categories:

| Category | Primary Atlassian Source | What It Governs | Applicability to Worklog Studio |
| --- | --- | --- | --- |
| **Atlassian Marketplace Cloud Apps** | [Marketplace Security Requirements](https://developer.atlassian.com/platform/marketplace/security-requirements/), [Jira Cloud Security Overview](https://developer.atlassian.com/cloud/jira/platform/security-overview/) | Commercial/ecosystem apps listed on Atlassian Marketplace (Forge or Connect). Explicitly prohibits collecting raw user API tokens or bypassing Marketplace auth frameworks. | **Does not directly apply** — Worklog Studio has no planned Marketplace listing (`D-060`). |
| **General Jira Cloud REST Auth & Third-Party Integration Guidance** | [Basic Auth for REST APIs](https://developer.atlassian.com/cloud/jira/platform/basic-auth-for-rest-apis/), [Third-Party Integration Guidance](https://www.atlassian.com/blog/developers/building-secure-and-scalable-integrations-our-guidance-for-third-party-apps), [OAuth 2.0 (3LO) Apps](https://developer.atlassian.com/cloud/jira/platform/oauth-2-3lo-apps/) | Recommends Basic Auth + API tokens for personal scripts, CLI tools, and simple REST clients, while directing distributable multi-user/commercial integrations toward a single registered OAuth 2.0 (3LO) app and discouraging apps from instructing end users to paste personal API tokens. | **Ambiguous / unconfirmed** for an open/manual-download, zero-backend local desktop client where the user's token never leaves their own Windows device or touches any developer-operated server. |
| **Jira Data Center / Server PATs** | [Using Personal Access Tokens](https://confluence.atlassian.com/enterprise/using-personal-access-tokens-1026032365.html) | Recommends user-created Personal Access Tokens (`Authorization: Bearer <pat>`) for external scripts and desktop/CLI clients calling self-hosted Jira Data Center REST APIs. | **Directly supported** by self-hosted customer instance administrators (subject to each customer's own PAT policy). |

**Key conclusion:** Technical REST connectivity via API tokens/PATs is documented and supported, and Marketplace cloud-app rules do not apply to an unlisted desktop tool. However, Atlassian's general third-party integration guidance leaves **unconfirmed** whether publicly distributing a standalone local-credential desktop client that asks users to supply their own Atlassian Cloud API token is acceptable without formal clarification or OAuth 2.0. That ambiguity cannot be silently waived or converted into a claim of vendor approval.

## 2. Direct Tenant, Scoped-Token & PAT Endpoint Contracts (Synthetic Fixtures)

All transport contracts below use non-real synthetic fixtures (`https://synth-tenant.atlassian.net`, `synth-cloud-id-0000`, `https://synth-dc.example.invalid`, `user@synth.example.invalid`). Zero real credentials or live endpoints are used.

| Mode | Base Endpoint Pattern | Authorization Header | Identity Verification (`GET`) | Notes & Constraints |
| --- | --- | --- | --- | --- |
| **Jira Cloud — Unscoped API Token** | `https://{site}.atlassian.net/rest/api/3/...` | `Basic base64(email:api_token)` | `GET /rest/api/3/myself` | Direct tenant URL; inherits full user account permissions. |
| **Jira Cloud — Scoped API Token** | `https://api.atlassian.com/ex/jira/{cloudId}/rest/api/3/...` | `Basic base64(email:scoped_api_token)` | `GET /ex/jira/{cloudId}/rest/api/3/myself` | **Must** route through `api.atlassian.com` gateway (direct tenant URL rejects scoped tokens). Requires granular scopes (e.g., `read:jira-work`, `write:jira-work`, `read:jira-user`). `{cloudId}` is bound to the connection record during setup. |
| **Jira Data Center — PAT** | `https://{host}/rest/api/2/...` | `Bearer <personal_access_token>` | `GET /rest/api/2/myself` | Stateless Bearer header (do not exchange for session cookies). Inherits user permissions; instance admins may restrict PAT creation or max TTL. |

### Identity Verification, Expiry & Reconnect Behavior

1. **Identity verification (`JWD-009`/`JWD-011`):** Every new or updated connection verifies TLS (HTTPS only; no redirect credential forwarding, `TM-09`), calls `/myself`, and stores the resolved `accountId` (Cloud) or `key`/`name` (Data Center) + `displayName` + normalized `baseUrl`/`cloudId` in SQLite while keeping the token exclusively in Windows Credential Manager (`TB-3`).
2. **Atlassian Cloud token expiry & inactivity revocation** (per [Manage API tokens for your Atlassian account](https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/), checked 2026-12-25):
   - **Max lifespan:** User-created Cloud API tokens default to **1 year** (configurable from **1 day to 1 year**).
   - **90-day inactivity revocation:** Any user-account Cloud API token (scoped or unscoped) unused for **90 days** is automatically revoked by Atlassian (with an automated email notice at 60 days); each successful API call resets the 90-day timer.
   - **Jira Data Center PATs:** Expiry is configured at creation or capped by instance administrators.
3. **Reconnect & failure handling:**
   - HTTP `401 Unauthorized` (expired, revoked, or rotated token) or `403 Forbidden` (insufficient scopes on a scoped Cloud token or revoked instance access) transitions the connection to `Needs reconnect` without deleting local drafts or receipts (`FR-027`, `FR-034`, `FR-041`).
   - Pending or failed mutations are **never** auto-retried; the user explicitly supplies a replacement token (stored in Windows Credential Manager), re-verifies `/myself` (confirming same account/tenant to prevent cross-account confusion, `TM-03`), and then explicitly confirms any pending publish action.
   - If a scoped token lacks `write:jira-work` (or equivalent worklog write scope), read operations may succeed while publish fails with `403`; the UI surfaces the exact scope/permission mismatch and instructs the user to rotate to a token with worklog read/write scopes.

## 3. Evidence Classification & Public-Release Owner Disposition

| Classification | Findings |
| --- | --- |
| **Supported** | Direct HTTPS REST calls using Cloud unscoped API tokens (`{site}.atlassian.net`), Cloud scoped API tokens (`api.atlassian.com/ex/jira/{cloudId}`), and Jira Data Center PATs (`Authorization: Bearer`) for personal/self-hosted use. |
| **Unsupported / Prohibited** | Listing an API-token-collecting app on Atlassian Marketplace; collecting/transmitting user API tokens to a third-party server; auto-retrying mutations on auth failure; claiming vendor endorsement without written clarification. |
| **Unresolved** | Whether Atlassian considers an unlisted, zero-backend, manually downloaded public desktop tool using user-generated local API tokens compliant with its general third-party integration policy. |

### Required Owner Release Decision (Before `JWD-049`/`JWD-051` Public Distribution)

Before distributing a public Windows installer (`JWD-049`/`JWD-051`), the owner (`ru5iru`) must record an explicit disposition choosing one of:
1. **Owner-authorized provider clarification:** Contact Atlassian through an owner-authorized channel describing the exact zero-backend local-credential desktop architecture and record the written response.
2. **Scoped distribution decision:** Restrict public distribution to personal/self-hosted Jira Data Center PATs or internal/personal use while Jira Cloud third-party policy remains unconfirmed.
3. **Authorized architecture change (`JWD-052`):** If Atlassian explicitly prohibits standalone desktop API-token distribution, open a separate owner-authorized plan/ADR for OAuth 2.0 (3LO) rather than silently waiving a provider prohibition.

## 4. Primary Sources Checked (`2026-12-25`)

- Atlassian Developer: [Basic auth for REST APIs](https://developer.atlassian.com/cloud/jira/platform/basic-auth-for-rest-apis/)
- Atlassian Developer: [Security overview (Jira Cloud)](https://developer.atlassian.com/cloud/jira/platform/security-overview/)
- Atlassian Developer: [OAuth 2.0 (3LO) apps](https://developer.atlassian.com/cloud/jira/platform/oauth-2-3lo-apps/)
- Atlassian Developer: [Security requirements for Marketplace Cloud apps](https://developer.atlassian.com/platform/marketplace/security-requirements/)
- Atlassian Developer Blog: [Building secure and scalable integrations: our guidance for third-party apps](https://www.atlassian.com/blog/developers/building-secure-and-scalable-integrations-our-guidance-for-third-party-apps)
- Atlassian Support: [Manage API tokens for your Atlassian account](https://support.atlassian.com/atlassian-account/docs/manage-api-tokens-for-your-atlassian-account/)
- Atlassian Enterprise / Data Center: [Using Personal Access Tokens](https://confluence.atlassian.com/enterprise/using-personal-access-tokens-1026032365.html)
