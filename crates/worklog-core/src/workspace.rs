//! Pure offline personal workspace validation and records (JWD-060, JWD-062, JWD-063).
//!
//! Zero Tauri, SQLite, or provider dependencies. Reuses `JWD-012` duration and IANA timezone rules.

use crate::contracts::{MAX_DESCRIPTION_LEN, MAX_NAME_LEN, MAX_PAGE_LIMIT};
use crate::reporting::{
    compute_period_metrics, compute_timezone_range, MetricWorklogInput, PeriodKind,
};
use crate::time_input::{parse_duration_input, resolve_local_start_time, DstResolutionPolicy};

/// Mandatory truthful scope label for local-only daily totals (JWD-088, FR-045).
pub const LOCAL_ONLY_SCOPE_LABEL: &str = "Local entries only; no Jira connection configured";

/// Mandatory API-token mode disclosure shown in Connections UI (JWD-009, FR-001, NFR-001).
pub const JIRA_API_TOKEN_DISCLOSURE: &str =
    "Jira Cloud connections use personal email + API token held in Windows Credential Manager. \
     Tokens are never stored in SQLite or returned to the UI.";

/// Durable provider connection metadata (zero raw tokens stored in SQLite; JWD-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionRecord {
    pub connection_id: String,
    pub profile_id: String,
    pub provider_kind: String,
    pub resource_id: String,
    pub verified_user_id: String,
    pub safe_name: String,
    pub credential_ref: String,
    pub generation: i64,
}

/// Rust-calculated local daily summary for a single local date and IANA timezone (JWD-088).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalDailySummary {
    pub local_date: String,
    pub iana_zone: String,
    pub scope_label: &'static str,
    pub total_seconds: u64,
    pub total_matching_entries: usize,
    pub entries: Vec<LocalWorklogRecord>,
}

/// Parses `"YYYY-MM-DD"` into `(year, month, day)`.
pub fn parse_local_date_iso(raw: &str) -> Result<(i16, i8, i8), String> {
    let parts: Vec<&str> = raw.trim().split('-').collect();
    if parts.len() != 3 {
        return Err("Date must use YYYY-MM-DD format.".to_owned());
    }
    let year: i16 = parts[0]
        .parse()
        .map_err(|_| "Invalid year in date.".to_owned())?;
    let month: i8 = parts[1]
        .parse()
        .map_err(|_| "Invalid month in date.".to_owned())?;
    let day: i8 = parts[2]
        .parse()
        .map_err(|_| "Invalid day in date.".to_owned())?;
    Ok((year, month, day))
}

/// Computes the bounded local-only daily entry list and Rust-calculated daily total
/// using shared `JWD-029` timezone range rules (`compute_timezone_range` + `compute_period_metrics`).
pub fn compute_local_daily_summary(
    all_entries: &[LocalWorklogRecord],
    local_date_iso: &str,
    iana_zone: &str,
) -> Result<LocalDailySummary, String> {
    let ymd = parse_local_date_iso(local_date_iso)?;
    let range = compute_timezone_range(
        PeriodKind::Custom {
            start: ymd,
            end: ymd,
        },
        iana_zone.trim(),
    )
    .map_err(|e| e.to_string())?;

    let mut matching: Vec<LocalWorklogRecord> = Vec::new();
    let mut metric_inputs: Vec<MetricWorklogInput> = Vec::new();
    for entry in all_entries {
        if let Ok(ts) = entry.start_utc.parse::<jiff::Timestamp>() {
            let secs = ts.as_second();
            if secs >= range.start_utc_inclusive && secs < range.end_utc_exclusive {
                metric_inputs.push(MetricWorklogInput {
                    started_at_utc_secs: secs,
                    duration_secs: entry.duration_secs,
                });
                matching.push(entry.clone());
            }
        }
    }

    let metrics =
        compute_period_metrics(&range, &metric_inputs, 28_800).map_err(|e| e.to_string())?;
    let total_matching_entries = matching.len();
    matching.truncate(MAX_PAGE_LIMIT as usize);

    Ok(LocalDailySummary {
        local_date: format!("{:04}-{:02}-{:02}", ymd.0, ymd.1, ymd.2),
        iana_zone: range.iana_zone,
        scope_label: LOCAL_ONLY_SCOPE_LABEL,
        total_seconds: metrics.total_seconds,
        total_matching_entries,
        entries: matching,
    })
}

/// Durable local personal profile record (one device-local profile, no hosted identity).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceProfileRecord {
    pub profile_id: String,
    pub display_name: String,
    pub lock_enabled: bool,
    pub created_at_utc: String,
}

/// Durable local project record scoped to a local profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalProjectRecord {
    pub project_id: String,
    pub profile_id: String,
    pub name: String,
    pub archived: bool,
}

/// Durable optional local task record scoped to a local project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTaskRecord {
    pub task_id: String,
    pub project_id: String,
    pub title: String,
    pub archived: bool,
}

/// Durable provider-independent local worklog draft record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalWorklogRecord {
    pub local_id: String,
    pub profile_id: String,
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub connection_id: Option<String>,
    pub target_issue_key: Option<String>,
    pub revision: i64,
    pub duration_secs: u32,
    pub start_utc: String,
    pub iana_zone: String,
    pub description: String,
    pub draft_state: &'static str,
}

/// Validated worklog draft fields ready for transactional SQLite persistence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedWorklogDraft {
    pub duration_secs: u32,
    pub start_utc: String,
    pub iana_zone: String,
    pub description: String,
}

/// Validates a bounded single-line display name, project name, or task title (1..=120 chars).
pub fn validate_bounded_label(raw: &str, field_label: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("{field_label} cannot be empty."));
    }
    if trimmed.chars().count() > MAX_NAME_LEN {
        return Err(format!(
            "{field_label} cannot exceed {MAX_NAME_LEN} characters."
        ));
    }
    if trimmed.chars().any(|c| c.is_control()) {
        return Err(format!("{field_label} cannot contain control characters."));
    }
    Ok(trimmed.to_owned())
}

/// Validates a worklog description (bounded to 4,000 characters).
pub fn validate_worklog_description(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.chars().count() > MAX_DESCRIPTION_LEN {
        return Err(format!(
            "Description cannot exceed {MAX_DESCRIPTION_LEN} characters."
        ));
    }
    Ok(trimmed.to_owned())
}

/// Parses `"YYYY-MM-DDTHH:MM"` (HTML datetime-local format) into civil components.
pub fn parse_local_datetime_iso(raw: &str) -> Result<(i16, i8, i8, i8, i8), String> {
    let text = raw.trim();
    let (date_part, time_part) = text
        .split_once('T')
        .ok_or_else(|| "Start date/time must use YYYY-MM-DDTHH:MM format.".to_owned())?;
    let date_parts: Vec<&str> = date_part.split('-').collect();
    let time_parts: Vec<&str> = time_part.split(':').collect();
    if date_parts.len() != 3 || time_parts.len() < 2 || time_parts.len() > 3 {
        return Err("Start date/time must use YYYY-MM-DDTHH:MM format.".to_owned());
    }
    let year: i16 = date_parts[0]
        .parse()
        .map_err(|_| "Invalid year in start date/time.".to_owned())?;
    let month: i8 = date_parts[1]
        .parse()
        .map_err(|_| "Invalid month in start date/time.".to_owned())?;
    let day: i8 = date_parts[2]
        .parse()
        .map_err(|_| "Invalid day in start date/time.".to_owned())?;
    let hour: i8 = time_parts[0]
        .parse()
        .map_err(|_| "Invalid hour in start date/time.".to_owned())?;
    let minute: i8 = time_parts[1]
        .parse()
        .map_err(|_| "Invalid minute in start date/time.".to_owned())?;
    Ok((year, month, day, hour, minute))
}

/// Parses a start that is already an exact instant (`...Z` or a numeric offset, as Jira returns it).
/// Returns `None` for a local `YYYY-MM-DDTHH:MM` value.
fn parse_start_instant(raw: &str) -> Option<jiff::Timestamp> {
    let text = raw.trim();
    if let Ok(instant) = text.parse::<jiff::Timestamp>() {
        return Some(instant);
    }
    // Jira writes offsets without a colon: +0530.
    let split = text.len().checked_sub(5)?;
    let tail = text.get(split..)?;
    if !(tail.starts_with('+') || tail.starts_with('-'))
        || !tail[1..].chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    format!("{}{}:{}", &text[..split], &tail[..3], &tail[3..])
        .parse()
        .ok()
}

/// Formats an instant as the local `YYYY-MM-DDTHH:MM` value shown in edit forms.
pub fn local_iso_in_zone(instant_text: &str, iana_zone: &str) -> Result<String, String> {
    let instant = parse_start_instant(instant_text)
        .ok_or_else(|| "Stored start is not a valid instant.".to_owned())?;
    let zone = jiff::tz::TimeZone::get(iana_zone.trim())
        .map_err(|_| "Unknown IANA timezone.".to_owned())?;
    let local = zone.to_datetime(instant);
    Ok(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}",
        local.year(),
        local.month(),
        local.day(),
        local.hour(),
        local.minute()
    ))
}

/// Validates duration, start, IANA timezone, and description using shared `JWD-012` rules.
pub fn validate_worklog_draft_input(
    duration_input: &str,
    start_local_iso: &str,
    iana_zone: &str,
    description: &str,
) -> Result<ValidatedWorklogDraft, String> {
    let checked_dur = parse_duration_input(duration_input).map_err(|e| e.to_string())?;
    // An exact instant keeps a source start unchanged, including seconds and DST offset.
    let (start_utc, zone_name) = if let Some(instant) = parse_start_instant(start_local_iso) {
        let zone_name = iana_zone.trim();
        jiff::tz::TimeZone::get(zone_name).map_err(|_| "Unknown IANA timezone.".to_owned())?;
        (instant.to_string(), zone_name.to_owned())
    } else {
        let (year, month, day, hour, minute) = parse_local_datetime_iso(start_local_iso)?;
        let zoned = resolve_local_start_time(
            year,
            month,
            day,
            hour,
            minute,
            iana_zone.trim(),
            DstResolutionPolicy::RejectAmbiguous,
        )
        .map_err(|e| e.to_string())?;
        let utc = jiff::Timestamp::from_second(zoned.utc_epoch_secs)
            .map(|ts| ts.to_string())
            .map_err(|_| "Failed to format resolved UTC timestamp.".to_owned())?;
        (utc, zoned.iana_timezone)
    };
    let desc = validate_worklog_description(description)?;

    Ok(ValidatedWorklogDraft {
        duration_secs: checked_dur.get(),
        start_utc,
        iana_zone: zone_name,
        description: desc,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        local_iso_in_zone, parse_local_datetime_iso, validate_bounded_label,
        validate_worklog_draft_input,
    };

    #[test]
    fn exact_source_instant_is_preserved_in_any_accepted_form() {
        for (raw, expected) in [
            ("2026-11-03T08:15:42Z", "2026-11-03T08:15:42Z"),
            ("2026-11-03T13:45:42.000+0530", "2026-11-03T08:15:42Z"),
            // Second 01:30 in a repeated DST hour stays the second one.
            ("2026-11-01T01:30:00-05:00", "2026-11-01T06:30:00Z"),
        ] {
            let draft = validate_worklog_draft_input("1h", raw, "America/New_York", "");
            assert_eq!(draft.map(|d| d.start_utc), Ok(expected.to_owned()), "{raw}");
        }
        assert!(
            validate_worklog_draft_input("1h", "2026-11-03T08:15:42Z", "Nope/Zone", "").is_err()
        );
        assert_eq!(
            local_iso_in_zone("2026-11-03T08:15:42Z", "Asia/Colombo"),
            Ok("2026-11-03T13:45".to_owned())
        );
    }

    #[test]
    fn bounded_label_accepts_clean_names_and_rejects_empty_or_control() {
        assert_eq!(
            validate_bounded_label("  Personal Workspace  ", "Profile name"),
            Ok("Personal Workspace".to_owned())
        );
        assert!(validate_bounded_label("   ", "Profile name").is_err());
        assert!(validate_bounded_label("bad\nname", "Profile name").is_err());
        assert!(validate_bounded_label(&"x".repeat(121), "Profile name").is_err());
    }

    #[test]
    fn worklog_draft_validation_reuses_jwd012_duration_and_timezone_rules() {
        assert_eq!(
            parse_local_datetime_iso("2026-12-26T09:30"),
            Ok((2026, 12, 26, 9, 30))
        );
        let ok = validate_worklog_draft_input(
            "1h 30m",
            "2026-12-26T09:30",
            "Asia/Colombo",
            "Offline draft",
        );
        assert!(ok.is_ok());
        if let Ok(v) = ok {
            assert_eq!(v.duration_secs, 5400);
            assert_eq!(v.start_utc, "2026-12-26T04:00:00Z");
            assert_eq!(v.iana_zone, "Asia/Colombo");
            assert_eq!(v.description, "Offline draft");
        }

        // Invalid duration & invalid timezone fail visibly
        assert!(validate_worklog_draft_input("0m", "2026-12-26T09:30", "UTC", "bad").is_err());
        assert!(
            validate_worklog_draft_input("30m", "2026-12-26T09:30", "Mars/Olympus", "bad").is_err()
        );
    }

    #[test]
    fn daily_summary_uses_shared_timezone_ranges_and_truthful_local_scope() {
        let entries = vec![
            super::LocalWorklogRecord {
                local_id: "w1".to_owned(),
                profile_id: "p1".to_owned(),
                project_id: None,
                task_id: None,
                connection_id: None,
                target_issue_key: None,
                revision: 1,
                duration_secs: 2700,
                start_utc: "2026-12-26T09:00:00Z".to_owned(),
                iana_zone: "UTC".to_owned(),
                description: "Morning".to_owned(),
                draft_state: "local_only",
            },
            super::LocalWorklogRecord {
                local_id: "w2".to_owned(),
                profile_id: "p1".to_owned(),
                project_id: Some("proj1".to_owned()),
                task_id: None,
                connection_id: None,
                target_issue_key: None,
                revision: 1,
                duration_secs: 5400,
                start_utc: "2026-12-26T14:00:00Z".to_owned(),
                iana_zone: "UTC".to_owned(),
                description: "Afternoon".to_owned(),
                draft_state: "local_only",
            },
            super::LocalWorklogRecord {
                local_id: "w3".to_owned(),
                profile_id: "p1".to_owned(),
                project_id: None,
                task_id: None,
                connection_id: None,
                target_issue_key: None,
                revision: 1,
                duration_secs: 3600,
                start_utc: "2026-12-27T01:00:00Z".to_owned(),
                iana_zone: "UTC".to_owned(),
                description: "Next day".to_owned(),
                draft_state: "local_only",
            },
        ];

        let summary = super::compute_local_daily_summary(&entries, "2026-12-26", "UTC");
        assert!(summary.is_ok());
        if let Ok(s) = summary {
            assert_eq!(s.total_seconds, 8100);
            assert_eq!(s.total_matching_entries, 2);
            assert_eq!(s.entries.len(), 2);
            assert_eq!(s.scope_label, super::LOCAL_ONLY_SCOPE_LABEL);
        }
    }
}
