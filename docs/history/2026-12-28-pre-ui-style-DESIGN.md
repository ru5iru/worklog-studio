# Presentation direction and starter honesty

The only implemented screen is startup diagnostics. Its question: “Can this development build reach the native Rust runtime?” Its largest block is the actual runtime check. Jira connectivity is explicitly Not implemented. No product sample issues, totals, running timer or fake connection state is displayed.

Inventory: one local development workspace; Windows target; Rust core; Tauri bridge; startup check; no account; no worklogs; first JWD-001 task; planned native credentials; planned SQLite. These are the screen's real objects, not fabricated metrics.

Direction: framed-sheet, seed 827296153, selected from framed-sheet and achromatic-ledger because a quiet settings-like screen should separate development context from actionable runtime verification. No redraws. The tinted frame is a low-chroma teal-grey; the sheet stays white. IBM Plex Sans is bundled locally at 400/500/600, IBM Plex Mono at 400 for task keys. The product mark is a small elapsed-bar/ledger glyph; the distinctive element is the explicit native-runtime-versus-browser verification state.

Tokens follow frontend/src/styles.css: 24px spacing, 22px title, 16px section title, 14px body, 12px metadata, 16px sheet radius and 6px controls. At 1440px the grid is 228px context + remaining sheet + 8px outer inset. At narrow preview widths context folds away and the runtime action stays visible. There are no inert navigation items or fake product actions.

The UI owns presentation/focus/input only. No business calculation or credential/network/storage feature is introduced for visual polish. Native state changes will come from typed commands/events. Use semantic labels, visible focus, text rendering of untrusted content, bounded overlays and honest zero/missing/loading/error states.

Baseline renderer screenshots/inspection are recorded in STARTER_VERIFICATION.md when available. They do not verify Windows WebView2, Rust IPC or product scenarios. Future product UI tasks expand this direction and must exercise real actions, not only static screen layouts.

The development SVG and generated desktop icons are provisional local build assets, not an approved release identity. JWD-049 owns final branding/identifier review. The static lint warning for monospace is intentional: IBM Plex Mono appears only on the JWD-001 task identifier, matching the app-screen rule for keys. The rendered inspector reports no failures or warnings at 1440/768/390px.


## Current planned product flows

The unchanged diagnostic name/layout/assets remain provisional; historical screenshots are not product acceptance. JWD-087 introduces React presentation later.

The first usable screen supports zero-provider local entry, a saved-entry list and native daily total, including restart/reopen. Keep local Save distinct from every Jira Publish confirmation.

Pending changes shows local-only/unpublished work, known rejections, detected conflicts and Needs checking distinctly. Each entry has its own final exact account/destination/change confirmation, including bulk entries and retries. Split review separately approves both result entries before either step. Cancelled or changed approval sends nothing.

On confirmed publication, show its receipt/result and remove completed local worklog content. Published history is requested into memory for reports/inspection with source/range completeness and last-refresh time. No permanent imported-history navigation or offline published-history promise. Unavailable requested Jira coverage gives Local entries only; Jira history unavailable and an explicitly labelled local-only CSV action. Unknown amounts remain clearly uncertain rather than silently contributing twice.

Check publication is a guided comparison of retained local work and temporary recent Jira candidates with known IDs/evidence. It is distinct from a detected remote-edit conflict screen. Avoid vague Retry controls on unknown outcomes; linking evidence is read-only, while any later publication needs a new confirmation.

Settings -> Backups defaults to Daily and three successful automatic copies, offers frequency including Never and configurable retention, and keeps manual encrypted export available. Explain that automatic local copies are device-bound recovery and portable password exports support independent transfer. Never is not silently overridden; existing/manual files are not removed merely by disabling automatic backups.

Windows has one instance, main close-to-tray and one Rust timer across main/floating/tray. Active-session Quit offers Save locally and quit, Pause and quit, or Cancel; failed save retains the session/app and successful save never publishes. Reopening a locked instance never unlocks it.

Use visible focus, labelled controls, topmost nested-overlay ownership and app-managed confirmations. Preserve keyboard/high-DPI behavior; later mobile needs deliberate touch/native lifecycle design and actual target acceptance. No new product wireframe/assets or runtime behavior are implemented by this planning update.

## Behavior diagrams before product UI

[Diagram plan](DIAGRAM_PLAN.md) G02/G10-G16 covers use cases, user activities and navigation, including focus/overlay/cancel/error/locked states. JWD-109 creates behavior maps before JWD-087; it does not redesign the diagnostic screen or supply product mockups. The unchanged diagnostic screen still points to JWD-001 as its native-readiness task; the first eligible documentation task is now JWD-115, which defines the security criteria used by the design work.
