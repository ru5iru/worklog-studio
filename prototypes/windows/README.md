# Windows prototype review

Open index.html directly in a browser; no install, build or server. Keep the adjacent scripts, stylesheet and assets together. This is a JWD-139..141 shell, component, startup and local-work prototype increment, not a product build.

- UI-001: workspace shell and proposed daily-work hierarchy.
- UI-054: shared control, row, feedback and nested-dialog styled draft examples.
- UI-002/003/004: styled startup, local-profile and OS-lock drafts with 30 explicit scenarios.
- UI-005..010: six owner-confirmed styled local-work surfaces with 59 named scenarios.
- UI-011..053: planned; no working screen is implied.

Use the left catalogue or hash links such as index.html#UI-054. Search by surface ID, name or task. Browser Back/Forward follows the reviewed surface. Reset clears ephemeral sample inputs and returns to the shell. No data persists after closing/reloading.

The owner confirmed this shell grouping on 2026-12-29: compact top navigation and bottom status bar, Quick Entry/saved work first, compact timer beside them, project management one action away. At the minimum frame the secondary column stacks below the daily-work section. The catalogue is a review tool outside the product frame, not a new product sidebar.

All data is synthetic. No network, credentials, application bridge, business calculations or durable storage. Native behavior, actual validation, provider publication and encrypted backup are not simulated as real operations. Owner confirmed the shell arrangement on 2026-12-29. Styled drafts support Dark/Light/System and compact/comfortable row density. See review.md for contrast proposals and remaining decisions. Final exact-artifact owner approval belongs to JWD-150.

Local fonts: JetBrains Mono 6.0.1 (assets/jetbrains-mono-LICENSE.txt) and IBM Plex Sans 5.3.1, SIL Open Font License, copied from the installed pinned package; license retained in assets/ibm-plex-sans-LICENSE.txt. app-icon.svg is the existing repository provisional application mark. No CDN/assets download/runtime dependency is introduced.

Startup flow confirmed by owner on 2026-12-30, after wireframes and before styling. Scenario selector and hashes such as `index.html#UI-004/enable-failed` are review controls outside the product frame. Setup inputs remain ephemeral through failures/navigation; Reset returns sample values and the shell. Windows verification/storage results are labelled simulations.

Local-work flow confirmed by owner on 2026-12-30 before styling. Review `index.html#UI-005/dst` or `index.html#UI-010/undo-error`. Selected-row context carries explicit start/date/zone/offset and optional project/task into detail, edit and removal; result states select prepared snapshots, not a working database. Navigation/save-failure retain ephemeral typed drafts; Reset clears them. A destination remains unpublished, local removal never deletes provider records, and only explicit Undo restores its sample. Project/task archive results preserve selected context.
