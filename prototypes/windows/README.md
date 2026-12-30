# Windows desktop prototype 2.0

Open **index.html** directly in Edge. The default is a Windows desktop workspace, with menus, command bar, navigation pane, working content and status. Use **Review screens** at the bottom for the 55-surface catalogue and failure scenarios. Use File/View/Tools/Help or the navigation pane for normal workflows; F1 opens keyboard help. Window controls and OS handoffs are labelled previews.

The [desktop reassessment and inventory](../../docs/DESKTOP_UX_REDESIGN.md) explains all screens, relationships and design changes. Baseline 2.0 supersedes the 1.x website-like compositions. Final design approval remains pending under JWD-150; completed task history below is retained.

# Earlier workflow implementation record

Open index.html directly in a browser; no install, build or server. Keep the adjacent scripts, stylesheet and assets together. This is the complete JWD-139..149 Windows HTML prototype (revision 1.1, all 54 review surfaces UI-001..054), not a product build.

- UI-001: workspace shell and proposed daily-work hierarchy.
- UI-054: shared control, row, feedback and nested-dialog styled draft examples.
- UI-002/003/004: styled startup, local-profile and OS-lock drafts with 30 explicit scenarios.
- UI-005..010: six owner-confirmed styled local-work surfaces with 59 named scenarios.
- UI-011..016: six owner-confirmed styled timer/lifecycle surfaces with 47 scenarios.
- UI-017..019: three owner-confirmed styled connection surfaces with 36 scenarios.
- UI-020..026 (JWD-144): Assigned Issues, Find by key, responsive Inspector, transient worklogs, separate status transition, protected notes and file exchange.
- UI-030..033 (JWD-145): Remote edit/delete/Undo staging, duplicate worklog, split staging (original ID preserved on Part 1) and bulk local creation.
- UI-034..039 (JWD-146): Pending queue, exact per-entry approval, split/bulk outcomes, Base/Local/Latest conflict resolution, Needs checking reconciliation and minimal receipts.
- UI-040..046 (JWD-147): Summary range/KPIs, List, Week, Projects, independent Heatmap, Jira-wide Estimate Report and combined/local-only CSV export proxy.
- UI-027..029 (JWD-148): Worklog templates (Apply prefills only), bounded account-qualified recents and owner-approved Ctrl+K Command Palette (slash "/" excluded).
- UI-047..053 (JWD-149): Preferences, automatic local backups (Daily/Never, 3 copies), portable encrypted export proxy, restore preview/recovery consent, privacy/erase, About/licenses and Windows OS handoff storyboards.

The default entry is the full-window Today workspace. Select **Review screens** in the bottom status bar to reveal the catalogue, scenario, theme and density review controls. Use that optional catalogue or hash links such as index.html#UI-054. Search by surface ID, name or task. Browser Back/Forward follows the reviewed surface. Reset clears ephemeral sample inputs and returns to the shell. No data persists after closing/reloading.

The owner confirmed this shell grouping on 2026-12-29: compact top navigation and bottom status bar, Quick Entry/saved work first, compact timer beside them, project management one action away. At the minimum frame the secondary column stacks below the daily-work section. The catalogue is a review tool outside the product frame, not a new product sidebar.

All data is synthetic. No network, credentials, application bridge, business calculations or durable storage. Native behavior, actual validation, provider publication and encrypted backup are not simulated as real operations. Owner confirmed the shell arrangement on 2026-12-29. Styled drafts support Dark/Light/System and compact/comfortable row density. See review.md for contrast proposals and remaining decisions. Final exact-artifact owner approval belongs to JWD-150.

Local fonts: JetBrains Mono 6.0.1 (assets/jetbrains-mono-LICENSE.txt) and IBM Plex Sans 5.3.1, SIL Open Font License, copied from the installed pinned package; license retained in assets/ibm-plex-sans-LICENSE.txt. app-icon.svg is the existing repository provisional application mark. No CDN/assets download/runtime dependency is introduced.

Startup flow confirmed by owner on 2026-12-30, after wireframes and before styling. Scenario selector and hashes such as `index.html#UI-004/enable-failed` are review controls outside the product frame. Setup inputs remain ephemeral through failures/navigation; Reset returns sample values and the shell. Windows verification/storage results are labelled simulations.

Local-work flow confirmed by owner on 2026-12-30 before styling. Review `index.html#UI-005/dst` or `index.html#UI-010/undo-error`. Selected-row context carries explicit start/date/zone/offset and optional project/task into detail, edit and removal; result states select prepared snapshots, not a working database. Navigation/save-failure retain ephemeral typed drafts; Reset clears them. A destination remains unpublished, local removal never deletes provider records, and only explicit Undo restores its sample. Project/task archive results preserve selected context.

Timer flow confirmed before styling on 2026-12-30. Review `index.html#UI-013/minimum` and `index.html#UI-016/dirty-note`. One ephemeral session is shared across main/floating/review; all elapsed/start/sleep values are prepared. Reset returns the original running sample. Floating frames are 320x96/280x88 logical client previews, excluding browser/OS decoration. No native always-on-top, DPI, tray, sleep detection or actual Quit is performed.

Connections flow confirmed before styling on2026-12-30. Review `index.html#UI-017/empty` and `index.html#UI-018/mismatch`. Tokens are fixed read-only placeholders, identities use .invalid domains, and capabilities/credential removal are simulated. Selected-account outcomes preserve other account membership/status and retain unpublished/Needs checking data. Display labels are ephemeral and Reset restores them. No future provider or Jira OAuth login is presented as working.
