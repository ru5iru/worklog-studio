# Presentation direction and starter honesty

The only implemented screen is startup diagnostics. Its question: “Can this development build reach the native Rust runtime?” Its largest block is the actual runtime check. Jira connectivity is explicitly Not implemented. No product sample issues, totals, running timer or fake connection state is displayed.

Inventory: one local development workspace; Windows target; Rust core; Tauri bridge; startup check; no account; no worklogs; first JWD-001 task; planned native credentials; planned SQLite. These are the screen's real objects, not fabricated metrics.

Direction: framed-sheet, seed 827296153, selected from framed-sheet and achromatic-ledger because a quiet settings-like screen should separate development context from actionable runtime verification. No redraws. The tinted frame is a low-chroma teal-grey; the sheet stays white. IBM Plex Sans is bundled locally at 400/500/600, IBM Plex Mono at 400 for task keys. The product mark is a small elapsed-bar/ledger glyph; the distinctive element is the explicit native-runtime-versus-browser verification state.

Tokens follow frontend/src/styles.css: 24px spacing, 22px title, 16px section title, 14px body, 12px metadata, 16px sheet radius and 6px controls. At 1440px the grid is 228px context + remaining sheet + 8px outer inset. At narrow preview widths context folds away and the runtime action stays visible. There are no inert navigation items or fake product actions.

The UI owns presentation/focus/input only. No business calculation or credential/network/storage feature is introduced for visual polish. Native state changes will come from typed commands/events. Use semantic labels, visible focus, text rendering of untrusted content, bounded overlays and honest zero/missing/loading/error states.

Baseline renderer screenshots/inspection are recorded in STARTER_VERIFICATION.md when available. They do not verify Windows WebView2, Rust IPC or product scenarios. Future product UI tasks expand this direction and must exercise real actions, not only static screen layouts.

The development SVG and generated desktop icons are provisional local build assets, not an approved release identity. JWD-049 owns final branding/identifier review. The static lint warning for monospace is intentional: IBM Plex Mono appears only on the JWD-001 task identifier, matching the app-screen rule for keys. The rendered inspector reports no failures or warnings at 1440/768/390px.


## Worklog Studio product direction after requirements gathering

The diagnostic name now reads Worklog Studio; layout/assets remain provisional. Historical renderer screenshots predate the rename. Product screens must open a useful local workspace with zero connections, show local Save separately from Publish, label pending/conflict/unknown states and the exact destination account, and expose connection filters without confusing local versus remote totals. Avoid presenting unsupported provider actions as working controls.

Windows includes tray and floating-timer surfaces. Later Android/iOS need deliberate touch layouts, native navigation/file selection and lifecycle controls; resizing the desktop shell alone is not mobile acceptance. Preserve keyboard accessibility on desktop and add mobile screen-reader/touch checks. Final branding and release identity remain a release review.
