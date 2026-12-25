//! Platform-independent Rust application ports (JWD-006).
//!
//! Adapters in `src-tauri` (SQLite, Windows Credential Manager, HTTP, clock/IDs)
//! implement these traits; core use cases depend strictly on these ports.

use crate::contracts::{AppResult, ListWorklogsQuery};
use crate::domain::{
    ConnectionGeneration, ConnectionId, LocalProfile, LocalWorklogDraft, ProfileId,
    ProviderConnection, PublicationReceipt, WorklogId,
};
use std::path::Path;

/// Authoritative UTC clock boundary owned by the native host.
pub trait ClockPort {
    fn now_utc_secs(&self) -> i64;
}

/// Deterministic or UUID-backed local identifier generator.
pub trait IdGeneratorPort {
    fn next_id(&self, prefix: &str) -> AppResult<String>;
}

/// Persistence boundary for the single local profile.
pub trait ProfileRepository {
    fn get_profile(&self, id: &ProfileId) -> AppResult<Option<LocalProfile>>;
    fn save_profile(&self, profile: &LocalProfile) -> AppResult<()>;
}

/// Persistence boundary for active local worklog drafts and minimal publication receipts.
pub trait WorklogRepository {
    fn save_draft(&self, draft: &LocalWorklogDraft) -> AppResult<()>;
    fn get_draft(&self, id: &WorklogId) -> AppResult<Option<LocalWorklogDraft>>;
    fn list_drafts(&self, query: &ListWorklogsQuery) -> AppResult<Vec<LocalWorklogDraft>>;
    fn delete_draft(&self, id: &WorklogId) -> AppResult<bool>;
    fn record_receipt(&self, receipt: &PublicationReceipt) -> AppResult<()>;
}

/// Persistence boundary for isolated provider connections (no raw tokens stored).
pub trait ConnectionRepository {
    fn list_connections(&self, profile_id: &ProfileId) -> AppResult<Vec<ProviderConnection>>;
    fn save_connection(&self, connection: &ProviderConnection) -> AppResult<()>;
    fn bump_generation(&self, id: &ConnectionId) -> AppResult<ConnectionGeneration>;
}

/// Encrypted local-key and portable-passphrase backup boundary.
pub trait BackupPort {
    fn create_local_backup(&self, target_path: &Path, plaintext: &[u8]) -> AppResult<()>;
    fn export_portable(
        &self,
        target_path: &Path,
        plaintext: &[u8],
        passphrase: &str,
    ) -> AppResult<()>;
    fn restore_portable(&self, backup_path: &Path, passphrase: &str) -> AppResult<Vec<u8>>;
}

#[cfg(test)]
mod tests {
    use super::{ClockPort, WorklogRepository};
    use crate::contracts::{AppResult, ListWorklogsQuery};
    use crate::domain::{
        CheckedDurationSecs, LocalWorklogDraft, ProfileId, PublicationReceipt, WorklogId,
        ZonedStartInstant,
    };
    use std::cell::RefCell;
    use std::collections::HashMap;

    struct FixedClock(i64);
    impl ClockPort for FixedClock {
        fn now_utc_secs(&self) -> i64 {
            self.0
        }
    }

    #[derive(Default)]
    struct MemoryWorklogRepo {
        drafts: RefCell<HashMap<WorklogId, LocalWorklogDraft>>,
        receipts: RefCell<Vec<PublicationReceipt>>,
    }

    impl WorklogRepository for MemoryWorklogRepo {
        fn save_draft(&self, draft: &LocalWorklogDraft) -> AppResult<()> {
            self.drafts
                .borrow_mut()
                .insert(draft.id.clone(), draft.clone());
            Ok(())
        }

        fn get_draft(&self, id: &WorklogId) -> AppResult<Option<LocalWorklogDraft>> {
            Ok(self.drafts.borrow().get(id).cloned())
        }

        fn list_drafts(&self, query: &ListWorklogsQuery) -> AppResult<Vec<LocalWorklogDraft>> {
            query.validate()?;
            let mut items: Vec<_> = self
                .drafts
                .borrow()
                .values()
                .filter(|d| d.profile_id == query.profile_id)
                .cloned()
                .collect();
            items.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
            Ok(items
                .into_iter()
                .skip(query.offset as usize)
                .take(query.limit as usize)
                .collect())
        }

        fn delete_draft(&self, id: &WorklogId) -> AppResult<bool> {
            Ok(self.drafts.borrow_mut().remove(id).is_some())
        }

        fn record_receipt(&self, receipt: &PublicationReceipt) -> AppResult<()> {
            self.receipts.borrow_mut().push(receipt.clone());
            Ok(())
        }
    }

    #[test]
    fn memory_worklog_repository_satisfies_pure_port_contract() {
        let clock = FixedClock(1_766_600_000);
        let repo = MemoryWorklogRepo::default();
        if let (Ok(wid), Ok(pid), Ok(started), Ok(dur)) = (
            WorklogId::new("wls-port-1"),
            ProfileId::new("profile-default"),
            ZonedStartInstant::new(clock.now_utc_secs(), "UTC"),
            CheckedDurationSecs::new(1800),
        ) {
            let draft = LocalWorklogDraft::new_local(
                wid.clone(),
                pid.clone(),
                started,
                dur,
                "Pure port contract test".to_owned(),
            );
            assert!(repo.save_draft(&draft).is_ok());
            assert_eq!(repo.get_draft(&wid), Ok(Some(draft)));

            let listed = repo.list_drafts(&ListWorklogsQuery {
                profile_id: pid,
                limit: 10,
                offset: 0,
            });
            assert!(listed.is_ok());
            if let Ok(rows) = listed {
                assert_eq!(rows.len(), 1);
            }
            assert_eq!(repo.delete_draft(&wid), Ok(true));
        }
    }
}
