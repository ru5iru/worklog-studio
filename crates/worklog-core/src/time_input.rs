//! Pure Rust duration parsing, IANA timezone resolution, explicit DST policy,
//! and quarter-hour default rounding with date rollover (JWD-012).

use crate::domain::{CheckedDurationSecs, ZonedStartInstant, MAX_WORKLOG_DURATION_SECS};
use jiff::civil::DateTime;
use jiff::tz::{AmbiguousOffset, Disambiguation, TimeZone};
use jiff::ToSpan;
use std::fmt;

/// Explicit caller policy for DST gaps (nonexistent) and folds (ambiguous).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DstResolutionPolicy {
    /// Default: never silently normalize; require explicit caller resolution.
    RejectAmbiguous,
    /// Explicitly pick the earlier offset (e.g. first occurrence of a repeated fold hour).
    UseEarlierOffset,
    /// Explicitly pick the later offset (e.g. second occurrence of a fold or post-gap shift).
    UseLaterOffset,
}

/// Typed validation errors for duration and local start-time input rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeInputError {
    InvalidDuration(&'static str),
    InvalidTimezone(&'static str),
    InvalidLocalDateTime(&'static str),
    NonexistentLocalTime {
        zone: String,
        local_iso: String,
    },
    AmbiguousLocalTime {
        zone: String,
        local_iso: String,
        earlier_utc_secs: i64,
        later_utc_secs: i64,
    },
}

impl fmt::Display for TimeInputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDuration(reason) => write!(f, "INVALID_DURATION: {reason}"),
            Self::InvalidTimezone(reason) => write!(f, "INVALID_TIMEZONE: {reason}"),
            Self::InvalidLocalDateTime(reason) => write!(f, "INVALID_LOCAL_DATETIME: {reason}"),
            Self::NonexistentLocalTime { zone, local_iso } => write!(
                f,
                "DST_GAP: local time {local_iso} does not exist in {zone}; explicit resolution required."
            ),
            Self::AmbiguousLocalTime {
                zone, local_iso, ..
            } => write!(
                f,
                "DST_FOLD: local time {local_iso} occurs twice in {zone}; explicit offset choice required."
            ),
        }
    }
}

/// Parses a decimal number `int[.frac]` with at most 2 fractional digits into `value * 100`.
fn parse_scaled_hundredths(raw: &str) -> Result<u64, TimeInputError> {
    if raw.is_empty() || raw.len() > 12 {
        return Err(TimeInputError::InvalidDuration("invalid numeric token"));
    }
    let mut parts = raw.split('.');
    let whole_str = parts
        .next()
        .ok_or(TimeInputError::InvalidDuration("missing whole number"))?;
    let frac_str = parts.next();
    if parts.next().is_some() {
        return Err(TimeInputError::InvalidDuration("multiple decimal points"));
    }
    if whole_str.is_empty() || !whole_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(TimeInputError::InvalidDuration("non-digit whole number"));
    }
    let whole: u64 = whole_str
        .parse()
        .map_err(|_| TimeInputError::InvalidDuration("duration integer overflow"))?;

    let frac: u64 = match frac_str {
        None => 0,
        Some(f) if f.is_empty() || f.len() > 2 || !f.bytes().all(|b| b.is_ascii_digit()) => {
            return Err(TimeInputError::InvalidDuration(
                "fractional duration supports 1 or 2 ASCII digits",
            ));
        }
        Some(f) => {
            let parsed: u64 = f
                .parse()
                .map_err(|_| TimeInputError::InvalidDuration("fractional overflow"))?;
            if f.len() == 1 {
                parsed * 10
            } else {
                parsed
            }
        }
    };

    whole
        .checked_mul(100)
        .and_then(|v| v.checked_add(frac))
        .ok_or(TimeInputError::InvalidDuration("duration overflow"))
}

/// Parses user duration input into strictly positive checked seconds.
///
/// Supported formats:
/// - Bare integer minutes: `"30"` -> `1800`
/// - Explicit minutes: `"45m"` -> `2700`
/// - Hours (integer or decimal up to 2 places): `"1.5h"` -> `5400`, `"2h"` -> `7200`
/// - Compound hours + minutes: `"1h 30m"` or `"1h30m"` -> `5400`
///
/// Rejects zero, negatives, day (`d`) / week (`w`) / second (`s`) units, and overflow.
pub fn parse_duration_input(raw: &str) -> Result<CheckedDurationSecs, TimeInputError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return Err(TimeInputError::InvalidDuration(
            "duration must be 1..=32 characters",
        ));
    }
    if trimmed.contains('-') || trimmed.contains('+') {
        return Err(TimeInputError::InvalidDuration(
            "negative or signed durations are rejected",
        ));
    }

    let lower = trimmed.to_ascii_lowercase();
    if lower.contains('d') || lower.contains('w') || lower.contains('s') {
        return Err(TimeInputError::InvalidDuration(
            "unsupported duration unit (only minutes and hours are accepted)",
        ));
    }

    // Bare positive integer minutes (e.g. "30").
    if lower.bytes().all(|b| b.is_ascii_digit()) {
        let mins: u64 = lower
            .parse()
            .map_err(|_| TimeInputError::InvalidDuration("duration overflow"))?;
        let secs = mins
            .checked_mul(60)
            .ok_or(TimeInputError::InvalidDuration("duration overflow"))?;
        return finalize_seconds(secs);
    }

    // Tokenize compact or space-separated hour/minute components (e.g. "1h 30m", "1h30m", "1.5h").
    let mut total_secs: u64 = 0;
    let mut seen_h = false;
    let mut seen_m = false;
    let mut current = String::new();

    for ch in lower.chars() {
        if ch.is_ascii_whitespace() {
            if !current.is_empty() {
                return Err(TimeInputError::InvalidDuration("missing unit on token"));
            }
            continue;
        }
        if ch == 'h' {
            if seen_h || seen_m {
                return Err(TimeInputError::InvalidDuration(
                    "hours must appear once before minutes",
                ));
            }
            let hundredths = parse_scaled_hundredths(&current)?;
            // 1 hour = 3600s -> 0.01 hour = 36s exact integer arithmetic.
            let secs = hundredths
                .checked_mul(36)
                .ok_or(TimeInputError::InvalidDuration("duration overflow"))?;
            total_secs = total_secs
                .checked_add(secs)
                .ok_or(TimeInputError::InvalidDuration("duration overflow"))?;
            seen_h = true;
            current.clear();
        } else if ch == 'm' {
            if seen_m || current.contains('.') {
                return Err(TimeInputError::InvalidDuration(
                    "minutes must be a single whole-number component",
                ));
            }
            if current.is_empty() || !current.bytes().all(|b| b.is_ascii_digit()) {
                return Err(TimeInputError::InvalidDuration("invalid minutes value"));
            }
            let mins: u64 = current
                .parse()
                .map_err(|_| TimeInputError::InvalidDuration("duration overflow"))?;
            let secs = mins
                .checked_mul(60)
                .ok_or(TimeInputError::InvalidDuration("duration overflow"))?;
            total_secs = total_secs
                .checked_add(secs)
                .ok_or(TimeInputError::InvalidDuration("duration overflow"))?;
            seen_m = true;
            current.clear();
        } else if ch.is_ascii_digit() || ch == '.' {
            current.push(ch);
        } else {
            return Err(TimeInputError::InvalidDuration(
                "unexpected character in duration",
            ));
        }
    }

    if !current.is_empty() || (!seen_h && !seen_m) {
        return Err(TimeInputError::InvalidDuration("incomplete duration input"));
    }

    finalize_seconds(total_secs)
}

fn finalize_seconds(total_secs: u64) -> Result<CheckedDurationSecs, TimeInputError> {
    if total_secs == 0 {
        return Err(TimeInputError::InvalidDuration(
            "duration must be greater than zero",
        ));
    }
    if total_secs > u64::from(MAX_WORKLOG_DURATION_SECS) {
        return Err(TimeInputError::InvalidDuration(
            "duration exceeds single-entry maximum bound",
        ));
    }
    let secs_u32 = u32::try_from(total_secs)
        .map_err(|_| TimeInputError::InvalidDuration("duration overflow"))?;
    CheckedDurationSecs::new(secs_u32)
        .map_err(|_| TimeInputError::InvalidDuration("invalid checked duration"))
}

/// Resolves a local civil date/time in the configured IANA timezone under an explicit DST policy.
/// Under `DstResolutionPolicy::RejectAmbiguous`, nonexistent (gap) and ambiguous (fold) local
/// times return typed errors instead of silently normalizing.
pub fn resolve_local_start_time(
    year: i16,
    month: i8,
    day: i8,
    hour: i8,
    minute: i8,
    iana_zone: &str,
    policy: DstResolutionPolicy,
) -> Result<ZonedStartInstant, TimeInputError> {
    let tz = TimeZone::get(iana_zone)
        .map_err(|_| TimeInputError::InvalidTimezone("unknown IANA timezone identifier"))?;
    let dt = DateTime::new(year, month, day, hour, minute, 0, 0)
        .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid civil date or time"))?;
    let local_iso = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:00");
    let amb = tz.to_ambiguous_timestamp(dt);

    match amb.offset() {
        AmbiguousOffset::Unambiguous { .. } => {
            let ts = amb.unambiguous().map_err(|_| {
                TimeInputError::InvalidLocalDateTime("unambiguous resolution failed")
            })?;
            ZonedStartInstant::new(ts.as_second(), iana_zone)
                .map_err(|_| TimeInputError::InvalidTimezone("timezone identifier rejected"))
        }
        AmbiguousOffset::Gap { .. } => match policy {
            DstResolutionPolicy::RejectAmbiguous => Err(TimeInputError::NonexistentLocalTime {
                zone: iana_zone.to_owned(),
                local_iso,
            }),
            DstResolutionPolicy::UseEarlierOffset => {
                let ts = amb
                    .disambiguate(Disambiguation::Earlier)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("gap resolution failed"))?;
                ZonedStartInstant::new(ts.as_second(), iana_zone)
                    .map_err(|_| TimeInputError::InvalidTimezone("timezone identifier rejected"))
            }
            DstResolutionPolicy::UseLaterOffset => {
                let ts = amb
                    .disambiguate(Disambiguation::Later)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("gap resolution failed"))?;
                ZonedStartInstant::new(ts.as_second(), iana_zone)
                    .map_err(|_| TimeInputError::InvalidTimezone("timezone identifier rejected"))
            }
        },
        AmbiguousOffset::Fold { .. } => match policy {
            DstResolutionPolicy::RejectAmbiguous => {
                let earlier = amb
                    .clone()
                    .disambiguate(Disambiguation::Earlier)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("fold earlier failed"))?;
                let later = amb
                    .disambiguate(Disambiguation::Later)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("fold later failed"))?;
                Err(TimeInputError::AmbiguousLocalTime {
                    zone: iana_zone.to_owned(),
                    local_iso,
                    earlier_utc_secs: earlier.as_second(),
                    later_utc_secs: later.as_second(),
                })
            }
            DstResolutionPolicy::UseEarlierOffset => {
                let ts = amb
                    .disambiguate(Disambiguation::Earlier)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("fold resolution failed"))?;
                ZonedStartInstant::new(ts.as_second(), iana_zone)
                    .map_err(|_| TimeInputError::InvalidTimezone("timezone identifier rejected"))
            }
            DstResolutionPolicy::UseLaterOffset => {
                let ts = amb
                    .disambiguate(Disambiguation::Later)
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("fold resolution failed"))?;
                ZonedStartInstant::new(ts.as_second(), iana_zone)
                    .map_err(|_| TimeInputError::InvalidTimezone("timezone identifier rejected"))
            }
        },
    }
}

/// Rounds a local civil date/time to the nearest quarter-hour (half-up) while carrying
/// hour, day, month, and year rollover accurately.
pub fn round_quarter_hour_default(
    year: i16,
    month: i8,
    day: i8,
    hour: i8,
    minute: i8,
) -> Result<(i16, i8, i8, i8, i8), TimeInputError> {
    let dt = DateTime::new(year, month, day, hour, minute, 0, 0)
        .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid civil date or time"))?;
    let rem = i64::from(minute) % 15;
    let delta_mins = if rem >= 8 { 15 - rem } else { -rem };
    let rounded = dt
        .checked_add(delta_mins.minutes())
        .map_err(|_| TimeInputError::InvalidLocalDateTime("quarter-hour rollover overflow"))?;
    Ok((
        rounded.year(),
        rounded.month(),
        rounded.day(),
        rounded.hour(),
        rounded.minute(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        parse_duration_input, resolve_local_start_time, round_quarter_hour_default,
        DstResolutionPolicy, TimeInputError,
    };

    const REFERENCE_FIXTURE: &str = include_str!("../../../fixtures/reference-scenarios.json");

    #[test]
    fn duration_parser_matches_reference_scenarios_fixture_and_boundaries() {
        // Verify reference fixture still carries the expected canonical cases.
        assert!(REFERENCE_FIXTURE.contains("\"input\": \"30\""));
        assert!(REFERENCE_FIXTURE.contains("\"input\": \"1.5h\""));
        assert!(REFERENCE_FIXTURE.contains("\"input\": \"1h 30m\""));
        assert!(REFERENCE_FIXTURE.contains("\"input\": \"0\""));
        assert!(REFERENCE_FIXTURE.contains("\"input\": \"1d\""));

        let valid_cases = [
            ("30", 1800),
            ("45m", 2700),
            ("1.5h", 5400),
            ("1h 30m", 5400),
            ("1h30m", 5400),
            ("0.25h", 900),
            ("2H 15M", 8100),
        ];
        for (input, expected_secs) in valid_cases {
            let parsed = parse_duration_input(input);
            assert!(parsed.is_ok(), "expected valid duration for {input}");
            if let Ok(dur) = parsed {
                assert_eq!(dur.get(), expected_secs, "mismatch for {input}");
            }
        }

        let invalid_cases = [
            "",
            "0",
            "0m",
            "0h",
            "-30",
            "1d",
            "2w",
            "60s",
            "30m 1h",
            "1.5m",
            "99999999h",
            "1.125h",
            "abc",
        ];
        for input in invalid_cases {
            assert!(
                parse_duration_input(input).is_err(),
                "expected error for invalid duration {input}"
            );
        }
    }

    #[test]
    fn timezone_resolution_matches_reference_colombo_fixture() {
        assert!(REFERENCE_FIXTURE.contains("\"zone\": \"Asia/Colombo\""));
        assert!(REFERENCE_FIXTURE.contains("\"startUtcInclusive\": \"2026-09-30T18:30:00Z\""));

        // 2026-10-01T00:00:00+05:30 == 2026-09-30T18:30:00Z == 1790793000
        let res = resolve_local_start_time(
            2026,
            10,
            1,
            0,
            0,
            "Asia/Colombo",
            DstResolutionPolicy::RejectAmbiguous,
        );
        assert!(res.is_ok());
        if let Ok(zoned) = res {
            assert_eq!(zoned.utc_epoch_secs, 1_790_793_000);
            assert_eq!(zoned.iana_timezone, "Asia/Colombo");
        }
    }

    #[test]
    fn dst_spring_forward_gap_is_rejected_without_explicit_resolution() {
        // America/New_York springs forward on 2026-03-08 at 02:00 -> 03:00.
        let rejected = resolve_local_start_time(
            2026,
            3,
            8,
            2,
            30,
            "America/New_York",
            DstResolutionPolicy::RejectAmbiguous,
        );
        assert!(matches!(
            rejected,
            Err(TimeInputError::NonexistentLocalTime { .. })
        ));

        let explicit = resolve_local_start_time(
            2026,
            3,
            8,
            2,
            30,
            "America/New_York",
            DstResolutionPolicy::UseLaterOffset,
        );
        assert!(explicit.is_ok());
    }

    #[test]
    fn dst_fall_back_fold_requires_explicit_offset_choice() {
        // America/New_York falls back on 2026-11-01 at 02:00 -> 01:00; 01:30 occurs twice.
        let rejected = resolve_local_start_time(
            2026,
            11,
            1,
            1,
            30,
            "America/New_York",
            DstResolutionPolicy::RejectAmbiguous,
        );
        assert!(matches!(
            rejected,
            Err(TimeInputError::AmbiguousLocalTime { .. })
        ));

        let earlier = resolve_local_start_time(
            2026,
            11,
            1,
            1,
            30,
            "America/New_York",
            DstResolutionPolicy::UseEarlierOffset,
        );
        let later = resolve_local_start_time(
            2026,
            11,
            1,
            1,
            30,
            "America/New_York",
            DstResolutionPolicy::UseLaterOffset,
        );
        assert!(earlier.is_ok() && later.is_ok());
        if let (Ok(e), Ok(l)) = (earlier, later) {
            assert_eq!(l.utc_epoch_secs - e.utc_epoch_secs, 3600);
        }
    }

    #[test]
    fn quarter_hour_default_rounding_carries_day_month_and_year_rollover() {
        assert_eq!(
            round_quarter_hour_default(2026, 10, 1, 9, 7),
            Ok((2026, 10, 1, 9, 0))
        );
        assert_eq!(
            round_quarter_hour_default(2026, 10, 1, 9, 8),
            Ok((2026, 10, 1, 9, 15))
        );
        assert_eq!(
            round_quarter_hour_default(2026, 2, 28, 23, 53),
            Ok((2026, 3, 1, 0, 0))
        );
        assert_eq!(
            round_quarter_hour_default(2026, 12, 31, 23, 55),
            Ok((2027, 1, 1, 0, 0))
        );
    }
}
