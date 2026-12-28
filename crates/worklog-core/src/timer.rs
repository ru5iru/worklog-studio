//! Pure clock-derived persistent timer state machine (JWD-016, JWD-017, JWD-018, JWD-074).
//!
//! Elapsed work time is derived strictly from timestamps and persisted pause/sleep intervals,
//! NEVER from UI tick counts. Zero SQLite, HTTP, or Tauri dependencies.

use crate::ALLOWED_MAIN_WINDOW;

/// Secondary floating timer window label (restricted capability boundary; JWD-018).
pub const FLOATING_TIMER_WINDOW: &str = "floating-timer";

/// Rust-to-webview event emitted on every persisted timer state transition.
pub const TIMER_UPDATED_EVENT: &str = "worklog://timer-updated";

/// Rust-to-webview event emitted when explicit Quit is requested while a timer is active.
pub const QUIT_REQUESTED_EVENT: &str = "worklog://quit-requested";

/// Validates that a window label is permitted to observe/pause/resume the shared timer.
pub fn validate_timer_window(label: &str) -> Result<(), &'static str> {
    if label == ALLOWED_MAIN_WINDOW || label == FLOATING_TIMER_WINDOW {
        Ok(())
    } else {
        Err("Window is not authorized to access timer state.")
    }
}

/// Persisted timer lifecycle state matching SQLite `active_timer.state` CHECK constraint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Running,
    Paused,
    Review,
}

impl TimerState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Review => "review",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim() {
            "running" => Ok(Self::Running),
            "paused" => Ok(Self::Paused),
            "review" => Ok(Self::Review),
            other => Err(format!("Unknown timer state: {other}")),
        }
    }
}

/// One persisted pause interval in `timer_pauses`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerPauseInterval {
    pub paused_at_epoch_secs: i64,
    pub resumed_at_epoch_secs: Option<i64>,
}

/// One persisted sleep-gap decision in `timer_sleep_gaps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimerSleepGap {
    pub gap_start_epoch_secs: i64,
    pub gap_end_epoch_secs: i64,
    pub included: bool,
}

/// Authoritative Rust-owned active timer record persisted in SQLite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveTimerRecord {
    pub session_id: String,
    pub profile_id: String,
    pub revision: i64,
    pub state: TimerState,
    pub started_at_epoch_secs: i64,
    pub started_at_utc: String,
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub connection_id: Option<String>,
    pub target_issue_key: Option<String>,
    pub description: String,
    pub pauses: Vec<TimerPauseInterval>,
    pub sleep_gaps: Vec<TimerSleepGap>,
}

/// Derives elapsed active work seconds strictly from wall-clock timestamps and pause/sleep intervals.
/// Never returns negative values even if the system clock moves backwards (JWD-016, JWD-019).
pub fn compute_elapsed_work_secs(timer: &ActiveTimerRecord, now_epoch_secs: i64) -> u64 {
    let total_span = now_epoch_secs
        .saturating_sub(timer.started_at_epoch_secs)
        .max(0) as u64;

    let mut total_paused: u64 = 0;
    for p in &timer.pauses {
        let end = p.resumed_at_epoch_secs.unwrap_or(now_epoch_secs);
        let dur = end.saturating_sub(p.paused_at_epoch_secs).max(0) as u64;
        total_paused = total_paused.saturating_add(dur);
    }

    let mut excluded_sleep: u64 = 0;
    for g in &timer.sleep_gaps {
        if !g.included {
            let dur = g
                .gap_end_epoch_secs
                .saturating_sub(g.gap_start_epoch_secs)
                .max(0) as u64;
            excluded_sleep = excluded_sleep.saturating_add(dur);
        }
    }

    total_span
        .saturating_sub(total_paused)
        .saturating_sub(excluded_sleep)
}

/// Detects a wake/sleep gap strictly from wall-clock jump exceeding `min_gap_secs` (JWD-019).
/// Never equates screen lock with sleep.
pub fn detect_sleep_gap(
    last_heartbeat_epoch_secs: i64,
    now_epoch_secs: i64,
    min_gap_secs: i64,
) -> Option<(i64, i64)> {
    let delta = now_epoch_secs.saturating_sub(last_heartbeat_epoch_secs);
    if delta >= min_gap_secs.max(60) {
        Some((last_heartbeat_epoch_secs, now_epoch_secs))
    } else {
        None
    }
}

/// Formats an epoch-seconds value into a concise safe tray status string (zero work descriptions!).
pub fn format_safe_tray_status(state: Option<TimerState>, locked: bool) -> &'static str {
    if locked {
        return "Worklog Studio — Locked";
    }
    match state {
        None => "Worklog Studio — Idle",
        Some(TimerState::Running) => "Worklog Studio — Timer running",
        Some(TimerState::Paused) => "Worklog Studio — Timer paused",
        Some(TimerState::Review) => "Worklog Studio — Timer in review",
    }
}

/// Formats elapsed seconds as a valid `JWD-012` duration string (minimum `1m` for review pre-fill).
pub fn format_elapsed_for_draft_input(elapsed_secs: u64) -> String {
    let rounded_mins = elapsed_secs.div_ceil(60).max(1);
    let hrs = rounded_mins / 60;
    let mins = rounded_mins % 60;
    if hrs > 0 && mins > 0 {
        format!("{hrs}h {mins}m")
    } else if hrs > 0 {
        format!("{hrs}h")
    } else {
        format!("{mins}m")
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compute_elapsed_work_secs, format_elapsed_for_draft_input, format_safe_tray_status,
        validate_timer_window, ActiveTimerRecord, TimerPauseInterval, TimerSleepGap, TimerState,
        FLOATING_TIMER_WINDOW,
    };

    fn sample_timer(state: TimerState, started: i64) -> ActiveTimerRecord {
        ActiveTimerRecord {
            session_id: "tmr-1".to_owned(),
            profile_id: "prof-1".to_owned(),
            revision: 1,
            state,
            started_at_epoch_secs: started,
            started_at_utc: format!("epoch-utc-{started}"),
            project_id: None,
            task_id: None,
            connection_id: None,
            target_issue_key: None,
            description: "Secret work note never shown in tray".to_owned(),
            pauses: Vec::new(),
            sleep_gaps: Vec::new(),
        }
    }

    #[test]
    fn elapsed_is_derived_from_clock_and_excludes_pauses_and_excluded_sleep() {
        let mut t = sample_timer(TimerState::Running, 1_000);
        // 300s elapsed
        assert_eq!(compute_elapsed_work_secs(&t, 1_300), 300);

        // Pause from 1100 to 1200 (100s paused) -> 200s active
        t.pauses.push(TimerPauseInterval {
            paused_at_epoch_secs: 1_100,
            resumed_at_epoch_secs: Some(1_200),
        });
        assert_eq!(compute_elapsed_work_secs(&t, 1_300), 200);

        // Open pause starting at 1300 -> advancing clock to 1900 adds ZERO elapsed work!
        t.state = TimerState::Paused;
        t.pauses.push(TimerPauseInterval {
            paused_at_epoch_secs: 1_300,
            resumed_at_epoch_secs: None,
        });
        assert_eq!(compute_elapsed_work_secs(&t, 1_900), 200);

        // Excluded sleep gap of 50s subtracts 50s; included sleep gap subtracts 0s
        t.sleep_gaps.push(TimerSleepGap {
            gap_start_epoch_secs: 1_010,
            gap_end_epoch_secs: 1_060,
            included: false,
        });
        t.sleep_gaps.push(TimerSleepGap {
            gap_start_epoch_secs: 1_210,
            gap_end_epoch_secs: 1_240,
            included: true,
        });
        assert_eq!(compute_elapsed_work_secs(&t, 1_900), 150);
    }

    #[test]
    fn backwards_clock_skew_never_produces_negative_elapsed() {
        let t = sample_timer(TimerState::Running, 5_000);
        assert_eq!(compute_elapsed_work_secs(&t, 4_000), 0);
    }

    #[test]
    fn tray_status_never_leaks_work_descriptions_and_respects_lock() {
        assert_eq!(
            format_safe_tray_status(Some(TimerState::Running), true),
            "Worklog Studio — Locked"
        );
        assert_eq!(
            format_safe_tray_status(Some(TimerState::Running), false),
            "Worklog Studio — Timer running"
        );
        assert_eq!(format_elapsed_for_draft_input(0), "1m");
        assert_eq!(format_elapsed_for_draft_input(5_400), "1h 30m");
        assert!(validate_timer_window("main").is_ok());
        assert!(validate_timer_window(FLOATING_TIMER_WINDOW).is_ok());
        assert!(validate_timer_window("untrusted").is_err());
    }
}
