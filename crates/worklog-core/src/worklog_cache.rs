//! Bounded, connection- and generation-scoped session worklog memory cache (JWD-066).
//!
//! Remote worklog collections live strictly in process RAM and are NEVER written to SQLite,
//! logs, diagnostic dumps, or backup payloads. Purged on lock, disconnect, erase, and app exit.

use crate::provider::RemoteWorklogItem;
use std::collections::HashMap;

/// Maximum cached remote worklogs per connection in session memory.
pub const MAX_CACHED_WORKLOGS_PER_CONN: usize = 2_000;

/// Collision-safe remote worklog identity: `(connection_id, remote_worklog_id)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RemoteWorklogKey {
    pub connection_id: String,
    pub remote_worklog_id: String,
}

#[derive(Debug, Clone)]
struct IssueWorklogSlice {
    complete: bool,
    items: Vec<RemoteWorklogItem>,
}

#[derive(Debug, Clone)]
struct ConnectionWorklogBucket {
    generation: i64,
    by_issue: HashMap<String, IssueWorklogSlice>,
}

/// Bounded session-only store for fetched remote worklogs.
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
            });

        if generation < entry.generation {
            return false;
        }
        if generation > entry.generation {
            entry.generation = generation;
            entry.by_issue.clear();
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
            },
        );
    }

    /// Purges all transient remote worklog history across all connections (app lock / exit).
    pub fn purge_all(&mut self) {
        for bucket in self.buckets.values_mut() {
            bucket.by_issue.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SessionWorklogStore, MAX_CACHED_WORKLOGS_PER_CONN};
    use crate::provider::RemoteWorklogItem;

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

        // All-author inspector sees both Alice and Other on conn-a
        let (all_a, complete_a) = store.issue_worklogs_all_authors("conn-a", "PROJ-1");
        assert!(complete_a);
        assert_eq!(all_a.len(), 2);

        // Personal totals filter strictly to verified user on conn-a
        let mine_a = store.verified_user_worklogs("conn-a", "acct-alice");
        assert_eq!(mine_a.len(), 1);
        assert_eq!(mine_a[0].duration_secs, 1800);

        // Colliding remote_worklog_id "10001" on conn-b stays isolated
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

        // Disconnect bumps generation to 2 and clears RAM
        store.invalidate_and_purge_connection("conn-a", 2);
        assert!(store
            .verified_user_worklogs("conn-a", "acct-alice")
            .is_empty());

        // Late response from generation 1 MUST be rejected!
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

        // Bounded cap enforces MAX_CACHED_WORKLOGS_PER_CONN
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
}
