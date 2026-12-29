//! Pure Rust selected-period CSV serialization with formula neutralization (JWD-036).
//!
//! Operates strictly on the Rust-computed `SummaryPeriodBundle` so CSV export, List,
//! Week Grid, and Projects share identical timezone bounds and filtering.

use crate::summary::{SummaryEntrySource, SummaryPeriodBundle};

/// Neutralizes spreadsheet formula injection (leading `=`, `+`, `-`, `@`, `\t`, `\r`)
/// and applies RFC-4180 CSV quoting.
pub fn escape_csv_cell(raw: &str) -> String {
    let trimmed_start = raw.trim_start_matches(' ');
    let needs_formula_guard = trimmed_start
        .chars()
        .next()
        .map(|c| matches!(c, '=' | '+' | '-' | '@' | '\t' | '\r'))
        .unwrap_or(false);
    let safe = if needs_formula_guard {
        format!("'{raw}")
    } else {
        raw.to_owned()
    };
    let must_quote = safe.contains(',')
        || safe.contains('"')
        || safe.contains('\n')
        || safe.contains('\r')
        || needs_formula_guard;
    if must_quote {
        let doubled = safe.replace('"', "\"\"");
        format!("\"{doubled}\"")
    } else {
        safe
    }
}

/// Builds a deterministic default filename distinguishing complete combined exports
/// from explicitly labelled local-only exports.
pub fn suggested_csv_filename(start_date: &str, end_date: &str, remote_complete: bool) -> String {
    let scope_slug = if remote_complete {
        "combined"
    } else {
        "local-only"
    };
    let sanitize = |s: &str| -> String {
        s.chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect()
    };
    format!(
        "worklog-studio-{}-{}-to-{}.csv",
        scope_slug,
        sanitize(start_date),
        sanitize(end_date)
    )
}

fn format_duration_hm(secs: u32) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    if h > 0 && m > 0 {
        format!("{h}h {m}m")
    } else if h > 0 {
        format!("{h}h")
    } else {
        format!("{m}m")
    }
}

/// Serializes strictly the selected-period `SummaryPeriodBundle` rows into RFC-4180 CSV.
///
/// - `Needs checking` unknown creates are never mixed into verified worklog rows.
/// - `Scope`, `Source`, and `State` columns make local-only vs combined coverage explicit.
pub fn serialize_summary_csv(
    bundle: &SummaryPeriodBundle,
    scope_label: &str,
    remote_complete: bool,
) -> String {
    let mut out = String::new();
    out.push_str(
        "Scope,Source,State,Account,IssueOrItem,Project,LocalDate,StartedUTC,DurationSeconds,Duration,Description\r\n",
    );

    let export_scope = if remote_complete {
        scope_label
    } else {
        "Local entries only; Jira history unavailable"
    };

    for row in &bundle.rows {
        let (source_str, state_str) = match row.source {
            SummaryEntrySource::LocalDraft => ("local", "unpublished"),
            SummaryEntrySource::PendingOverlay => ("pending_overlay", "staged_local"),
            SummaryEntrySource::RemoteJira => ("jira", "confirmed_remote"),
        };
        let account = row.connection_label.as_deref().unwrap_or("Local");
        let dur_fmt = format_duration_hm(row.duration_secs);
        let cols = [
            escape_csv_cell(export_scope),
            escape_csv_cell(source_str),
            escape_csv_cell(state_str),
            escape_csv_cell(account),
            escape_csv_cell(&row.item_key),
            escape_csv_cell(&row.project_label),
            escape_csv_cell(&row.local_date),
            escape_csv_cell(&row.started_utc_iso),
            row.duration_secs.to_string(),
            escape_csv_cell(&dur_fmt),
            escape_csv_cell(&row.description),
        ];
        out.push_str(&cols.join(","));
        out.push_str("\r\n");
    }

    out
}

#[cfg(test)]
mod tests {
    use super::{escape_csv_cell, serialize_summary_csv, suggested_csv_filename};
    use crate::reporting::{compute_timezone_range, PeriodKind};
    use crate::summary::{compute_summary_period_bundle, LocalSummaryInput};
    use std::collections::HashMap;

    #[test]
    fn escapes_quotes_newlines_commas_and_formula_prefixes() {
        assert_eq!(escape_csv_cell("plain text"), "plain text");
        assert_eq!(escape_csv_cell("a, b"), "\"a, b\"");
        assert_eq!(escape_csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(escape_csv_cell("line1\nline2"), "\"line1\nline2\"");
        assert_eq!(
            escape_csv_cell("=CMD|' /C calc'!A0"),
            "\"'=CMD|' /C calc'!A0\""
        );
        assert_eq!(escape_csv_cell("+1+1"), "\"'+1+1\"");
        assert_eq!(escape_csv_cell("-2+3"), "\"'-2+3\"");
        assert_eq!(escape_csv_cell("@SUM(A1:A2)"), "\"'@SUM(A1:A2)\"");
        assert_eq!(
            escape_csv_cell("  =HYPERLINK(\"x\")"),
            "\"'  =HYPERLINK(\"\"x\"\")\""
        );
    }

    #[test]
    fn filename_and_csv_distinguish_local_only_from_combined_and_exclude_needs_checking() {
        assert_eq!(
            suggested_csv_filename("2026-12-28", "2027-01-03", true),
            "worklog-studio-combined-2026-12-28-to-2027-01-03.csv"
        );
        assert_eq!(
            suggested_csv_filename("2026-12-28", "2027-01-03", false),
            "worklog-studio-local-only-2026-12-28-to-2027-01-03.csv"
        );

        let range_res = compute_timezone_range(
            PeriodKind::WeekMonSun {
                year: 2026,
                month: 12,
                day: 28,
            },
            "UTC",
        );
        assert!(range_res.is_ok());
        let Ok(range) = range_res else {
            return;
        };
        let t0 = range.start_utc_inclusive + 3600;
        let locals = vec![
            LocalSummaryInput {
                local_id: "loc-1".into(),
                connection_id: None,
                connection_label: None,
                remote_worklog_id: None,
                item_key: None,
                item_summary: None,
                project_key: "UNASSIGNED".into(),
                project_label: "Unassigned".into(),
                started_at_utc_secs: t0,
                started_utc_iso: "2026-12-28T01:00:00Z".into(),
                duration_secs: 1800,
                description: "=1+1, \"quoted\"\nnext".into(),
                change_kind: "create".into(),
                is_needs_checking: false,
            },
            LocalSummaryInput {
                local_id: "loc-unknown".into(),
                connection_id: Some("conn-1".into()),
                connection_label: Some("Acme".into()),
                remote_worklog_id: None,
                item_key: Some("PROJ-1".into()),
                item_summary: Some("Unknown".into()),
                project_key: "PROJ".into(),
                project_label: "PROJ".into(),
                started_at_utc_secs: t0 + 3600,
                started_utc_iso: "2026-12-28T02:00:00Z".into(),
                duration_secs: 900,
                description: "Should not appear in verified rows".into(),
                change_kind: "create".into(),
                is_needs_checking: true,
            },
        ];

        let bundle_res =
            compute_summary_period_bundle(range, &locals, &[], &HashMap::new(), false, 28_800);
        assert!(bundle_res.is_ok());
        let Ok(bundle) = bundle_res else {
            return;
        };

        let csv = serialize_summary_csv(&bundle, "Local entries only", false);
        assert!(csv.contains("Local entries only; Jira history unavailable"));
        assert!(csv.contains("\"'=1+1, \"\"quoted\"\"\nnext\""));
        assert!(!csv.contains("Should not appear in verified rows"));
    }
}
