//! Pure Rust timezone-aware date ranges, daily buckets, and selected-period metrics (JWD-029).
//!
//! Shared by the offline worklog list, Summary metrics/grid, and CSV export selection
//! so all three surfaces use one authoritative range and timezone calculation.

use crate::time_input::TimeInputError;
use jiff::civil::{Date, Weekday};
use jiff::tz::TimeZone;
use jiff::Timestamp;

/// Supported period range selectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeriodKind {
    /// Monday through Sunday containing the anchor local date.
    WeekMonSun { year: i16, month: i8, day: i8 },
    /// Full calendar month (1st through last day of month).
    Month { year: i16, month: i8 },
    /// Inclusive custom range; reversed dates are normalized so `start <= end`.
    Custom {
        start: (i16, i8, i8),
        end: (i16, i8, i8),
    },
}

/// Authoritative timezone-aware local date range with exact half-open UTC bounds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimezoneDateRange {
    pub iana_zone: String,
    pub start_date: (i16, i8, i8),
    pub end_date: (i16, i8, i8),
    pub start_utc_inclusive: i64,
    pub end_utc_exclusive: i64,
    pub local_dates: Vec<(i16, i8, i8)>,
}

/// Minimal worklog contribution input for period aggregation (provider-neutral).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricWorklogInput {
    pub started_at_utc_secs: i64,
    pub duration_secs: u32,
}

/// Daily bucket for one local date in the selected range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DailyTotal {
    pub local_date: (i16, i8, i8),
    pub is_weekday: bool,
    pub total_seconds: u64,
    pub on_target: bool,
}

/// Selected-period summary metrics computed in Rust.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeriodMetrics {
    pub total_seconds: u64,
    pub logged_days: u32,
    pub average_per_logged_day_secs: u64,
    pub weekday_count: u32,
    pub on_target_weekdays: u32,
    /// On-target weekday percentage in basis points (`0..=10_000`, e.g. `8000` = `80.00%`).
    pub on_target_rate_bps: u32,
    pub daily_totals: Vec<DailyTotal>,
}

fn to_civil_date(ymd: (i16, i8, i8)) -> Result<Date, TimeInputError> {
    Date::new(ymd.0, ymd.1, ymd.2)
        .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid civil date"))
}

fn from_civil_date(d: Date) -> (i16, i8, i8) {
    (d.year(), d.month(), d.day())
}

fn is_mon_to_fri(weekday: Weekday) -> bool {
    !matches!(weekday, Weekday::Saturday | Weekday::Sunday)
}

fn start_of_day_utc(date: Date, tz: &TimeZone) -> Result<i64, TimeInputError> {
    let dt = date.at(0, 0, 0, 0);
    let ts = tz
        .to_ambiguous_timestamp(dt)
        .compatible()
        .map_err(|_| TimeInputError::InvalidLocalDateTime("failed resolving local midnight"))?;
    Ok(ts.as_second())
}

/// Computes an inclusive local date range and its exact half-open UTC bounds `[start, end)`
/// in the configured IANA timezone.
pub fn compute_timezone_range(
    kind: PeriodKind,
    iana_zone: &str,
) -> Result<TimezoneDateRange, TimeInputError> {
    let tz = TimeZone::get(iana_zone)
        .map_err(|_| TimeInputError::InvalidTimezone("unknown IANA timezone identifier"))?;

    let (start, end) = match kind {
        PeriodKind::WeekMonSun { year, month, day } => {
            let anchor = to_civil_date((year, month, day))?;
            let offset_from_mon = i64::from(anchor.weekday().to_monday_zero_offset());
            let mut mon = anchor;
            for _ in 0..offset_from_mon {
                mon = mon
                    .yesterday()
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("date underflow"))?;
            }
            let mut sun = mon;
            for _ in 0..6 {
                sun = sun
                    .tomorrow()
                    .map_err(|_| TimeInputError::InvalidLocalDateTime("date overflow"))?;
            }
            (mon, sun)
        }
        PeriodKind::Month { year, month } => {
            let first = to_civil_date((year, month, 1))?;
            let last = first.last_of_month();
            (first, last)
        }
        PeriodKind::Custom { start, end } => {
            let a = to_civil_date(start)?;
            let b = to_civil_date(end)?;
            if a <= b {
                (a, b)
            } else {
                (b, a)
            }
        }
    };

    let mut local_dates = Vec::new();
    let mut cursor = start;
    loop {
        local_dates.push(from_civil_date(cursor));
        if cursor == end {
            break;
        }
        cursor = cursor
            .tomorrow()
            .map_err(|_| TimeInputError::InvalidLocalDateTime("date range overflow"))?;
        if local_dates.len() > 3_660 {
            return Err(TimeInputError::InvalidLocalDateTime(
                "date range exceeds maximum 10-year bound",
            ));
        }
    }

    let next_day = end
        .tomorrow()
        .map_err(|_| TimeInputError::InvalidLocalDateTime("end date overflow"))?;
    let start_utc_inclusive = start_of_day_utc(start, &tz)?;
    let end_utc_exclusive = start_of_day_utc(next_day, &tz)?;

    Ok(TimezoneDateRange {
        iana_zone: iana_zone.to_owned(),
        start_date: from_civil_date(start),
        end_date: from_civil_date(end),
        start_utc_inclusive,
        end_utc_exclusive,
        local_dates,
    })
}

/// Filters worklogs belonging strictly to the shared half-open UTC range `[start, end)`
/// so grid, metrics, and CSV export select identical entries.
pub fn filter_entries_in_range(
    range: &TimezoneDateRange,
    entries: &[MetricWorklogInput],
) -> Vec<MetricWorklogInput> {
    entries
        .iter()
        .copied()
        .filter(|e| {
            e.started_at_utc_secs >= range.start_utc_inclusive
                && e.started_at_utc_secs < range.end_utc_exclusive
        })
        .collect()
}

/// Computes daily totals and selected-period metrics in the range's configured IANA timezone.
///
/// Rules (FR-013):
/// - Average is per logged day (days with `total_seconds > 0`).
/// - On-target threshold is 90% of `daily_target_secs` (`logged * 100 >= target * 90`).
/// - On-target denominator includes all selected Mon-Fri weekdays (including future dates).
pub fn compute_period_metrics(
    range: &TimezoneDateRange,
    entries: &[MetricWorklogInput],
    daily_target_secs: u64,
) -> Result<PeriodMetrics, TimeInputError> {
    let tz = TimeZone::get(&range.iana_zone)
        .map_err(|_| TimeInputError::InvalidTimezone("unknown IANA timezone identifier"))?;

    let mut daily_totals = Vec::with_capacity(range.local_dates.len());
    for &ymd in &range.local_dates {
        let d = to_civil_date(ymd)?;
        daily_totals.push(DailyTotal {
            local_date: ymd,
            is_weekday: is_mon_to_fri(d.weekday()),
            total_seconds: 0,
            on_target: false,
        });
    }

    for entry in filter_entries_in_range(range, entries) {
        let ts = Timestamp::from_second(entry.started_at_utc_secs)
            .map_err(|_| TimeInputError::InvalidLocalDateTime("invalid UTC timestamp"))?;
        let zoned = ts.to_zoned(tz.clone());
        let ymd = (zoned.year(), zoned.month(), zoned.day());
        if let Some(bucket) = daily_totals.iter_mut().find(|b| b.local_date == ymd) {
            bucket.total_seconds = bucket
                .total_seconds
                .saturating_add(u64::from(entry.duration_secs));
        }
    }

    let mut total_seconds: u64 = 0;
    let mut logged_days: u32 = 0;
    let mut weekday_count: u32 = 0;
    let mut on_target_weekdays: u32 = 0;

    for bucket in &mut daily_totals {
        total_seconds = total_seconds.saturating_add(bucket.total_seconds);
        if bucket.total_seconds > 0 {
            logged_days = logged_days.saturating_add(1);
        }
        let meets_target = daily_target_secs > 0
            && u128::from(bucket.total_seconds).saturating_mul(100)
                >= u128::from(daily_target_secs).saturating_mul(90);
        bucket.on_target = meets_target;
        if bucket.is_weekday {
            weekday_count = weekday_count.saturating_add(1);
            if meets_target {
                on_target_weekdays = on_target_weekdays.saturating_add(1);
            }
        }
    }

    let average_per_logged_day_secs = if logged_days > 0 {
        total_seconds / u64::from(logged_days)
    } else {
        0
    };
    let on_target_rate_bps = if weekday_count > 0 {
        on_target_weekdays
            .saturating_mul(10_000)
            .checked_div(weekday_count)
            .unwrap_or(0)
    } else {
        0
    };

    Ok(PeriodMetrics {
        total_seconds,
        logged_days,
        average_per_logged_day_secs,
        weekday_count,
        on_target_weekdays,
        on_target_rate_bps,
        daily_totals,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        compute_period_metrics, compute_timezone_range, filter_entries_in_range,
        MetricWorklogInput, PeriodKind,
    };

    #[test]
    fn colombo_single_day_matches_reference_fixture_bounds() {
        // 2026-10-01 in Asia/Colombo (+05:30):
        // start = 2026-09-30T18:30:00Z (1790793000), end = 2026-10-01T18:30:00Z (1790879400)
        let range = compute_timezone_range(
            PeriodKind::Custom {
                start: (2026, 10, 1),
                end: (2026, 10, 1),
            },
            "Asia/Colombo",
        );
        assert!(range.is_ok());
        if let Ok(r) = range {
            assert_eq!(r.start_utc_inclusive, 1_790_793_000);
            assert_eq!(r.end_utc_exclusive, 1_790_879_400);
            assert_eq!(r.end_utc_exclusive - r.start_utc_inclusive, 86_400);
            assert_eq!(r.local_dates, vec![(2026, 10, 1)]);
        }
    }

    #[test]
    fn new_york_dst_spring_forward_and_fall_back_day_lengths() {
        let spring = compute_timezone_range(
            PeriodKind::Custom {
                start: (2026, 3, 8),
                end: (2026, 3, 8),
            },
            "America/New_York",
        );
        assert!(spring.is_ok());
        if let Ok(r) = spring {
            assert_eq!(r.end_utc_exclusive - r.start_utc_inclusive, 23 * 3600);
        }

        let fall = compute_timezone_range(
            PeriodKind::Custom {
                start: (2026, 11, 1),
                end: (2026, 11, 1),
            },
            "America/New_York",
        );
        assert!(fall.is_ok());
        if let Ok(r) = fall {
            assert_eq!(r.end_utc_exclusive - r.start_utc_inclusive, 25 * 3600);
        }
    }

    #[test]
    fn week_month_and_reversed_custom_ranges_normalize_correctly() {
        // 2026-10-04 is Sunday -> Mon-Sun week is 2026-09-28 ..= 2026-10-04
        let week = compute_timezone_range(
            PeriodKind::WeekMonSun {
                year: 2026,
                month: 10,
                day: 4,
            },
            "UTC",
        );
        assert!(week.is_ok());
        if let Ok(r) = week {
            assert_eq!(r.start_date, (2026, 9, 28));
            assert_eq!(r.end_date, (2026, 10, 4));
            assert_eq!(r.local_dates.len(), 7);
        }

        // February 2024 leap year has 29 days; February 2026 has 28 days.
        let feb_leap = compute_timezone_range(
            PeriodKind::Month {
                year: 2024,
                month: 2,
            },
            "UTC",
        );
        let feb_std = compute_timezone_range(
            PeriodKind::Month {
                year: 2026,
                month: 2,
            },
            "UTC",
        );
        if let (Ok(l), Ok(s)) = (feb_leap, feb_std) {
            assert_eq!(l.local_dates.len(), 29);
            assert_eq!(s.local_dates.len(), 28);
        }

        // Reversed custom range normalizes cleanly.
        let custom = compute_timezone_range(
            PeriodKind::Custom {
                start: (2026, 10, 10),
                end: (2026, 10, 5),
            },
            "UTC",
        );
        if let Ok(r) = custom {
            assert_eq!(r.start_date, (2026, 10, 5));
            assert_eq!(r.end_date, (2026, 10, 10));
            assert_eq!(r.local_dates.len(), 6);
        }
    }

    #[test]
    fn metrics_use_logged_day_average_90_percent_target_and_all_weekdays() {
        // Mon 2026-10-05 ..= Sun 2026-10-11 (5 weekdays including future Wed-Fri)
        let range = compute_timezone_range(
            PeriodKind::WeekMonSun {
                year: 2026,
                month: 10,
                day: 6,
            },
            "UTC",
        );
        assert!(range.is_ok());
        if let Ok(r) = range {
            // Daily target = 8h (28,800s); 90% threshold = 25,920s.
            // Mon: 25,920s (exact 90% -> ON target)
            // Tue: 25,919s (just under 90% -> NOT on target)
            // Wed-Fri: 0s (future/unlogged weekdays still counted in weekday_count = 5)
            // Out-of-range entry before Mon is excluded by shared range filter.
            let entries = [
                MetricWorklogInput {
                    started_at_utc_secs: r.start_utc_inclusive - 60,
                    duration_secs: 3600,
                },
                MetricWorklogInput {
                    started_at_utc_secs: r.start_utc_inclusive + 3600,
                    duration_secs: 25_920,
                },
                MetricWorklogInput {
                    started_at_utc_secs: r.start_utc_inclusive + 86_400 + 3600,
                    duration_secs: 25_919,
                },
            ];

            let selected = filter_entries_in_range(&r, &entries);
            assert_eq!(selected.len(), 2);

            let metrics = compute_period_metrics(&r, &entries, 28_800);
            assert!(metrics.is_ok());
            if let Ok(m) = metrics {
                assert_eq!(m.total_seconds, 51_839);
                assert_eq!(m.logged_days, 2);
                assert_eq!(m.average_per_logged_day_secs, 51_839 / 2);
                assert_eq!(m.weekday_count, 5);
                assert_eq!(m.on_target_weekdays, 1);
                assert_eq!(m.on_target_rate_bps, 2_000); // 1/5 = 20.00%
            }
        }
    }
}
