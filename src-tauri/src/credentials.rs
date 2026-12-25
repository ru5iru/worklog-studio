//! Windows Credential Manager adapter implementing `worklog_core::credentials::CredentialStore` (JWD-003).

use worklog_core::credentials::{validate_credential_key, CredentialError, CredentialStore};

pub struct WindowsCredentialStore;

fn map_keyring_error(err: keyring::Error) -> CredentialError {
    match err {
        keyring::Error::NoEntry => CredentialError::NotFound,
        keyring::Error::NoStorageAccess(_) => CredentialError::StoreUnavailable(
            "Windows Credential Manager is locked or unavailable; no plaintext was persisted."
                .to_owned(),
        ),
        keyring::Error::TooLong(_, _) | keyring::Error::Invalid(_, _) => {
            CredentialError::InvalidKey("credential identifier exceeded platform limits")
        }
        _ => CredentialError::PlatformFailure(
            "Windows Credential Manager operation failed.".to_owned(),
        ),
    }
}

impl CredentialStore for WindowsCredentialStore {
    fn set_secret(
        &self,
        service: &str,
        account: &str,
        secret: &str,
    ) -> Result<(), CredentialError> {
        validate_credential_key(service, account)?;
        let entry = keyring::Entry::new(service, account).map_err(map_keyring_error)?;
        entry.set_password(secret).map_err(map_keyring_error)
    }

    fn get_secret(&self, service: &str, account: &str) -> Result<String, CredentialError> {
        validate_credential_key(service, account)?;
        let entry = keyring::Entry::new(service, account).map_err(map_keyring_error)?;
        entry.get_password().map_err(map_keyring_error)
    }

    fn delete_secret(&self, service: &str, account: &str) -> Result<(), CredentialError> {
        validate_credential_key(service, account)?;
        let entry = keyring::Entry::new(service, account).map_err(map_keyring_error)?;
        entry.delete_credential().map_err(map_keyring_error)
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::WindowsCredentialStore;
    use worklog_core::credentials::{
        run_synthetic_credential_roundtrip, DIAGNOSTIC_SERVICE_PREFIX,
    };

    #[test]
    fn windows_credential_manager_synthetic_roundtrip_and_cleanup() {
        let service = format!("{DIAGNOSTIC_SERVICE_PREFIX}ci-integration");
        let report = run_synthetic_credential_roundtrip(
            &WindowsCredentialStore,
            &service,
            "synthetic-ci-user",
        );
        assert!(report.is_ok());
        if let Ok(summary) = report {
            assert!(summary.created);
            assert!(summary.read_matched);
            assert!(summary.replaced);
            assert!(summary.replaced_read_matched);
            assert!(summary.deleted);
            assert!(summary.confirmed_absent);
        }
    }

    #[test]
    fn windows_local_key_encrypted_backup_roundtrip_and_cleanup() {
        let service = "worklog-studio.dev.jwd069.ci-backup";
        let account = "synthetic-backup-key";
        let path =
            std::env::temp_dir().join(format!("wls-jwd069-win-{}.wlsbak", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let payload = br#"{"schemaVersion":1,"synthetic":"windows-backup-proof"}"#;

        let enc = worklog_core::backup::encrypt_local_backup(
            &WindowsCredentialStore,
            service,
            account,
            &path,
            payload,
        );
        assert!(enc.is_ok());

        let dec = worklog_core::backup::decrypt_local_backup(
            &WindowsCredentialStore,
            service,
            account,
            &path,
        );
        assert_eq!(dec, Ok(payload.to_vec()));

        let _ = std::fs::remove_file(&path);
        let _ = worklog_core::credentials::CredentialStore::delete_secret(
            &WindowsCredentialStore,
            service,
            account,
        );
    }
}
