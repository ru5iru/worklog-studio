//! Native SQLite initialization, transactional migrations, failure preservation, and diagnostics (JWD-007).
//!
//! Uses bundled SQLite (`rusqlite = "=0.44.0"`) with `PRAGMA foreign_keys = ON` and WAL mode.
//! Never leaks business data into frontend diagnostics.

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use worklog_core::storage::{
    contains_forbidden_history_table, MigrationDef, StorageDiagnosticsSnapshot,
    CANONICAL_MIGRATIONS, CURRENT_SCHEMA_VERSION,
};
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
                "SELECT local_id, profile_id, project_id, task_id, connection_id,
                        revision, duration_secs, start_utc, iana_zone, description
                 FROM local_worklogs
                 WHERE profile_id = ?1
                 ORDER BY start_utc DESC, local_id DESC",
            )
            .map_err(|err| format!("Failed to prepare worklogs query: {err}"))?;
        let rows = stmt
            .query_map(params![profile_id], |row| {
                let dur_i64: i64 = row.get(6)?;
                Ok(LocalWorklogRecord {
                    local_id: row.get(0)?,
                    profile_id: row.get(1)?,
                    project_id: row.get(2)?,
                    task_id: row.get(3)?,
                    connection_id: row.get(4)?,
                    revision: row.get(5)?,
                    duration_secs: u32::try_from(dur_i64).unwrap_or(0),
                    start_utc: row.get(7)?,
                    iana_zone: row.get(8)?,
                    description: row.get(9)?,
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

    /// Creates a provider-independent local worklog draft offline using shared `JWD-012` validation (JWD-063).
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
        let validated =
            validate_worklog_draft_input(duration_input, start_local_iso, iana_zone, description)?;
        let mut conn = open_configured_connection(&self.db_path)?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|err| format!("Failed to start worklog transaction: {err}"))?;

        Self::validate_worklog_hierarchy(&tx, profile_id, project_id, task_id)?;

        let record = LocalWorklogRecord {
            local_id: next_local_id("wlg"),
            profile_id: profile_id.to_owned(),
            project_id: project_id.map(str::to_owned),
            task_id: task_id.map(str::to_owned),
            connection_id: None,
            revision: 1,
            duration_secs: validated.duration_secs,
            start_utc: validated.start_utc,
            iana_zone: validated.iana_zone,
            description: validated.description,
            draft_state: "local_only",
        };

        tx.execute(
            "INSERT INTO local_worklogs
             (local_id, profile_id, project_id, task_id, connection_id, revision, duration_secs, start_utc, iana_zone, description)
             VALUES (?1, ?2, ?3, ?4, NULL, 1, ?5, ?6, ?7, ?8)",
            params![
                record.local_id,
                record.profile_id,
                record.project_id,
                record.task_id,
                i64::from(record.duration_secs),
                record.start_utc,
                record.iana_zone,
                record.description,
            ],
        )
        .map_err(|err| format!("Failed to save local worklog draft: {err}"))?;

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

        tx.commit()
            .map_err(|err| format!("Failed to commit local worklog update: {err}"))?;

        Ok(LocalWorklogRecord {
            local_id: local_id.to_owned(),
            profile_id: profile_id.to_owned(),
            project_id: project_id.map(str::to_owned),
            task_id: task_id.map(str::to_owned),
            connection_id: None,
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
}

fn now_utc_iso_secs() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("epoch-utc-{secs}")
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
    fn database_initializes_once_and_survives_restart() {
        let db_path = unique_temp_db("init-restart");
        let first = AppStorage::initialize(db_path.clone());
        assert!(first.is_ok());
        if let Ok((_storage, diag)) = first {
            assert!(diag.initialized);
            assert_eq!(diag.schema_version, CURRENT_SCHEMA_VERSION);
            assert_eq!(diag.migrations_applied, 1);
            assert!(diag.foreign_keys_enabled);
            assert_eq!(diag.journal_mode, "wal");
            assert_eq!(diag.table_count, EXPECTED_V1_TABLES.len());
            assert!(!diag.has_published_history_table);
            assert!(diag.recovery_guidance.is_none());
        }

        // Simulate restart: reopen existing DB; migration count stays 1 and data survives.
        let second = AppStorage::initialize(db_path.clone());
        assert!(second.is_ok());
        if let Ok((_storage, diag)) = second {
            assert!(diag.initialized);
            assert_eq!(diag.schema_version, CURRENT_SCHEMA_VERSION);
            assert_eq!(diag.migrations_applied, 1);
        }

        if let Some(dir) = db_path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn failed_migration_preserves_previous_database_and_reports_recovery() {
        let db_path = unique_temp_db("failed-mig");
        assert!(initialize_with_migrations(&db_path, CANONICAL_MIGRATIONS).is_ok());

        // Insert a profile row at v1 to prove prior data survives a failed v2 migration.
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
            MigrationDef {
                version: 2,
                checksum: "v2-injected-failure",
                sql: "CREATE TABLE partial_should_rollback (id TEXT PRIMARY KEY); INVALID SQL SYNTAX HERE;",
            },
        ];

        let err = initialize_with_migrations(&db_path, &failing_migrations);
        assert!(err.is_err());
        if let Err(msg) = err {
            assert!(msg.contains("rolled back"));
            assert!(msg.contains("Recovery:"));
            assert!(msg.contains("pre-migration-v2.bak"));
        }

        // Verify previous DB remained at v1 with profile intact and safety backup created.
        let backup = db_path.with_file_name("worklog-studio.sqlite3.pre-migration-v2.bak");
        assert!(backup.is_file());
        if let Ok(conn) = open_configured_connection(&db_path) {
            let ver: Result<i64, _> =
                conn.query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                    r.get(0)
                });
            assert_eq!(ver, Ok(1));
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
                    "INSERT INTO local_worklogs VALUES ('w-bad', 'p1', NULL, NULL, 'c1', 1, 0, '2026-12-26T09:00:00Z', 'UTC', 'bad')",
                    [],
                )
                .is_err());

            // Valid draft + pending_change + active publication claim.
            assert!(conn
                .execute(
                    "INSERT INTO local_worklogs VALUES ('w1', 'p1', NULL, NULL, 'c1', 1, 1800, '2026-12-26T09:00:00Z', 'UTC', 'draft')",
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
                    Ok(ref d) if d.initialized && d.table_count == EXPECTED_V1_TABLES.len() && !d.has_published_history_table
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
}
