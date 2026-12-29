//! Pure Rust Summary merge and view aggregation (JWD-031, JWD-032, JWD-033, JWD-034, JWD-035).
//!
//! Combines durable local drafts, active pending overlays (counted once), and verified-user
//! in-memory Jira worklogs by trusted `(connection_id, remote_worklog_id)` identity.
//! - Receipt rows are NEVER counted as work.
//! - Unknown creates (`Needs checking`) are returned separately and NEVER added to verified totals.
//! - Jira-wide estimate totals are strictly separate from selected-period worklog totals.

use crate::reporting::{
    compute_period_metrics, compute_timezone_range, MetricWorklogInput, PeriodKind, PeriodMetrics,
    TimezoneDateRange,
};
use crate::time_input::TimeInputError;
use crate::worklog_cache::{last_day_of_month, shift_month, IssueEstimateMeta, MonthKey};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use std::collections::{BTreeMap, HashMap, HashSet};

/// Source classification of a merged Summary worklog row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryEntrySource {
    /// Local-only or unpublished draft (not yet confirmed on Jira).
    LocalDraft,
    /// Active staged pending update/split overlay replacing a remote record.
    PendingOverlay,
    /// Verified-user remote worklog fetched on demand into session memory.
    RemoteJira,
}

/// Input representing one durable local draft or staged pending change.
#[derive(Debug, Clone)]
pub struct LocalSummaryInput {
    pub local_id: String,
    pub connection_id: Option<String>,
    pub connection_label: Option<String>,
    pub remote_worklog_id: Option<String>,
    pub item_key: Option<String>,
    pub item_summary: Option<String>,
    pub project_key: String,
    pub project_label: String,
    pub started_at_utc_secs: i64,
    pub started_utc_iso: String,
    pub duration_secs: u32,
    pub description: String,
    /// `"create"`, `"update"`, `"delete"`, or `"split"`.
    pub change_kind: String,
    /// `true` when this local draft belongs to an unresolved `unknown` ("Needs checking") op.
    pub is_needs_checking: bool,
}

/// Input representing one verified-user remote worklog from session RAM.
#[derive(Debug, Clone)]
pub struct RemoteSummaryInput {
    pub connection_id: String,
    pub connection_label: String,
    pub remote_worklog_id: String,
    pub item_key: String,
    pub item_summary: String,
    pub project_key: String,
    pub started_at_utc_secs: i64,
    pub started_utc_iso: String,
    pub duration_secs: u32,
    pub description: String,
}

/// Unified verified worklog row inside a Summary view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryWorklogRow {
    pub row_id: String,
    pub source: SummaryEntrySource,
    pub local_id: Option<String>,
    pub connection_id: Option<String>,
    pub connection_label: Option<String>,
    pub remote_worklog_id: Option<String>,
    pub item_key: String,
    pub item_summary: String,
    pub project_key: String,
    pub project_label: String,
    pub local_date: String,
    pub started_at_utc_secs: i64,
    pub started_utc_iso: String,
    pub duration_secs: u32,
    pub description: String,
}

/// Needs-checking item excluded from verified combined totals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedsCheckingSummary {
    pub count: u32,
    pub total_seconds: u64,
}

/// Week grid row for one distinct issue/project in the selected 7-day week (JWD-032).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekGridRow {
    pub item_key: String,
    pub item_summary: String,
    pub project_key: String,
    pub connection_id: Option<String>,
    pub day_seconds: Vec<u64>,
    pub total_seconds: u64,
}

/// Weekly grid payload using Rust-provided local dates (JWD-032).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeekGridSummary {
    pub dates: Vec<String>,
    pub day_totals: Vec<u64>,
    pub rows: Vec<WeekGridRow>,
    pub grand_total_seconds: u64,
}

/// Project total grouping row reconciling with selected-period total (JWD-033).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectTotalRow {
    pub project_key: String,
    pub project_label: String,
    pub total_seconds: u64,
    pub entry_count: u32,
    pub items: Vec<(String, String, u64)>,
}

/// Report row separating selected-period logged time from Jira-wide issue estimates (JWD-035).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstimateReportRow {
    pub item_key: String,
    pub item_summary: String,
    pub project_key: String,
    pub connection_id: Option<String>,
    pub connection_label: Option<String>,
    pub selected_period_seconds: u64,
    pub estimates_available: bool,
    pub original_estimate_secs: Option<u64>,
    pub jira_total_spent_secs: Option<u64>,
    pub remaining_estimate_secs: Option<u64>,
    pub variance_secs: Option<i64>,
}

/// Heatmap day cell with reference hours/issues intensity levels (JWD-034).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatmapDayCell {
    pub local_date: String,
    pub day_of_month: i8,
    pub total_seconds: u64,
    pub distinct_issues: u32,
    /// `"0"`, `"low1"`, `"low2"`, `"low3"`, `"goal"`, `"over1"`, `"over2"`, `"over3"`.
    pub hours_level: String,
    /// `"0"`, `"n1"`, `"n2"`, `"n3"`, `"n4"`, `"n5"`, `"n6"`, `"n8"`.
    pub issues_level: String,
}

/// One calendar month block in the independent three-month heatmap (JWD-034).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatmapMonthBlock {
    pub year: i16,
    pub month: i8,
    pub first_weekday_mon0: u8,
    pub days: Vec<HeatmapDayCell>,
}

/// Complete merged period summary bundle.
#[derive(Debug, Clone)]
pub struct SummaryPeriodBundle {
    pub range: TimezoneDateRange,
    pub metrics: PeriodMetrics,
    pub needs_checking: NeedsCheckingSummary,
    pub rows: Vec<SummaryWorklogRow>,
    pub week_grid: WeekGridSummary,
    pub projects: Vec<ProjectTotalRow>,
    pub report_rows: Vec<EstimateReportRow>,
}

fn format_ymd(ymd: (i16, i8, i8)) -> String {
    format!("{:04}-{:02}-{:02}", ymd.0, ymd.1, ymd.2)
}

/// Returns the current UTC timestamp as an ISO-8601 string.
pub fn current_utc_iso() -> String {
    Timestamp::now().to_string()
}

/// Parses an ISO-8601 UTC timestamp (including Jira `+0000` offsets) into Unix epoch seconds.
pub fn parse_utc_iso_to_secs(iso: &str) -> i64 {
    let trimmed = iso.trim();
    if let Ok(ts) = trimmed.parse::<Timestamp>() {
        return ts.as_second();
    }
    if trimmed.len() >= 5 {
        let split_at = trimmed.len() - 5;
        let tail = &trimmed[split_at..];
        if (tail.starts_with('+') || tail.starts_with('-'))
            && tail[1..].chars().all(|c| c.is_ascii_digit())
        {
            let fixed = format!("{}{}:{}", &trimmed[..split_at], &tail[0..3], &tail[3..5]);
            if let Ok(ts) = fixed.parse::<Timestamp>() {
                return ts.as_second();
            }
        }
    }
    0
}

fn local_date_for_utc(started_utc_secs: i64, tz: &TimeZone) -> Result<String, TimeInputError> {
    let ts = Timestamp::from_second(started_utc_secs)
        .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid UTC timestamp"))?;
    let dt = tz.to_datetime(ts);
    Ok(format_ymd((dt.year(), dt.month(), dt.day())))
}

/// Classifies daily hours against `daily_target_secs` using reference heatmap thresholds.
pub fn classify_hours_level(total_seconds: u64, daily_target_secs: u64) -> &'static str {
    if total_seconds == 0 {
        return "0";
    }
    if daily_target_secs == 0 {
        return "goal";
    }
    let pct = (u128::from(total_seconds) * 100) / u128::from(daily_target_secs);
    if pct < 40 {
        "low1"
    } else if pct < 70 {
        "low2"
    } else if pct < 90 {
        "low3"
    } else if pct <= 110 {
        "goal"
    } else if pct <= 125 {
        "over1"
    } else if pct <= 145 {
        "over2"
    } else {
        "over3"
    }
}

/// Classifies distinct-issue count using reference heatmap thresholds.
pub fn classify_issues_level(distinct_issues: u32) -> &'static str {
    match distinct_issues {
        0 => "0",
        1 => "n1",
        2 => "n2",
        3 => "n3",
        4 => "n4",
        5 => "n5",
        6 | 7 => "n6",
        _ => "n8",
    }
}

/// Merges local drafts, active pending overlays, and verified-user remote worklogs for `range`.
///
/// Rules:
/// - Active staged updates/deletes/splits suppress their matched `(connection_id, remote_worklog_id)`
///   remote row so it is never double-counted.
/// - Staged deletes suppress the remote row and add 0s to verified totals.
/// - Unknown (`Needs checking`) local drafts are excluded from verified totals and counted separately.
/// - When `include_remote` is `false` (offline or incomplete remote coverage), only local drafts
///   are included in verified totals.
pub fn compute_summary_period_bundle(
    range: TimezoneDateRange,
    local_inputs: &[LocalSummaryInput],
    remote_inputs: &[RemoteSummaryInput],
    issue_estimates: &HashMap<(String, String), IssueEstimateMeta>,
    include_remote: bool,
    daily_target_secs: u64,
) -> Result<SummaryPeriodBundle, TimeInputError> {
    let tz = TimeZone::get(&range.iana_zone)
        .map_err(|_| TimeInputError::InvalidTimezone("unknown IANA timezone identifier"))?;

    let mut suppressed_remote: HashSet<(String, String)> = HashSet::new();
    let mut needs_checking_count: u32 = 0;
    let mut needs_checking_secs: u64 = 0;
    let mut rows: Vec<SummaryWorklogRow> = Vec::new();

    for l in local_inputs {
        if let (Some(cid), Some(rid)) = (&l.connection_id, &l.remote_worklog_id) {
            if matches!(l.change_kind.as_str(), "update" | "delete" | "split") {
                suppressed_remote.insert((cid.clone(), rid.clone()));
            }
        }
        let in_range = l.started_at_utc_secs >= range.start_utc_inclusive
            && l.started_at_utc_secs < range.end_utc_exclusive;
        if !in_range {
            continue;
        }
        if l.is_needs_checking {
            needs_checking_count = needs_checking_count.saturating_add(1);
            needs_checking_secs = needs_checking_secs.saturating_add(u64::from(l.duration_secs));
            continue;
        }
        if l.change_kind == "delete" {
            continue;
        }
        let local_date = local_date_for_utc(l.started_at_utc_secs, &tz)?;
        let source = if matches!(l.change_kind.as_str(), "update" | "split") {
            SummaryEntrySource::PendingOverlay
        } else {
            SummaryEntrySource::LocalDraft
        };
        let item_key = l
            .item_key
            .clone()
            .unwrap_or_else(|| l.project_label.clone());
        let item_summary = l
            .item_summary
            .clone()
            .unwrap_or_else(|| l.project_label.clone());
        rows.push(SummaryWorklogRow {
            row_id: format!("local:{}", l.local_id),
            source,
            local_id: Some(l.local_id.clone()),
            connection_id: l.connection_id.clone(),
            connection_label: l.connection_label.clone(),
            remote_worklog_id: l.remote_worklog_id.clone(),
            item_key,
            item_summary,
            project_key: l.project_key.clone(),
            project_label: l.project_label.clone(),
            local_date,
            started_at_utc_secs: l.started_at_utc_secs,
            started_utc_iso: l.started_utc_iso.clone(),
            duration_secs: l.duration_secs,
            description: l.description.clone(),
        });
    }

    if include_remote {
        for r in remote_inputs {
            if suppressed_remote.contains(&(r.connection_id.clone(), r.remote_worklog_id.clone())) {
                continue;
            }
            let in_range = r.started_at_utc_secs >= range.start_utc_inclusive
                && r.started_at_utc_secs < range.end_utc_exclusive;
            if !in_range {
                continue;
            }
            let local_date = local_date_for_utc(r.started_at_utc_secs, &tz)?;
            rows.push(SummaryWorklogRow {
                row_id: format!("remote:{}:{}", r.connection_id, r.remote_worklog_id),
                source: SummaryEntrySource::RemoteJira,
                local_id: None,
                connection_id: Some(r.connection_id.clone()),
                connection_label: Some(r.connection_label.clone()),
                remote_worklog_id: Some(r.remote_worklog_id.clone()),
                item_key: r.item_key.clone(),
                item_summary: r.item_summary.clone(),
                project_key: r.project_key.clone(),
                project_label: r.project_key.clone(),
                local_date,
                started_at_utc_secs: r.started_at_utc_secs,
                started_utc_iso: r.started_utc_iso.clone(),
                duration_secs: r.duration_secs,
                description: r.description.clone(),
            });
        }
    }

    // Sort newest first deterministically
    rows.sort_by(|a, b| {
        b.started_at_utc_secs
            .cmp(&a.started_at_utc_secs)
            .then_with(|| a.row_id.cmp(&b.row_id))
    });

    let metric_inputs: Vec<MetricWorklogInput> = rows
        .iter()
        .map(|r| MetricWorklogInput {
            started_at_utc_secs: r.started_at_utc_secs,
            duration_secs: r.duration_secs,
        })
        .collect();
    let metrics = compute_period_metrics(&range, &metric_inputs, daily_target_secs)?;

    // Build week grid (uses range.local_dates)
    let dates: Vec<String> = range.local_dates.iter().copied().map(format_ymd).collect();
    let date_idx: HashMap<&str, usize> = dates
        .iter()
        .enumerate()
        .map(|(i, d)| (d.as_str(), i))
        .collect();
    let mut day_totals = vec![0u64; dates.len()];
    let mut grid_map: BTreeMap<(Option<String>, String), WeekGridRow> = BTreeMap::new();
    for r in &rows {
        let key = (r.connection_id.clone(), r.item_key.clone());
        let entry = grid_map.entry(key).or_insert_with(|| WeekGridRow {
            item_key: r.item_key.clone(),
            item_summary: r.item_summary.clone(),
            project_key: r.project_key.clone(),
            connection_id: r.connection_id.clone(),
            day_seconds: vec![0u64; dates.len()],
            total_seconds: 0,
        });
        if let Some(&idx) = date_idx.get(r.local_date.as_str()) {
            let secs = u64::from(r.duration_secs);
            entry.day_seconds[idx] = entry.day_seconds[idx].saturating_add(secs);
            entry.total_seconds = entry.total_seconds.saturating_add(secs);
            day_totals[idx] = day_totals[idx].saturating_add(secs);
        }
    }
    let mut week_rows: Vec<WeekGridRow> = grid_map.into_values().collect();
    week_rows.sort_by(|a, b| {
        b.total_seconds
            .cmp(&a.total_seconds)
            .then_with(|| a.item_key.cmp(&b.item_key))
    });
    let grand_total_seconds: u64 = day_totals.iter().sum();
    let week_grid = WeekGridSummary {
        dates,
        day_totals,
        rows: week_rows,
        grand_total_seconds,
    };

    // Build project totals (reconciles 100% with metrics.total_seconds)
    struct ProjectAccum {
        label: String,
        total_seconds: u64,
        entry_count: u32,
        items: BTreeMap<String, (String, u64)>,
    }
    let mut proj_map: BTreeMap<String, ProjectAccum> = BTreeMap::new();
    for r in &rows {
        let pkey = if r.project_key.trim().is_empty() {
            "UNASSIGNED".to_owned()
        } else {
            r.project_key.clone()
        };
        let plabel = if r.project_label.trim().is_empty() {
            "Unassigned".to_owned()
        } else {
            r.project_label.clone()
        };
        let entry = proj_map.entry(pkey).or_insert_with(|| ProjectAccum {
            label: plabel,
            total_seconds: 0,
            entry_count: 0,
            items: BTreeMap::new(),
        });
        let secs = u64::from(r.duration_secs);
        entry.total_seconds = entry.total_seconds.saturating_add(secs);
        entry.entry_count = entry.entry_count.saturating_add(1);
        let item_entry = entry
            .items
            .entry(r.item_key.clone())
            .or_insert_with(|| (r.item_summary.clone(), 0));
        item_entry.1 = item_entry.1.saturating_add(secs);
    }
    let mut projects: Vec<ProjectTotalRow> = proj_map
        .into_iter()
        .map(|(project_key, accum)| {
            let mut items: Vec<(String, String, u64)> = accum
                .items
                .into_iter()
                .map(|(k, (s, v))| (k, s, v))
                .collect();
            items.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
            ProjectTotalRow {
                project_key,
                project_label: accum.label,
                total_seconds: accum.total_seconds,
                entry_count: accum.entry_count,
                items,
            }
        })
        .collect();
    projects.sort_by(|a, b| {
        b.total_seconds
            .cmp(&a.total_seconds)
            .then_with(|| a.project_key.cmp(&b.project_key))
    });

    // Build estimate report rows (JWD-035): selected-period membership vs Jira-wide totals
    let mut rep_map: BTreeMap<(Option<String>, String), EstimateReportRow> = BTreeMap::new();
    for r in &rows {
        let key = (r.connection_id.clone(), r.item_key.clone());
        let entry = rep_map.entry(key).or_insert_with(|| {
            let meta = if include_remote {
                r.connection_id
                    .as_ref()
                    .and_then(|cid| issue_estimates.get(&(cid.clone(), r.item_key.clone())))
            } else {
                None
            };
            let (estimates_available, orig, spent, rem, var) = if let Some(m) = meta {
                let variance = match (m.time_spent_secs, m.original_estimate_secs) {
                    (Some(s), Some(o)) => Some(s as i64 - o as i64),
                    _ => None,
                };
                (
                    true,
                    m.original_estimate_secs,
                    m.time_spent_secs,
                    m.remaining_estimate_secs,
                    variance,
                )
            } else {
                (false, None, None, None, None)
            };
            EstimateReportRow {
                item_key: r.item_key.clone(),
                item_summary: r.item_summary.clone(),
                project_key: r.project_key.clone(),
                connection_id: r.connection_id.clone(),
                connection_label: r.connection_label.clone(),
                selected_period_seconds: 0,
                estimates_available,
                original_estimate_secs: orig,
                jira_total_spent_secs: spent,
                remaining_estimate_secs: rem,
                variance_secs: var,
            }
        });
        entry.selected_period_seconds = entry
            .selected_period_seconds
            .saturating_add(u64::from(r.duration_secs));
    }
    let mut report_rows: Vec<EstimateReportRow> = rep_map.into_values().collect();
    report_rows.sort_by(|a, b| {
        b.selected_period_seconds
            .cmp(&a.selected_period_seconds)
            .then_with(|| a.item_key.cmp(&b.item_key))
    });

    Ok(SummaryPeriodBundle {
        range,
        metrics,
        needs_checking: NeedsCheckingSummary {
            count: needs_checking_count,
            total_seconds: needs_checking_secs,
        },
        rows,
        week_grid,
        projects,
        report_rows,
    })
}

/// Computes the independent three-month heatmap ending at `(anchor_year, anchor_month)` (JWD-034).
pub fn compute_three_month_heatmap(
    anchor_year: i16,
    anchor_month: i8,
    iana_zone: &str,
    local_inputs: &[LocalSummaryInput],
    remote_inputs: &[RemoteSummaryInput],
    include_remote: bool,
    daily_target_secs: u64,
) -> Result<(Vec<MonthKey>, Vec<HeatmapMonthBlock>), TimeInputError> {
    let m0 = shift_month(anchor_year, anchor_month, -2);
    let m1 = shift_month(anchor_year, anchor_month, -1);
    let m2 = (anchor_year, anchor_month);
    let months = vec![m0, m1, m2];

    let start = (m0.0, m0.1, 1);
    let end = (m2.0, m2.1, last_day_of_month(m2.0, m2.1));
    let range = compute_timezone_range(PeriodKind::Custom { start, end }, iana_zone)?;
    let empty_meta = HashMap::new();
    let bundle = compute_summary_period_bundle(
        range,
        local_inputs,
        remote_inputs,
        &empty_meta,
        include_remote,
        daily_target_secs,
    )?;

    let mut day_secs: HashMap<String, u64> = HashMap::new();
    let mut day_issues: HashMap<String, HashSet<String>> = HashMap::new();
    for r in &bundle.rows {
        *day_secs.entry(r.local_date.clone()).or_insert(0) += u64::from(r.duration_secs);
        day_issues
            .entry(r.local_date.clone())
            .or_default()
            .insert(r.item_key.clone());
    }

    let mut blocks = Vec::with_capacity(3);
    for (y, m) in &months {
        let first_date = jiff::civil::Date::new(*y, *m, 1)
            .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid heatmap month"))?;
        let first_weekday_mon0 = first_date.weekday().to_monday_zero_offset() as u8;
        let last_day = last_day_of_month(*y, *m);
        let mut days = Vec::with_capacity(last_day as usize);
        for d in 1..=last_day {
            let ymd = format_ymd((*y, *m, d));
            let secs = *day_secs.get(&ymd).unwrap_or(&0);
            let distinct = day_issues.get(&ymd).map(|s| s.len() as u32).unwrap_or(0);
            days.push(HeatmapDayCell {
                local_date: ymd,
                day_of_month: d,
                total_seconds: secs,
                distinct_issues: distinct,
                hours_level: classify_hours_level(secs, daily_target_secs).to_owned(),
                issues_level: classify_issues_level(distinct).to_owned(),
            });
        }
        blocks.push(HeatmapMonthBlock {
            year: *y,
            month: *m,
            first_weekday_mon0,
            days,
        });
    }

    Ok((months, blocks))
}

#[cfg(test)]
mod tests {
    use super::{
        classify_hours_level, classify_issues_level, compute_summary_period_bundle,
        compute_three_month_heatmap, LocalSummaryInput, RemoteSummaryInput,
    };
    use crate::reporting::{compute_timezone_range, PeriodKind};
    use crate::worklog_cache::IssueEstimateMeta;
    use std::collections::HashMap;

    #[test]
    fn merges_overlays_once_excludes_needs_checking_and_reconciles_projects_and_report() {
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
        let t0 = range.start_utc_inclusive + 3600; // Mon 01:00 UTC

        let locals = vec![
            // Local-only unpublished draft (30m)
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
                description: "Offline notes".into(),
                change_kind: "create".into(),
                is_needs_checking: false,
            },
            // Active pending edit overlay replacing remote wl-10 (45m instead of 1h)
            LocalSummaryInput {
                local_id: "loc-2".into(),
                connection_id: Some("conn-1".into()),
                connection_label: Some("Acme".into()),
                remote_worklog_id: Some("wl-10".into()),
                item_key: Some("PROJ-1".into()),
                item_summary: Some("Build summary".into()),
                project_key: "PROJ".into(),
                project_label: "PROJ".into(),
                started_at_utc_secs: t0 + 3600,
                started_utc_iso: "2026-12-28T02:00:00Z".into(),
                duration_secs: 2700,
                description: "Edited locally".into(),
                change_kind: "update".into(),
                is_needs_checking: false,
            },
            // Needs checking unknown create (20m) — MUST be excluded from verified total!
            LocalSummaryInput {
                local_id: "loc-3".into(),
                connection_id: Some("conn-1".into()),
                connection_label: Some("Acme".into()),
                remote_worklog_id: None,
                item_key: Some("PROJ-1".into()),
                item_summary: Some("Build summary".into()),
                project_key: "PROJ".into(),
                project_label: "PROJ".into(),
                started_at_utc_secs: t0 + 7200,
                started_utc_iso: "2026-12-28T03:00:00Z".into(),
                duration_secs: 1200,
                description: "Unknown timeout".into(),
                change_kind: "create".into(),
                is_needs_checking: true,
            },
        ];

        let remotes = vec![
            // Suppressed by loc-2 pending overlay
            RemoteSummaryInput {
                connection_id: "conn-1".into(),
                connection_label: "Acme".into(),
                remote_worklog_id: "wl-10".into(),
                item_key: "PROJ-1".into(),
                item_summary: "Build summary".into(),
                project_key: "PROJ".into(),
                started_at_utc_secs: t0 + 3600,
                started_utc_iso: "2026-12-28T02:00:00Z".into(),
                duration_secs: 3600,
                description: "Original remote".into(),
            },
            // Clean remote worklog (1h)
            RemoteSummaryInput {
                connection_id: "conn-1".into(),
                connection_label: "Acme".into(),
                remote_worklog_id: "wl-11".into(),
                item_key: "PROJ-1".into(),
                item_summary: "Build summary".into(),
                project_key: "PROJ".into(),
                started_at_utc_secs: t0 + 10800,
                started_utc_iso: "2026-12-28T04:00:00Z".into(),
                duration_secs: 3600,
                description: "Confirmed remote".into(),
            },
        ];

        let mut estimates = HashMap::new();
        estimates.insert(
            ("conn-1".into(), "PROJ-1".into()),
            IssueEstimateMeta {
                item_key: "PROJ-1".into(),
                summary: "Build summary".into(),
                project_key: "PROJ".into(),
                original_estimate_secs: Some(36_000), // 10h Jira-wide
                time_spent_secs: Some(28_800),        // 8h Jira-wide (larger than selected period!)
                remaining_estimate_secs: Some(7_200), // 2h Jira-wide
            },
        );

        let bundle_res =
            compute_summary_period_bundle(range, &locals, &remotes, &estimates, true, 28_800);
        assert!(bundle_res.is_ok());
        let Ok(bundle) = bundle_res else {
            return;
        };

        // Verified total = 1800 (loc-1) + 2700 (loc-2 overlay) + 3600 (wl-11) = 8100s
        assert_eq!(bundle.metrics.total_seconds, 8100);
        assert_eq!(bundle.needs_checking.count, 1);
        assert_eq!(bundle.needs_checking.total_seconds, 1200);

        // Project totals reconcile 100% with selected-period total
        let proj_sum: u64 = bundle.projects.iter().map(|p| p.total_seconds).sum();
        assert_eq!(proj_sum, bundle.metrics.total_seconds);
        assert_eq!(
            bundle.week_grid.grand_total_seconds,
            bundle.metrics.total_seconds
        );

        // Report distinguishes selected-period (6300s) from Jira-wide spent (28800s)
        let proj1_opt = bundle.report_rows.iter().find(|r| r.item_key == "PROJ-1");
        assert!(proj1_opt.is_some());
        if let Some(proj1) = proj1_opt {
            assert_eq!(proj1.selected_period_seconds, 6300);
            assert!(proj1.estimates_available);
            assert_eq!(proj1.jira_total_spent_secs, Some(28_800));
            assert_eq!(proj1.original_estimate_secs, Some(36_000));
            assert_eq!(proj1.variance_secs, Some(-7_200));
        }

        // Local-only item has estimates_available = false
        let unassigned_opt = bundle
            .report_rows
            .iter()
            .find(|r| r.item_key == "Unassigned");
        assert!(unassigned_opt.is_some());
        if let Some(unassigned) = unassigned_opt {
            assert!(!unassigned.estimates_available);
            assert_eq!(unassigned.jira_total_spent_secs, None);
        }
    }

    #[test]
    fn heatmap_thresholds_and_three_month_window_are_independent() {
        assert_eq!(classify_hours_level(0, 28_800), "0");
        assert_eq!(classify_hours_level(7_200, 28_800), "low1"); // 25%
        assert_eq!(classify_hours_level(25_920, 28_800), "goal"); // 90%
        assert_eq!(classify_hours_level(36_000, 28_800), "over1"); // 125%
        assert_eq!(classify_issues_level(0), "0");
        assert_eq!(classify_issues_level(1), "n1");
        assert_eq!(classify_issues_level(8), "n8");

        let hm_res = compute_three_month_heatmap(2026, 12, "UTC", &[], &[], false, 28_800);
        assert!(hm_res.is_ok());
        if let Ok((months, blocks)) = hm_res {
            assert_eq!(months, vec![(2026, 10), (2026, 11), (2026, 12)]);
            assert_eq!(blocks.len(), 3);
            assert_eq!(blocks[0].days.len(), 31);
            assert_eq!(blocks[1].days.len(), 30);
            assert_eq!(blocks[2].days.len(), 31);
        }
    }
}
