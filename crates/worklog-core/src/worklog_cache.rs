//! Bounded, connection- and generation-scoped session worklog memory cache (JWD-066, JWD-030).
//!
//! Remote worklog collections, month completeness, and Jira-wide issue estimate metadata live
//! strictly in process RAM and are NEVER written to SQLite, logs, diagnostic dumps, or backup
//! payloads. Purged on lock, disconnect, erase, and app exit.

use crate::provider::RemoteWorklogItem;
use std::collections::{HashMap, HashSet};

/// Maximum cached remote worklogs per connection in session memory.
pub const MAX_CACHED_WORKLOGS_PER_CONN: usize = 2_000;

/// Maximum months loaded in a single on-demand custom range request before reporting incomplete.
pub const MAX_CUSTOM_RANGE_MONTHS: usize = 12;

/// Year-month key `(year, month)` where `month` is `1..=12`.
pub type MonthKey = (i16, i8);

/// Collision-safe remote worklog identity: `(connection_id, remote_worklog_id)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RemoteWorklogKey {
    pub connection_id: String,
    pub remote_worklog_id: String,
}

/// Jira-wide issue metadata cached in session RAM alongside on-demand worklogs (JWD-035).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueEstimateMeta {
    pub item_key: String,
    pub summary: String,
    pub project_key: String,
    pub original_estimate_secs: Option<u64>,
    pub time_spent_secs: Option<u64>,
    pub remaining_estimate_secs: Option<u64>,
}

/// Coverage snapshot returned for a requested set of months on one connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthCoverageSnapshot {
    pub complete: bool,
    pub loaded_months: Vec<MonthKey>,
    pub missing_or_failed_months: Vec<MonthKey>,
    pub last_success_utc: Option<String>,
    pub error_message: Option<String>,
    pub verified_user_items: Vec<RemoteWorklogItem>,
    pub issue_meta: HashMap<String, IssueEstimateMeta>,
}

#[derive(Debug, Clone)]
struct IssueWorklogSlice {
    complete: bool,
    items: Vec<RemoteWorklogItem>,
}

#[derive(Debug, Clone)]
struct MonthWorklogSlice {
    complete: bool,
    last_refreshed_utc: Option<String>,
    error_message: Option<String>,
    items: Vec<RemoteWorklogItem>,
    issue_meta: HashMap<String, IssueEstimateMeta>,
}

#[derive(Debug, Clone)]
struct ConnectionWorklogBucket {
    generation: i64,
    by_issue: HashMap<String, IssueWorklogSlice>,
    by_month: HashMap<MonthKey, MonthWorklogSlice>,
}

/// Computes the ordered list of calendar months covering `[start_ymd, end_ymd]` inclusive.
/// Returns `(months, truncated)` where `truncated` is `true` if the range exceeded
/// `MAX_CUSTOM_RANGE_MONTHS`.
pub fn months_covering_range(start: (i16, i8, i8), end: (i16, i8, i8)) -> (Vec<MonthKey>, bool) {
    let (s, e) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    let mut out = Vec::new();
    let mut y = s.0;
    let mut m = s.1;
    while (y, m) <= (e.0, e.1) {
        if out.len() >= MAX_CUSTOM_RANGE_MONTHS {
            return (out, true);
        }
        out.push((y, m));
        if m == 12 {
            y += 1;
            m = 1;
        } else {
            m += 1;
        }
    }
    (out, false)
}

/// Returns the last day of `(year, month)` (`28..=31`).
pub fn last_day_of_month(year: i16, month: i8) -> i8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if leap {
                29
            } else {
                28
            }
        }
        _ => 28,
    }
}

/// Shifts `(year, month)` by `delta_months` (positive or negative).
pub fn shift_month(year: i16, month: i8, delta_months: i32) -> MonthKey {
    let total = i32::from(year) * 12 + (i32::from(month) - 1) + delta_months;
    let new_year = total.div_euclid(12) as i16;
    let new_month = (total.rem_euclid(12) + 1) as i8;
    (new_year, new_month)
}

/// Bounded session-only store for fetched remote worklogs and month completeness.
#[derive(Debug, Default)]
pub struct SessionWorklogStore {
    buckets: HashMap<String, ConnectionWorklogBucket>,
}

impl SessionWorklogStore {
    /// Stores a fetched issue worklog collection ONLY if `generation` is current (prevents late
    /// in-flight responses from repopulating disconnected/erased account data).
    /// Returns `true` if stored, `false` if rejected as stale generation.
    pub fn store_issue_worklogs(
        &mut self,
        connection_id: &str,
        generation: i64,
        issue_key: &str,
        mut items: Vec<RemoteWorklogItem>,
        complete: bool,
    ) -> bool {
        let entry = self
            .buckets
            .entry(connection_id.to_owned())
            .or_insert_with(|| ConnectionWorklogBucket {
                generation,
                by_issue: HashMap::new(),
                by_month: HashMap::new(),
            });

        if generation < entry.generation {
            return false;
        }
        if generation > entry.generation {
            entry.generation = generation;
            entry.by_issue.clear();
            entry.by_month.clear();
        }

        // Enforce per-connection bounded memory cap
        let current_other_count: usize = entry
            .by_issue
            .iter()
            .filter(|(k, _)| k.as_str() != issue_key)
            .map(|(_, v)| v.items.len())
            .sum();
        let remaining_cap = MAX_CACHED_WORKLOGS_PER_CONN.saturating_sub(current_other_count);
        let capped_complete = if items.len() > remaining_cap {
            items.truncate(remaining_cap);
            false
        } else {
            complete
        };

        entry.by_issue.insert(
            issue_key.to_owned(),
            IssueWorklogSlice {
                complete: capped_complete,
                items,
            },
        );
        true
    }

    /// Stores a fetched calendar month of remote worklogs + issue estimate metadata ONLY if
    /// `generation` is current. Deduplicates repeated pages by `remote_worklog_id` and enforces
    /// `MAX_CACHED_WORKLOGS_PER_CONN`.
    #[allow(clippy::too_many_arguments)]
    pub fn store_month_worklogs(
        &mut self,
        connection_id: &str,
        generation: i64,
        month: MonthKey,
        items: Vec<RemoteWorklogItem>,
        issue_meta: HashMap<String, IssueEstimateMeta>,
        complete: bool,
        last_refreshed_utc: Option<String>,
        error_message: Option<String>,
    ) -> bool {
        let entry = self
            .buckets
            .entry(connection_id.to_owned())
            .or_insert_with(|| ConnectionWorklogBucket {
                generation,
                by_issue: HashMap::new(),
                by_month: HashMap::new(),
            });

        if generation < entry.generation {
            return false;
        }
        if generation > entry.generation {
            entry.generation = generation;
            entry.by_issue.clear();
            entry.by_month.clear();
        }

        // Deduplicate by remote_worklog_id (guards against repeated-page Jira responses)
        let mut seen = HashSet::new();
        let mut deduped = Vec::with_capacity(items.len());
        for item in items {
            if seen.insert(item.remote_worklog_id.clone()) {
                deduped.push(item);
            }
        }

        let other_month_count: usize = entry
            .by_month
            .iter()
            .filter(|(k, _)| **k != month)
            .map(|(_, v)| v.items.len())
            .sum();
        let remaining_cap = MAX_CACHED_WORKLOGS_PER_CONN.saturating_sub(other_month_count);
        let capped_complete = if deduped.len() > remaining_cap {
            deduped.truncate(remaining_cap);
            false
        } else {
            complete
        };

        entry.by_month.insert(
            month,
            MonthWorklogSlice {
                complete: capped_complete,
                last_refreshed_utc,
                error_message,
                items: deduped,
                issue_meta,
            },
        );
        true
    }

    /// Returns `true` if `month` is already completely loaded at `generation` for `connection_id`.
    pub fn has_complete_month(
        &self,
        connection_id: &str,
        generation: i64,
        month: MonthKey,
    ) -> bool {
        self.buckets
            .get(connection_id)
            .filter(|b| b.generation == generation)
            .and_then(|b| b.by_month.get(&month))
            .map(|s| s.complete)
            .unwrap_or(false)
    }

    /// Evaluates completeness and collects verified-user remote worklogs + issue metadata across
    /// `requested_months`. Only all-success requested coverage sets `complete = true`.
    pub fn month_coverage(
        &self,
        connection_id: &str,
        generation: i64,
        verified_user_id: &str,
        requested_months: &[MonthKey],
    ) -> MonthCoverageSnapshot {
        let mut loaded_months = Vec::new();
        let mut missing_or_failed_months = Vec::new();
        let mut last_success_utc: Option<String> = None;
        let mut error_message: Option<String> = None;
        let mut seen_ids = HashSet::new();
        let mut verified_user_items = Vec::new();
        let mut issue_meta = HashMap::new();

        let bucket = self
            .buckets
            .get(connection_id)
            .filter(|b| b.generation == generation);

        for &m in requested_months {
            if let Some(slice) = bucket.and_then(|b| b.by_month.get(&m)) {
                if slice.complete {
                    loaded_months.push(m);
                    if let Some(ts) = &slice.last_refreshed_utc {
                        if last_success_utc
                            .as_ref()
                            .map(|prev| ts > prev)
                            .unwrap_or(true)
                        {
                            last_success_utc = Some(ts.clone());
                        }
                    }
                    for item in &slice.items {
                        if item.author_id == verified_user_id
                            && seen_ids.insert(item.remote_worklog_id.clone())
                        {
                            verified_user_items.push(item.clone());
                        }
                    }
                    for (k, v) in &slice.issue_meta {
                        issue_meta.insert(k.clone(), v.clone());
                    }
                } else {
                    missing_or_failed_months.push(m);
                    if error_message.is_none() {
                        error_message = slice.error_message.clone();
                    }
                }
            } else {
                missing_or_failed_months.push(m);
            }
        }

        let complete = !requested_months.is_empty() && missing_or_failed_months.is_empty();
        MonthCoverageSnapshot {
            complete,
            loaded_months,
            missing_or_failed_months,
            last_success_utc,
            error_message,
            verified_user_items,
            issue_meta,
        }
    }

    /// Reads all-author worklogs for read-only issue inspection (outside personal totals).
    pub fn issue_worklogs_all_authors(
        &self,
        connection_id: &str,
        issue_key: &str,
    ) -> (Vec<RemoteWorklogItem>, bool) {
        self.buckets
            .get(connection_id)
            .and_then(|b| b.by_issue.get(issue_key))
            .map(|s| (s.items.clone(), s.complete))
            .unwrap_or_else(|| (Vec::new(), false))
    }

    /// Reads ONLY verified-user worklogs for personal reporting totals (excludes other authors).
    pub fn verified_user_worklogs(
        &self,
        connection_id: &str,
        verified_user_id: &str,
    ) -> Vec<RemoteWorklogItem> {
        let Some(bucket) = self.buckets.get(connection_id) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for slice in bucket.by_issue.values() {
            for item in &slice.items {
                if item.author_id == verified_user_id {
                    out.push(item.clone());
                }
            }
        }
        out
    }

    /// Advances generation and purges all transient worklogs for one connection (disconnect/erase).
    pub fn invalidate_and_purge_connection(&mut self, connection_id: &str, new_generation: i64) {
        self.buckets.insert(
            connection_id.to_owned(),
            ConnectionWorklogBucket {
                generation: new_generation,
                by_issue: HashMap::new(),
                by_month: HashMap::new(),
            },
        );
    }

    /// Purges all transient remote worklog history across all connections (app lock / exit).
    pub fn purge_all(&mut self) {
        for bucket in self.buckets.values_mut() {
            bucket.by_issue.clear();
            bucket.by_month.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        last_day_of_month, months_covering_range, shift_month, IssueEstimateMeta,
        SessionWorklogStore, MAX_CACHED_WORKLOGS_PER_CONN, MAX_CUSTOM_RANGE_MONTHS,
    };
    use crate::provider::RemoteWorklogItem;
    use std::collections::HashMap;

    fn mk_wl(id: &str, key: &str, author: &str, secs: u32) -> RemoteWorklogItem {
        RemoteWorklogItem {
            remote_worklog_id: id.to_owned(),
            item_key: key.to_owned(),
            author_id: author.to_owned(),
            started_utc: "2026-12-26T09:00:00Z".to_owned(),
            duration_secs: secs,
            description: format!("Worklog {id}"),
        }
    }

    #[test]
    fn two_accounts_with_colliding_ids_stay_isolated_and_author_filtered() {
        let mut store = SessionWorklogStore::default();
        assert!(store.store_issue_worklogs(
            "conn-a",
            1,
            "PROJ-1",
            vec![
                mk_wl("10001", "PROJ-1", "acct-alice", 1800),
                mk_wl("10002", "PROJ-1", "acct-other", 3600),
            ],
            true,
        ));
        assert!(store.store_issue_worklogs(
            "conn-b",
            1,
            "PROJ-1",
            vec![mk_wl("10001", "PROJ-1", "acct-bob", 900)],
            true,
        ));

        let (all_a, complete_a) = store.issue_worklogs_all_authors("conn-a", "PROJ-1");
        assert!(complete_a);
        assert_eq!(all_a.len(), 2);

        let mine_a = store.verified_user_worklogs("conn-a", "acct-alice");
        assert_eq!(mine_a.len(), 1);
        assert_eq!(mine_a[0].duration_secs, 1800);

        let mine_b = store.verified_user_worklogs("conn-b", "acct-bob");
        assert_eq!(mine_b.len(), 1);
        assert_eq!(mine_b[0].duration_secs, 900);
    }

    #[test]
    fn generation_boundary_rejects_late_stale_fetches_and_purge_clears_ram() {
        let mut store = SessionWorklogStore::default();
        assert!(store.store_issue_worklogs(
            "conn-a",
            1,
            "PROJ-1",
            vec![mk_wl("10001", "PROJ-1", "acct-alice", 1800)],
            true,
        ));

        store.invalidate_and_purge_connection("conn-a", 2);
        assert!(store
            .verified_user_worklogs("conn-a", "acct-alice")
            .is_empty());

        assert!(!store.store_issue_worklogs(
            "conn-a",
            1,
            "PROJ-1",
            vec![mk_wl("10001", "PROJ-1", "acct-alice", 1800)],
            true,
        ));
        assert!(store
            .verified_user_worklogs("conn-a", "acct-alice")
            .is_empty());

        let huge: Vec<_> = (0..(MAX_CACHED_WORKLOGS_PER_CONN + 50))
            .map(|i| mk_wl(&format!("id-{i}"), "PROJ-2", "acct-alice", 60))
            .collect();
        assert!(store.store_issue_worklogs("conn-a", 2, "PROJ-2", huge, true));
        let (capped, complete) = store.issue_worklogs_all_authors("conn-a", "PROJ-2");
        assert_eq!(capped.len(), MAX_CACHED_WORKLOGS_PER_CONN);
        assert!(!complete);

        store.purge_all();
        assert!(store
            .verified_user_worklogs("conn-a", "acct-alice")
            .is_empty());
    }

    #[test]
    fn month_coverage_handles_empty_partial_repeated_pages_and_generation_race() {
        let mut store = SessionWorklogStore::default();

        // Empty month succeeds with complete = true and 0 items
        assert!(store.store_month_worklogs(
            "conn-a",
            1,
            (2026, 11),
            vec![],
            HashMap::new(),
            true,
            Some("2026-12-28T10:00:00Z".into()),
            None,
        ));

        // Repeated page deduplication + verified-user filtering
        let mut meta = HashMap::new();
        meta.insert(
            "PROJ-1".into(),
            IssueEstimateMeta {
                item_key: "PROJ-1".into(),
                summary: "Task one".into(),
                project_key: "PROJ".into(),
                original_estimate_secs: Some(14400),
                time_spent_secs: Some(7200),
                remaining_estimate_secs: Some(7200),
            },
        );
        assert!(store.store_month_worklogs(
            "conn-a",
            1,
            (2026, 12),
            vec![
                mk_wl("wl-1", "PROJ-1", "acct-alice", 1800),
                mk_wl("wl-1", "PROJ-1", "acct-alice", 1800), // duplicate page entry
                mk_wl("wl-2", "PROJ-1", "acct-other", 3600), // other author excluded
            ],
            meta,
            true,
            Some("2026-12-28T10:05:00Z".into()),
            None,
        ));

        let cov = store.month_coverage("conn-a", 1, "acct-alice", &[(2026, 11), (2026, 12)]);
        assert!(cov.complete);
        assert_eq!(cov.loaded_months, vec![(2026, 11), (2026, 12)]);
        assert_eq!(cov.verified_user_items.len(), 1);
        assert_eq!(cov.verified_user_items[0].remote_worklog_id, "wl-1");
        assert_eq!(
            cov.last_success_utc.as_deref(),
            Some("2026-12-28T10:05:00Z")
        );
        assert_eq!(
            cov.issue_meta
                .get("PROJ-1")
                .and_then(|m| m.original_estimate_secs),
            Some(14400)
        );

        // Partial month failure marks overall coverage incomplete
        assert!(store.store_month_worklogs(
            "conn-a",
            1,
            (2027, 1),
            vec![],
            HashMap::new(),
            false,
            None,
            Some("503 Service Unavailable".into()),
        ));
        let partial = store.month_coverage("conn-a", 1, "acct-alice", &[(2026, 12), (2027, 1)]);
        assert!(!partial.complete);
        assert_eq!(partial.missing_or_failed_months, vec![(2027, 1)]);
        assert_eq!(
            partial.error_message.as_deref(),
            Some("503 Service Unavailable")
        );

        // Generation invalidation rejects stale month write
        store.invalidate_and_purge_connection("conn-a", 2);
        assert!(!store.store_month_worklogs(
            "conn-a",
            1,
            (2026, 12),
            vec![mk_wl("wl-1", "PROJ-1", "acct-alice", 1800)],
            HashMap::new(),
            true,
            None,
            None,
        ));
        let after_purge = store.month_coverage("conn-a", 2, "acct-alice", &[(2026, 12)]);
        assert!(!after_purge.complete);
        assert!(after_purge.verified_user_items.is_empty());
    }

    #[test]
    fn months_covering_range_bounds_large_ranges_and_helpers_work() {
        let (months, trunc) = months_covering_range((2026, 11, 15), (2027, 1, 5));
        assert!(!trunc);
        assert_eq!(months, vec![(2026, 11), (2026, 12), (2027, 1)]);

        let (capped, trunc2) = months_covering_range((2025, 1, 1), (2027, 12, 31));
        assert!(trunc2);
        assert_eq!(capped.len(), MAX_CUSTOM_RANGE_MONTHS);

        assert_eq!(last_day_of_month(2024, 2), 29);
        assert_eq!(last_day_of_month(2026, 2), 28);
        assert_eq!(shift_month(2026, 1, -2), (2025, 11));
        assert_eq!(shift_month(2026, 11, 2), (2027, 1));
    }
}
