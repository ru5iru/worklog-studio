//! Native SQLite initialization, transactional migrations, failure preservation, and diagnostics (JWD-007).
//!
//! Uses bundled SQLite (`rusqlite = "=0.44.0"`) with `PRAGMA foreign_keys = ON` and WAL mode.
//! Never leaks business data into frontend diagnostics.

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use worklog_core::conflicts::validate_split_durations;
use worklog_core::jira_policy::validate_jira_issue_key;
use worklog_core::publication::{
    compute_approval_hash, PendingOperationSummary, PublicationReceiptRecord,
};
use worklog_core::storage::{
    contains_forbidden_history_table, MigrationDef, StorageDiagnosticsSnapshot,
    CANONICAL_MIGRATIONS, CURRENT_SCHEMA_VERSION,
};
use worklog_core::timer::{ActiveTimerRecord, TimerPauseInterval, TimerSleepGap, TimerState};
use worklog_core::workspace::{
    validate_bounded_label, validate_worklog_draft_input, ConnectionRecord, LocalProjectRecord,
    LocalTaskRecord, LocalWorklogRecord, WorkspaceProfileRecord,
};

static LOCAL_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

fn next_local_id(prefix: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = LOCAL_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{nanos}-{seq}")
}

const DB_FILENAME: &str = "worklog-studio.sqlite3";
const DB_DIR_ENV_VAR: &str = "WORKLOG_STUDIO_DB_DIR";

/// Optional target for atomically starting the next timer immediately after local save (JWD-017).
#[derive(Debug, Clone)]
pub struct NextTimerTarget {
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub connection_id: Option<String>,
    pub target_issue_key: Option<String>,
    pub description: String,
}

/// One entry in a bulk local draft creation request (JWD-026).
#[derive(Debug, Clone)]
pub struct BulkDraftInput {
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub connection_id: Option<String>,
    pub target_issue_key: Option<String>,
    pub duration_input: String,
    pub start_local_iso: String,
    pub iana_zone: String,
    pub description: String,
}

/// An unresolved two-part split, seen from its original worklog (JWD-154).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitRecovery {
    pub original_operation_id: String,
    pub original_local_id: String,
    pub original_remote_id: String,
    pub original_part_secs: u32,
    /// `None` once the second part is confirmed in Jira and its draft is gone.
    pub new_part: Option<SplitNewPart>,
    /// The second part's Jira ID, when step 1 was confirmed.
    pub known_new_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitNewPart {
    pub local_id: String,
    pub duration_secs: u32,
    pub operation_id: Option<String>,
}

/// Owns the path to the initialized per-profile SQLite database file.
#[derive(Debug, Clone)]
pub struct AppStorage {
    db_path: PathBuf,
}

impl AppStorage {
    /// Resolves the database directory (`WORKLOG_STUDIO_DB_DIR` for isolated tests, or Tauri local data dir).
    pub fn resolve_db_path(default_data_dir: PathBuf) -> PathBuf {
        let base = match std::env::var(DB_DIR_ENV_VAR) {
            Ok(raw) if !raw.trim().is_empty() => PathBuf::from(raw.trim()),
            _ => default_data_dir,
        };
        base.join(DB_FILENAME)
    }

    /// Initializes the database at `db_path` with canonical migrations, preserving previous DB on failure.
    pub fn initialize(db_path: PathBuf) -> Result<(Self, StorageDiagnosticsSnapshot), String> {
        initialize_with_migrations(&db_path, CANONICAL_MIGRATIONS)?;
        let storage = Self { db_path };
        let diag = storage.diagnostics()?;
        Ok((storage, diag))
    }

    /// Reads sanitized schema/migration diagnostics without querying any business data rows.
    pub fn diagnostics(&self) -> Result<StorageDiagnosticsSnapshot, String> {
        let conn = open_configured_connection(&self.db_path)?;
        inspect_diagnostics(&conn)
    }

    /// Reads the single device-local personal profile if initialized (JWD-060).
    pub fn get_active_profile(&self) -> Result<Option<WorkspaceProfileRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.query_row(
            "SELECT profile_id, display_name, lock_enabled, created_at_utc
             FROM local_profile
             ORDER BY created_at_utc ASC
             LIMIT 1",
            [],
            |row| {
                let lock_int: i64 = row.get(2)?;
                Ok(WorkspaceProfileRecord {
                    profile_id: row.get(0)?,
                    display_name: row.get(1)?,
                    lock_enabled: lock_int == 1,
                    created_at_utc: row.get(3)?,
                })
            },
        )
        .optional()
        .map_err(|err| format!("Failed to read local profile: {err}"))
    }

    /// Creates the single device-local personal profile without requiring any provider setup (JWD-060).
    /// Stores the app lock choice on the local profile (JWD-155).
    pub fn set_lock_enabled(&self, enabled: bool) -> Result<(), String> {
        let conn = open_configured_connection(&self.db_path)?;
        let changed = conn
            .execute(
                "UPDATE local_profile SET lock_enabled = ?1",
                params![i64::from(enabled)],
            )
            .map_err(|err| format!("Failed to save the app lock setting: {err}"))?;
        if changed == 0 {
            return Err("Create a local profile before changing app lock.".to_owned());
        }
        Ok(())
    }

    pub fn create_profile(&self, display_name: &str) -> Result<WorkspaceProfileRecord, String> {
        let valid_name = validate_bounded_label(display_name, "Profile name")?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start profile transaction: {err}"))?;

        let existing_count: i64 = tx
            .query_row("SELECT COUNT(*) FROM local_profile", [], |r| r.get(0))
            .map_err(|err| format!("Failed to check existing local profile: {err}"))?;
        if existing_count > 0 {
            return Err(
                "A local personal profile already exists; reopen it instead of creating a duplicate."
                    .to_owned(),
            );
        }

        let record = WorkspaceProfileRecord {
            profile_id: next_local_id("prof"),
            display_name: valid_name,
            lock_enabled: false,
            created_at_utc: now_utc_iso_secs(),
        };

        tx.execute(
            "INSERT INTO local_profile (profile_id, display_name, lock_enabled, created_at_utc)
             VALUES (?1, ?2, 0, ?3)",
            params![
                record.profile_id,
                record.display_name,
                record.created_at_utc
            ],
        )
        .map_err(|err| format!("Failed to persist local profile: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit local profile: {err}"))?;
        Ok(record)
    }

    /// Lists local projects for a profile (JWD-062).
    pub fn list_projects(
        &self,
        profile_id: &str,
        include_archived: bool,
    ) -> Result<Vec<LocalProjectRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let sql = if include_archived {
            "SELECT project_id, profile_id, name, archived FROM local_projects WHERE profile_id = ?1 ORDER BY archived ASC, name ASC"
        } else {
            "SELECT project_id, profile_id, name, archived FROM local_projects WHERE profile_id = ?1 AND archived = 0 ORDER BY name ASC"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|err| format!("Failed to prepare project query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalProjectRecord {
                    project_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    name: row.get(2)?,
                    archived: arch == 1,
                })
            })
            .map_err(|err| format!("Failed to query local projects: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode local project: {err}"))?);
        }
        Ok(out)
    }

    /// Creates a local project scoped to `profile_id` (JWD-062).
    pub fn create_project(
        &self,
        profile_id: &str,
        name: &str,
    ) -> Result<LocalProjectRecord, String> {
        let valid_name = validate_bounded_label(name, "Project name")?;
        let conn = open_configured_connection(&self.db_path)?;
        let record = LocalProjectRecord {
            project_id: next_local_id("proj"),
            profile_id: profile_id.to_owned(),
            name: valid_name,
            archived: false,
        };
        conn.execute(
            "INSERT INTO local_projects (project_id, profile_id, name, archived) VALUES (?1, ?2, ?3, 0)",
            params![record.project_id, record.profile_id, record.name],
        )
        .map_err(|err| format!("Failed to create local project: {err}"))?;
        Ok(record)
    }

    /// Renames an existing local project owned by `profile_id` (JWD-062).
    pub fn rename_project(
        &self,
        profile_id: &str,
        project_id: &str,
        name: &str,
    ) -> Result<LocalProjectRecord, String> {
        let valid_name = validate_bounded_label(name, "Project name")?;
        let conn = open_configured_connection(&self.db_path)?;
        let changed = conn
            .execute(
                "UPDATE local_projects SET name = ?1 WHERE project_id = ?2 AND profile_id = ?3",
                params![valid_name, project_id, profile_id],
            )
            .map_err(|err| format!("Failed to rename local project: {err}"))?;
        if changed == 0 {
            return Err("Local project not found for this profile.".to_owned());
        }
        conn.query_row(
            "SELECT project_id, profile_id, name, archived FROM local_projects WHERE project_id = ?1 AND profile_id = ?2",
            params![project_id, profile_id],
            |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalProjectRecord {
                    project_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    name: row.get(2)?,
                    archived: arch == 1,
                })
            },
        )
        .map_err(|err| format!("Failed to read renamed local project: {err}"))
    }

    /// Archives or unarchives a local project without deleting historical worklogs (JWD-062).
    pub fn set_project_archived(
        &self,
        profile_id: &str,
        project_id: &str,
        archived: bool,
    ) -> Result<LocalProjectRecord, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let arch_int: i64 = i64::from(archived);
        let changed = conn
            .execute(
                "UPDATE local_projects SET archived = ?1 WHERE project_id = ?2 AND profile_id = ?3",
                params![arch_int, project_id, profile_id],
            )
            .map_err(|err| format!("Failed to update project archive state: {err}"))?;
        if changed == 0 {
            return Err("Local project not found for this profile.".to_owned());
        }
        conn.query_row(
            "SELECT project_id, profile_id, name, archived FROM local_projects WHERE project_id = ?1 AND profile_id = ?2",
            params![project_id, profile_id],
            |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalProjectRecord {
                    project_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    name: row.get(2)?,
                    archived: arch == 1,
                })
            },
        )
        .map_err(|err| format!("Failed to read local project: {err}"))
    }

    /// Lists optional local tasks for a project owned by `profile_id` (JWD-062).
    pub fn list_tasks(
        &self,
        profile_id: &str,
        project_id: &str,
        include_archived: bool,
    ) -> Result<Vec<LocalTaskRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let sql = if include_archived {
            "SELECT t.task_id, t.project_id, t.title, t.archived
             FROM local_tasks t
             INNER JOIN local_projects p ON p.project_id = t.project_id
             WHERE p.profile_id = ?1 AND t.project_id = ?2
             ORDER BY t.archived ASC, t.title ASC"
        } else {
            "SELECT t.task_id, t.project_id, t.title, t.archived
             FROM local_tasks t
             INNER JOIN local_projects p ON p.project_id = t.project_id
             WHERE p.profile_id = ?1 AND t.project_id = ?2 AND t.archived = 0
             ORDER BY t.title ASC"
        };
        let mut stmt = conn
            .prepare(sql)
            .map_err(|err| format!("Failed to prepare task query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id, project_id], |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalTaskRecord {
                    task_id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    archived: arch == 1,
                })
            })
            .map_err(|err| format!("Failed to query local tasks: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode local task: {err}"))?);
        }
        Ok(out)
    }

    /// Creates an optional local task under a verified project of `profile_id` (JWD-062).
    pub fn create_task(
        &self,
        profile_id: &str,
        project_id: &str,
        title: &str,
    ) -> Result<LocalTaskRecord, String> {
        let valid_title = validate_bounded_label(title, "Task title")?;
        let conn = open_configured_connection(&self.db_path)?;
        let owns_project: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM local_projects WHERE project_id = ?1 AND profile_id = ?2",
                params![project_id, profile_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to validate parent project: {err}"))?;
        if owns_project == 0 {
            return Err("Parent project does not exist for this profile.".to_owned());
        }
        let record = LocalTaskRecord {
            task_id: next_local_id("task"),
            project_id: project_id.to_owned(),
            title: valid_title,
            archived: false,
        };
        conn.execute(
            "INSERT INTO local_tasks (task_id, project_id, title, archived) VALUES (?1, ?2, ?3, 0)",
            params![record.task_id, record.project_id, record.title],
        )
        .map_err(|err| format!("Failed to create local task: {err}"))?;
        Ok(record)
    }

    /// Renames a local task owned by `profile_id` (JWD-062).
    pub fn rename_task(
        &self,
        profile_id: &str,
        task_id: &str,
        title: &str,
    ) -> Result<LocalTaskRecord, String> {
        let valid_title = validate_bounded_label(title, "Task title")?;
        let conn = open_configured_connection(&self.db_path)?;
        let changed = conn
            .execute(
                "UPDATE local_tasks SET title = ?1
                 WHERE task_id = ?2
                   AND project_id IN (SELECT project_id FROM local_projects WHERE profile_id = ?3)",
                params![valid_title, task_id, profile_id],
            )
            .map_err(|err| format!("Failed to rename local task: {err}"))?;
        if changed == 0 {
            return Err("Local task not found for this profile.".to_owned());
        }
        conn.query_row(
            "SELECT task_id, project_id, title, archived FROM local_tasks WHERE task_id = ?1",
            params![task_id],
            |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalTaskRecord {
                    task_id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    archived: arch == 1,
                })
            },
        )
        .map_err(|err| format!("Failed to read renamed local task: {err}"))
    }

    /// Archives or unarchives a local task without removing historical worklogs (JWD-062).
    pub fn set_task_archived(
        &self,
        profile_id: &str,
        task_id: &str,
        archived: bool,
    ) -> Result<LocalTaskRecord, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let arch_int: i64 = i64::from(archived);
        let changed = conn
            .execute(
                "UPDATE local_tasks SET archived = ?1
                 WHERE task_id = ?2
                   AND project_id IN (SELECT project_id FROM local_projects WHERE profile_id = ?3)",
                params![arch_int, task_id, profile_id],
            )
            .map_err(|err| format!("Failed to update task archive state: {err}"))?;
        if changed == 0 {
            return Err("Local task not found for this profile.".to_owned());
        }
        conn.query_row(
            "SELECT task_id, project_id, title, archived FROM local_tasks WHERE task_id = ?1",
            params![task_id],
            |row| {
                let arch: i64 = row.get(3)?;
                Ok(LocalTaskRecord {
                    task_id: row.get(0)?,
                    project_id: row.get(1)?,
                    title: row.get(2)?,
                    archived: arch == 1,
                })
            },
        )
        .map_err(|err| format!("Failed to read local task: {err}"))
    }

    /// Validates optional project/task references for a worklog draft belonging to `profile_id`.
    fn validate_worklog_hierarchy(
        conn: &Connection,
        profile_id: &str,
        project_id: Option<&str>,
        task_id: Option<&str>,
    ) -> Result<(), String> {
        if let Some(pid) = project_id {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM local_projects WHERE project_id = ?1 AND profile_id = ?2",
                    params![pid, profile_id],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate project reference: {err}"))?;
            if exists == 0 {
                return Err("Selected local project does not belong to this profile.".to_owned());
            }
        }
        if let Some(tid) = task_id {
            let Some(pid) = project_id else {
                return Err(
                    "A local task cannot be selected without its parent local project.".to_owned(),
                );
            };
            let matches: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM local_tasks WHERE task_id = ?1 AND project_id = ?2",
                    params![tid, pid],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate task reference: {err}"))?;
            if matches == 0 {
                return Err("Selected local task does not belong to the chosen project.".to_owned());
            }
        }
        Ok(())
    }

    /// Lists all durable local worklog drafts for `profile_id` ordered by start_utc DESC (JWD-063).
    pub fn list_worklogs(&self, profile_id: &str) -> Result<Vec<LocalWorklogRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT local_id, profile_id, project_id, task_id, connection_id, target_issue_key,
                        revision, duration_secs, start_utc, iana_zone, description
                 FROM local_worklogs
                 WHERE profile_id = ?1
                 ORDER BY start_utc DESC, local_id DESC",
            )
            .map_err(|err| format!("Failed to prepare worklogs query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                let dur_i64: i64 = row.get(7)?;
                Ok(LocalWorklogRecord {
                    local_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    project_id: row.get(2)?,
                    task_id: row.get(3)?,
                    connection_id: row.get(4)?,
                    target_issue_key: row.get(5)?,
                    revision: row.get(6)?,
                    duration_secs: u32::try_from(dur_i64).unwrap_or(0),
                    start_utc: row.get(8)?,
                    iana_zone: row.get(9)?,
                    description: row.get(10)?,
                    draft_state: "local_only",
                })
            })
            .map_err(|err| format!("Failed to query local worklogs: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode local worklog: {err}"))?);
        }
        Ok(out)
    }

    /// Creates a provider-independent local worklog draft offline (test helper; production uses `create_worklog_with_destination`).
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub fn create_worklog(
        &self,
        profile_id: &str,
        project_id: Option<&str>,
        task_id: Option<&str>,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        self.create_worklog_with_destination(
            profile_id,
            project_id,
            task_id,
            None,
            None,
            duration_input,
            start_local_iso,
            iana_zone,
            description,
        )
    }

    /// Creates a local worklog draft with optional verified external destination (JWD-064, JWD-014).
    /// Zero provider network mutations occur here.
    #[allow(clippy::too_many_arguments)]
    pub fn create_worklog_with_destination(
        &self,
        profile_id: &str,
        project_id: Option<&str>,
        task_id: Option<&str>,
        connection_id: Option<&str>,
        target_issue_key: Option<&str>,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let bound_dest = match (connection_id, target_issue_key) {
            (None, None) => None,
            (Some(cid), Some(raw_key)) => {
                let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                Some((cid.trim().to_owned(), key))
            }
            _ => {
                return Err(
                    "External destination requires both a verified connectionId and issue key."
                        .to_owned(),
                );
            }
        };

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start worklog transaction: {err}"))?;

        Self::validate_worklog_hierarchy(&tx, profile_id, project_id, task_id)?;
        if let Some((ref cid, _)) = bound_dest {
            let owns_conn: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                    params![cid, profile_id],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate connection ownership: {err}"))?;
            if owns_conn == 0 {
                return Err(
                    "FORBIDDEN: target connection does not belong to this local profile."
                        .to_owned(),
                );
            }
        }

        let record = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: project_id.map(str::to_owned),
            task_id: task_id.map(str::to_owned),
            connection_id: bound_dest.as_ref().map(|(c, _)| c.clone()),
            target_issue_key: bound_dest.as_ref().map(|(_, k)| k.clone()),
            revision: 1,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        };

        tx.execute(
            "INSERT INTO local_worklogs
             (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8, ?9, ?10)",
            params![
                record.local_id,
                record.profile_id,
                record.project_id,
                record.task_id,
                record.connection_id,
                record.target_issue_key,
                i64::from(record.duration_secs),
                record.start_utc,
                record.iana_zone,
                record.description,
            ],
        )
        .map_err(|err| format!("Failed to save local worklog draft: {err}"))?;

        if bound_dest.is_some() {
            let change_id = next_local_id("chg");
            tx.execute(
                "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
                 VALUES (?1, ?2, 1, 'create', NULL, NULL, NULL)",
                params![change_id, record.local_id],
            )
            .map_err(|err| format!("Failed to stage pending change: {err}"))?;
        }

        tx.commit()
            .map_err(|err| format!("Failed to commit local worklog draft: {err}"))?;
        Ok(record)
    }

    /// Updates a local worklog draft with optimistic revision checking (JWD-063).
    #[allow(clippy::too_many_arguments)]
    pub fn update_worklog(
        &self,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        project_id: Option<&str>,
        task_id: Option<&str>,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start worklog update transaction: {err}"))?;

        Self::validate_worklog_hierarchy(&tx, profile_id, project_id, task_id)?;

        let new_revision = expected_revision
            .checked_add(1)
            .ok_or_else(|| "Worklog revision overflow.".to_owned())?;

        let changed = tx
            .execute(
                "UPDATE local_worklogs
                 SET project_id = ?1, task_id = ?2, duration_secs = ?3,
                     start_utc = ?4, iana_zone = ?5, description = ?6, revision = ?7
                 WHERE local_id = ?8 AND profile_id = ?9 AND revision = ?10",
                params![
                    project_id,
                    task_id,
                    i64::from(validated.duration_secs),
                    validated.start_utc,
                    validated.iana_zone,
                    validated.description,
                    new_revision,
                    local_id,
                    profile_id,
                    expected_revision,
                ],
            )
            .map_err(|err| format!("Failed to update local worklog draft: {err}"))?;

        if changed == 0 {
            return Err(
                "STALE_REVISION: local worklog was modified or does not exist; reload and retry."
                    .to_owned(),
            );
        }

        // Invalidate any prior pending approval when draft content changes
        let _ = tx.execute(
            "UPDATE pending_changes SET entry_revision = ?1, approval_hash = NULL WHERE local_id = ?2",
            params![new_revision, local_id],
        );

        let (conn_id, target_key): (Option<String>, Option<String>) = tx
            .query_row(
                "SELECT connection_id, target_issue_key FROM local_worklogs WHERE local_id = ?1",
                params![local_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|err| format!("Failed to read updated worklog destination: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit local worklog update: {err}"))?;

        Ok(LocalWorklogRecord {
            local_id: local_id.to_owned(),
            profile_id: profile_id.to_owned(),
            project_id: project_id.map(str::to_owned),
            task_id: task_id.map(str::to_owned),
            connection_id: conn_id,
            target_issue_key: target_key,
            revision: new_revision,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        })
    }

    /// Lists all saved provider connections for `profile_id` (metadata only, zero tokens; JWD-009).
    pub fn list_connections(&self, profile_id: &str) -> Result<Vec<ConnectionRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT connection_id, profile_id, provider_kind, resource_id, verified_user_id,
                        safe_name, credential_ref, generation
                 FROM connections
                 WHERE profile_id = ?1
                 ORDER BY safe_name ASC, connection_id ASC",
            )
            .map_err(|err| format!("Failed to prepare connections query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                Ok(ConnectionRecord {
                    connection_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    provider_kind: row.get(2)?,
                    resource_id: row.get(3)?,
                    verified_user_id: row.get(4)?,
                    safe_name: row.get(5)?,
                    credential_ref: row.get(6)?,
                    generation: row.get(7)?,
                })
            })
            .map_err(|err| format!("Failed to query connections: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode connection: {err}"))?);
        }
        Ok(out)
    }

    /// Reads one trusted connection scoped strictly to `profile_id` (JWD-009).
    pub fn get_connection(
        &self,
        profile_id: &str,
        connection_id: &str,
    ) -> Result<Option<ConnectionRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.query_row(
            "SELECT connection_id, profile_id, provider_kind, resource_id, verified_user_id,
                    safe_name, credential_ref, generation
             FROM connections
             WHERE profile_id = ?1 AND connection_id = ?2",
            params![profile_id, connection_id],
            |row| {
                Ok(ConnectionRecord {
                    connection_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    provider_kind: row.get(2)?,
                    resource_id: row.get(3)?,
                    verified_user_id: row.get(4)?,
                    safe_name: row.get(5)?,
                    credential_ref: row.get(6)?,
                    generation: row.get(7)?,
                })
            },
        )
        .optional()
        .map_err(|err| format!("Failed to read connection: {err}"))
    }

    /// Upserts a verified provider connection, detecting duplicate `(provider_kind, resource_id, verified_user_id)`
    /// within the profile and updating the existing row explicitly rather than duplicating (JWD-009).
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_verified_connection(
        &self,
        profile_id: &str,
        provider_kind: &str,
        resource_id: &str,
        verified_user_id: &str,
        safe_name: &str,
        credential_ref: &str,
    ) -> Result<(ConnectionRecord, bool), String> {
        let valid_name = validate_bounded_label(safe_name, "Connection name")?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start connection transaction: {err}"))?;

        let existing: Option<(String, i64)> = tx
            .query_row(
                "SELECT connection_id, generation
                 FROM connections
                 WHERE profile_id = ?1 AND provider_kind = ?2
                   AND resource_id = ?3 AND verified_user_id = ?4",
                params![profile_id, provider_kind, resource_id, verified_user_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|err| format!("Failed to check duplicate connection: {err}"))?;

        let (record, updated_existing) = if let Some((existing_id, old_gen)) = existing {
            let next_gen = old_gen.saturating_add(1);
            tx.execute(
                "UPDATE connections
                 SET safe_name = ?1, credential_ref = ?2, generation = ?3
                 WHERE connection_id = ?4 AND profile_id = ?5",
                params![
                    valid_name,
                    credential_ref,
                    next_gen,
                    existing_id,
                    profile_id
                ],
            )
            .map_err(|err| format!("Failed to update existing connection: {err}"))?;
            (
                ConnectionRecord {
                    connection_id: existing_id,
                    profile_id: profile_id.to_owned(),
                    provider_kind: provider_kind.to_owned(),
                    resource_id: resource_id.to_owned(),
                    verified_user_id: verified_user_id.to_owned(),
                    safe_name: valid_name,
                    credential_ref: credential_ref.to_owned(),
                    generation: next_gen,
                },
                true,
            )
        } else {
            let new_id = next_local_id("conn");
            tx.execute(
                "INSERT INTO connections
                 (connection_id, profile_id, provider_kind, resource_id, verified_user_id, safe_name, credential_ref, generation)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)",
                params![
                    new_id,
                    profile_id,
                    provider_kind,
                    resource_id,
                    verified_user_id,
                    valid_name,
                    credential_ref,
                ],
            )
            .map_err(|err| format!("Failed to insert verified connection: {err}"))?;
            (
                ConnectionRecord {
                    connection_id: new_id,
                    profile_id: profile_id.to_owned(),
                    provider_kind: provider_kind.to_owned(),
                    resource_id: resource_id.to_owned(),
                    verified_user_id: verified_user_id.to_owned(),
                    safe_name: valid_name,
                    credential_ref: credential_ref.to_owned(),
                    generation: 1,
                },
                false,
            )
        };

        tx.commit()
            .map_err(|err| format!("Failed to commit verified connection: {err}"))?;
        Ok((record, updated_existing))
    }

    /// Binds or unbinds a draft to zero or one verified external destination (JWD-064).
    /// Rejects cross-account/forged targets and refuses retargeting while an active/unknown operation exists.
    pub fn bind_draft_destination(
        &self,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        connection_id: Option<&str>,
        target_issue_key: Option<&str>,
    ) -> Result<LocalWorklogRecord, String> {
        let bound_dest = match (connection_id, target_issue_key) {
            (None, None) => None,
            (Some(cid), Some(raw_key)) => {
                let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                Some((cid.trim().to_owned(), key))
            }
            _ => {
                return Err(
                    "External destination requires both a verified connectionId and issue key."
                        .to_owned(),
                );
            }
        };

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start destination binding transaction: {err}"))?;

        let blocked_ops: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM publication_operations op
                 INNER JOIN pending_changes pc ON pc.change_id = op.change_id
                 WHERE pc.local_id = ?1 AND op.state IN ('prepared', 'sending', 'unknown')",
                params![local_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to check active publication operations: {err}"))?;
        if blocked_ops > 0 {
            return Err(
                "CONFLICT: cannot change destination while a publication operation is in-flight or Needs checking."
                    .to_owned(),
            );
        }

        if let Some((ref cid, _)) = bound_dest {
            let owns_conn: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                    params![cid, profile_id],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate connection ownership: {err}"))?;
            if owns_conn == 0 {
                return Err(
                    "FORBIDDEN: target connection does not belong to this local profile."
                        .to_owned(),
                );
            }
        }

        let new_rev = expected_revision
            .checked_add(1)
            .ok_or_else(|| "Worklog revision overflow.".to_owned())?;
        let cid_ref = bound_dest.as_ref().map(|(c, _)| c.as_str());
        let key_ref = bound_dest.as_ref().map(|(_, k)| k.as_str());

        let changed = tx
            .execute(
                "UPDATE local_worklogs
                 SET connection_id = ?1, target_issue_key = ?2, revision = ?3
                 WHERE local_id = ?4 AND profile_id = ?5 AND revision = ?6",
                params![
                    cid_ref,
                    key_ref,
                    new_rev,
                    local_id,
                    profile_id,
                    expected_revision
                ],
            )
            .map_err(|err| format!("Failed to bind draft destination: {err}"))?;
        if changed == 0 {
            return Err(
                "STALE_REVISION: draft was modified or not found; reload before binding target."
                    .to_owned(),
            );
        }

        if bound_dest.is_some() {
            let existing_change: Option<String> = tx
                .query_row(
                    "SELECT change_id FROM pending_changes WHERE local_id = ?1",
                    params![local_id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|err| format!("Failed to query pending_changes: {err}"))?;
            if let Some(cid) = existing_change {
                tx.execute(
                    "UPDATE pending_changes SET entry_revision = ?1, approval_hash = NULL WHERE change_id = ?2",
                    params![new_rev, cid],
                )
                .map_err(|err| format!("Failed to update pending_changes: {err}"))?;
            } else {
                let change_id = next_local_id("chg");
                tx.execute(
                    "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
                     VALUES (?1, ?2, ?3, 'create', NULL, NULL, NULL)",
                    params![change_id, local_id, new_rev],
                )
                .map_err(|err| format!("Failed to insert pending_changes: {err}"))?;
            }
        } else {
            tx.execute(
                "DELETE FROM pending_changes WHERE local_id = ?1",
                params![local_id],
            )
            .map_err(|err| format!("Failed to clear pending_changes: {err}"))?;
        }

        let updated = tx
            .query_row(
                "SELECT local_id, profile_id, project_id, task_id, connection_id, target_issue_key,
                        revision, duration_secs, start_utc, iana_zone, description
                 FROM local_worklogs WHERE local_id = ?1",
                params![local_id],
                |row| {
                    let dur_i64: i64 = row.get(7)?;
                    Ok(LocalWorklogRecord {
                        local_id: row.get(0)?,
                        profile_id: row.get(1)?,
                        project_id: row.get(2)?,
                        task_id: row.get(3)?,
                        connection_id: row.get(4)?,
                        target_issue_key: row.get(5)?,
                        revision: row.get(6)?,
                        duration_secs: u32::try_from(dur_i64).unwrap_or(0),
                        start_utc: row.get(8)?,
                        iana_zone: row.get(9)?,
                        description: row.get(10)?,
                        draft_state: "local_only",
                    })
                },
            )
            .map_err(|err| format!("Failed to read bound draft: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit destination binding: {err}"))?;
        Ok(updated)
    }

    /// Atomically claims an explicitly approved draft revision for a single publication attempt (JWD-013, JWD-065).
    #[allow(clippy::too_many_arguments)]
    pub fn claim_publication_operation(
        &self,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        expected_connection_id: &str,
        expected_issue_key: &str,
        provided_approval_hash: &str,
    ) -> Result<(String, String, LocalWorklogRecord), String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start publication claim transaction: {err}"))?;

        let draft = tx
            .query_row(
                "SELECT local_id, profile_id, project_id, task_id, connection_id, target_issue_key,
                        revision, duration_secs, start_utc, iana_zone, description
                 FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2",
                params![local_id, profile_id],
                |row| {
                    let dur_i64: i64 = row.get(7)?;
                    Ok(LocalWorklogRecord {
                        local_id: row.get(0)?,
                        profile_id: row.get(1)?,
                        project_id: row.get(2)?,
                        task_id: row.get(3)?,
                        connection_id: row.get(4)?,
                        target_issue_key: row.get(5)?,
                        revision: row.get(6)?,
                        duration_secs: u32::try_from(dur_i64).unwrap_or(0),
                        start_utc: row.get(8)?,
                        iana_zone: row.get(9)?,
                        description: row.get(10)?,
                        draft_state: "local_only",
                    })
                },
            )
            .optional()
            .map_err(|err| format!("Failed to load draft for publication: {err}"))?
            .ok_or_else(|| "Draft not found for this profile.".to_owned())?;

        if draft.revision != expected_revision
            || draft.connection_id.as_deref() != Some(expected_connection_id)
            || draft.target_issue_key.as_deref() != Some(expected_issue_key)
        {
            return Err(
                "STALE_REVISION: draft revision or destination changed; review and confirm again."
                    .to_owned(),
            );
        }

        let expected_hash = compute_approval_hash(
            &draft.local_id,
            draft.revision,
            expected_connection_id,
            expected_issue_key,
            &draft.start_utc,
            draft.duration_secs,
            &draft.description,
        );
        if provided_approval_hash.trim() != expected_hash {
            return Err(
                "STALE_REVISION: per-entry confirmation does not match exact draft content; confirm again."
                    .to_owned(),
            );
        }

        let change_id: String = tx
            .query_row(
                "SELECT change_id FROM pending_changes WHERE local_id = ?1",
                params![local_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| format!("Failed to query pending change: {err}"))?
            .ok_or_else(|| "Draft is not bound to an external destination.".to_owned())?;

        let unknown_count: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM publication_operations WHERE change_id = ?1 AND state = 'unknown'",
                params![change_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to check Needs checking state: {err}"))?;
        if unknown_count > 0 {
            return Err(
                "OUTCOME_UNKNOWN: this draft has an unresolved Needs checking operation; reconcile before retrying."
                    .to_owned(),
            );
        }

        let op_id = next_local_id("op");
        let attempt_id = next_local_id("att");

        tx.execute(
            "INSERT INTO publication_operations (operation_id, change_id, attempt_id, bound_revision, state, created_at_utc)
             VALUES (?1, ?2, ?3, ?4, 'sending', ?5)",
            params![op_id, change_id, attempt_id, expected_revision, now_utc_iso_secs()],
        )
        .map_err(|err| {
            format!("CONFLICT: another publication attempt is already active for this draft revision ({err}).")
        })?;

        tx.execute(
            "UPDATE pending_changes SET approval_hash = ?1 WHERE change_id = ?2",
            params![expected_hash, change_id],
        )
        .map_err(|err| format!("Failed to record consumed approval hash: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit atomic publication claim: {err}"))?;
        Ok((op_id, attempt_id, draft))
    }

    /// Atomically writes minimal receipt + external_associations and deletes completed `local_worklogs` (FR-037).
    pub fn commit_confirmed_publication(
        &self,
        profile_id: &str,
        operation_id: &str,
        remote_worklog_id: &str,
    ) -> Result<PublicationReceiptRecord, String> {
        self.commit_confirmed_publication_with_outcome(
            profile_id,
            operation_id,
            remote_worklog_id,
            "confirmed_create",
        )
    }

    /// Atomically writes minimal receipt (with explicit outcome kind) + external_associations and deletes completed `local_worklogs`.
    pub fn commit_confirmed_publication_with_outcome(
        &self,
        profile_id: &str,
        operation_id: &str,
        remote_worklog_id: &str,
        outcome: &str,
    ) -> Result<PublicationReceiptRecord, String> {
        let valid_remote_id = validate_bounded_label(remote_worklog_id, "Remote worklog ID")?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start confirmation cleanup transaction: {err}"))?;

        let (local_id, connection_id, project_id, task_id): (
            String,
            String,
            Option<String>,
            Option<String>,
        ) = tx
            .query_row(
                "SELECT lw.local_id, lw.connection_id, lw.project_id, lw.task_id
                 FROM publication_operations op
                 INNER JOIN pending_changes pc ON pc.change_id = op.change_id
                 INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
                 WHERE op.operation_id = ?1 AND lw.profile_id = ?2",
                params![operation_id, profile_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()
            .map_err(|err| format!("Failed to locate operation for cleanup: {err}"))?
            .ok_or_else(|| "Publication operation not found for this profile.".to_owned())?;

        let confirmed_at = now_utc_iso_secs();

        tx.execute(
            "INSERT INTO publication_receipts
             (operation_id, original_local_id, connection_id, remote_worklog_id, outcome, confirmed_at_utc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![operation_id, local_id, connection_id, valid_remote_id, outcome, confirmed_at],
        )
        .map_err(|err| format!("Failed to write minimal publication receipt: {err}"))?;

        tx.execute(
            "INSERT OR REPLACE INTO external_associations
             (connection_id, remote_worklog_id, local_project_id, local_task_id)
             VALUES (?1, ?2, ?3, ?4)",
            params![connection_id, valid_remote_id, project_id, task_id],
        )
        .map_err(|err| format!("Failed to write external association: {err}"))?;

        tx.execute(
            "DELETE FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2",
            params![local_id, profile_id],
        )
        .map_err(|err| format!("Failed to remove completed local worklog payload: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit receipt and cleanup transaction: {err}"))?;

        Ok(PublicationReceiptRecord {
            operation_id: operation_id.to_owned(),
            original_local_id: local_id,
            connection_id,
            remote_worklog_id: valid_remote_id,
            outcome: outcome.to_owned(),
            confirmed_at_utc: confirmed_at,
        })
    }

    pub fn record_rejected_publication(&self, operation_id: &str) -> Result<(), String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.execute(
            "UPDATE publication_operations SET state = 'rejected' WHERE operation_id = ?1",
            params![operation_id],
        )
        .map_err(|err| format!("Failed to record rejected publication state: {err}"))?;
        Ok(())
    }

    pub fn record_unknown_publication(&self, operation_id: &str) -> Result<(), String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.execute(
            "UPDATE publication_operations SET state = 'unknown' WHERE operation_id = ?1",
            params![operation_id],
        )
        .map_err(|err| format!("Failed to record Needs checking state: {err}"))?;
        Ok(())
    }

    pub fn reconcile_in_flight_on_startup(&self) -> Result<usize, String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.execute(
            "UPDATE publication_operations SET state = 'unknown' WHERE state = 'sending'",
            [],
        )
        .map_err(|err| format!("Failed to reconcile in-flight operations on startup: {err}"))
    }

    /// Describes the split behind an unresolved operation, or `None` if it is not one (JWD-154).
    /// Works from the drafts that remain, so splits claimed before steps were saved are covered.
    pub fn split_recovery(
        &self,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<Option<SplitRecovery>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let read = |sql: &str, key: &str| {
            conn.query_row(sql, params![key, profile_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })
            .optional()
            .map_err(|err| format!("Failed to read split recovery state: {err}"))
        };
        const ROW: &str = "SELECT op.operation_id, lw.local_id, lw.duration_secs,
                   pc.split_group_id, pc.base_payload_json
            FROM publication_operations op
            INNER JOIN pending_changes pc ON pc.change_id = op.change_id
            INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
            WHERE lw.profile_id = ?2 AND op.state = 'unknown'";
        let Some(this) = read(&format!("{ROW} AND op.operation_id = ?1"), operation_id)? else {
            return Ok(None);
        };
        let Some(group) = this.3.clone() else {
            return Ok(None);
        };
        // The original is the part holding the captured Jira baseline.
        let (original, new_part) = if this.4.is_some() {
            let sibling: Option<(String, i64, Option<String>)> = conn
                .query_row(
                    "SELECT lw.local_id, lw.duration_secs, op.operation_id
                     FROM pending_changes pc
                     INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
                     LEFT JOIN publication_operations op
                       ON op.change_id = pc.change_id AND op.state = 'unknown'
                     WHERE pc.split_group_id = ?1 AND pc.base_payload_json IS NULL
                       AND lw.profile_id = ?2",
                    params![group, profile_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()
                .map_err(|err| format!("Failed to read the new split part: {err}"))?;
            (this, sibling)
        } else {
            let found = read(
                &format!("{ROW} AND pc.split_group_id = ?1 AND pc.base_payload_json IS NOT NULL"),
                &group,
            )?;
            let Some(original) = found else {
                return Ok(None);
            };
            (original, Some((this.1, this.2, Some(this.0))))
        };
        let original_remote_id = original
            .4
            .as_deref()
            .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
            .and_then(|v| v.get("remoteWorklogId")?.as_str().map(str::to_owned))
            .filter(|id| !id.is_empty());
        let Some(original_remote_id) = original_remote_id else {
            return Ok(None);
        };
        let known_new_id: Option<String> = conn
            .query_row(
                "SELECT remote_worklog_id FROM publication_operation_steps
                 WHERE operation_id = ?1 AND step_index = 1 AND state = 'confirmed'",
                params![original.0],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| format!("Failed to read split step state: {err}"))?
            .flatten();
        let seconds = |value: i64| u32::try_from(value).unwrap_or(0);
        Ok(Some(SplitRecovery {
            original_operation_id: original.0,
            original_local_id: original.1,
            original_remote_id,
            original_part_secs: seconds(original.2),
            new_part: new_part.map(|(local_id, secs, operation_id)| SplitNewPart {
                local_id,
                duration_secs: seconds(secs),
                operation_id,
            }),
            known_new_id,
        }))
    }

    /// Records that the new split part exists in Jira. The original is still full length
    /// there, so its part stays as an update for the user to review and publish (JWD-154).
    pub fn resolve_split_new_part(
        &self,
        profile_id: &str,
        split: &SplitRecovery,
        remote_worklog_id: &str,
    ) -> Result<PublicationReceiptRecord, String> {
        let part = split
            .new_part
            .as_ref()
            .ok_or_else(|| "This split has no unsent new part.".to_owned())?;
        let valid_remote_id = validate_bounded_label(remote_worklog_id, "Remote worklog ID")?;
        let operation_id = part
            .operation_id
            .clone()
            .unwrap_or_else(|| split.original_operation_id.clone());
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start split recovery transaction: {err}"))?;
        let connection_id: String = tx
            .query_row(
                "SELECT connection_id FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2",
                params![part.local_id, profile_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to read the new split part: {err}"))?;
        let confirmed_at = now_utc_iso_secs();
        tx.execute(
            "INSERT INTO publication_receipts
             (operation_id, original_local_id, connection_id, remote_worklog_id, outcome, confirmed_at_utc)
             VALUES (?1, ?2, ?3, ?4, 'split', ?5)",
            params![operation_id, part.local_id, connection_id, valid_remote_id, confirmed_at],
        )
        .map_err(|err| format!("Failed to write split recovery receipt: {err}"))?;
        tx.execute(
            "DELETE FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2",
            params![part.local_id, profile_id],
        )
        .map_err(|err| format!("Failed to remove the linked split part: {err}"))?;
        close_original_as_update(&tx, &split.original_operation_id)?;
        tx.commit()
            .map_err(|err| format!("Failed to commit split recovery: {err}"))?;
        Ok(PublicationReceiptRecord {
            operation_id,
            original_local_id: part.local_id.clone(),
            connection_id,
            remote_worklog_id: valid_remote_id,
            outcome: "split".to_owned(),
            confirmed_at_utc: confirmed_at,
        })
    }

    pub fn reconcile_mark_not_applied(
        &self,
        profile_id: &str,
        operation_id: &str,
    ) -> Result<(), String> {
        let split = self.split_recovery(profile_id, operation_id)?;
        if let Some((Some(_), Some(id))) = split
            .as_ref()
            .map(|s| (s.new_part.as_ref(), s.known_new_id.as_ref()))
        {
            return Err(format!(
                "Jira confirmed the second part as worklog {id}. Link it instead."
            ));
        }
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start reconciliation transaction: {err}"))?;
        if let Some(split) = split {
            match &split.new_part {
                // Neither part was applied: both stay drafts of the same split.
                Some(part) => {
                    for id in [
                        Some(&split.original_operation_id),
                        part.operation_id.as_ref(),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        tx.execute(
                            "UPDATE publication_operations SET state = 'rejected' WHERE operation_id = ?1",
                            params![id],
                        )
                        .map_err(|err| format!("Failed to mark split not applied: {err}"))?;
                    }
                }
                // The second part exists; only shortening the original is left.
                None => close_original_as_update(&tx, &split.original_operation_id)?,
            }
            return tx
                .commit()
                .map_err(|err| format!("Failed to commit not-applied reconciliation: {err}"));
        }
        let changed = tx
            .execute(
                "UPDATE publication_operations
                 SET state = 'rejected'
                 WHERE operation_id = ?1
                   AND state = 'unknown'
                   AND change_id IN (
                       SELECT pc.change_id FROM pending_changes pc
                       INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
                       WHERE lw.profile_id = ?2
                   )",
                params![operation_id, profile_id],
            )
            .map_err(|err| format!("Failed to mark operation not applied: {err}"))?;
        if changed == 0 {
            return Err("No matching Needs checking operation found for this profile.".to_owned());
        }
        tx.commit()
            .map_err(|err| format!("Failed to commit not-applied reconciliation: {err}"))?;
        Ok(())
    }

    pub fn list_receipts(&self, profile_id: &str) -> Result<Vec<PublicationReceiptRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT r.operation_id, r.original_local_id, r.connection_id, r.remote_worklog_id,
                        r.outcome, r.confirmed_at_utc
                 FROM publication_receipts r
                 INNER JOIN connections c ON c.connection_id = r.connection_id
                 WHERE c.profile_id = ?1
                 ORDER BY r.confirmed_at_utc DESC",
            )
            .map_err(|err| format!("Failed to prepare receipts query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                Ok(PublicationReceiptRecord {
                    operation_id: row.get(0)?,
                    original_local_id: row.get(1)?,
                    connection_id: row.get(2)?,
                    remote_worklog_id: row.get(3)?,
                    outcome: row.get(4)?,
                    confirmed_at_utc: row.get(5)?,
                })
            })
            .map_err(|err| format!("Failed to query publication receipts: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode receipt: {err}"))?);
        }
        Ok(out)
    }

    pub fn list_pending_operations(
        &self,
        profile_id: &str,
    ) -> Result<Vec<PendingOperationSummary>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT op.operation_id, op.change_id, lw.local_id, lw.connection_id,
                        COALESCE(lw.target_issue_key, ''), op.bound_revision, op.state, op.created_at_utc
                 FROM publication_operations op
                 INNER JOIN pending_changes pc ON pc.change_id = op.change_id
                 INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
                 WHERE lw.profile_id = ?1
                 ORDER BY op.created_at_utc DESC",
            )
            .map_err(|err| format!("Failed to prepare pending operations query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                Ok(PendingOperationSummary {
                    operation_id: row.get(0)?,
                    change_id: row.get(1)?,
                    local_id: row.get(2)?,
                    connection_id: row.get(3)?,
                    target_issue_key: row.get(4)?,
                    bound_revision: row.get(5)?,
                    state: row.get(6)?,
                    created_at_utc: row.get(7)?,
                })
            })
            .map_err(|err| format!("Failed to query pending operations: {err}"))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|err| format!("Failed to decode pending operation: {err}"))?);
        }
        Ok(out)
    }

    fn load_active_timer_tx(
        tx: &rusqlite::Connection,
        profile_id: &str,
    ) -> Result<Option<ActiveTimerRecord>, String> {
        struct RawActiveTimerRow {
            session_id: String,
            revision: i64,
            state_str: String,
            started_at_utc: String,
            project_id: Option<String>,
            task_id: Option<String>,
            connection_id: Option<String>,
            target_issue_key: Option<String>,
            description: String,
        }
        let row_opt: Option<RawActiveTimerRow> = tx
            .query_row(
                "SELECT session_id, revision, state, started_at_utc,
                        project_id, task_id, connection_id, target_issue_key, description
                 FROM active_timer
                 WHERE profile_id = ?1",
                params![profile_id],
                |r| {
                    Ok(RawActiveTimerRow {
                        session_id: r.get(0)?,
                        revision: r.get(1)?,
                        state_str: r.get(2)?,
                        started_at_utc: r.get(3)?,
                        project_id: r.get(4)?,
                        task_id: r.get(5)?,
                        connection_id: r.get(6)?,
                        target_issue_key: r.get(7)?,
                        description: r.get(8)?,
                    })
                },
            )
            .optional()
            .map_err(|err| format!("Failed to load active timer: {err}"))?;

        let Some(RawActiveTimerRow {
            session_id,
            revision,
            state_str,
            started_at_utc,
            project_id,
            task_id,
            connection_id,
            target_issue_key,
            description,
        }) = row_opt
        else {
            return Ok(None);
        };

        let mut p_stmt = tx
            .prepare(
                "SELECT paused_at_utc, resumed_at_utc
                 FROM timer_pauses
                 WHERE session_id = ?1
                 ORDER BY paused_at_utc ASC",
            )
            .map_err(|err| format!("Failed to prepare timer_pauses query: {err}"))?;
        let p_rows = p_stmt
            .query_map(params![session_id], |r| {
                let p_str: String = r.get(0)?;
                let r_opt: Option<String> = r.get(1)?;
                Ok(TimerPauseInterval {
                    paused_at_epoch_secs: parse_epoch_utc(&p_str),
                    resumed_at_epoch_secs: r_opt.as_deref().map(parse_epoch_utc),
                })
            })
            .map_err(|err| format!("Failed to query timer_pauses: {err}"))?;
        let mut pauses = Vec::new();
        for p in p_rows {
            pauses.push(p.map_err(|err| format!("Failed to decode pause interval: {err}"))?);
        }

        let mut g_stmt = tx
            .prepare(
                "SELECT gap_start_utc, gap_end_utc, included
                 FROM timer_sleep_gaps
                 WHERE session_id = ?1
                 ORDER BY gap_start_utc ASC",
            )
            .map_err(|err| format!("Failed to prepare timer_sleep_gaps query: {err}"))?;
        let g_rows = g_stmt
            .query_map(params![session_id], |r| {
                let gs: String = r.get(0)?;
                let ge: String = r.get(1)?;
                let inc: i64 = r.get(2)?;
                Ok(TimerSleepGap {
                    gap_start_epoch_secs: parse_epoch_utc(&gs),
                    gap_end_epoch_secs: parse_epoch_utc(&ge),
                    included: inc == 1,
                })
            })
            .map_err(|err| format!("Failed to query timer_sleep_gaps: {err}"))?;
        let mut sleep_gaps = Vec::new();
        for g in g_rows {
            sleep_gaps.push(g.map_err(|err| format!("Failed to decode sleep gap: {err}"))?);
        }

        Ok(Some(ActiveTimerRecord {
            session_id,
            profile_id: profile_id.to_owned(),
            revision,
            state: TimerState::parse(&state_str)?,
            started_at_epoch_secs: parse_epoch_utc(&started_at_utc),
            started_at_utc,
            project_id,
            task_id,
            connection_id,
            target_issue_key,
            description,
            pauses,
            sleep_gaps,
        }))
    }

    /// Reads the single persisted active timer for `profile_id` if any (JWD-016).
    pub fn get_active_timer(&self, profile_id: &str) -> Result<Option<ActiveTimerRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        Self::load_active_timer_tx(&conn, profile_id)
    }

    /// Starts a new persisted timer for `profile_id`; enforces at most one active timer via UNIQUE(profile_id) (JWD-016).
    #[allow(clippy::too_many_arguments)]
    pub fn start_timer(
        &self,
        profile_id: &str,
        project_id: Option<&str>,
        task_id: Option<&str>,
        connection_id: Option<&str>,
        target_issue_key: Option<&str>,
        description: &str,
    ) -> Result<ActiveTimerRecord, String> {
        let bound_dest = match (connection_id, target_issue_key) {
            (None, None) => None,
            (Some(cid), Some(raw_key)) => {
                let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                Some((cid.trim().to_owned(), key))
            }
            _ => {
                return Err(
                    "Timer external target requires both a verified connectionId and issue key."
                        .to_owned(),
                );
            }
        };
        let clean_desc = description.trim().to_owned();
        if clean_desc.chars().count() > 4_000 {
            return Err("Timer description exceeds 4,000 characters.".to_owned());
        }

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start timer transaction: {err}"))?;
        Self::validate_worklog_hierarchy(&tx, profile_id, project_id, task_id)?;
        if let Some((ref cid, _)) = bound_dest {
            let owns: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                    params![cid, profile_id],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate timer connection: {err}"))?;
            if owns == 0 {
                return Err(
                    "FORBIDDEN: timer connection does not belong to this profile.".to_owned(),
                );
            }
        }

        let session_id = next_local_id("tmr");
        let started_utc = now_utc_iso_secs();
        tx.execute(
            "INSERT INTO active_timer
             (session_id, profile_id, revision, state, started_at_utc, project_id, task_id, connection_id, target_issue_key, description)
             VALUES (?1, ?2, 1, 'running', ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                session_id,
                profile_id,
                started_utc,
                project_id,
                task_id,
                bound_dest.as_ref().map(|(c, _)| c.as_str()),
                bound_dest.as_ref().map(|(_, k)| k.as_str()),
                clean_desc,
            ],
        )
        .map_err(|_| {
            "CONFLICT: an active timer is already running or in review for this profile; review or discard it first."
                .to_owned()
        })?;

        let rec = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to read newly started timer.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit started timer: {err}"))?;
        Ok(rec)
    }

    /// Idempotently pauses the active timer; pausing an already-paused timer is a safe no-op (JWD-016).
    pub fn pause_timer(&self, profile_id: &str) -> Result<ActiveTimerRecord, String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start pause transaction: {err}"))?;
        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer to pause.".to_owned())?;
        if current.state == TimerState::Paused {
            tx.commit()
                .map_err(|err| format!("Failed to commit idempotent pause: {err}"))?;
            return Ok(current);
        }
        if current.state == TimerState::Review {
            return Err("Timer is currently in review; cancel or save review first.".to_owned());
        }

        let paused_utc = format!(
            "epoch-utc-{}",
            now_epoch_secs_unique(&tx, &current.session_id)?
        );
        tx.execute(
            "INSERT INTO timer_pauses (session_id, paused_at_utc, resumed_at_utc) VALUES (?1, ?2, NULL)",
            params![current.session_id, paused_utc],
        )
        .map_err(|err| format!("Failed to record pause interval: {err}"))?;
        tx.execute(
            "UPDATE active_timer SET state = 'paused', revision = revision + 1 WHERE session_id = ?1",
            params![current.session_id],
        )
        .map_err(|err| format!("Failed to update timer state to paused: {err}"))?;

        let updated = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to reload paused timer.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit pause timer: {err}"))?;
        Ok(updated)
    }

    /// Idempotently resumes the active timer; resuming an already-running timer is a safe no-op (JWD-016).
    pub fn resume_timer(&self, profile_id: &str) -> Result<ActiveTimerRecord, String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start resume transaction: {err}"))?;
        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer to resume.".to_owned())?;
        if current.state == TimerState::Running {
            tx.commit()
                .map_err(|err| format!("Failed to commit idempotent resume: {err}"))?;
            return Ok(current);
        }
        if current.state == TimerState::Review {
            return Err("Timer is currently in review; cancel or save review first.".to_owned());
        }

        let resumed_utc = now_utc_iso_secs();
        tx.execute(
            "UPDATE timer_pauses SET resumed_at_utc = ?1 WHERE session_id = ?2 AND resumed_at_utc IS NULL",
            params![resumed_utc, current.session_id],
        )
        .map_err(|err| format!("Failed to close pause interval: {err}"))?;
        tx.execute(
            "UPDATE active_timer SET state = 'running', revision = revision + 1 WHERE session_id = ?1",
            params![current.session_id],
        )
        .map_err(|err| format!("Failed to update timer state to running: {err}"))?;

        let updated = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to reload resumed timer.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit resume timer: {err}"))?;
        Ok(updated)
    }

    /// Transitions the active timer to `review` without finalizing or deleting it (JWD-016, JWD-017).
    pub fn open_timer_review(&self, profile_id: &str) -> Result<ActiveTimerRecord, String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start review transaction: {err}"))?;
        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer to review.".to_owned())?;
        if current.state == TimerState::Review {
            tx.commit()
                .map_err(|err| format!("Failed to commit idempotent review open: {err}"))?;
            return Ok(current);
        }
        if current.state == TimerState::Running {
            let paused_utc = format!(
                "epoch-utc-{}",
                now_epoch_secs_unique(&tx, &current.session_id)?
            );
            tx.execute(
                "INSERT INTO timer_pauses (session_id, paused_at_utc, resumed_at_utc) VALUES (?1, ?2, NULL)",
                params![current.session_id, paused_utc],
            )
            .map_err(|err| format!("Failed to freeze timer for review: {err}"))?;
        }
        tx.execute(
            "UPDATE active_timer SET state = 'review', revision = revision + 1 WHERE session_id = ?1",
            params![current.session_id],
        )
        .map_err(|err| format!("Failed to enter timer review state: {err}"))?;

        let updated = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to reload reviewed timer.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit open review: {err}"))?;
        Ok(updated)
    }

    /// Cancels timer review, preserving the exact current session (JWD-017).
    pub fn cancel_timer_review(
        &self,
        profile_id: &str,
        resume_running: bool,
    ) -> Result<ActiveTimerRecord, String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start cancel-review transaction: {err}"))?;
        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer in review.".to_owned())?;
        if current.state != TimerState::Review {
            tx.commit()
                .map_err(|err| format!("Failed to commit cancel-review no-op: {err}"))?;
            return Ok(current);
        }
        let next_state = if resume_running {
            let resumed_utc = now_utc_iso_secs();
            tx.execute(
                "UPDATE timer_pauses SET resumed_at_utc = ?1 WHERE session_id = ?2 AND resumed_at_utc IS NULL",
                params![resumed_utc, current.session_id],
            )
            .map_err(|err| format!("Failed to resume pause on cancel review: {err}"))?;
            "running"
        } else {
            "paused"
        };
        tx.execute(
            "UPDATE active_timer SET state = ?1, revision = revision + 1 WHERE session_id = ?2",
            params![next_state, current.session_id],
        )
        .map_err(|err| format!("Failed to restore timer state after review cancel: {err}"))?;

        let updated = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to reload timer after cancel review.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit cancel review: {err}"))?;
        Ok(updated)
    }

    /// Atomically saves the reviewed timer as a LOCAL draft, resolves the active timer,
    /// and optionally starts a selected next task in the same transaction (zero Jira writes; JWD-017).
    #[allow(clippy::too_many_arguments)]
    pub fn commit_timer_to_local_draft(
        &self,
        profile_id: &str,
        expected_revision: i64,
        project_id: Option<&str>,
        task_id: Option<&str>,
        connection_id: Option<&str>,
        target_issue_key: Option<&str>,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
        switch_next: Option<NextTimerTarget>,
    ) -> Result<(LocalWorklogRecord, Option<ActiveTimerRecord>), String> {
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let bound_dest = match (connection_id, target_issue_key) {
            (None, None) => None,
            (Some(cid), Some(raw_key)) => {
                let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                Some((cid.trim().to_owned(), key))
            }
            _ => {
                return Err(
                    "External destination requires both a verified connectionId and issue key."
                        .to_owned(),
                );
            }
        };

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start timer-save transaction: {err}"))?;

        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer session to resolve.".to_owned())?;
        if current.revision != expected_revision {
            return Err(
                "STALE_REVISION: active timer changed; reload review before saving.".to_owned(),
            );
        }

        Self::validate_worklog_hierarchy(&tx, profile_id, project_id, task_id)?;
        if let Some((ref cid, _)) = bound_dest {
            let owns: i64 = tx
                .query_row(
                    "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                    params![cid, profile_id],
                    |r| r.get(0),
                )
                .map_err(|err| format!("Failed to validate connection ownership: {err}"))?;
            if owns == 0 {
                return Err(
                    "FORBIDDEN: target connection does not belong to this profile.".to_owned(),
                );
            }
        }

        let worklog = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: project_id.map(str::to_owned),
            task_id: task_id.map(str::to_owned),
            connection_id: bound_dest.as_ref().map(|(c, _)| c.clone()),
            target_issue_key: bound_dest.as_ref().map(|(_, k)| k.clone()),
            revision: 1,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        };

        tx.execute(
            "INSERT INTO local_worklogs
             (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8, ?9, ?10)",
            params![
                worklog.local_id,
                worklog.profile_id,
                worklog.project_id,
                worklog.task_id,
                worklog.connection_id,
                worklog.target_issue_key,
                i64::from(worklog.duration_secs),
                worklog.start_utc,
                worklog.iana_zone,
                worklog.description,
            ],
        )
        .map_err(|err| format!("Failed to save local worklog from timer: {err}"))?;

        if bound_dest.is_some() {
            let change_id = next_local_id("chg");
            tx.execute(
                "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
                 VALUES (?1, ?2, 1, 'create', NULL, NULL, NULL)",
                params![change_id, worklog.local_id],
            )
            .map_err(|err| format!("Failed to stage pending change from timer: {err}"))?;
        }

        tx.execute(
            "DELETE FROM active_timer WHERE session_id = ?1 AND revision = ?2",
            params![current.session_id, expected_revision],
        )
        .map_err(|err| format!("Failed to clear resolved timer: {err}"))?;

        let next_timer = if let Some(next) = switch_next {
            let next_bound = match (
                next.connection_id.as_deref(),
                next.target_issue_key.as_deref(),
            ) {
                (None, None) => None,
                (Some(cid), Some(raw_key)) => {
                    let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                    Some((cid.trim().to_owned(), key))
                }
                _ => {
                    return Err(
                        "Next timer external target requires both connectionId and issue key."
                            .to_owned(),
                    );
                }
            };
            Self::validate_worklog_hierarchy(
                &tx,
                profile_id,
                next.project_id.as_deref(),
                next.task_id.as_deref(),
            )?;
            let next_id = next_local_id("tmr");
            tx.execute(
                "INSERT INTO active_timer
                 (session_id, profile_id, revision, state, started_at_utc, project_id, task_id, connection_id, target_issue_key, description)
                 VALUES (?1, ?2, 1, 'running', ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    next_id,
                    profile_id,
                    now_utc_iso_secs(),
                    next.project_id,
                    next.task_id,
                    next_bound.as_ref().map(|(c, _)| c.as_str()),
                    next_bound.as_ref().map(|(_, k)| k.as_str()),
                    next.description.trim(),
                ],
            )
            .map_err(|err| format!("Failed to start switched next timer: {err}"))?;
            Self::load_active_timer_tx(&tx, profile_id)?
        } else {
            None
        };

        tx.commit()
            .map_err(|err| format!("Failed to commit timer-to-local-draft transaction: {err}"))?;
        Ok((worklog, next_timer))
    }

    /// Discards the active timer with optimistic revision checking; creates zero local worklogs and zero Jira writes (JWD-017).
    pub fn discard_timer(&self, profile_id: &str, expected_revision: i64) -> Result<(), String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start discard-timer transaction: {err}"))?;
        let changed = tx
            .execute(
                "DELETE FROM active_timer WHERE profile_id = ?1 AND revision = ?2",
                params![profile_id, expected_revision],
            )
            .map_err(|err| format!("Failed to discard active timer: {err}"))?;
        if changed == 0 {
            return Err(
                "STALE_REVISION: active timer changed or does not exist; reload before discarding."
                    .to_owned(),
            );
        }
        tx.commit()
            .map_err(|err| format!("Failed to commit discard timer: {err}"))?;
        Ok(())
    }

    /// Persists a wake-detected sleep-gap include/exclude decision exactly once (JWD-019).
    pub fn record_timer_sleep_gap(
        &self,
        profile_id: &str,
        expected_revision: i64,
        gap_start_epoch_secs: i64,
        gap_end_epoch_secs: i64,
        included: bool,
    ) -> Result<ActiveTimerRecord, String> {
        if gap_end_epoch_secs <= gap_start_epoch_secs {
            return Err("Sleep gap end must be strictly after gap start.".to_owned());
        }
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start sleep-gap transaction: {err}"))?;
        let current = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "No active timer for sleep-gap resolution.".to_owned())?;
        if current.revision != expected_revision {
            return Err(
                "STALE_REVISION: active timer changed; reload before resolving sleep gap."
                    .to_owned(),
            );
        }

        let start_str = format!("epoch-utc-{gap_start_epoch_secs}");
        let end_str = format!("epoch-utc-{gap_end_epoch_secs}");
        tx.execute(
            "INSERT INTO timer_sleep_gaps (session_id, gap_start_utc, gap_end_utc, included)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                current.session_id,
                start_str,
                end_str,
                if included { 1 } else { 0 }
            ],
        )
        .map_err(|_| {
            "CONFLICT: this sleep-gap decision was already persisted for the current timer session."
                .to_owned()
        })?;
        tx.execute(
            "UPDATE active_timer SET revision = revision + 1 WHERE session_id = ?1",
            params![current.session_id],
        )
        .map_err(|err| format!("Failed to increment timer revision for sleep gap: {err}"))?;

        let updated = Self::load_active_timer_tx(&tx, profile_id)?
            .ok_or_else(|| "Failed to reload timer after sleep-gap resolution.".to_owned())?;
        tx.commit()
            .map_err(|err| format!("Failed to commit sleep-gap decision: {err}"))?;
        Ok(updated)
    }

    /// Creates multiple local drafts with separate trusted targets in one atomic transaction (zero POSTs; JWD-026).
    pub fn create_bulk_worklogs(
        &self,
        profile_id: &str,
        items: &[BulkDraftInput],
    ) -> Result<Vec<LocalWorklogRecord>, String> {
        if items.is_empty() || items.len() > 50 {
            return Err("Bulk draft creation requires between 1 and 50 entries.".to_owned());
        }
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start bulk draft transaction: {err}"))?;

        let mut created = Vec::with_capacity(items.len());
        for item in items {
            let validated = validate_worklog_draft_input(
                &item.duration_input,
                &item.start_local_iso,
                &item.iana_zone,
                &item.description,
            )?;
            let bound_dest = match (
                item.connection_id.as_deref(),
                item.target_issue_key.as_deref(),
            ) {
                (None, None) => None,
                (Some(cid), Some(raw_key)) => {
                    let key = validate_jira_issue_key(raw_key).map_err(|e| e.to_string())?;
                    let owns: i64 = tx
                        .query_row(
                            "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                            params![cid.trim(), profile_id],
                            |r| r.get(0),
                        )
                        .map_err(|err| format!("Failed to validate bulk connection: {err}"))?;
                    if owns == 0 {
                        return Err("FORBIDDEN: bulk draft target connection does not belong to this profile.".to_owned());
                    }
                    Some((cid.trim().to_owned(), key))
                }
                _ => {
                    return Err(
                        "External destination requires both a verified connectionId and issue key."
                            .to_owned(),
                    );
                }
            };
            Self::validate_worklog_hierarchy(
                &tx,
                profile_id,
                item.project_id.as_deref(),
                item.task_id.as_deref(),
            )?;

            let rec = LocalWorklogRecord {
                local_id: next_local_id("wlg"),
                profile_id: profile_id.to_owned(),
                project_id: item.project_id.clone(),
                task_id: item.task_id.clone(),
                connection_id: bound_dest.as_ref().map(|(c, _)| c.clone()),
                target_issue_key: bound_dest.as_ref().map(|(_, k)| k.clone()),
                revision: 1,
                duration_secs: validated.duration_secs,
                start_utc: validated.start_utc,
                iana_zone: validated.iana_zone,
                description: validated.description,
                draft_state: "local_only",
            };
            tx.execute(
                "INSERT INTO local_worklogs
                 (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?8, ?9, ?10)",
                params![
                    rec.local_id,
                    rec.profile_id,
                    rec.project_id,
                    rec.task_id,
                    rec.connection_id,
                    rec.target_issue_key,
                    i64::from(rec.duration_secs),
                    rec.start_utc,
                    rec.iana_zone,
                    rec.description,
                ],
            )
            .map_err(|err| format!("Failed to insert bulk draft: {err}"))?;

            if bound_dest.is_some() {
                let change_id = next_local_id("chg");
                tx.execute(
                    "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
                     VALUES (?1, ?2, 1, 'create', NULL, NULL, NULL)",
                    params![change_id, rec.local_id],
                )
                .map_err(|err| format!("Failed to stage bulk pending change: {err}"))?;
            }
            created.push(rec);
        }

        tx.commit()
            .map_err(|err| format!("Failed to commit bulk drafts: {err}"))?;
        Ok(created)
    }

    /// Stages a local working edit against a captured remote worklog baseline (zero provider call; JWD-021).
    #[allow(clippy::too_many_arguments)]
    pub fn stage_remote_worklog_edit(
        &self,
        profile_id: &str,
        connection_id: &str,
        target_issue_key: &str,
        base_payload_json: &str,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let valid_key = validate_jira_issue_key(target_issue_key).map_err(|e| e.to_string())?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start stage-edit transaction: {err}"))?;

        let owns: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                params![connection_id.trim(), profile_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to validate connection ownership: {err}"))?;
        if owns == 0 {
            return Err("FORBIDDEN: target connection does not belong to this profile.".to_owned());
        }

        let rec = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: None,
            task_id: None,
            connection_id: Some(connection_id.trim().to_owned()),
            target_issue_key: Some(valid_key),
            revision: 1,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        };
        tx.execute(
            "INSERT INTO local_worklogs
             (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
             VALUES (?1, ?2, NULL, NULL, ?3, ?4, 1, ?5, ?6, ?7, ?8)",
            params![
                rec.local_id,
                rec.profile_id,
                rec.connection_id,
                rec.target_issue_key,
                i64::from(rec.duration_secs),
                rec.start_utc,
                rec.iana_zone,
                rec.description,
            ],
        )
        .map_err(|err| format!("Failed to insert staged edit draft: {err}"))?;

        let change_id = next_local_id("chg");
        tx.execute(
            "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
             VALUES (?1, ?2, 1, 'update', NULL, NULL, ?3)",
            params![change_id, rec.local_id, base_payload_json],
        )
        .map_err(|err| format!("Failed to stage pending update baseline: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit staged edit: {err}"))?;
        Ok(rec)
    }

    /// Reads `(change_id, change_kind, base_payload_json)` for a draft if staged in `pending_changes`.
    pub fn get_pending_change_meta(
        &self,
        profile_id: &str,
        local_id: &str,
    ) -> Result<Option<(String, String, Option<String>)>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.query_row(
            "SELECT pc.change_id, pc.change_kind, pc.base_payload_json
             FROM pending_changes pc
             INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
             WHERE lw.profile_id = ?1 AND lw.local_id = ?2",
            params![profile_id, local_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(|err| format!("Failed to read pending change metadata: {err}"))
    }

    /// Maps `local_id -> (change_kind, split_group_id)` for all staged drafts in a profile (JWD-021, JWD-024).
    pub fn list_pending_change_kinds(
        &self,
        profile_id: &str,
    ) -> Result<HashMap<String, (String, Option<String>)>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT pc.local_id, pc.change_kind, pc.split_group_id
                 FROM pending_changes pc
                 INNER JOIN local_worklogs lw ON lw.local_id = pc.local_id
                 WHERE lw.profile_id = ?1",
            )
            .map_err(|err| format!("Failed to prepare pending change kinds query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|err| format!("Failed to query pending change kinds: {err}"))?;
        let mut map = HashMap::new();
        for item in rows {
            let (lid, kind, split_gid) =
                item.map_err(|err| format!("Failed to decode change kind: {err}"))?;
            map.insert(lid, (kind, split_gid));
        }
        Ok(map)
    }

    /// Stages a remote worklog deletion locally with captured baseline (zero provider call; JWD-022).
    #[allow(clippy::too_many_arguments)]
    pub fn stage_remote_worklog_delete(
        &self,
        profile_id: &str,
        connection_id: &str,
        target_issue_key: &str,
        base_payload_json: &str,
        duration_secs: u32,
        start_utc: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        if duration_secs == 0 {
            return Err("Staged delete requires positive baseline duration.".to_owned());
        }
        let valid_key = validate_jira_issue_key(target_issue_key).map_err(|e| e.to_string())?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start stage-delete transaction: {err}"))?;

        let owns: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                params![connection_id.trim(), profile_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to validate connection ownership: {err}"))?;
        if owns == 0 {
            return Err("FORBIDDEN: target connection does not belong to this profile.".to_owned());
        }

        let rec = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: None,
            task_id: None,
            connection_id: Some(connection_id.trim().to_owned()),
            target_issue_key: Some(valid_key),
            revision: 1,
            duration_secs,
            start_utc: start_utc.trim().to_owned(),
            iana_zone: "UTC".to_owned(),
            description: description.trim().to_owned(),
            draft_state: "local_only",
        };
        tx.execute(
            "INSERT INTO local_worklogs
             (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
             VALUES (?1, ?2, NULL, NULL, ?3, ?4, 1, ?5, ?6, 'UTC', ?7)",
            params![
                rec.local_id,
                rec.profile_id,
                rec.connection_id,
                rec.target_issue_key,
                i64::from(rec.duration_secs),
                rec.start_utc,
                rec.description,
            ],
        )
        .map_err(|err| format!("Failed to insert staged delete draft: {err}"))?;

        let change_id = next_local_id("chg");
        tx.execute(
            "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
             VALUES (?1, ?2, 1, 'delete', NULL, NULL, ?3)",
            params![change_id, rec.local_id, base_payload_json],
        )
        .map_err(|err| format!("Failed to stage pending delete baseline: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit staged delete: {err}"))?;
        Ok(rec)
    }

    /// Cancels a staged pending change before send (refuses if sending or Needs checking; JWD-022, JWD-068).
    pub fn undo_staged_pending_change(
        &self,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
    ) -> Result<(), String> {
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start undo transaction: {err}"))?;

        let blocked: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM publication_operations op
                 INNER JOIN pending_changes pc ON pc.change_id = op.change_id
                 WHERE pc.local_id = ?1 AND op.state IN ('prepared', 'sending', 'unknown')",
                params![local_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to check active ops before undo: {err}"))?;
        if blocked > 0 {
            return Err(
                "CONFLICT: cannot undo while an operation is in-flight or Needs checking; reconcile first."
                    .to_owned(),
            );
        }

        let deleted = tx
            .execute(
                "DELETE FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2 AND revision = ?3",
                params![local_id, profile_id, expected_revision],
            )
            .map_err(|err| format!("Failed to cancel staged pending change: {err}"))?;
        if deleted == 0 {
            return Err(
                "STALE_REVISION: staged change was modified or not found; reload before undoing."
                    .to_owned(),
            );
        }
        tx.commit()
            .map_err(|err| format!("Failed to commit undo staged change: {err}"))?;
        Ok(())
    }

    /// Stages a two-part split group locally after validating positive parts summing to source (zero Jira calls; JWD-024, JWD-025).
    #[allow(clippy::too_many_arguments)]
    pub fn stage_remote_worklog_split(
        &self,
        profile_id: &str,
        connection_id: &str,
        target_issue_key: &str,
        base_payload_json: &str,
        source_duration_secs: u32,
        part1_duration_input: &str,
        part1_description: &str,
        part2_duration_input: &str,
        part2_description: &str,
        start_local_iso: &str,
        iana_zone: &str,
    ) -> Result<(String, LocalWorklogRecord, LocalWorklogRecord), String> {
        let valid_key = validate_jira_issue_key(target_issue_key).map_err(|e| e.to_string())?;
        let v1 = validate_worklog_draft_input(
            part1_duration_input,
            start_local_iso,
            iana_zone,
            part1_description,
        )?;
        let v2 = validate_worklog_draft_input(
            part2_duration_input,
            start_local_iso,
            iana_zone,
            part2_description,
        )?;
        validate_split_durations(source_duration_secs, v1.duration_secs, v2.duration_secs)?;

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start stage-split transaction: {err}"))?;

        let owns: i64 = tx
            .query_row(
                "SELECT COUNT(*) FROM connections WHERE connection_id = ?1 AND profile_id = ?2",
                params![connection_id.trim(), profile_id],
                |r| r.get(0),
            )
            .map_err(|err| format!("Failed to validate split connection ownership: {err}"))?;
        if owns == 0 {
            return Err("FORBIDDEN: target connection does not belong to this profile.".to_owned());
        }

        let split_group_id = next_local_id("spl");
        let rec1 = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: None,
            task_id: None,
            connection_id: Some(connection_id.trim().to_owned()),
            target_issue_key: Some(valid_key.clone()),
            revision: 1,
            duration_secs: v1.duration_secs,
            start_utc: v1.start_utc,
            iana_zone: v1.iana_zone,
            description: v1.description,
            draft_state: "local_only",
        };
        let rec2 = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: None,
            task_id: None,
            connection_id: Some(connection_id.trim().to_owned()),
            target_issue_key: Some(valid_key),
            revision: 1,
            duration_secs: v2.duration_secs,
            start_utc: v2.start_utc,
            iana_zone: v2.iana_zone,
            description: v2.description,
            draft_state: "local_only",
        };

        for (rec, base_opt) in [(&rec1, Some(base_payload_json)), (&rec2, None)] {
            tx.execute(
                "INSERT INTO local_worklogs
                 (local_id, profile_id, project_id, task_id, connection_id, target_issue_key, revision, duration_secs, start_utc, iana_zone, description)
                 VALUES (?1, ?2, NULL, NULL, ?3, ?4, 1, ?5, ?6, ?7, ?8)",
                params![
                    rec.local_id,
                    rec.profile_id,
                    rec.connection_id,
                    rec.target_issue_key,
                    i64::from(rec.duration_secs),
                    rec.start_utc,
                    rec.iana_zone,
                    rec.description,
                ],
            )
            .map_err(|err| format!("Failed to insert split part draft: {err}"))?;

            let change_id = next_local_id("chg");
            tx.execute(
                "INSERT INTO pending_changes (change_id, local_id, entry_revision, change_kind, split_group_id, approval_hash, base_payload_json)
                 VALUES (?1, ?2, 1, 'split', ?3, NULL, ?4)",
                params![change_id, rec.local_id, split_group_id, base_opt],
            )
            .map_err(|err| format!("Failed to stage split pending change: {err}"))?;
        }

        tx.commit()
            .map_err(|err| format!("Failed to commit staged split group: {err}"))?;
        Ok((split_group_id, rec1, rec2))
    }

    /// Persists one split step outcome in `publication_operation_steps` (JWD-024, JWD-153).
    /// Step 2 rewrites the original worklog, so it keeps the original remote ID.
    pub fn record_operation_step(
        &self,
        operation_id: &str,
        step_index: i64,
        step_kind: &str,
        remote_worklog_id: Option<&str>,
        state: &str,
    ) -> Result<(), String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.execute(
            "INSERT OR REPLACE INTO publication_operation_steps
             (operation_id, step_index, step_kind, remote_worklog_id, preserves_original_id, state)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                operation_id,
                step_index,
                step_kind,
                remote_worklog_id,
                i64::from(step_kind == "update_original"),
                state
            ],
        )
        .map_err(|err| format!("Failed to record operation step: {err}"))?;
        Ok(())
    }

    /// Deletes a completed split part draft after writing its minimal receipt (JWD-024).
    pub fn record_additional_receipt_and_delete_draft(
        &self,
        profile_id: &str,
        operation_id: &str,
        local_id: &str,
        connection_id: &str,
        remote_worklog_id: &str,
        outcome: &str,
    ) -> Result<PublicationReceiptRecord, String> {
        let valid_remote_id = validate_bounded_label(remote_worklog_id, "Remote worklog ID")?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start split receipt transaction: {err}"))?;
        let confirmed_at = now_utc_iso_secs();
        tx.execute(
            "INSERT INTO publication_receipts
             (operation_id, original_local_id, connection_id, remote_worklog_id, outcome, confirmed_at_utc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                operation_id,
                local_id,
                connection_id,
                valid_remote_id,
                outcome,
                confirmed_at
            ],
        )
        .map_err(|err| format!("Failed to insert split receipt: {err}"))?;
        // With the new part in Jira, what is left of the split is an update of the original.
        tx.execute(
            "UPDATE pending_changes SET change_kind = 'update'
             WHERE base_payload_json IS NOT NULL AND split_group_id =
                 (SELECT split_group_id FROM pending_changes WHERE local_id = ?1)",
            params![local_id],
        )
        .map_err(|err| format!("Failed to keep the original as an update: {err}"))?;
        tx.execute(
            "DELETE FROM local_worklogs WHERE local_id = ?1 AND profile_id = ?2",
            params![local_id, profile_id],
        )
        .map_err(|err| format!("Failed to remove completed split part draft: {err}"))?;
        tx.commit()
            .map_err(|err| format!("Failed to commit split receipt: {err}"))?;
        Ok(PublicationReceiptRecord {
            operation_id: operation_id.to_owned(),
            original_local_id: local_id.to_owned(),
            connection_id: connection_id.to_owned(),
            remote_worklog_id: valid_remote_id,
            outcome: outcome.to_owned(),
            confirmed_at_utc: confirmed_at,
        })
    }

    /// Resolves a detected conflict by revising local content and refreshing the accepted remote baseline (JWD-068).
    #[allow(clippy::too_many_arguments)]
    pub fn resolve_conflict_revise_local(
        &self,
        profile_id: &str,
        local_id: &str,
        expected_revision: i64,
        refreshed_base_payload_json: &str,
        duration_input: &str,
        start_local_iso: &str,
        iana_zone: &str,
        description: &str,
    ) -> Result<LocalWorklogRecord, String> {
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start conflict-revise transaction: {err}"))?;

        let new_rev = expected_revision
            .checked_add(1)
            .ok_or_else(|| "Worklog revision overflow.".to_owned())?;
        let changed = tx
            .execute(
                "UPDATE local_worklogs
                 SET duration_secs = ?1, start_utc = ?2, iana_zone = ?3, description = ?4, revision = ?5
                 WHERE local_id = ?6 AND profile_id = ?7 AND revision = ?8",
                params![
                    i64::from(validated.duration_secs),
                    validated.start_utc,
                    validated.iana_zone,
                    validated.description,
                    new_rev,
                    local_id,
                    profile_id,
                    expected_revision,
                ],
            )
            .map_err(|err| format!("Failed to update revised local draft: {err}"))?;
        if changed == 0 {
            return Err("STALE_REVISION: draft changed before conflict resolution.".to_owned());
        }

        let change_id: String = tx
            .query_row(
                "SELECT change_id FROM pending_changes WHERE local_id = ?1",
                params![local_id],
                |r| r.get(0),
            )
            .map_err(|err| {
                format!("Failed to locate pending change for conflict resolution: {err}")
            })?;
        tx.execute(
            "UPDATE pending_changes SET entry_revision = ?1, approval_hash = NULL, base_payload_json = ?2 WHERE change_id = ?3",
            params![new_rev, refreshed_base_payload_json, change_id],
        )
        .map_err(|err| format!("Failed to refresh accepted baseline: {err}"))?;
        tx.execute(
            "DELETE FROM conflicts WHERE change_id = ?1",
            params![change_id],
        )
        .map_err(|err| format!("Failed to clear resolved conflict row: {err}"))?;

        let (conn_id, target_key): (Option<String>, Option<String>) = tx
            .query_row(
                "SELECT connection_id, target_issue_key FROM local_worklogs WHERE local_id = ?1",
                params![local_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|err| format!("Failed to read revised draft destination: {err}"))?;

        tx.commit()
            .map_err(|err| format!("Failed to commit conflict resolution: {err}"))?;
        Ok(LocalWorklogRecord {
            local_id: local_id.to_owned(),
            profile_id: profile_id.to_owned(),
            project_id: None,
            task_id: None,
            connection_id: conn_id,
            target_issue_key: target_key,
            revision: new_rev,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        })
    }

    /// Reads `(change_kind, base_remote_worklog_id)` from `pending_changes` for a local draft (JWD-031).
    pub fn get_summary_pending_change_meta(
        &self,
        local_id: &str,
    ) -> Result<(String, Option<String>), String> {
        let conn = open_configured_connection(&self.db_path)?;
        let raw: Option<(String, Option<String>)> = conn
            .query_row(
                "SELECT change_kind, base_payload_json FROM pending_changes WHERE local_id = ?1",
                params![local_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|err| format!("Failed to read pending_changes metadata: {err}"))?;
        let Some((change_kind, base_json_opt)) = raw else {
            return Ok(("create".to_owned(), None));
        };
        let remote_id = match base_json_opt {
            Some(json_str) => {
                let parsed: serde_json::Value = serde_json::from_str(&json_str)
                    .map_err(|err| format!("Invalid base_payload_json: {err}"))?;
                parsed
                    .get("remoteWorklogId")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            }
            None => None,
        };
        Ok((change_kind, remote_id))
    }

    /// Reads one persisted note for a local project/task or connection-scoped external item (JWD-038).
    pub fn get_note(
        &self,
        profile_id: &str,
        scope_kind: &str,
        scope_id: &str,
        connection_id: Option<&str>,
    ) -> Result<Option<NoteRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        conn.query_row(
            "SELECT note_id, scope_kind, scope_id, connection_id, body, updated_at_utc
             FROM notes
             WHERE profile_id = ?1 AND scope_kind = ?2 AND scope_id = ?3
               AND COALESCE(connection_id, '') = COALESCE(?4, '')",
            params![profile_id, scope_kind, scope_id, connection_id],
            |r| {
                Ok(NoteRecord {
                    note_id: r.get(0)?,
                    scope_kind: r.get(1)?,
                    scope_id: r.get(2)?,
                    connection_id: r.get(3)?,
                    body: r.get(4)?,
                    updated_at_utc: r.get(5)?,
                })
            },
        )
        .optional()
        .map_err(|err| format!("Failed to read note: {err}"))
    }

    /// Upserts a validated note inside an IMMEDIATE transaction (JWD-038).
    pub fn upsert_note(
        &self,
        profile_id: &str,
        scope_kind: &str,
        scope_id: &str,
        connection_id: Option<&str>,
        body: &str,
        updated_at_utc: &str,
    ) -> Result<NoteRecord, String> {
        if !matches!(scope_kind, "local_project" | "local_task" | "external_item") {
            return Err("Invalid note scope kind.".to_owned());
        }
        if scope_kind == "external_item" && connection_id.map(str::trim).unwrap_or("").is_empty() {
            return Err("External item notes require an explicit connection ID.".to_owned());
        }
        let valid_body = worklog_core::notes::validate_note_body(body)?;
        let trimmed_scope_id = scope_id.trim();
        if trimmed_scope_id.is_empty() || trimmed_scope_id.len() > 128 {
            return Err("Invalid note scope identifier.".to_owned());
        }

        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start note save transaction: {err}"))?;

        let existing_id: Option<String> = tx
            .query_row(
                "SELECT note_id FROM notes
                 WHERE profile_id = ?1 AND scope_kind = ?2 AND scope_id = ?3
                   AND COALESCE(connection_id, '') = COALESCE(?4, '')",
                params![profile_id, scope_kind, trimmed_scope_id, connection_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|err| format!("Failed to query existing note: {err}"))?;

        let note_id = match existing_id {
            Some(id) => {
                tx.execute(
                    "UPDATE notes SET body = ?1, updated_at_utc = ?2 WHERE note_id = ?3",
                    params![valid_body, updated_at_utc, id],
                )
                .map_err(|err| format!("Failed to update note: {err}"))?;
                id
            }
            None => {
                let id = next_local_id("note");
                tx.execute(
                    "INSERT INTO notes (note_id, profile_id, scope_kind, scope_id, connection_id, body, updated_at_utc)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        id,
                        profile_id,
                        scope_kind,
                        trimmed_scope_id,
                        connection_id,
                        valid_body,
                        updated_at_utc
                    ],
                )
                .map_err(|err| format!("Failed to insert note: {err}"))?;
                id
            }
        };

        tx.commit()
            .map_err(|err| format!("Failed to commit note: {err}"))?;
        Ok(NoteRecord {
            note_id,
            scope_kind: scope_kind.to_owned(),
            scope_id: trimmed_scope_id.to_owned(),
            connection_id: connection_id.map(str::to_owned),
            body: valid_body,
            updated_at_utc: updated_at_utc.to_owned(),
        })
    }

    /// Lists all external-item notes strictly for one connection (JWD-039).
    pub fn list_connection_notes(
        &self,
        profile_id: &str,
        connection_id: &str,
    ) -> Result<Vec<NoteRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT note_id, scope_kind, scope_id, connection_id, body, updated_at_utc
                 FROM notes
                 WHERE profile_id = ?1 AND scope_kind = 'external_item' AND connection_id = ?2
                 ORDER BY scope_id ASC",
            )
            .map_err(|err| format!("Failed to prepare connection notes query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id, connection_id], |r| {
                Ok(NoteRecord {
                    note_id: r.get(0)?,
                    scope_kind: r.get(1)?,
                    scope_id: r.get(2)?,
                    connection_id: r.get(3)?,
                    body: r.get(4)?,
                    updated_at_utc: r.get(5)?,
                })
            })
            .map_err(|err| format!("Failed to list connection notes: {err}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|err| format!("Failed to read note row: {err}"))?);
        }
        Ok(out)
    }

    /// Lists reusable worklog templates for a profile (JWD-040).
    pub fn list_templates(&self, profile_id: &str) -> Result<Vec<WorklogTemplateRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT template_id, name, project_id, task_id, connection_id, target_issue_key, duration_input, description, updated_at_utc
                 FROM worklog_templates
                 WHERE profile_id = ?1
                 ORDER BY name ASC",
            )
            .map_err(|err| format!("Failed to prepare template list query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                Ok(WorklogTemplateRecord {
                    template_id: r.get(0)?,
                    name: r.get(1)?,
                    project_id: r.get(2)?,
                    task_id: r.get(3)?,
                    connection_id: r.get(4)?,
                    target_issue_key: r.get(5)?,
                    duration_input: r.get(6)?,
                    description: r.get(7)?,
                    updated_at_utc: r.get(8)?,
                })
            })
            .map_err(|err| format!("Failed to list templates: {err}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|err| format!("Failed to read template row: {err}"))?);
        }
        Ok(out)
    }

    /// Creates or updates a reusable worklog template using the shared duration validator (JWD-040).
    pub fn upsert_template(
        &self,
        input: UpsertTemplateInput<'_>,
    ) -> Result<WorklogTemplateRecord, String> {
        let valid_name = validate_bounded_label(input.name, "Template name")?;
        let _secs = worklog_core::time_input::parse_duration_input(input.duration_input)
            .map_err(|e| e.to_string())?;
        if input.description.len() > 4000 {
            return Err("Template description exceeds 4000 characters.".to_owned());
        }
        let valid_key = match input
            .target_issue_key
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(k) => Some(
                worklog_core::jira_policy::validate_jira_issue_key(k).map_err(|e| e.to_string())?,
            ),
            None => None,
        };
        let now_utc = worklog_core::summary::current_utc_iso();
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start template transaction: {err}"))?;

        let template_id = if let Some(tid) = input.template_id.filter(|s| !s.trim().is_empty()) {
            let changed = tx
                .execute(
                    "UPDATE worklog_templates
                     SET name = ?1, project_id = ?2, task_id = ?3, connection_id = ?4,
                         target_issue_key = ?5, duration_input = ?6, description = ?7, updated_at_utc = ?8
                     WHERE template_id = ?9 AND profile_id = ?10",
                    params![
                        valid_name,
                        input.project_id,
                        input.task_id,
                        input.connection_id,
                        valid_key,
                        input.duration_input.trim(),
                        input.description.trim(),
                        now_utc,
                        tid,
                        input.profile_id
                    ],
                )
                .map_err(|err| format!("Failed to update template: {err}"))?;
            if changed == 0 {
                return Err("Template not found for this profile.".to_owned());
            }
            tid.to_owned()
        } else {
            let tid = next_local_id("tpl");
            tx.execute(
                "INSERT INTO worklog_templates
                 (template_id, profile_id, name, project_id, task_id, connection_id, target_issue_key, duration_input, description, updated_at_utc)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    tid,
                    input.profile_id,
                    valid_name,
                    input.project_id,
                    input.task_id,
                    input.connection_id,
                    valid_key,
                    input.duration_input.trim(),
                    input.description.trim(),
                    now_utc
                ],
            )
            .map_err(|err| format!("Failed to insert template: {err}"))?;
            tid
        };

        tx.commit()
            .map_err(|err| format!("Failed to commit template: {err}"))?;
        Ok(WorklogTemplateRecord {
            template_id,
            name: valid_name,
            project_id: input.project_id.map(str::to_owned),
            task_id: input.task_id.map(str::to_owned),
            connection_id: input.connection_id.map(str::to_owned),
            target_issue_key: valid_key,
            duration_input: input.duration_input.trim().to_owned(),
            description: input.description.trim().to_owned(),
            updated_at_utc: now_utc,
        })
    }

    /// Deletes one reusable worklog template without touching worklogs or active timer (JWD-040).
    pub fn delete_template(&self, profile_id: &str, template_id: &str) -> Result<bool, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let deleted = conn
            .execute(
                "DELETE FROM worklog_templates WHERE template_id = ?1 AND profile_id = ?2",
                params![template_id, profile_id],
            )
            .map_err(|err| format!("Failed to delete template: {err}"))?;
        Ok(deleted > 0)
    }

    /// Records a bounded, deduplicated recent local task or external issue (JWD-041).
    pub fn record_recent_item(
        &self,
        profile_id: &str,
        scope_kind: &str,
        scope_id: &str,
        connection_id: Option<&str>,
        label: &str,
    ) -> Result<(), String> {
        if !matches!(scope_kind, "local_task" | "external_item") {
            return Err("Invalid recent item scope kind.".to_owned());
        }
        let now_utc = worklog_core::summary::current_utc_iso();
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start recents transaction: {err}"))?;
        tx.execute(
            "DELETE FROM recent_items
             WHERE profile_id = ?1 AND scope_kind = ?2 AND scope_id = ?3
               AND COALESCE(connection_id, '') = COALESCE(?4, '')",
            params![profile_id, scope_kind, scope_id, connection_id],
        )
        .map_err(|err| format!("Failed to deduplicate recent item: {err}"))?;
        let rid = next_local_id("rec");
        tx.execute(
            "INSERT INTO recent_items (recent_id, profile_id, scope_kind, scope_id, connection_id, label, last_used_at_utc)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![rid, profile_id, scope_kind, scope_id, connection_id, label, now_utc],
        )
        .map_err(|err| format!("Failed to insert recent item: {err}"))?;
        // Keep strictly the 12 most recent items per profile
        tx.execute(
            "DELETE FROM recent_items
             WHERE profile_id = ?1
               AND recent_id NOT IN (
                   SELECT recent_id FROM recent_items
                   WHERE profile_id = ?1
                   ORDER BY last_used_at_utc DESC, rowid DESC
                   LIMIT 12
               )",
            params![profile_id],
        )
        .map_err(|err| format!("Failed to bound recent items: {err}"))?;
        tx.commit()
            .map_err(|err| format!("Failed to commit recent item: {err}"))?;
        Ok(())
    }

    /// Lists up to 12 most recently used local tasks and external items (JWD-041).
    pub fn list_recent_items(&self, profile_id: &str) -> Result<Vec<RecentItemRecord>, String> {
        let conn = open_configured_connection(&self.db_path)?;
        let mut stmt = conn
            .prepare(
                "SELECT recent_id, scope_kind, scope_id, connection_id, label, last_used_at_utc
                 FROM recent_items
                 WHERE profile_id = ?1
                 ORDER BY last_used_at_utc DESC, rowid DESC
                 LIMIT 12",
            )
            .map_err(|err| format!("Failed to prepare recents query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |r| {
                Ok(RecentItemRecord {
                    recent_id: r.get(0)?,
                    scope_kind: r.get(1)?,
                    scope_id: r.get(2)?,
                    connection_id: r.get(3)?,
                    label: r.get(4)?,
                    last_used_at_utc: r.get(5)?,
                })
            })
            .map_err(|err| format!("Failed to list recent items: {err}"))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|err| format!("Failed to read recent item: {err}"))?);
        }
        Ok(out)
    }

    /// Records a detected preflight conflict in the `conflicts` table (JWD-067, JWD-153).
    /// `base_version` is the accepted baseline, `remote_version` what Jira returned ("" if gone).
    pub fn record_preflight_conflict(
        &self,
        change_id: &str,
        conflict_kind: &str,
        remote_payload_json: Option<&str>,
    ) -> Result<(), String> {
        let conn = open_configured_connection(&self.db_path)?;
        let conflict_id = next_local_id("cnf");
        let remote = remote_payload_json.unwrap_or("");
        let comparison = serde_json::json!({
            "kind": conflict_kind,
            "detectedAtUtc": now_utc_iso_secs(),
        })
        .to_string();
        let written = conn
            .execute(
                "INSERT OR REPLACE INTO conflicts
                 (conflict_id, change_id, base_version, remote_version, comparison_json)
                 SELECT ?1, change_id, COALESCE(base_payload_json, ''), ?3, ?4
                 FROM pending_changes WHERE change_id = ?2",
                params![conflict_id, change_id, remote, comparison],
            )
            .map_err(|err| format!("Failed to record preflight conflict: {err}"))?;
        if written == 0 {
            return Err(
                "Failed to record preflight conflict: pending change not found.".to_owned(),
            );
        }
        Ok(())
    }
}

/// Closes an unresolved split operation, leaving the original as a publishable update.
fn close_original_as_update(conn: &Connection, operation_id: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE pending_changes SET change_kind = 'update', approval_hash = NULL
         WHERE change_id = (SELECT change_id FROM publication_operations WHERE operation_id = ?1)",
        params![operation_id],
    )
    .map_err(|err| format!("Failed to keep the original as an update: {err}"))?;
    conn.execute(
        "UPDATE publication_operations SET state = 'rejected' WHERE operation_id = ?1",
        params![operation_id],
    )
    .map_err(|err| format!("Failed to close the split operation: {err}"))?;
    Ok(())
}

fn now_epoch_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn now_epoch_secs_unique(tx: &rusqlite::Connection, session_id: &str) -> Result<i64, String> {
    let mut candidate = now_epoch_secs();
    let max_existing: Option<String> = tx
        .query_row(
            "SELECT MAX(paused_at_utc) FROM timer_pauses WHERE session_id = ?1",
            params![session_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|err| format!("Failed to inspect timer_pauses keys: {err}"))?
        .flatten();
    if let Some(prev) = max_existing {
        let prev_secs = parse_epoch_utc(&prev);
        if candidate <= prev_secs {
            candidate = prev_secs.saturating_add(1);
        }
    }
    Ok(candidate)
}

fn parse_epoch_utc(raw: &str) -> i64 {
    raw.trim()
        .strip_prefix("epoch-utc-")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
}

fn now_utc_iso_secs() -> String {
    format!("epoch-utc-{}", now_epoch_secs())
}

fn open_configured_connection(db_path: &Path) -> Result<Connection, String> {
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create storage directory: {err}"))?;
    }
    let conn = Connection::open(db_path)
        .map_err(|err| format!("Failed to open SQLite database: {err}"))?;
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA busy_timeout = 5000;",
    )
    .map_err(|err| format!("Failed to configure SQLite pragmas: {err}"))?;
    Ok(conn)
}

/// Runs all pending migrations transactionally, creating a pre-migration safety copy if upgrading an existing DB.
pub fn initialize_with_migrations(
    db_path: &Path,
    migrations: &[MigrationDef],
) -> Result<usize, String> {
    let existed_before =
        db_path.is_file() && fs::metadata(db_path).map(|m| m.len() > 0).unwrap_or(false);
    let mut conn = open_configured_connection(db_path)?;

    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            checksum TEXT NOT NULL,
            applied_at_utc TEXT NOT NULL
        );",
    )
    .map_err(|err| format!("Failed to ensure schema_migrations table: {err}"))?;

    let current_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|err| format!("Failed to read schema version: {err}"))?;

    let pending: Vec<&MigrationDef> = migrations
        .iter()
        .filter(|m| m.version > current_version)
        .collect();

    if pending.is_empty() {
        return Ok(0);
    }

    let mut safety_backup: Option<PathBuf> = None;
    if existed_before && current_version > 0 {
        let target_ver = pending.last().map(|m| m.version).unwrap_or(current_version);
        let backup_name = format!(
            "{}.pre-migration-v{target_ver}.bak",
            db_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(DB_FILENAME)
        );
        let backup_path = db_path.with_file_name(backup_name);
        fs::copy(db_path, &backup_path).map_err(|err| {
            format!(
                "Failed to create pre-migration safety copy before upgrading schema: {err}. \
                 Recovery: free disk space or check folder permissions, then relaunch."
            )
        })?;
        safety_backup = Some(backup_path);
    }

    let mut applied = 0usize;
    for mig in pending {
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| {
                format!(
                    "Failed to start migration v{} transaction: {err}",
                    mig.version
                )
            })?;

        if let Err(err) = tx.execute_batch(mig.sql) {
            let _ = tx.rollback();
            let recovery = match &safety_backup {
                Some(path) => format!(
                    "Migration v{} failed and was rolled back ({err}). \
                     Previous database remains at v{current_version} and a pre-migration copy was preserved at {}. \
                     Recovery: close Worklog Studio, keep the preserved copy safe, and restore or inspect before retrying.",
                    mig.version,
                    path.display()
                ),
                None => format!(
                    "Migration v{} failed and was rolled back ({err}). \
                     Previous database remains intact at v{current_version}. \
                     Recovery: check storage permissions and disk space before retrying.",
                    mig.version
                ),
            };
            return Err(recovery);
        }

        if let Err(err) = tx.execute(
            "INSERT INTO schema_migrations (version, checksum, applied_at_utc) VALUES (?1, ?2, ?3)",
            params![mig.version, mig.checksum, now_utc_iso_secs()],
        ) {
            let _ = tx.rollback();
            return Err(format!(
                "Failed to record schema_migrations v{} ({err}); transaction rolled back. \
                 Recovery: verify storage write permissions and relaunch.",
                mig.version
            ));
        }

        tx.commit().map_err(|err| {
            format!(
                "Failed to commit migration v{} ({err}). \
                 Recovery: check disk health and restore from pre-migration backup if needed.",
                mig.version
            )
        })?;
        applied += 1;
    }

    Ok(applied)
}

fn inspect_diagnostics(conn: &Connection) -> Result<StorageDiagnosticsSnapshot, String> {
    let fk_flag: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .map_err(|err| format!("Failed to query PRAGMA foreign_keys: {err}"))?;
    let journal_mode: String = conn
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .map_err(|err| format!("Failed to query PRAGMA journal_mode: {err}"))?;
    let schema_version: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |row| row.get(0),
        )
        .map_err(|err| format!("Failed to query schema_version: {err}"))?;
    let migrations_applied: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
            row.get(0)
        })
        .map_err(|err| format!("Failed to count schema_migrations: {err}"))?;

    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .map_err(|err| format!("Failed to inspect sqlite_master: {err}"))?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|err| format!("Failed to read table names: {err}"))?;
    let mut tables = Vec::new();
    for item in rows {
        tables.push(item.map_err(|err| format!("Failed to decode table name: {err}"))?);
    }

    let has_forbidden = contains_forbidden_history_table(&tables);
    let initialized = schema_version >= CURRENT_SCHEMA_VERSION && fk_flag == 1 && !has_forbidden;

    Ok(StorageDiagnosticsSnapshot {
        initialized,
        schema_version,
        expected_schema_version: CURRENT_SCHEMA_VERSION,
        migrations_applied: usize::try_from(migrations_applied).unwrap_or(0),
        foreign_keys_enabled: fk_flag == 1,
        journal_mode: journal_mode.to_ascii_lowercase(),
        table_count: tables.len(),
        has_published_history_table: has_forbidden,
        recovery_guidance: if initialized {
            None
        } else {
            Some(
                "Database schema requires attention; inspect migrations or restore from backup."
                    .to_owned(),
            )
        },
    })
}

/// Persisted per-project, per-task, or connection-scoped external-item note (JWD-038).
#[derive(Debug, Clone)]
pub struct NoteRecord {
    pub note_id: String,
    pub scope_kind: String,
    pub scope_id: String,
    pub connection_id: Option<String>,
    pub body: String,
    pub updated_at_utc: String,
}

/// Persisted reusable worklog template (JWD-040).
#[derive(Debug, Clone)]
pub struct WorklogTemplateRecord {
    pub template_id: String,
    pub name: String,
    pub project_id: Option<String>,
    pub task_id: Option<String>,
    pub connection_id: Option<String>,
    pub target_issue_key: Option<String>,
    pub duration_input: String,
    pub description: String,
    pub updated_at_utc: String,
}

/// Input for creating or updating a worklog template (JWD-040).
pub struct UpsertTemplateInput<'a> {
    pub profile_id: &'a str,
    pub template_id: Option<&'a str>,
    pub name: &'a str,
    pub project_id: Option<&'a str>,
    pub task_id: Option<&'a str>,
    pub connection_id: Option<&'a str>,
    pub target_issue_key: Option<&'a str>,
    pub duration_input: &'a str,
    pub description: &'a str,
}

/// Bounded recent local task or external issue record (JWD-041).
#[derive(Debug, Clone)]
pub struct RecentItemRecord {
    pub recent_id: String,
    pub scope_kind: String,
    pub scope_id: String,
    pub connection_id: Option<String>,
    pub label: String,
    pub last_used_at_utc: String,
}

#[cfg(test)]
mod tests {
    use super::{initialize_with_migrations, open_configured_connection, AppStorage};
    use rusqlite::params;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};
    use worklog_core::storage::{
        MigrationDef, CANONICAL_MIGRATIONS, CURRENT_SCHEMA_VERSION, EXPECTED_V1_TABLES,
    };

    fn unique_temp_db(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "worklog-studio-jwd007-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        dir.join("worklog-studio.sqlite3")
    }

    #[test]
    fn an_existing_v4_database_upgrades_and_keeps_its_rows() {
        let db_path = unique_temp_db("upgrade-v5");
        assert_eq!(
            super::initialize_with_migrations(&db_path, &CANONICAL_MIGRATIONS[..4]),
            Ok(4)
        );
        let seeded = super::open_configured_connection(&db_path).and_then(|conn| {
            conn.execute_batch(
                "INSERT INTO local_profile (profile_id, display_name, lock_enabled, created_at_utc)
                 VALUES ('p1', 'Synthetic', 0, '2026-11-03T09:00:00Z');",
            )
            .map_err(|err| err.to_string())
        });
        assert_eq!(seeded, Ok(()));
        let upgraded = AppStorage::initialize(db_path);
        assert!(upgraded.is_ok());
        if let Ok((storage, diag)) = upgraded {
            assert_eq!(diag.schema_version, CURRENT_SCHEMA_VERSION);
            assert!(storage
                .get_active_profile()
                .is_ok_and(|p| p.is_some_and(|p| p.profile_id == "p1")));
            assert!(storage
                .record_operation_step("missing", 1, "create_second_part", None, "sending")
                .is_err_and(|e| e.contains("FOREIGN KEY")));
        }
    }

    #[test]
    fn database_initializes_once_and_survives_restart() {
        let db_path = unique_temp_db("init-restart");
        let first = AppStorage::initialize(db_path.clone());
        assert!(first.is_ok());
        if let Ok((_storage, diag)) = first {
            assert!(diag.initialized);
            assert_eq!(diag.schema_version, CURRENT_SCHEMA_VERSION);
            assert_eq!(diag.migrations_applied, CANONICAL_MIGRATIONS.len());
            assert!(diag.foreign_keys_enabled);
            assert_eq!(diag.journal_mode, "wal");
            assert_eq!(diag.table_count, EXPECTED_V1_TABLES.len() + 3);
            assert!(!diag.has_published_history_table);
            assert!(diag.recovery_guidance.is_none());
        }

        // Simulate restart: reopen existing DB; migration count stays unchanged and data survives.
        let second = AppStorage::initialize(db_path.clone());
        assert!(second.is_ok());
        if let Ok((_storage, diag)) = second {
            assert!(diag.initialized);
            assert_eq!(diag.schema_version, CURRENT_SCHEMA_VERSION);
            assert_eq!(diag.migrations_applied, CANONICAL_MIGRATIONS.len());
        }

        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn failed_migration_preserves_previous_database_and_reports_recovery() {
        let db_path = unique_temp_db("failed-mig");
        assert!(initialize_with_migrations(&db_path, CANONICAL_MIGRATIONS).is_ok());

        // Insert a profile row at v1 to prove prior data survives a failed later migration.
        if let Ok(conn) = open_configured_connection(&db_path) {
            assert!(conn
                .execute(
                    "INSERT INTO local_profile (profile_id, display_name, lock_enabled, created_at_utc) VALUES (?1, ?2, 0, ?3)",
                    params!["prof-1", "Local Owner", "2026-12-26T00:00:00Z"],
                )
                .is_ok());
        }

        let failing_migrations = [
            CANONICAL_MIGRATIONS[0],
            CANONICAL_MIGRATIONS[1],
            CANONICAL_MIGRATIONS[2],
            CANONICAL_MIGRATIONS[3],
            CANONICAL_MIGRATIONS[4],
            MigrationDef {
                version: 6,
                checksum: "v6-injected-failure",
                sql: "CREATE TABLE partial_should_rollback (id TEXT PRIMARY KEY); INVALID SQL SYNTAX HERE;",
            },
        ];

        let err = initialize_with_migrations(&db_path, &failing_migrations);
        assert!(err.is_err());
        if let Err(msg) = err {
            assert!(msg.contains("rolled back"));
            assert!(msg.contains("Recovery:"));
            assert!(msg.contains("pre-migration-v6.bak"));
        }

        // Verify previous DB remained at v5 with profile intact and safety backup created.
        let backup = db_path.with_file_name("worklog-studio.sqlite3.pre-migration-v6.bak");
        assert!(backup.is_file());
        if let Ok(conn) = open_configured_connection(&db_path) {
            let ver: Result<i64, _> =
                conn.query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                    r.get(0)
                });
            assert_eq!(ver, Ok(CURRENT_SCHEMA_VERSION));
            let name: Result<String, _> = conn.query_row(
                "SELECT display_name FROM local_profile WHERE profile_id = 'prof-1'",
                [],
                |r| r.get(0),
            );
            assert_eq!(name, Ok("Local Owner".to_owned()));
        }

        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn schema_enforces_atomic_claims_uniqueness_and_receipt_survival() {
        let db_path = unique_temp_db("constraints");
        assert!(initialize_with_migrations(&db_path, CANONICAL_MIGRATIONS).is_ok());
        let conn_res = open_configured_connection(&db_path);
        assert!(conn_res.is_ok());
        if let Ok(conn) = conn_res {
            assert!(conn
                .execute(
                    "INSERT INTO local_profile VALUES ('p1', 'Owner', 0, '2026-12-26T00:00:00Z')",
                    [],
                )
                .is_ok());
            assert!(conn
                .execute(
                    "INSERT INTO connections VALUES ('c1', 'p1', 'jira', 'res-1', 'user-1', 'Work', 'cred-1', 1)",
                    [],
                )
                .is_ok());
            // Duplicate (provider_kind, resource_id, verified_user_id) must fail.
            assert!(conn
                .execute(
                    "INSERT INTO connections VALUES ('c2', 'p1', 'jira', 'res-1', 'user-1', 'Dup', 'cred-2', 1)",
                    [],
                )
                .is_err());

            // duration_secs <= 0 must fail CHECK constraint.
            assert!(conn
                .execute(
                    "INSERT INTO local_worklogs VALUES ('w-bad', 'p1', NULL, NULL, 'c1', 1, 0, '2026-12-26T09:00:00Z', 'UTC', 'bad', NULL)",
                    [],
                )
                .is_err());

            // Valid draft + pending_change + active publication claim.
            assert!(conn
                .execute(
                    "INSERT INTO local_worklogs VALUES ('w1', 'p1', NULL, NULL, 'c1', 1, 1800, '2026-12-26T09:00:00Z', 'UTC', 'draft', 'WLS-1')",
                    [],
                )
                .is_ok());
            assert!(conn
                .execute(
                    "INSERT INTO pending_changes VALUES ('ch1', 'w1', 1, 'create', NULL, 'hash1', NULL)",
                    [],
                )
                .is_ok());
            assert!(conn
                .execute(
                    "INSERT INTO publication_operations VALUES ('op1', 'ch1', 'att1', 1, 'sending', '2026-12-26T09:01:00Z')",
                    [],
                )
                .is_ok());
            // Second concurrent active claim for same (change_id, bound_revision) must fail partial unique index!
            assert!(conn
                .execute(
                    "INSERT INTO publication_operations VALUES ('op2', 'ch1', 'att2', 1, 'prepared', '2026-12-26T09:01:01Z')",
                    [],
                )
                .is_err());

            // Confirmed receipt + external_association survive deleting local_worklogs (no dangling FK!).
            assert!(conn
                .execute(
                    "INSERT INTO publication_receipts VALUES ('op1', 'w1', 'c1', 'remote-99', 'confirmed_create', '2026-12-26T09:02:00Z')",
                    [],
                )
                .is_ok());
            assert!(conn
                .execute(
                    "INSERT INTO external_associations VALUES ('c1', 'remote-99', NULL, NULL)",
                    [],
                )
                .is_ok());
            assert!(conn
                .execute("DELETE FROM local_worklogs WHERE local_id = 'w1'", [])
                .is_ok());

            let receipt_count: Result<i64, _> = conn.query_row(
                "SELECT COUNT(*) FROM publication_receipts WHERE original_local_id = 'w1'",
                [],
                |r| r.get(0),
            );
            assert_eq!(receipt_count, Ok(1));
        }

        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn local_profile_creates_reopens_and_blocks_duplicate_without_reset() {
        let db_path = unique_temp_db("profile-jwd060");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            assert_eq!(storage.get_active_profile(), Ok(None));
            assert!(storage.create_profile("   ").is_err());

            let created = storage.create_profile("  Rusiru Offline  ");
            assert!(created.is_ok());
            if let Ok(profile) = created {
                assert_eq!(profile.display_name, "Rusiru Offline");
                assert!(!profile.lock_enabled);
                // Second profile creation must fail without resetting the first
                assert!(storage.create_profile("Second Profile").is_err());

                // Simulate restart: reopen DB and verify profile survives intact
                let reopened = AppStorage::initialize(db_path.clone());
                assert!(reopened.is_ok());
                if let Ok((storage2, _)) = reopened {
                    assert_eq!(storage2.get_active_profile(), Ok(Some(profile)));
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn projects_and_tasks_crud_archive_and_hierarchy_validation() {
        let db_path = unique_temp_db("proj-task-jwd062");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            if let Ok(profile) = storage.create_profile("Local Dev") {
                let proj_res = storage.create_project(&profile.profile_id, "Core App");
                assert!(proj_res.is_ok());
                if let Ok(proj) = proj_res {
                    // Invalid parent project rejected
                    assert!(storage
                        .create_task(&profile.profile_id, "missing-proj", "Orphan")
                        .is_err());

                    let task_res =
                        storage.create_task(&profile.profile_id, &proj.project_id, "Initial Task");
                    assert!(task_res.is_ok());
                    if let Ok(task) = task_res {
                        let renamed_p = storage.rename_project(
                            &profile.profile_id,
                            &proj.project_id,
                            "Core Desktop",
                        );
                        assert!(matches!(renamed_p, Ok(ref p) if p.name == "Core Desktop"));

                        let renamed_t =
                            storage.rename_task(&profile.profile_id, &task.task_id, "Refined Task");
                        assert!(matches!(renamed_t, Ok(ref t) if t.title == "Refined Task"));

                        // Archive task & project: active list hides them, include_archived retains them
                        assert!(storage
                            .set_task_archived(&profile.profile_id, &task.task_id, true)
                            .is_ok());
                        assert!(storage
                            .set_project_archived(&profile.profile_id, &proj.project_id, true)
                            .is_ok());

                        assert_eq!(
                            storage
                                .list_projects(&profile.profile_id, false)
                                .map(|v| v.len()),
                            Ok(0)
                        );
                        assert_eq!(
                            storage
                                .list_projects(&profile.profile_id, true)
                                .map(|v| v.len()),
                            Ok(1)
                        );
                        assert_eq!(
                            storage
                                .list_tasks(&profile.profile_id, &proj.project_id, true)
                                .map(|v| v.len()),
                            Ok(1)
                        );
                    }
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn worklog_drafts_save_edit_reject_stale_revision_and_survive_archive_and_restart() {
        let db_path = unique_temp_db("worklogs-jwd063");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            if let Ok(profile) = storage.create_profile("Draft Author") {
                // 1. Unassigned draft succeeds offline
                let unassigned = storage.create_worklog(
                    &profile.profile_id,
                    None,
                    None,
                    "45m",
                    "2026-12-26T09:00",
                    "UTC",
                    "Unassigned offline entry",
                );
                assert!(unassigned.is_ok());
                if let Ok(ref entry) = unassigned {
                    assert_eq!(entry.revision, 1);
                    assert_eq!(entry.duration_secs, 2700);
                    assert_eq!(entry.draft_state, "local_only");
                }

                // 2. Project + task draft succeeds, task without project fails
                if let Ok(proj) = storage.create_project(&profile.profile_id, "Alpha") {
                    if let Ok(task) =
                        storage.create_task(&profile.profile_id, &proj.project_id, "Spec")
                    {
                        assert!(storage
                            .create_worklog(
                                &profile.profile_id,
                                None,
                                Some(&task.task_id),
                                "30m",
                                "2026-12-26T10:00",
                                "UTC",
                                "Missing project"
                            )
                            .is_err());

                        let assigned = storage.create_worklog(
                            &profile.profile_id,
                            Some(&proj.project_id),
                            Some(&task.task_id),
                            "1h 30m",
                            "2026-12-26T10:30",
                            "Asia/Colombo",
                            "Assigned offline draft",
                        );
                        assert!(assigned.is_ok());
                        if let Ok(entry) = assigned {
                            // Edit with valid revision bumps to rev 2
                            let updated = storage.update_worklog(
                                &profile.profile_id,
                                &entry.local_id,
                                1,
                                Some(&proj.project_id),
                                Some(&task.task_id),
                                "2h",
                                "2026-12-26T10:30",
                                "Asia/Colombo",
                                "Updated offline draft",
                            );
                            assert!(
                                matches!(updated, Ok(ref u) if u.revision == 2 && u.duration_secs == 7200)
                            );

                            // Stale revision 1 is rejected
                            let stale = storage.update_worklog(
                                &profile.profile_id,
                                &entry.local_id,
                                1,
                                Some(&proj.project_id),
                                Some(&task.task_id),
                                "1h",
                                "2026-12-26T10:30",
                                "Asia/Colombo",
                                "Stale edit",
                            );
                            assert!(stale.is_err());
                        }

                        // Archiving task and project preserves saved worklogs across restart!
                        assert!(storage
                            .set_task_archived(&profile.profile_id, &task.task_id, true)
                            .is_ok());
                        assert!(storage
                            .set_project_archived(&profile.profile_id, &proj.project_id, true)
                            .is_ok());
                    }
                }

                // Reopen DB (restart) and verify both drafts survived
                if let Ok((storage2, _)) = AppStorage::initialize(db_path.clone()) {
                    let listed = storage2.list_worklogs(&profile.profile_id);
                    assert_eq!(listed.map(|v| v.len()), Ok(2));
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn abuse_sql_injection_and_stale_revision_leave_durable_state_safe() {
        let db_path = unique_temp_db("abuse-jwd121");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            let sqli = "'; DROP TABLE local_profile; --";
            let prof_res = storage.create_profile(sqli);
            assert!(prof_res.is_ok());
            if let Ok(profile) = prof_res {
                assert_eq!(profile.display_name, sqli);
                let proj_res = storage.create_project(&profile.profile_id, "Proj ' OR 1=1 --");
                assert!(proj_res.is_ok());
                if let Ok(proj) = proj_res {
                    let wl_res = storage.create_worklog(
                        &profile.profile_id,
                        Some(&proj.project_id),
                        None,
                        "30m",
                        "2026-12-26T09:00",
                        "UTC",
                        sqli,
                    );
                    assert!(wl_res.is_ok());
                    if let Ok(wl) = wl_res {
                        // Hostile stale revision update rejected; original row untouched
                        assert!(storage
                            .update_worklog(
                                &profile.profile_id,
                                &wl.local_id,
                                999,
                                Some(&proj.project_id),
                                None,
                                "8h",
                                "2026-12-26T09:00",
                                "UTC",
                                "tampered"
                            )
                            .is_err());
                        // Cross-profile/nonexistent project hierarchy rejected
                        assert!(storage
                            .create_task("other-profile", &proj.project_id, "Hijack")
                            .is_err());
                    }
                }
                // All 17 tables and zero published-history invariant remain intact!
                let diag = storage.diagnostics();
                assert!(matches!(
                    diag,
                    Ok(ref d) if d.initialized && d.table_count == EXPECTED_V1_TABLES.len() + 3 && !d.has_published_history_table
                ));
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn multiple_jira_connections_persist_and_deduplicate_same_identity() {
        let db_path = unique_temp_db("conns-jwd009");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            if let Ok(profile) = storage.create_profile("Multi Jira Owner") {
                let first = storage.upsert_verified_connection(
                    &profile.profile_id,
                    "jira_cloud",
                    "https://site-a.atlassian.net",
                    "acct-a",
                    "Site A",
                    "cred-a",
                );
                assert!(matches!(first, Ok((ref c, false)) if c.generation == 1));

                let second = storage.upsert_verified_connection(
                    &profile.profile_id,
                    "jira_cloud",
                    "https://site-b.atlassian.net",
                    "acct-b",
                    "Site B",
                    "cred-b",
                );
                assert!(matches!(second, Ok((ref c, false)) if c.generation == 1));

                // Duplicate (provider, resource, verified_user_id) updates explicitly & bumps generation
                let dup = storage.upsert_verified_connection(
                    &profile.profile_id,
                    "jira_cloud",
                    "https://site-a.atlassian.net",
                    "acct-a",
                    "Site A Refreshed",
                    "cred-a-2",
                );
                assert!(
                    matches!(dup, Ok((ref c, true)) if c.generation == 2 && c.safe_name == "Site A Refreshed")
                );

                // Restart persistence retains exactly 2 distinct connections
                if let Ok((storage2, _)) = AppStorage::initialize(db_path.clone()) {
                    let listed = storage2.list_connections(&profile.profile_id);
                    assert_eq!(listed.map(|v| v.len()), Ok(2));
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn publication_claim_cleanup_needs_checking_and_reconciliation_enforced() {
        let db_path = unique_temp_db("pub-jwd013-091");
        let init = AppStorage::initialize(db_path.clone());
        assert!(init.is_ok());
        if let Ok((storage, _)) = init {
            if let Ok(profile) = storage.create_profile("Pub Owner") {
                if let Ok((conn, _)) = storage.upsert_verified_connection(
                    &profile.profile_id,
                    "jira_cloud",
                    "https://acme.atlassian.net",
                    "acct-1",
                    "Acme",
                    "cred-1",
                ) {
                    if let Ok(draft) = storage.create_worklog(
                        &profile.profile_id,
                        None,
                        None,
                        "1h",
                        "2026-12-26T09:00",
                        "UTC",
                        "Ready to publish",
                    ) {
                        assert!(storage
                            .bind_draft_destination(
                                &profile.profile_id,
                                &draft.local_id,
                                1,
                                Some("forged-conn"),
                                Some("WLS-10")
                            )
                            .is_err());

                        let bound = storage.bind_draft_destination(
                            &profile.profile_id,
                            &draft.local_id,
                            1,
                            Some(&conn.connection_id),
                            Some("WLS-10"),
                        );
                        assert!(matches!(
                            bound,
                            Ok(ref b) if b.revision == 2 && b.target_issue_key.as_deref() == Some("WLS-10")
                        ));

                        if let Ok(b) = bound {
                            let hash = super::compute_approval_hash(
                                &b.local_id,
                                b.revision,
                                &conn.connection_id,
                                "WLS-10",
                                &b.start_utc,
                                b.duration_secs,
                                &b.description,
                            );
                            assert!(storage
                                .claim_publication_operation(
                                    &profile.profile_id,
                                    &b.local_id,
                                    b.revision,
                                    &conn.connection_id,
                                    "WLS-10",
                                    "wrong-hash"
                                )
                                .is_err());

                            let claim1 = storage.claim_publication_operation(
                                &profile.profile_id,
                                &b.local_id,
                                b.revision,
                                &conn.connection_id,
                                "WLS-10",
                                &hash,
                            );
                            assert!(claim1.is_ok());
                            assert!(storage
                                .claim_publication_operation(
                                    &profile.profile_id,
                                    &b.local_id,
                                    b.revision,
                                    &conn.connection_id,
                                    "WLS-10",
                                    &hash,
                                )
                                .is_err());

                            if let Ok((op_id, _, _)) = claim1 {
                                assert_eq!(storage.reconcile_in_flight_on_startup(), Ok(1));
                                assert!(storage
                                    .bind_draft_destination(
                                        &profile.profile_id,
                                        &b.local_id,
                                        b.revision,
                                        None,
                                        None
                                    )
                                    .is_err());
                                assert!(storage
                                    .claim_publication_operation(
                                        &profile.profile_id,
                                        &b.local_id,
                                        b.revision,
                                        &conn.connection_id,
                                        "WLS-10",
                                        &hash,
                                    )
                                    .is_err());

                                let rec = storage.commit_confirmed_publication(
                                    &profile.profile_id,
                                    &op_id,
                                    "remote-wl-777",
                                );
                                assert!(
                                    matches!(rec, Ok(ref r) if r.remote_worklog_id == "remote-wl-777")
                                );
                                assert_eq!(
                                    storage.list_worklogs(&profile.profile_id).map(|v| v.len()),
                                    Ok(0)
                                );
                                assert_eq!(
                                    storage.list_receipts(&profile.profile_id).map(|v| v.len()),
                                    Ok(1)
                                );
                            }
                        }
                    }
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn persistent_timer_idempotent_pause_review_commit_switch_and_discard() {
        let db_path = unique_temp_db("timer-jwd016-017");
        assert!(AppStorage::initialize(db_path.clone()).is_ok());
        if let Ok((storage, _)) = AppStorage::initialize(db_path.clone()) {
            if let Ok(profile) = storage.create_profile("Timer Owner") {
                let started =
                    storage.start_timer(&profile.profile_id, None, None, None, None, "Deep work");
                assert!(started.is_ok());
                // Second concurrent timer MUST fail (UNIQUE(profile_id))
                assert!(storage
                    .start_timer(&profile.profile_id, None, None, None, None, "Second")
                    .is_err());

                // Idempotent pause
                let p1 = storage.pause_timer(&profile.profile_id);
                let p2 = storage.pause_timer(&profile.profile_id);
                assert!(
                    matches!((&p1, &p2), (Ok(a), Ok(b)) if a.revision == b.revision && a.pauses.len() == 1)
                );

                // Idempotent resume
                let r1 = storage.resume_timer(&profile.profile_id);
                let r2 = storage.resume_timer(&profile.profile_id);
                assert!(matches!((&r1, &r2), (Ok(a), Ok(b)) if a.revision == b.revision));

                // Review does not finalize; cancel review preserves session
                let rev = storage.open_timer_review(&profile.profile_id);
                assert!(matches!(rev, Ok(ref t) if t.state == super::TimerState::Review));
                let cancelled = storage.cancel_timer_review(&profile.profile_id, false);
                assert!(matches!(cancelled, Ok(ref t) if t.state == super::TimerState::Paused));

                // Failed local save (invalid duration) preserves active timer untouched
                if let Ok(t) = storage.open_timer_review(&profile.profile_id) {
                    assert!(storage
                        .commit_timer_to_local_draft(
                            &profile.profile_id,
                            t.revision,
                            None,
                            None,
                            None,
                            None,
                            "0m",
                            "2026-12-26T09:00",
                            "UTC",
                            "Should fail",
                            None,
                        )
                        .is_err());
                    assert!(matches!(
                        storage.get_active_timer(&profile.profile_id),
                        Ok(Some(ref still)) if still.session_id == t.session_id
                    ));

                    // Successful local save + atomic switch to next timer
                    let committed = storage.commit_timer_to_local_draft(
                        &profile.profile_id,
                        t.revision,
                        None,
                        None,
                        None,
                        None,
                        "25m",
                        "2026-12-26T09:00",
                        "UTC",
                        "Saved from timer",
                        Some(super::NextTimerTarget {
                            project_id: None,
                            task_id: None,
                            connection_id: None,
                            target_issue_key: None,
                            description: "Switched next task".to_owned(),
                        }),
                    );
                    assert!(matches!(
                        committed,
                        Ok((ref wl, Some(ref next))) if wl.duration_secs == 1500 && next.description == "Switched next task"
                    ));

                    // Stale discard rejected; exact revision discard removes timer with zero extra worklog
                    if let Ok((_, Some(next))) = committed {
                        assert!(storage
                            .discard_timer(&profile.profile_id, next.revision + 9)
                            .is_err());
                        assert!(storage
                            .discard_timer(&profile.profile_id, next.revision)
                            .is_ok());
                        assert_eq!(storage.get_active_timer(&profile.profile_id), Ok(None));
                        assert_eq!(
                            storage.list_worklogs(&profile.profile_id).map(|v| v.len()),
                            Ok(1)
                        );
                    }
                }
            }
        }
        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }
}
