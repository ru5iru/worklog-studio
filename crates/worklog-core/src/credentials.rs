//! Platform-neutral credential store port and synthetic round-trip diagnostics (JWD-003).
//!
//! Never embeds secret values in returned DTOs, error messages, or logs.

use std::fmt;

/// Namespace prefix enforced for pre-release synthetic credential diagnostics.
pub const DIAGNOSTIC_SERVICE_PREFIX: &str = "worklog-studio.dev.jwd003.";

const SYNTHETIC_SECRET_V1: &str = "wls-synthetic-v1-ephemeral";
const SYNTHETIC_SECRET_V2: &str = "wls-synthetic-v2-ephemeral";

/// Typed, secret-free errors returned by a credential store adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CredentialError {
    InvalidKey(&'static str),
    NotFound,
    StoreUnavailable(String),
    PlatformFailure(String),
}

impl fmt::Display for CredentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey(reason) => write!(f, "Invalid credential key: {reason}"),
            Self::NotFound => write!(f, "Credential entry was not found."),
            Self::StoreUnavailable(msg) => write!(f, "Credential store unavailable: {msg}"),
            Self::PlatformFailure(msg) => write!(f, "Credential store failure: {msg}"),
        }
    }
}

/// Replaceable OS credential-store boundary owned by the Rust core.
pub trait CredentialStore {
    fn set_secret(&self, service: &str, account: &str, secret: &str)
        -> Result<(), CredentialError>;
    fn get_secret(&self, service: &str, account: &str) -> Result<String, CredentialError>;
    fn delete_secret(&self, service: &str, account: &str) -> Result<(), CredentialError>;
}

/// Sanitized outcome of a synthetic create/read/replace/delete round-trip.
/// Contains boolean verification flags and target scope only — never secret material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialRoundtripReport {
    pub target_scope: String,
    pub created: bool,
    pub read_matched: bool,
    pub replaced: bool,
    pub replaced_read_matched: bool,
    pub deleted: bool,
    pub confirmed_absent: bool,
}

/// Validates bounded ASCII credential service and account identifiers.
pub fn validate_credential_key(service: &str, account: &str) -> Result<(), CredentialError> {
    if service.is_empty() || service.len() > 96 {
        return Err(CredentialError::InvalidKey(
            "service must be 1..=96 ASCII characters",
        ));
    }
    if account.is_empty() || account.len() > 96 {
        return Err(CredentialError::InvalidKey(
            "account must be 1..=96 ASCII characters",
        ));
    }
    let valid_char = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_');
    if !service.bytes().all(valid_char) || !account.bytes().all(valid_char) {
        return Err(CredentialError::InvalidKey(
            "service and account must use ASCII alphanumeric, '.', '-', or '_' only",
        ));
    }
    Ok(())
}

/// Exercises create, read, replace, read-after-replace, delete, and absent check
/// under an explicitly scoped synthetic diagnostic key, cleaning up on failure.
pub fn run_synthetic_credential_roundtrip<S: CredentialStore>(
    store: &S,
    service: &str,
    account: &str,
) -> Result<CredentialRoundtripReport, CredentialError> {
    validate_credential_key(service, account)?;
    if !service.starts_with(DIAGNOSTIC_SERVICE_PREFIX) {
        return Err(CredentialError::InvalidKey(
            "diagnostic round-trip requires the worklog-studio.dev.jwd003. prefix",
        ));
    }

    // Best-effort pre-clean in case a previous interrupted run left a synthetic entry.
    let _ = store.delete_secret(service, account);

    if let Err(err) = store.set_secret(service, account, SYNTHETIC_SECRET_V1) {
        return Err(err);
    }

    let first_read = match store.get_secret(service, account) {
        Ok(val) => val,
        Err(err) => {
            let _ = store.delete_secret(service, account);
            return Err(err);
        }
    };
    let read_matched = first_read == SYNTHETIC_SECRET_V1;
    drop(first_read);

    if let Err(err) = store.set_secret(service, account, SYNTHETIC_SECRET_V2) {
        let _ = store.delete_secret(service, account);
        return Err(err);
    }

    let second_read = match store.get_secret(service, account) {
        Ok(val) => val,
        Err(err) => {
            let _ = store.delete_secret(service, account);
            return Err(err);
        }
    };
    let replaced_read_matched = second_read == SYNTHETIC_SECRET_V2;
    drop(second_read);

    store.delete_secret(service, account)?;
    let confirmed_absent = matches!(
        store.get_secret(service, account),
        Err(CredentialError::NotFound)
    );

    Ok(CredentialRoundtripReport {
        target_scope: format!("{service}/{account}"),
        created: true,
        read_matched,
        replaced: true,
        replaced_read_matched,
        deleted: true,
        confirmed_absent,
    })
}

/// Deterministic adapter simulating a locked or unavailable OS credential store.
/// Never persists plaintext anywhere.
pub struct UnavailableCredentialStore;

impl CredentialStore for UnavailableCredentialStore {
    fn set_secret(
        &self,
        service: &str,
        account: &str,
        _secret: &str,
    ) -> Result<(), CredentialError> {
        validate_credential_key(service, account)?;
        Err(CredentialError::StoreUnavailable(
            "OS credential store is locked or unavailable; no plaintext was persisted.".to_owned(),
        ))
    }

    fn get_secret(&self, service: &str, account: &str) -> Result<String, CredentialError> {
        validate_credential_key(service, account)?;
        Err(CredentialError::StoreUnavailable(
            "OS credential store is locked or unavailable.".to_owned(),
        ))
    }

    fn delete_secret(&self, service: &str, account: &str) -> Result<(), CredentialError> {
        validate_credential_key(service, account)?;
        Err(CredentialError::StoreUnavailable(
            "OS credential store is locked or unavailable.".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        run_synthetic_credential_roundtrip, CredentialError, CredentialStore,
        UnavailableCredentialStore, DIAGNOSTIC_SERVICE_PREFIX, SYNTHETIC_SECRET_V1,
        SYNTHETIC_SECRET_V2,
    };
    use std::cell::RefCell;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStore {
        entries: RefCell<HashMap<(String, String), String>>,
    }

    impl CredentialStore for MemoryStore {
        fn set_secret(
            &self,
            service: &str,
            account: &str,
            secret: &str,
        ) -> Result<(), CredentialError> {
            self.entries
                .borrow_mut()
                .insert((service.to_owned(), account.to_owned()), secret.to_owned());
            Ok(())
        }

        fn get_secret(&self, service: &str, account: &str) -> Result<String, CredentialError> {
            self.entries
                .borrow()
                .get(&(service.to_owned(), account.to_owned()))
                .cloned()
                .ok_or(CredentialError::NotFound)
        }

        fn delete_secret(&self, service: &str, account: &str) -> Result<(), CredentialError> {
            self.entries
                .borrow_mut()
                .remove(&(service.to_owned(), account.to_owned()))
                .map(|_| ())
                .ok_or(CredentialError::NotFound)
        }
    }

    #[test]
    fn synthetic_roundtrip_creates_replaces_deletes_and_leaves_no_secret_in_dto() {
        let store = MemoryStore::default();
        let service = format!("{DIAGNOSTIC_SERVICE_PREFIX}unit");
        let report = run_synthetic_credential_roundtrip(&store, &service, "synthetic-user");
        assert!(report.is_ok());
        if let Ok(summary) = report {
            assert!(summary.created);
            assert!(summary.read_matched);
            assert!(summary.replaced);
            assert!(summary.replaced_read_matched);
            assert!(summary.deleted);
            assert!(summary.confirmed_absent);
            let debug_repr = format!("{summary:?}");
            assert!(!debug_repr.contains(SYNTHETIC_SECRET_V1));
            assert!(!debug_repr.contains(SYNTHETIC_SECRET_V2));
        }
        assert!(store.entries.borrow().is_empty());
    }

    #[test]
    fn unavailable_store_returns_typed_error_without_plaintext_fallback() {
        let service = format!("{DIAGNOSTIC_SERVICE_PREFIX}locked");
        let result = run_synthetic_credential_roundtrip(
            &UnavailableCredentialStore,
            &service,
            "synthetic-user",
        );
        assert!(matches!(result, Err(CredentialError::StoreUnavailable(_))));
        if let Err(err) = result {
            let msg = err.to_string();
            assert!(msg.contains("no plaintext was persisted"));
            assert!(!msg.contains(SYNTHETIC_SECRET_V1));
        }
    }

    #[test]
    fn rejects_non_diagnostic_service_namespace() {
        let store = MemoryStore::default();
        let result =
            run_synthetic_credential_roundtrip(&store, "worklog-studio.prod.jira", "account-1");
        assert!(matches!(result, Err(CredentialError::InvalidKey(_))));
    }
}
