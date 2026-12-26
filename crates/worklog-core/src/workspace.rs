//! Pure offline personal workspace validation and records (JWD-060, JWD-062, JWD-063).
//!
//! Zero Tauri, SQLite, or provider dependencies. Reuses `JWD-012` duration and IANA timezone rules.

use crate::contracts::{MAX_DESCRIPTION_LEN, MAX_NAME_LEN};
use crate::time_input::{parse_duration_input, resolve_local_start_time, DstResolutionPolicy};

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

/// Validates duration, local start date/time, IANA timezone, and description using shared `JWD-012` rules.
pub fn validate_worklog_draft_input(
    duration_input: &str,
    start_local_iso: &str,
    iana_zone: &str,
    description: &str,
) -> Result<ValidatedWorklogDraft, String> {
    let checked_dur = parse_duration_input(duration_input).map_err(|e| e.to_string())?;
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
    let desc = validate_worklog_description(description)?;
    let start_utc = jiff::Timestamp::from_second(zoned.utc_epoch_secs())
        .map(|ts| ts.to_string())
        .map_err(|_| "Failed to format resolved UTC timestamp.".to_owned())?;

    Ok(ValidatedWorklogDraft {
        duration_secs: checked_dur.as_u32(),
        start_utc,
        iana_zone: zoned.iana_zone().to_owned(),
        description: desc,
    })
}

#[cfg(test)]
mod tests {
    use super::{parse_local_datetime_iso, validate_bounded_label, validate_worklog_draft_input};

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
}
