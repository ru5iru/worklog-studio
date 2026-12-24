# Release and recovery plan

Independently distributed personal Windows worklog application; no Jira Marketplace listing is planned. No installer/product release exists. The diagnostic starter keeps bundling disabled and desktop:build uses --no-bundle.

## Windows release gates

- Integrate all 105 MVP tasks and the adapted canonical parity checklist. Native/artifact evidence is mandatory; docs/frontend CI is insufficient.
- JWD-001 proves prerequisites, real Cargo.lock, native compilation and automatic locked checks. JWD-090 first accepts useful offline save/list/daily-total/restart before Jira work.
- JWD-013/015/091/092 prove per-entry confirmation, minimal receipts, confirmed payload cleanup and Needs checking recovery without automatic retry.
- JWD-030 through JWD-037 prove bounded on-demand memory history, complete combined coverage and labelled local-only/offline exports with measured resource behavior.
- JWD-069 through JWD-072/JWD-048 prove established encryption/key integration, Daily/Never/three-copy settings, manual export, interruption recovery and old-draft reconciliation.
- JWD-073 assesses authentication guidance applicability for this standalone local desktop deployment, endpoint modes and expiry/reconnection. It is independent of native/product development. Unresolved/unsupported applicability needs owner disposition before public Jira release; it does not authorize silent OAuth/hosting or a false vendor approval/prohibition.
- JWD-047 reviews actual locked dependencies/licenses/audit disposition, notices, capabilities/CSP and removal of developer/mock/WebDriver authority.
- Owner chooses product license, final identity/icon and signing/distribution policy, then explicitly authorizes publication. Public download does not select an open-source license.

## Artifact acceptance

JWD-049 must deliberately enable packaging and use an installer-producing command. The starter --no-bundle command alone is not installer evidence. Install on a clean supported Windows machine without development runtimes and verify WebView2 handling, launch, upgrade/uninstall/data retention and artifact hashes.

Run S0-S11: local offline work; two sandbox connections; individual confirmation for every entry/retry; receipt/cleanup/readback; guided lost-response recovery; timer/main/floating/tray/duplicate launch; sleep and Quit choices; history requested only on demand; combined/local-only reports and CSV; local tools; lock/disconnect/erase; Never/Daily/configurable three-backup recovery. Include high-DPI/keyboard and real production performance observations.

Live provider calls/writes require a separately authorized disposable sandbox. No signing, publication, remote Git or provider registration/contact is performed by planning. Hosted CI state is unverified here.

## Later releases

The 20 later tasks in phases 8-10 cover separately approved automatic-publication exploration, browser sign-in, selected browser-export import, other desktop platforms and Android/iOS. Automatic publication remains unapproved and may require revisiting per-attempt confirmation; uncertain writes never auto-replay.

Each mobile target needs its own real artifact, credential/file/lifecycle/touch/accessibility/recovery evidence. Shared Rust is portability, not proof of a mobile build. iOS needs macOS/Xcode. No cloud sync or shared cross-device timer is added.

No telemetry, app cloud database, updater service or hosted authentication helper is included. Downloads are manual initially; future boundaries require explicit design/approval.

## Rollback and recovery

A compatible verified encrypted recovery point precedes risky migration/restore. Never is not silently overridden; offer an explicitly approved one-off manual copy or cancel safely. Unsupported newer schemas fail without reset.

Restore/reconnect does not send queued work or resume old timers. Provider-bound drafts are held for remote reconciliation because an old backup can predate successful publication. Code/database rollback cannot undo Jira writes. Preserve known IDs/minimal receipts and review uncertain outcomes before new per-entry confirmation. Logical cleanup never rewrites user exports or promises forensic erasure.

## Source snapshots

Historical starter ZIP evidence is not an installer or a current revision archive. No new ZIP/bundle is requested by this docs update. If later authorized, include only reviewed intended source/docs/config, exclude Git metadata/dependencies/build outputs/credentials/databases/backups, and verify exact membership/hashes. Historical records keep their original results.

## Diagram freshness gate

JWD-112 reviews implemented Windows diagrams before JWD-049, using real schema/interface/phase evidence; proposed installer/signing/distribution remains labelled pending. JWD-049/JWD-050 reconcile delivery/deployment views after installer tests, and JWD-051 verifies final diagram/catalog freshness. The [diagram plan](DIAGRAM_PLAN.md) and NFR-016 define coverage. Android/iOS diagrams are later tasks and cannot block Windows release.

## SSDLC release and maintenance readiness

Follow [SSDLC_PLAN.md](SSDLC_PLAN.md). JWD-047 consolidates current source/secret/dependency/security-regression evidence and threat mitigations with valid finding dispositions. JWD-123 reporting/support policy and JWD-124 triage precede JWD-049 readiness. JWD-049 verifies the chosen integrity/authenticity mechanism under the owner-approved signing/distribution policy; hash equality alone is not publisher authentication. After the actual candidate exists, JWD-122 produces validated component/SBOM/provenance evidence bound to its exact bytes, then JWD-125 rehearses a synthetic incident/manual replacement. JWD-050 requires that evidence; JWD-051 checks exact final identity, support/response readiness and no expired blocking exception. Regenerate evidence after signing/rebuilds. Preserve release manifests and maintenance responsibility without claiming reproducible bytes unless demonstrated. Public contacts, keys/signing, live communications or distribution changes remain owner-authorized; this adds no automatic updater or application telemetry.
