# Worklog Studio style guide

Purpose: define the visual contract for new UI and incremental restyling of existing screens.
Update when: an owner-approved visual decision or an implementation task changes tokens, components, screen adaptations or verified evidence.

## Authority and limits

Owner direction, 2026-12-28: use Jira Time Tracker as the wireframe for reusable screens and preserve its colors, typography and component treatments. Worklog Studio may change navigation/content to support local work, multiple connections and explicit publication. It is not a pixel-for-pixel clone. This guide is the canonical visual contract under NFR-021; [DESIGN.md](DESIGN.md) explains adoption and screen ownership.

Source of truth inspected: canonical React `src/` in `ru5iru/jira-time-tracker`, commit `bc99b2b13779082dd39c276c3737d266677c5f9d`. The frozen standalone HTML is excluded. Resolve original styling in load order: `src/index.css` semantic HSL channels; then globals/page styles; finally `src/styles/workspace.css` semantic aliases and component overrides, as imported by `src/main.tsx`. The older hex declarations in globals.css are overridden and must not be copied as the effective palette. See the [pinned reference source](https://github.com/ru5iru/jira-time-tracker/tree/bc99b2b13779082dd39c276c3737d266677c5f9d/src).

This is an approved target, not implemented visual acceptance. At the inspected Studio base `c055428`, shared CSS still uses a light teal frame, black buttons and IBM Plex Mono. No production CSS, assets, dependencies or native behavior changes in this planning revision. Original screens are wireframes/design references, never a runtime dependency; published documentation must remain usable without the sibling checkout.

## Color tokens

The source HSL values are authoritative; these hex values are rounded sRGB equivalents for review. Implement semantic CSS custom properties rather than embedding per-component literals. White primary-action text is `#ffffff` in both themes. Follow the full source HSL precision when implementing.

| Role / reference token | Dark | Light |
| --- | --- | --- |
| Canvas (`background`) | `#0b0f17` | `#f3f5f9` |
| Main text (`foreground`) | `#e6ebf4` | `#141a26` |
| Panel/overlay (`card`) | `#111722` | `#ffffff` |
| Secondary surface (`secondary`) | `#171e2b` | `#f6f8fb` |
| Raised/pressed surface (`surface-3`) | `#1e2735` | `#eceff5` |
| Hover (`hover`) | `#1a2230` | `#f0f3f9` |
| Dividers (`border`) | `#232d3d` | `#dfe4ec` |
| Control outline (`border-strong`) | `#31405a` | `#c5cddb` |
| Secondary text (`muted-foreground`) | `#a3afc2` | `#4a5568` |
| Metadata (`hint`) | `#6f7d93` | `#7a8699` |
| Primary action/selection (`primary`) | `#4c8dff` | `#2563eb` |
| Success (`success`) | `#3fb97c` | `#15874f` |
| Attention (`warning`) | `#e5a63a` | `#b26a00` |
| Destructive/error (`destructive`) | `#ef5b5b` | `#c93434` |

Derive accent/selected, success, attention and error washes at 14% opacity; accent borders at 45%. Use the primary token for links, selected tabs and timer emphasis. Use the corresponding foreground/surface tokens for text and backgrounds. Theme changes apply to main, dialogs, inspector and floating window together; `color-scheme` and native form controls follow the chosen theme. Support explicit Dark/Light and a system-following choice. JWD-126 implements application/window theme rendering; JWD-043 owns durable preference storage and restart behavior.

States must also have text/icons: green does not imply remote publication, and local save says Saved locally. Needs checking uses an attention treatment and explicit unresolved text, never a success badge or ordinary automatic Retry. Local-only/unpublished, confirmed, known rejected, conflict, unknown and incomplete history remain distinguishable. Preserve source/range/account labels.

## Type, geometry and icons

| Element | Target |
| --- | --- |
| Body / controls | IBM Plex Sans, 400/500/600; default 13px / 1.45 |
| Keys, durations, figures | JetBrains Mono with tabular numbers; usually 11-12px; large KPI 20px / 1.2 at 600 |
| Labels / metadata | 11-12px, normally 11.5px; secondary/hint tokens, readable contrast |
| Section / dialog headings | About 15px at 600; larger headings only where the screen needs hierarchy |
| Spacing | 4, 8, 12, 16, 24px; shared variables rather than unrelated values |
| Corners | 4px small/key/cell, 6px control, 10px panel/dialog; pills only for chips/counts |
| Borders / shadows | 1px semantic dividers; flat ordinary panels; overlay shadow only for elevated UI |
| Desktop controls | Compact 28px baseline; icon control 28px with a 16px icon; 26/32px contextual variants |
| Motion | Purposeful short state transitions; honor reduced motion; no decorative loading choreography |

Bundle fonts and Lucide-family outline icons locally, with a consistent stroke/size vocabulary (usually 14-16px, larger only when purposeful). Reuse existing IBM Plex Sans; JWD-126 reviews/pins JetBrains Mono and migrates IBM Plex Mono usages; JWD-127 reviews/pins a suitable Lucide package or licensed bundled subset. Record exact versions, licenses, notices, lockfile and security checks in those tasks. This document adds no package, remote font stylesheet or icon CDN. Do not copy the reference's Google Fonts transport. Do not substitute platform emoji for action icons.

Compact measurements are the desktop baseline, not a reason to truncate text or reduce accessible targets. Provide a roomier density where needed; touch targets are at least 44px on later mobile. Preserve visible focus, meaningful contrast and high-DPI scaling. Accessibility corrections may adapt the source's spacing/colors with a documented rationale; do not perpetuate a reference defect merely to match pixels.

## Component contract

| Component | Reference treatment and required states |
| --- | --- |
| Button | Neutral secondary-surface/outlined default, blue primary with white text, quiet ghost/icon, red destructive. Same geometry across screens; explicit hover/focus/pressed/disabled/loading. Destructive styling is reserved for destructive actions. |
| Field / select / textarea | Canvas background, strong border, 6px corner, consistent label/help/error; blue focus border with soft ring. Textareas grow; validation text is adjacent and announced. |
| Tabs / segmented filters | Connected or aligned compact controls; selected uses soft blue fill/blue text or blue indicator. Counts use restrained monospace badges. |
| List / table / key badge | Aligned compact rows, quiet horizontal dividers, row hover and selected state, right-aligned durations, small outlined key badges. Offer usable density; no diagnostic IDs as primary product copy. |
| Panel / settings section | Surface background, 1px border, 10px corner, 14-16px heading area and 12-16px internal spacing; avoid wrapping every field in another card. |
| Inspector / drawer | Roughly 320px desktop inspector, semantic section dividers, identity/status, details, quick entry and worklogs. When space is insufficient, use an accessible reachable drawer rather than silently hiding details. |
| Dialog | Surface, 10px corner, bounded scrollable body, clear header/close and separated action footer; normally up to about 520px wide. Topmost overlay owns Escape, traps focus and restores the trigger. |
| Toast / banner / tooltip | Semantic status tone plus text/icon; app-managed destructive confirmation; transient feedback does not block normal input. Keep focusable recovery actions reachable. |
| Progress / loading / empty | Thin meaningful progress bars, matching row skeletons, honest zero/empty states and labelled incomplete/error coverage. Never invent worklogs or totals for visual richness. |
| Summary / charts | Compact KPI strip, period controls, outlined week grid and day groups, understated project bars and source-derived heatmap levels/legend. Rust supplies totals/ranges; styling never recomputes business values. |
| Timer | Blue-accented tabular elapsed value, compact shared controls and clear paused/review states; main/floating views consume one Rust session and the same theme tokens. Native tray menus follow OS conventions. |

Reusable components must accept presentation props and typed callbacks; they must not grow provider HTTP, credential storage, SQL, arbitrary file access, timer arithmetic or business validation. New screens use these same primitives. Any rendering test gallery contains synthetic data and is development/test-only.

## Screen wireframes and adaptations

[DESIGN.md](DESIGN.md) maps source screens to Studio tasks. Preserve useful structure: navigation/toolbars, filtering/sorting/density, issue rows and inspector, shared entry/review dialogs, Summary tabs and controls, settings sections and floating timer. Adapt content and route organization to the local-first workflows; a global single Jira account is never assumed.

Desktop shell reference: 48px navigation, flexible content and 26px status bar, with bounded scrolling and a right inspector when space permits. Existing Studio's 228px diagnostic sidebar and 16px white inset sheet are transitional, not the future product template. Keep developer diagnostics separate from daily-use routes. New local project/task, connection chooser, Pending changes, recovery/conflict and backup screens use the same palette/primitives even when the reference has no equivalent screen. Worklog Studio keeps its own name and provisional mark; final branding remains JWD-049.

## Acceptance and maintenance

JWD-131 establishes reference/Studio comparisons for the implemented surfaces; each later UI task extends them, with JWD-037/JWD-045/JWD-050 consolidating the full Windows flow. Use deterministic synthetic data and record exact reference/candidate commits, theme, viewport and scale. Compare layout/components and computed token/font values, not only full-page pixel diffs of different products. Changes to intended goldens need review; never auto-bless a mismatch.

Check both themes at 1440x900, the current default 1120x760 and minimum native client size 720x540; exercise 100%, 125%, 150% and 200% Windows display scaling, keyboard, reduced motion, overflow and main/floating theme propagation. Reconfirm configured window limits when implementing. Browser-only 390px previews may inform later mobile adaptation but prove no native mobile acceptance. Verify real WebView2 focus/resize/window behavior using an exact-candidate built artifact as required by the native workflow.

Cover default, hover, focus, selected, disabled, loading, empty, error, validation, conflict, Needs checking and partial/offline coverage. Verify named controls, topmost focus containment/restoration, contrast and readable truncation/detail access. Use the reference appearance as the baseline while preserving every local-save/publish/connection/timer safety invariant. Existing DONE tasks remain accepted history; this new visual requirement is completed only by the new tasks and later UI acceptance evidence.
