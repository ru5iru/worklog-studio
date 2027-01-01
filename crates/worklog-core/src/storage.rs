//! Portable SQLite schema definitions, migration metadata, and diagnostics contract (JWD-007).
//!
//! Reconciled with `docs/DATA_MODEL.md` and `docs/diagrams/g07-physical-erd-*.mmd`.
//! Zero published-history tables; remote worklog history stays in session RAM only.

/// Current canonical SQLite schema version.
pub const CURRENT_SCHEMA_VERSION: i64 = 5;

/// Forbidden table names that must never exist in SQLite (published history stays in RAM).
pub const FORBIDDEN_HISTORY_TABLES: &[&str] = &[
    "published_worklogs",
    "worklog_history",
    "remote_worklog_cache",
    "remote_worklogs",
    "imported_worklogs",
];

/// Expected canonical durable tables initialized by schema v1.
pub const EXPECTED_V1_TABLES: &[&str] = &[
    "schema_migrations",
    "local_profile",
    "local_projects",
    "local_tasks",
    "connections",
    "preferences",
    "active_timer",
    "timer_pauses",
    "timer_sleep_gaps",
    "backup_catalog",
    "local_worklogs",
    "pending_changes",
    "publication_operations",
    "publication_operation_steps",
    "conflicts",
    "publication_receipts",
    "external_associations",
];

/// Definition of one immutable, transactional schema migration.
#[derive(Debug, Clone, Copy)]
pub struct MigrationDef {
    pub version: i64,
    pub checksum: &'static str,
    pub sql: &'static str,
}

/// Complete v1 DDL reconciled with G07 physical ERD and FR-019/020/021/024/027/037/042.
pub const SCHEMA_V1_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY NOT NULL,
    checksum TEXT NOT NULL,
    applied_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS local_profile (
    profile_id TEXT PRIMARY KEY NOT NULL,
    display_name TEXT NOT NULL,
    lock_enabled INTEGER NOT NULL DEFAULT 0 CHECK(lock_enabled IN (0, 1)),
    created_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS local_projects (
    project_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE RESTRICT,
    name TEXT NOT NULL,
    archived INTEGER NOT NULL DEFAULT 0 CHECK(archived IN (0, 1))
);

CREATE TABLE IF NOT EXISTS local_tasks (
    task_id TEXT PRIMARY KEY NOT NULL,
    project_id TEXT NOT NULL REFERENCES local_projects(project_id) ON DELETE RESTRICT,
    title TEXT NOT NULL,
    archived INTEGER NOT NULL DEFAULT 0 CHECK(archived IN (0, 1))
);

CREATE TABLE IF NOT EXISTS connections (
    connection_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE RESTRICT,
    provider_kind TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    verified_user_id TEXT NOT NULL,
    safe_name TEXT NOT NULL DEFAULT '',
    credential_ref TEXT NOT NULL,
    generation INTEGER NOT NULL DEFAULT 1 CHECK(generation >= 1),
    UNIQUE(provider_kind, resource_id, verified_user_id)
);

CREATE TABLE IF NOT EXISTS preferences (
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    connection_id TEXT NOT NULL DEFAULT '',
    pref_key TEXT NOT NULL,
    pref_value TEXT NOT NULL,
    PRIMARY KEY (profile_id, connection_id, pref_key)
);

CREATE TABLE IF NOT EXISTS active_timer (
    session_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL UNIQUE REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    revision INTEGER NOT NULL DEFAULT 1 CHECK(revision >= 1),
    state TEXT NOT NULL CHECK(state IN ('running', 'paused', 'review')),
    started_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS timer_pauses (
    session_id TEXT NOT NULL REFERENCES active_timer(session_id) ON DELETE CASCADE,
    paused_at_utc TEXT NOT NULL,
    resumed_at_utc TEXT,
    PRIMARY KEY (session_id, paused_at_utc)
);

CREATE TABLE IF NOT EXISTS timer_sleep_gaps (
    session_id TEXT NOT NULL REFERENCES active_timer(session_id) ON DELETE CASCADE,
    gap_start_utc TEXT NOT NULL,
    gap_end_utc TEXT NOT NULL,
    included INTEGER NOT NULL CHECK(included IN (0, 1)),
    PRIMARY KEY (session_id, gap_start_utc)
);

CREATE TABLE IF NOT EXISTS backup_catalog (
    backup_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    backup_type TEXT NOT NULL CHECK(backup_type IN ('auto', 'manual')),
    schema_version INTEGER NOT NULL,
    safe_key_ref TEXT,
    created_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS local_worklogs (
    local_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE RESTRICT,
    project_id TEXT REFERENCES local_projects(project_id) ON DELETE RESTRICT,
    task_id TEXT REFERENCES local_tasks(task_id) ON DELETE RESTRICT,
    connection_id TEXT REFERENCES connections(connection_id) ON DELETE RESTRICT,
    revision INTEGER NOT NULL DEFAULT 1 CHECK(revision >= 1),
    duration_secs INTEGER NOT NULL CHECK(duration_secs > 0),
    start_utc TEXT NOT NULL,
    iana_zone TEXT NOT NULL,
    description TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pending_changes (
    change_id TEXT PRIMARY KEY NOT NULL,
    local_id TEXT NOT NULL UNIQUE REFERENCES local_worklogs(local_id) ON DELETE CASCADE,
    entry_revision INTEGER NOT NULL CHECK(entry_revision >= 1),
    change_kind TEXT NOT NULL CHECK(change_kind IN ('create', 'update', 'delete', 'split')),
    split_group_id TEXT,
    approval_hash TEXT,
    base_payload_json TEXT
);

CREATE TABLE IF NOT EXISTS publication_operations (
    operation_id TEXT PRIMARY KEY NOT NULL,
    change_id TEXT NOT NULL REFERENCES pending_changes(change_id) ON DELETE CASCADE,
    attempt_id TEXT NOT NULL UNIQUE,
    bound_revision INTEGER NOT NULL CHECK(bound_revision >= 1),
    state TEXT NOT NULL CHECK(state IN ('prepared', 'sending', 'confirmed', 'rejected', 'unknown')),
    created_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS publication_operation_steps (
    operation_id TEXT NOT NULL REFERENCES publication_operations(operation_id) ON DELETE CASCADE,
    step_index INTEGER NOT NULL CHECK(step_index >= 1),
    remote_worklog_id TEXT,
    preserves_original_id INTEGER NOT NULL DEFAULT 0 CHECK(preserves_original_id IN (0, 1)),
    PRIMARY KEY (operation_id, step_index)
);

CREATE TABLE IF NOT EXISTS conflicts (
    conflict_id TEXT PRIMARY KEY NOT NULL,
    change_id TEXT NOT NULL UNIQUE REFERENCES pending_changes(change_id) ON DELETE CASCADE,
    base_version TEXT NOT NULL,
    remote_version TEXT NOT NULL,
    comparison_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS publication_receipts (
    operation_id TEXT PRIMARY KEY NOT NULL,
    original_local_id TEXT NOT NULL,
    connection_id TEXT NOT NULL REFERENCES connections(connection_id) ON DELETE RESTRICT,
    remote_worklog_id TEXT NOT NULL,
    outcome TEXT NOT NULL CHECK(outcome IN ('confirmed_create', 'update', 'delete', 'split')),
    confirmed_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS external_associations (
    connection_id TEXT NOT NULL REFERENCES connections(connection_id) ON DELETE RESTRICT,
    remote_worklog_id TEXT NOT NULL,
    local_project_id TEXT REFERENCES local_projects(project_id) ON DELETE SET NULL,
    local_task_id TEXT REFERENCES local_tasks(task_id) ON DELETE SET NULL,
    PRIMARY KEY (connection_id, remote_worklog_id)
);

CREATE INDEX IF NOT EXISTS idx_local_worklogs_profile_start
    ON local_worklogs(profile_id, start_utc);
CREATE INDEX IF NOT EXISTS idx_local_worklogs_connection
    ON local_worklogs(connection_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_pub_ops_active_claim
    ON publication_operations(change_id, bound_revision)
    WHERE state IN ('prepared', 'sending');
CREATE INDEX IF NOT EXISTS idx_pub_receipts_conn_remote
    ON publication_receipts(connection_id, remote_worklog_id);
"#;

/// Schema v2 migration: binds optional verified external issue key to unpublished drafts (JWD-064).
pub const SCHEMA_V2_SQL: &str = r#"
ALTER TABLE local_worklogs ADD COLUMN target_issue_key TEXT;
"#;

/// Schema v3 migration: adds optional target & draft metadata columns to `active_timer` (JWD-016).
pub const SCHEMA_V3_SQL: &str = r#"
ALTER TABLE active_timer ADD COLUMN project_id TEXT REFERENCES local_projects(project_id) ON DELETE SET NULL;
ALTER TABLE active_timer ADD COLUMN task_id TEXT REFERENCES local_tasks(task_id) ON DELETE SET NULL;
ALTER TABLE active_timer ADD COLUMN connection_id TEXT REFERENCES connections(connection_id) ON DELETE SET NULL;
ALTER TABLE active_timer ADD COLUMN target_issue_key TEXT;
ALTER TABLE active_timer ADD COLUMN description TEXT NOT NULL DEFAULT '';
"#;

/// Ordered canonical migrations shipped with the application.
/// Schema v4 migration: adds durable per-item notes (JWD-038), worklog templates (JWD-040),
/// and bounded deduplicated recent items (JWD-041).
pub const SCHEMA_V4_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS notes (
    note_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    scope_kind TEXT NOT NULL CHECK(scope_kind IN ('local_project', 'local_task', 'external_item')),
    scope_id TEXT NOT NULL,
    connection_id TEXT REFERENCES connections(connection_id) ON DELETE CASCADE,
    body TEXT NOT NULL,
    updated_at_utc TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_notes_scope
    ON notes(profile_id, scope_kind, scope_id, COALESCE(connection_id, ''));

CREATE TABLE IF NOT EXISTS worklog_templates (
    template_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    project_id TEXT REFERENCES local_projects(project_id) ON DELETE SET NULL,
    task_id TEXT REFERENCES local_tasks(task_id) ON DELETE SET NULL,
    connection_id TEXT REFERENCES connections(connection_id) ON DELETE SET NULL,
    target_issue_key TEXT,
    duration_input TEXT NOT NULL,
    description TEXT NOT NULL,
    updated_at_utc TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS recent_items (
    recent_id TEXT PRIMARY KEY NOT NULL,
    profile_id TEXT NOT NULL REFERENCES local_profile(profile_id) ON DELETE CASCADE,
    scope_kind TEXT NOT NULL CHECK(scope_kind IN ('local_task', 'external_item')),
    scope_id TEXT NOT NULL,
    connection_id TEXT REFERENCES connections(connection_id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    last_used_at_utc TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_recent_items_scope
    ON recent_items(profile_id, scope_kind, scope_id, COALESCE(connection_id, ''));
"#;

pub const CANONICAL_MIGRATIONS: &[MigrationDef] = &[
    MigrationDef {
        version: 1,
        checksum: "v1-g07-reconciled-initial-schema",
        sql: SCHEMA_V1_SQL,
    },
    MigrationDef {
        version: 2,
        checksum: "v2-jwd064-draft-target-issue-key",
        sql: SCHEMA_V2_SQL,
    },
    MigrationDef {
        version: 3,
        checksum: "v3-jwd016-timer-target-metadata",
        sql: SCHEMA_V3_SQL,
    },
    MigrationDef {
        version: 4,
        checksum: "v4-jwd038-040-041-notes-templates-recents",
        sql: SCHEMA_V4_SQL,
    },
    MigrationDef {
        version: 5,
        checksum: "v5-jwd153-split-step-state",
        sql: SCHEMA_V5_SQL,
    },
];

/// Schema v5 migration: split steps record what ran and how it ended (JWD-153).
pub const SCHEMA_V5_SQL: &str = r#"
ALTER TABLE publication_operation_steps ADD COLUMN step_kind TEXT NOT NULL DEFAULT '';
ALTER TABLE publication_operation_steps ADD COLUMN state TEXT NOT NULL DEFAULT 'unknown'
    CHECK(state IN ('sending', 'confirmed', 'rejected', 'unknown'));
"#;

/// Sanitized storage diagnostics snapshot safe to expose to the main window.
/// Discloses schema/migration health only — zero business rows, worklogs, or secrets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageDiagnosticsSnapshot {
    pub initialized: bool,
    pub schema_version: i64,
    pub expected_schema_version: i64,
    pub migrations_applied: usize,
    pub foreign_keys_enabled: bool,
    pub journal_mode: String,
    pub table_count: usize,
    pub has_published_history_table: bool,
    pub recovery_guidance: Option<String>,
}

/// Checks whether any discovered SQLite table name violates the zero-published-history invariant.
pub fn contains_forbidden_history_table(table_names: &[String]) -> bool {
    table_names.iter().any(|name| {
        let lower = name.to_ascii_lowercase();
        FORBIDDEN_HISTORY_TABLES.contains(&lower.as_str())
    })
}

#[cfg(test)]
mod tests {
    use super::{
        contains_forbidden_history_table, CANONICAL_MIGRATIONS, CURRENT_SCHEMA_VERSION,
        EXPECTED_V1_TABLES, SCHEMA_V1_SQL,
    };

    #[test]
    fn canonical_migrations_match_current_schema_version() {
        assert_eq!(CANONICAL_MIGRATIONS.len(), 5);
        assert_eq!(
            CANONICAL_MIGRATIONS.last().map(|m| m.version),
            Some(CURRENT_SCHEMA_VERSION)
        );
        for table in EXPECTED_V1_TABLES {
            assert!(
                SCHEMA_V1_SQL.contains(table),
                "Missing expected table {table} in SCHEMA_V1_SQL"
            );
        }
    }

    #[test]
    fn forbidden_history_table_detector_catches_published_ledgers() {
        let safe = vec![
            "local_worklogs".to_owned(),
            "publication_receipts".to_owned(),
        ];
        assert!(!contains_forbidden_history_table(&safe));

        let bad = vec!["local_worklogs".to_owned(), "published_worklogs".to_owned()];
        assert!(contains_forbidden_history_table(&bad));
    }
}
