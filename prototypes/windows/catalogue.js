/* Synthetic design-review metadata; no product data or business rules. */
window.prototypeCatalogue = [
  {
    "id": "UI-001",
    "name": "Prototype catalogue and workspace shell",
    "form": "Review entry / shared shell",
    "task": "JWD-139",
    "requirements": [
      "NFR-006",
      "NFR-021",
      "NFR-022"
    ],
    "states": "Linked screen/scenario index, navigation/status bar, route/back/close rules, synthetic-data marker; unbuilt surfaces labelled planned.",
    "stage": "wireframe"
  },
  {
    "id": "UI-002",
    "name": "Startup and storage recovery",
    "form": "Screen",
    "task": "JWD-140",
    "requirements": [
      "FR-042",
      "FR-045",
      "NFR-008"
    ],
    "states": "Starting/ready, interrupted or unsupported migration, unavailable/corrupt storage, recovery guidance and duplicate-launch focus storyboard.",
    "stage": "planned"
  },
  {
    "id": "UI-003",
    "name": "First launch and local profile",
    "form": "Screen",
    "task": "JWD-140",
    "requirements": [
      "FR-021",
      "FR-024",
      "FR-045"
    ],
    "states": "One profile offline, useful local destination, optional later Jira setup, validation/create failure; no hosted signup or profile picker.",
    "stage": "planned"
  },
  {
    "id": "UI-004",
    "name": "Lock and OS verification",
    "form": "Screen / OS proxy",
    "task": "JWD-140",
    "requirements": [
      "FR-022",
      "FR-011"
    ],
    "states": "Locked-safe content, verification/cancel/failed/unavailable, enable/disable lock; active timer preserved.",
    "stage": "planned"
  },
  {
    "id": "UI-005",
    "name": "Today and Entries",
    "form": "Screen",
    "task": "JWD-141",
    "requirements": [
      "FR-024",
      "FR-045",
      "FR-039"
    ],
    "states": "Current day/zone, totals, local/source status, saved entries; empty/populated/filter/no-results/offline/error/long text.",
    "stage": "planned"
  },
  {
    "id": "UI-006",
    "name": "Quick Entry and local edit",
    "form": "Inline form / dialog",
    "task": "JWD-141",
    "requirements": [
      "FR-004",
      "FR-005",
      "FR-024"
    ],
    "states": "Duration, current date/time/zone, project/task/unassigned, description; validation/saving/failure/success; Save locally never publishes.",
    "stage": "planned"
  },
  {
    "id": "UI-007",
    "name": "Saved draft and destination binding",
    "form": "Drawer / selector",
    "task": "JWD-141",
    "requirements": [
      "FR-029",
      "FR-025",
      "FR-037"
    ],
    "states": "Unpublished detail, one account/issue destination or unbound, exact connection identity, bind/unbind and review handoff.",
    "stage": "planned"
  },
  {
    "id": "UI-008",
    "name": "Local projects and tasks",
    "form": "Screen",
    "task": "JWD-141",
    "requirements": [
      "FR-023"
    ],
    "states": "Projects, optional tasks, active/archived/filter/empty/error; usable without a provider.",
    "stage": "planned"
  },
  {
    "id": "UI-009",
    "name": "Project/task management",
    "form": "Dialog family",
    "task": "JWD-141",
    "requirements": [
      "FR-023"
    ],
    "states": "Create/edit labels, archive/unarchive, appropriate confirmation; existing worklog relationships retained.",
    "stage": "planned"
  },
  {
    "id": "UI-010",
    "name": "Local draft removal and Undo",
    "form": "Dialog / feedback",
    "task": "JWD-141",
    "requirements": [
      "FR-006",
      "FR-024"
    ],
    "states": "Explicit local removal scope, cancel/failure and bounded undo/recreation; remote records untouched.",
    "stage": "planned"
  },
  {
    "id": "UI-011",
    "name": "Main timer and start context",
    "form": "Embedded panel",
    "task": "JWD-142",
    "requirements": [
      "FR-011"
    ],
    "states": "Idle/running/paused, local/issue context, one Pause/Resume, Stop and Review, secondary actions on demand.",
    "stage": "planned"
  },
  {
    "id": "UI-012",
    "name": "Timer review, switch and discard",
    "form": "Dialog family",
    "task": "JWD-142",
    "requirements": [
      "FR-011"
    ],
    "states": "Editable duration/description, local save/failure/cancel, switch after review and explicit discard; sustained typing focus.",
    "stage": "planned"
  },
  {
    "id": "UI-013",
    "name": "Compact floating timer",
    "form": "Separate window preview",
    "task": "JWD-142",
    "requirements": [
      "FR-012",
      "NFR-021"
    ],
    "states": "STYLE_GUIDE working client-size targets, running/paused/no-session/error, long context and 24+/100+ hours; one Pause/Resume, no developer diagnostics.",
    "stage": "planned"
  },
  {
    "id": "UI-014",
    "name": "Detected sleep interval",
    "form": "Dialog",
    "task": "JWD-142",
    "requirements": [
      "FR-035"
    ],
    "states": "Explicit include/exclude, pending/resolved/repeated-wake snapshots; absent when no unresolved gap exists.",
    "stage": "planned"
  },
  {
    "id": "UI-015",
    "name": "Tray, main close and second launch",
    "form": "OS storyboard / proxy",
    "task": "JWD-142",
    "requirements": [
      "FR-034",
      "FR-042"
    ],
    "states": "Show main, close hides to tray, menu states, second launch focuses existing instance; no actual native tray/instance ownership.",
    "stage": "planned"
  },
  {
    "id": "UI-016",
    "name": "Quit and unsaved-work decisions",
    "form": "Dialog family",
    "task": "JWD-142",
    "requirements": [
      "FR-044",
      "FR-011",
      "FR-017"
    ],
    "states": "Save locally and quit/Pause and quit/Cancel; failed save retains session; dirty-note guard composes with Quit; close-to-tray retains editor.",
    "stage": "planned"
  },
  {
    "id": "UI-017",
    "name": "Connections list and detail",
    "form": "Settings screen",
    "task": "JWD-143",
    "requirements": [
      "FR-027",
      "FR-028"
    ],
    "states": "Multiple Jira sites/accounts, identity/labels/capabilities, connected/disconnected/unavailable; no pretend future-provider integrations.",
    "stage": "planned"
  },
  {
    "id": "UI-018",
    "name": "Jira API-token verification",
    "form": "Form / dialog",
    "task": "JWD-143",
    "requirements": [
      "FR-001",
      "FR-027"
    ],
    "states": "Site/email/sample masked token/label, verifying/verified/invalid/timeout, reverify identity and test failure; OAuth later.",
    "stage": "planned"
  },
  {
    "id": "UI-019",
    "name": "Disconnect selected account",
    "form": "Dialog",
    "task": "JWD-143",
    "requirements": [
      "FR-020",
      "FR-027"
    ],
    "states": "Account identified, retain unpublished/unknown work and other accounts, cancel/error/success; no remote deletion or retarget.",
    "stage": "planned"
  },
  {
    "id": "UI-020",
    "name": "Assigned Issues",
    "form": "Screen",
    "task": "JWD-144",
    "requirements": [
      "FR-002",
      "FR-027"
    ],
    "states": "Account, load/refresh, text/status filters, sort/density, selection, priority/due/time cues; complete/incomplete/empty/error.",
    "stage": "planned"
  },
  {
    "id": "UI-021",
    "name": "Find by key",
    "form": "Inline search / result",
    "task": "JWD-144",
    "requirements": [
      "FR-003"
    ],
    "states": "Loading/not-found/error/result, explicit account, keyboard; direct lookup does not redefine assigned membership; result opens inspector actions.",
    "stage": "planned"
  },
  {
    "id": "UI-022",
    "name": "Inspector and responsive drawer",
    "form": "Pane / drawer",
    "task": "JWD-144",
    "requirements": [
      "FR-003",
      "FR-004",
      "FR-011",
      "FR-029"
    ],
    "states": "Identity/details, Log locally to UI-006 and Start/Switch timer to UI-011/012 with selected issue/account context; narrow drawer, unique active fields and topmost focus/restore. Open in Jira uses an account-specific validated destination and labelled system-browser handoff simulation: invalid/unavailable destination, cancel and launch failure; no real external navigation/network.",
    "stage": "planned"
  },
  {
    "id": "UI-023",
    "name": "Issue worklogs and estimates",
    "form": "Inspector panel",
    "task": "JWD-144",
    "requirements": [
      "FR-005",
      "FR-038"
    ],
    "states": "On-demand transient history, estimate/spent, last refresh, loading/incomplete/offline/error and maintenance entry points.",
    "stage": "planned"
  },
  {
    "id": "UI-024",
    "name": "Issue status transition",
    "form": "Menu / confirmation",
    "task": "JWD-144",
    "requirements": [
      "FR-010"
    ],
    "states": "Available/unsupported/empty, separate issue/account approval, cancelled/rejected/unknown; separate from worklog publication.",
    "stage": "planned"
  },
  {
    "id": "UI-025",
    "name": "Notes and dirty-change guard",
    "form": "Editor / drawer / dialog",
    "task": "JWD-144",
    "requirements": [
      "FR-017"
    ],
    "states": "Scoped local notes, saved/dirty/save-error, Save/Discard/Cancel, late read/same-issue refresh and same key in two accounts.",
    "stage": "planned"
  },
  {
    "id": "UI-026",
    "name": "Notes files and linked-file disclosure",
    "form": "Dialog / OS proxy",
    "task": "JWD-144",
    "requirements": [
      "FR-017"
    ],
    "states": "Sample import/export picker, format/size/validation/cancel/write errors, dirty overwrite guard, explicit linked path/write-outcome disclosure.",
    "stage": "planned"
  },
  {
    "id": "UI-027",
    "name": "Templates and Apply",
    "form": "Drawer / dialogs",
    "task": "JWD-148",
    "requirements": [
      "FR-018"
    ],
    "states": "Compact Apply and on-demand create/remove, optional account/issue context, empty/invalid/save/delete errors; Apply prefills only.",
    "stage": "planned"
  },
  {
    "id": "UI-028",
    "name": "Recent local/external items",
    "form": "Inline list / palette",
    "task": "JWD-148",
    "requirements": [
      "FR-018"
    ],
    "states": "Bounded/deduplicated, local tasks and account-qualified issues, reopen/missing/disconnected/empty; no wrong-account lookup.",
    "stage": "planned"
  },
  {
    "id": "UI-029",
    "name": "Command palette",
    "form": "Overlay",
    "task": "JWD-148",
    "requirements": [
      "FR-018",
      "NFR-006"
    ],
    "states": "Search/recent/actions, selected/empty/loading/error, shortcut/editor exclusions, nested focus and shared entry/review.",
    "stage": "planned"
  },
  {
    "id": "UI-030",
    "name": "Remote edit/delete and Undo",
    "form": "Dialog family",
    "task": "JWD-145",
    "requirements": [
      "FR-005",
      "FR-006",
      "FR-026"
    ],
    "states": "Preserve intended start/zone/estimate rules, local staging, deletion/cancel/failure and explicit recreation disclosure.",
    "stage": "planned"
  },
  {
    "id": "UI-031",
    "name": "Duplicate worklog",
    "form": "Dialog",
    "task": "JWD-145",
    "requirements": [
      "FR-007",
      "FR-029"
    ],
    "states": "Editable source-prefill, valid visible date/time/zone, keep/clear destination, local save only, original untouched.",
    "stage": "planned"
  },
  {
    "id": "UI-032",
    "name": "Split staging",
    "form": "Dialog",
    "task": "JWD-145",
    "requirements": [
      "FR-008",
      "FR-026"
    ],
    "states": "Two positive parts, unchanged total, original ID/timing semantics, validation/cancel; zero provider mutations.",
    "stage": "planned"
  },
  {
    "id": "UI-033",
    "name": "Bulk local creation",
    "form": "Drawer / form",
    "task": "JWD-145",
    "requirements": [
      "FR-009",
      "FR-041"
    ],
    "states": "Issues with reviewed date/time/zone/account, per-row validation and local outcomes; no blanket publication approval.",
    "stage": "planned"
  },
  {
    "id": "UI-034",
    "name": "Pending changes",
    "form": "Screen",
    "task": "JWD-146",
    "requirements": [
      "FR-025",
      "FR-026",
      "FR-037"
    ],
    "states": "New/edit/delete/split, account/source context, ready/conflict/Needs checking/restored-held, empty/error; no full published ledger.",
    "stage": "planned"
  },
  {
    "id": "UI-035",
    "name": "Exact-entry publication/retry",
    "form": "Confirmation dialog",
    "task": "JWD-146",
    "requirements": [
      "FR-025",
      "FR-041",
      "FR-042"
    ],
    "states": "Exact destination/revision/change/start/zone/estimate effect, stale/changed and claimed/busy; separate entry/retry approval.",
    "stage": "planned"
  },
  {
    "id": "UI-036",
    "name": "Split/bulk publication outcomes",
    "form": "Queue detail / review",
    "task": "JWD-146",
    "requirements": [
      "FR-008",
      "FR-009",
      "FR-041"
    ],
    "states": "Both split entries approved before ordered send, original retained, partial/failed/unknown; per-entry bulk outcomes, no blind resend.",
    "stage": "planned"
  },
  {
    "id": "UI-037",
    "name": "Conflict comparison/resolution",
    "form": "Drawer / review",
    "task": "JWD-146",
    "requirements": [
      "FR-030"
    ],
    "states": "Base/local/latest, resolve/revise/discard/cancel, fresh preflight/approval; changes invalidate previous approval.",
    "stage": "planned"
  },
  {
    "id": "UI-038",
    "name": "Needs checking reconciliation",
    "form": "Wizard / drawer",
    "task": "JWD-146",
    "requirements": [
      "FR-040"
    ],
    "states": "After-send timeout/drop/crash/cancel, read-only candidates, supported identity/manual evidence, link/not-applied/unresolved; no fuzzy match or automatic retry.",
    "stage": "planned"
  },
  {
    "id": "UI-039",
    "name": "Result and minimal receipt",
    "form": "Detail / feedback",
    "task": "JWD-146",
    "requirements": [
      "FR-037",
      "FR-040"
    ],
    "states": "Confirmed receipt/cleanup, known rejection/conflict/cleanup failure/unknown retention; no fabricated full published-history payload.",
    "stage": "planned"
  },
  {
    "id": "UI-040",
    "name": "Summary range and scope",
    "form": "Screen shell",
    "task": "JWD-147",
    "requirements": [
      "FR-013",
      "FR-038",
      "FR-039"
    ],
    "states": "Week/month/custom, current anchor/zone/account, KPIs/coverage/last refresh, loading/complete/offline/incomplete; unknown totals separate.",
    "stage": "planned"
  },
  {
    "id": "UI-041",
    "name": "Summary List",
    "form": "Tab",
    "task": "JWD-147",
    "requirements": [
      "FR-004",
      "FR-005",
      "FR-014",
      "FR-026",
      "FR-039"
    ],
    "states": "Date groups, source/account, filter/no-results, readable local start/zone, combined/local-only totals. Create via UI-006; local row edits via UI-006 and fetched row stages edits via UI-030/Pending. Save/stage, cancel and failure return preserves period, zone, account, filter and source context; unavailable/read-only action reasons.",
    "stage": "planned"
  },
  {
    "id": "UI-042",
    "name": "Summary Week",
    "form": "Tab",
    "task": "JWD-147",
    "requirements": [
      "FR-013",
      "FR-014"
    ],
    "states": "Monday-Sunday, navigation, project/issue rows/totals, keyboard cells; same date/zone handed to Quick Entry.",
    "stage": "planned"
  },
  {
    "id": "UI-043",
    "name": "Summary Projects",
    "form": "Tab",
    "task": "JWD-147",
    "requirements": [
      "FR-004",
      "FR-005",
      "FR-014",
      "FR-026",
      "FR-039"
    ],
    "states": "Restrained distribution, local/unassigned/provider identity, detail, empty/partial source labels. Project-detail creation/local editing via UI-006 and fetched-entry staging via UI-030/Pending; save/stage, cancel and failure return preserves selected scope/context and explains unavailable/read-only actions.",
    "stage": "planned"
  },
  {
    "id": "UI-044",
    "name": "Independent Heatmap/day detail",
    "form": "Tab / detail",
    "task": "JWD-147",
    "requirements": [
      "FR-015"
    ],
    "states": "Independent three-month anchor, hours/distinct-issues, legend/day detail; navigation does not change Summary period.",
    "stage": "planned"
  },
  {
    "id": "UI-045",
    "name": "Estimate Report",
    "form": "Tab",
    "task": "JWD-147",
    "requirements": [
      "FR-015"
    ],
    "states": "Jira-wide estimate/spent versus selected-period hours, variance/missing/unsupported metadata and offline.",
    "stage": "planned"
  },
  {
    "id": "UI-046",
    "name": "CSV scope/save/outcome",
    "form": "Dialog / OS proxy",
    "task": "JWD-147",
    "requirements": [
      "FR-016",
      "FR-039"
    ],
    "states": "Selected period and combined/local-only filename/scope, sample picker/cancel/failure/success; no actual filesystem export.",
    "stage": "planned"
  },
  {
    "id": "UI-047",
    "name": "Reporting/display preferences",
    "form": "Settings screen",
    "task": "JWD-149",
    "requirements": [
      "FR-019"
    ],
    "states": "Timezone/target/weekend, Dark/Light/System/density, invalid/dirty/save-error/restart snapshots; profile calendar shared.",
    "stage": "planned"
  },
  {
    "id": "UI-048",
    "name": "Automatic backup settings/status",
    "form": "Settings screen",
    "task": "JWD-149",
    "requirements": [
      "FR-031",
      "FR-043"
    ],
    "states": "Daily/Never/frequency, default three successful copies/configurable retention, last success/disabled/error/missed due; manual exports never pruned.",
    "stage": "planned"
  },
  {
    "id": "UI-049",
    "name": "Portable backup export",
    "form": "Wizard / OS proxy",
    "task": "JWD-149",
    "requirements": [
      "FR-032",
      "FR-043"
    ],
    "states": "Separate password/confirmation, exclusions/recovery limits, sample picker/progress/cancel/error/success; no real encryption or secret storage.",
    "stage": "planned"
  },
  {
    "id": "UI-050",
    "name": "Restore preview/recovery",
    "form": "Wizard / OS proxy",
    "task": "JWD-149",
    "requirements": [
      "FR-033",
      "FR-031"
    ],
    "states": "Mock choose/unlock/validate/counts/replace, wrong password/corrupt/unsupported/interrupted, recovery copy with Never consent or Cancel; reconnect/held drafts/no resumed timer or sends.",
    "stage": "planned"
  },
  {
    "id": "UI-051",
    "name": "Privacy and local erase",
    "form": "Settings / confirmation",
    "task": "JWD-149",
    "requirements": [
      "FR-020",
      "NFR-010"
    ],
    "states": "Disconnect versus erasure, owned data/backups/keys versus preserved exports, pending/timer implications, partial cleanup/cancel/error; no provider deletion.",
    "stage": "planned"
  },
  {
    "id": "UI-052",
    "name": "About/licenses/help/manual update",
    "form": "Informational settings",
    "task": "JWD-149",
    "requirements": [
      "NFR-011",
      "NFR-019",
      "NFR-020"
    ],
    "states": "Version/licenses/privacy/help/recovery/manual update, pending contact/signing honestly labelled; no endorsement, telemetry or auto-updater.",
    "stage": "planned"
  },
  {
    "id": "UI-053",
    "name": "Install and upgrade OS handoffs",
    "form": "OS storyboard / proxy",
    "task": "JWD-149",
    "requirements": [
      "NFR-002",
      "NFR-008",
      "NFR-011"
    ],
    "states": "Install/uninstall/manual upgrade, Windows trust/OS verification/file pickers and upgrade failure/recovery; simulated, not native acceptance.",
    "stage": "planned"
  },
  {
    "id": "UI-054",
    "name": "Shared components/feedback",
    "form": "Review gallery",
    "task": "JWD-139",
    "requirements": [
      "NFR-006",
      "NFR-021",
      "NFR-022"
    ],
    "states": "Buttons/fields/tabs/badges/table/dialog/toast/banner; hover/focus/pressed/disabled/loading/errors, non-color meaning, nested overlays/overflow.",
    "stage": "wireframe"
  }
];
