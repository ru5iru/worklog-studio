//! Assigned-issue query pagination, completeness checks, sorting/filtering, and inspector isolation (JWD-010, JWD-011).
//!
//! Pure portable Rust core: keeps assigned-query membership strictly separate from shared issue entities
//! and scoped to `connection_id` so direct lookups and Summary never redefine the Issues list.

use crate::contracts::{AppError, AppErrorCode, AppResult, ErrorGuidance};
use crate::provider::{AssignedIssuesPage, ExternalWorkItem};
use std::collections::{HashMap, HashSet};

/// Explicit due-date-filtered reference JQL for assigned active issues (JWD-010).
pub const ASSIGNED_ISSUES_JQL: &str =
    "assignee = currentUser() AND statusCategory != Done AND (duedate is EMPTY OR duedate >= -30d) ORDER BY updated DESC";

/// Maximum cursor pages fetched in one assigned-query refresh (prevents unbounded loops).
pub const MAX_ASSIGNED_PAGES: usize = 50;

/// Supported sort keys for the Issues view (JWD-010).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueSortField {
    Key,
    Updated,
    DueDate,
    Priority,
}

impl IssueSortField {
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "key" => Self::Key,
            "duedate" | "due_date" => Self::DueDate,
            "priority" => Self::Priority,
            _ => Self::Updated,
        }
    }
}

fn priority_rank(name: Option<&str>) -> u8 {
    match name.map(|s| s.to_ascii_lowercase()).as_deref() {
        Some("highest") | Some("blocker") | Some("critical") => 0,
        Some("high") => 1,
        Some("medium") => 2,
        Some("low") => 3,
        Some("lowest") => 4,
        _ => 5,
    }
}

/// Complete cursor-paginated assigned-issue collector with repeated/missing cursor detection (JWD-010).
pub fn collect_complete_assigned_pages<F>(mut fetch_page: F) -> AppResult<Vec<ExternalWorkItem>>
where
    F: FnMut(Option<&str>) -> AppResult<AssignedIssuesPage>,
{
    let mut all_items = Vec::new();
    let mut seen_tokens: HashSet<String> = HashSet::new();
    let mut next_token: Option<String> = None;

    for _ in 0..MAX_ASSIGNED_PAGES {
        let page = fetch_page(next_token.as_deref())?;
        all_items.extend(page.items);

        if page.is_last {
            return Ok(all_items);
        }

        let Some(token) = page.next_page_token.filter(|t| !t.trim().is_empty()) else {
            return Err(AppError::new(
                AppErrorCode::IncompleteCollection,
                ErrorGuidance::RetryExplicitly,
                "Jira assigned-issue query reported more pages without a nextPageToken.",
                None,
            ));
        };

        if !seen_tokens.insert(token.clone()) {
            return Err(AppError::new(
                AppErrorCode::IncompleteCollection,
                ErrorGuidance::RetryExplicitly,
                "Jira assigned-issue query repeated a pagination cursor; load marked incomplete.",
                None,
            ));
        }
        next_token = Some(token);
    }

    Err(AppError::new(
        AppErrorCode::IncompleteCollection,
        ErrorGuidance::RetryExplicitly,
        "Jira assigned-issue query exceeded maximum pagination depth.",
        None,
    ))
}

#[derive(Debug, Clone, Default)]
struct AssignedMembership {
    keys: Vec<String>,
    complete: bool,
}

/// Session-memory store keeping assigned-query membership separate from inspected issue entities.
#[derive(Debug, Default)]
pub struct SessionIssuesStore {
    assigned_by_connection: HashMap<String, AssignedMembership>,
    entities: HashMap<(String, String), ExternalWorkItem>,
}

impl SessionIssuesStore {
    /// Replaces assigned-query membership for `connection_id` after a complete paginated load.
    /// A valid empty list sets `complete = true`.
    pub fn replace_assigned(&mut self, connection_id: &str, items: Vec<ExternalWorkItem>) {
        let mut keys = Vec::with_capacity(items.len());
        for item in items {
            let key = item.item_key.clone();
            keys.push(key.clone());
            self.entities.insert((connection_id.to_owned(), key), item);
        }
        self.assigned_by_connection.insert(
            connection_id.to_owned(),
            AssignedMembership {
                keys,
                complete: true,
            },
        );
    }

    /// Stores a directly looked-up issue entity for inspection WITHOUT altering assigned membership (JWD-011).
    pub fn record_inspected_issue(&mut self, item: ExternalWorkItem) {
        let key = (item.connection_id.clone(), item.item_key.clone());
        self.entities.insert(key, item);
    }

    /// Returns whether `connection_id` has a complete assigned-query snapshot in session memory.
    pub fn is_assigned_complete(&self, connection_id: &str) -> bool {
        self.assigned_by_connection
            .get(connection_id)
            .is_some_and(|m| m.complete)
    }

    /// Returns the assigned issue keys strictly for `connection_id`.
    pub fn assigned_keys(&self, connection_id: &str) -> Vec<String> {
        self.assigned_by_connection
            .get(connection_id)
            .map(|m| m.keys.clone())
            .unwrap_or_default()
    }

    /// Browses assigned issues for `connection_id` with keyboard text filtering and deterministic sorting.
    pub fn browse_assigned(
        &self,
        connection_id: &str,
        sort_by: IssueSortField,
        filter_text: &str,
    ) -> Vec<ExternalWorkItem> {
        let Some(membership) = self.assigned_by_connection.get(connection_id) else {
            return Vec::new();
        };
        let needle = filter_text.trim().to_ascii_lowercase();
        let mut items: Vec<ExternalWorkItem> = membership
            .keys
            .iter()
            .filter_map(|k| self.entities.get(&(connection_id.to_owned(), k.clone())))
            .filter(|item| {
                if needle.is_empty() {
                    return true;
                }
                item.item_key.to_ascii_lowercase().contains(&needle)
                    || item.summary.to_ascii_lowercase().contains(&needle)
                    || item.status_name.to_ascii_lowercase().contains(&needle)
            })
            .cloned()
            .collect();

        match sort_by {
            IssueSortField::Key => items.sort_by(|a, b| a.item_key.cmp(&b.item_key)),
            IssueSortField::Updated => items.sort_by(|a, b| {
                b.updated_at
                    .as_deref()
                    .unwrap_or("")
                    .cmp(a.updated_at.as_deref().unwrap_or(""))
                    .then_with(|| a.item_key.cmp(&b.item_key))
            }),
            IssueSortField::DueDate => items.sort_by(|a, b| {
                let da = a.due_date.as_deref().unwrap_or("9999-12-31");
                let db = b.due_date.as_deref().unwrap_or("9999-12-31");
                da.cmp(db).then_with(|| a.item_key.cmp(&b.item_key))
            }),
            IssueSortField::Priority => items.sort_by(|a, b| {
                priority_rank(a.priority_name.as_deref())
                    .cmp(&priority_rank(b.priority_name.as_deref()))
                    .then_with(|| a.item_key.cmp(&b.item_key))
            }),
        }
        items
    }
}

#[cfg(test)]
mod tests {
    use super::{collect_complete_assigned_pages, IssueSortField, SessionIssuesStore};
    use crate::contracts::AppErrorCode;
    use crate::provider::{AssignedIssuesPage, ExternalWorkItem};

    fn sample_item(
        conn: &str,
        key: &str,
        priority: &str,
        due: Option<&str>,
        updated: &str,
    ) -> ExternalWorkItem {
        ExternalWorkItem {
            connection_id: conn.to_owned(),
            item_key: key.to_owned(),
            summary: format!("Summary for {key}"),
            status_name: "In Progress".to_owned(),
            priority_name: Some(priority.to_owned()),
            due_date: due.map(str::to_owned),
            updated_at: Some(updated.to_owned()),
            assignee_name: Some("Alice".to_owned()),
            original_estimate_secs: None,
            remaining_estimate_secs: None,
            time_spent_secs: None,
            browse_url: Some(format!("https://acme.atlassian.net/browse/{key}")),
        }
    }

    #[test]
    fn pagination_collects_all_pages_handles_empty_and_rejects_bad_cursors() {
        // Multi-page success
        let mut call = 0;
        let ok = collect_complete_assigned_pages(|tok| {
            call += 1;
            if call == 1 {
                assert!(tok.is_none());
                Ok(AssignedIssuesPage {
                    items: vec![sample_item(
                        "c1",
                        "WLS-1",
                        "Low",
                        Some("2026-12-30"),
                        "2026-12-25T10:00:00Z",
                    )],
                    next_page_token: Some("tok-2".to_owned()),
                    is_last: false,
                })
            } else {
                assert_eq!(tok, Some("tok-2"));
                Ok(AssignedIssuesPage {
                    items: vec![sample_item(
                        "c1",
                        "WLS-2",
                        "High",
                        Some("2026-12-27"),
                        "2026-12-26T10:00:00Z",
                    )],
                    next_page_token: None,
                    is_last: true,
                })
            }
        });
        assert!(matches!(ok, Ok(ref v) if v.len() == 2));

        // Valid empty list remains complete
        let empty = collect_complete_assigned_pages(|_| {
            Ok(AssignedIssuesPage {
                items: Vec::new(),
                next_page_token: None,
                is_last: true,
            })
        });
        assert!(matches!(empty, Ok(ref v) if v.is_empty()));

        // Missing cursor when is_last == false -> IncompleteCollection
        let missing = collect_complete_assigned_pages(|_| {
            Ok(AssignedIssuesPage {
                items: Vec::new(),
                next_page_token: None,
                is_last: false,
            })
        });
        assert!(matches!(missing, Err(ref e) if e.code == AppErrorCode::IncompleteCollection));

        // Repeated cursor -> IncompleteCollection
        let repeated = collect_complete_assigned_pages(|_| {
            Ok(AssignedIssuesPage {
                items: Vec::new(),
                next_page_token: Some("loop-tok".to_owned()),
                is_last: false,
            })
        });
        assert!(matches!(repeated, Err(ref e) if e.code == AppErrorCode::IncompleteCollection));
    }

    #[test]
    fn direct_lookup_never_redefines_assigned_membership_and_sorts_correctly() {
        let mut store = SessionIssuesStore::default();
        store.replace_assigned(
            "c1",
            vec![
                sample_item(
                    "c1",
                    "WLS-20",
                    "Low",
                    Some("2026-12-30"),
                    "2026-12-24T09:00:00Z",
                ),
                sample_item(
                    "c1",
                    "WLS-10",
                    "Highest",
                    Some("2026-12-27"),
                    "2026-12-26T09:00:00Z",
                ),
            ],
        );
        assert!(store.is_assigned_complete("c1"));

        // Direct lookup of an unassigned issue must NOT appear in assigned list!
        store.record_inspected_issue(sample_item(
            "c1",
            "OTHER-99",
            "Critical",
            Some("2026-12-26"),
            "2026-12-26T12:00:00Z",
        ));
        assert_eq!(store.assigned_keys("c1"), vec!["WLS-20", "WLS-10"]);

        let by_key = store.browse_assigned("c1", IssueSortField::Key, "");
        assert_eq!(by_key[0].item_key, "WLS-10");
        assert_eq!(by_key[1].item_key, "WLS-20");

        let by_priority = store.browse_assigned("c1", IssueSortField::Priority, "");
        assert_eq!(by_priority[0].item_key, "WLS-10");

        let filtered = store.browse_assigned("c1", IssueSortField::Updated, "wls-20");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].item_key, "WLS-20");
    }
}
