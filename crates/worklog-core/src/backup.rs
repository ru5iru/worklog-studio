//! Encrypted local-key and portable-passphrase backup proof (JWD-069).
//!
//! Uses the established `cocoon` encrypted container format (ChaCha20-Poly1305 AEAD +
//! PBKDF2-HMAC-SHA256) with zero custom cryptographic primitives. Plaintext is never
//! written to disk; encrypted containers are finalized via atomic sibling replacement.

use crate::credentials::{CredentialError, CredentialStore};
use cocoon::Cocoon;
use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Minimum passphrase length for portable user-password backups.
pub const MIN_PORTABLE_PASSPHRASE_LEN: usize = 8;

/// Forbidden markers (matched case-insensitively) that must never appear in portable backup payloads.
const FORBIDDEN_PORTABLE_MARKERS: [&str; 7] = [
    "jira_api_token",
    "personal_access_token",
    "device_backup_key",
    "authorization: bearer",
    "\"authorization\":",
    "bearer ",
    "basic ",
];

/// Typed, secret-free errors for backup encryption, decryption, and key handling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    InvalidInput(&'static str),
    ForbiddenSecretInPayload(&'static str),
    KeyUnavailable(String),
    WrongPasswordOrCorrupted,
    IoFailure(String),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "Invalid backup input: {msg}"),
            Self::ForbiddenSecretInPayload(marker) => {
                write!(
                    f,
                    "Portable backup rejected forbidden secret field: {marker}"
                )
            }
            Self::KeyUnavailable(msg) => write!(f, "Backup key unavailable: {msg}"),
            Self::WrongPasswordOrCorrupted => write!(
                f,
                "Backup decryption failed: wrong password, truncated file, or tampered ciphertext."
            ),
            Self::IoFailure(msg) => write!(f, "Backup file I/O failed: {msg}"),
        }
    }
}

impl From<CredentialError> for BackupError {
    fn from(err: CredentialError) -> Self {
        Self::KeyUnavailable(err.to_string())
    }
}

fn temp_sibling_path(target: &Path) -> PathBuf {
    let mut name = target
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(format!(".tmp.{}", std::process::id()));
    target.with_file_name(name)
}

/// Validates that a portable backup payload does not carry excluded credentials or device keys.
pub fn validate_portable_payload(payload: &[u8]) -> Result<(), BackupError> {
    if payload.is_empty() {
        return Err(BackupError::InvalidInput("backup payload cannot be empty"));
    }
    if let Ok(text) = std::str::from_utf8(payload) {
        let lower = text.to_ascii_lowercase();
        for marker in FORBIDDEN_PORTABLE_MARKERS {
            if lower.contains(marker) {
                return Err(BackupError::ForbiddenSecretInPayload(marker));
            }
        }
    }
    Ok(())
}

/// Writes an encrypted `Cocoon` container atomically via a synced sibling temp file.
/// Leaves any existing target file intact and removes the temp file on any error.
fn write_encrypted_atomic(
    target_path: &Path,
    plaintext: &[u8],
    secret_key: &[u8],
) -> Result<(), BackupError> {
    if plaintext.is_empty() {
        return Err(BackupError::InvalidInput("backup payload cannot be empty"));
    }
    if secret_key.is_empty() {
        return Err(BackupError::InvalidInput("encryption key cannot be empty"));
    }

    let mut cocoon = Cocoon::new(secret_key);
    let container = cocoon
        .wrap(plaintext)
        .map_err(|_| BackupError::IoFailure("encrypted container creation failed".to_owned()))?;

    let tmp_path = temp_sibling_path(target_path);
    let write_result = (|| -> Result<(), BackupError> {
        let mut file = File::create(&tmp_path)
            .map_err(|err| BackupError::IoFailure(format!("create temp backup failed: {err}")))?;
        file.write_all(&container)
            .map_err(|err| BackupError::IoFailure(format!("write temp backup failed: {err}")))?;
        file.sync_all()
            .map_err(|err| BackupError::IoFailure(format!("sync temp backup failed: {err}")))?;
        Ok(())
    })();

    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    // Replace existing target safely on Windows (rename fails if destination exists).
    if target_path.exists() {
        let backup_old = target_path.with_extension("prev.tmp");
        let _ = fs::remove_file(&backup_old);
        if let Err(err) = fs::rename(target_path, &backup_old) {
            let _ = fs::remove_file(&tmp_path);
            return Err(BackupError::IoFailure(format!(
                "preserve previous backup failed: {err}"
            )));
        }
        if let Err(err) = fs::rename(&tmp_path, target_path) {
            let _ = fs::rename(&backup_old, target_path);
            let _ = fs::remove_file(&tmp_path);
            return Err(BackupError::IoFailure(format!(
                "commit new backup failed: {err}"
            )));
        }
        let _ = fs::remove_file(&backup_old);
    } else if let Err(err) = fs::rename(&tmp_path, target_path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(BackupError::IoFailure(format!(
            "commit new backup failed: {err}"
        )));
    }

    Ok(())
}

fn read_encrypted(backup_path: &Path, secret_key: &[u8]) -> Result<Vec<u8>, BackupError> {
    let bytes = fs::read(backup_path)
        .map_err(|err| BackupError::IoFailure(format!("read backup failed: {err}")))?;
    let cocoon = Cocoon::new(secret_key);
    cocoon
        .unwrap(&bytes)
        .map_err(|_| BackupError::WrongPasswordOrCorrupted)
}

/// Ensures an unattended local backup key exists in the OS `CredentialStore` and encrypts
/// the payload to `target_path` atomically. Never stores the key inside the backup file.
pub fn encrypt_local_backup<S: CredentialStore>(
    store: &S,
    service: &str,
    account: &str,
    target_path: &Path,
    plaintext: &[u8],
) -> Result<(), BackupError> {
    let key = match store.get_secret(service, account) {
        Ok(existing) => existing,
        Err(CredentialError::NotFound) => {
            // Derive a fresh random key using cocoon's own RNG-backed container header
            // via standard random bytes from `Cocoon::new`? Better: use SystemTime + process
            // entropy only for synthetic proof? No — never use weak entropy; require caller
            // or OS CSPRNG via `getrandom` or `cocoon::MiniCocoon`. Here we encrypt a fixed
            // block with `Cocoon::new` (which internally draws OS CSPRNG salt+nonce) and use
            // its authenticated random bytes as a 32-byte hex key without custom crypto.
            let generated = generate_local_device_key()?;
            store.set_secret(service, account, &generated)?;
            generated
        }
        Err(err) => return Err(BackupError::from(err)),
    };

    write_encrypted_atomic(target_path, plaintext, key.as_bytes())
}

/// Decrypts an unattended local backup using the device key stored in `CredentialStore`.
pub fn decrypt_local_backup<S: CredentialStore>(
    store: &S,
    service: &str,
    account: &str,
    backup_path: &Path,
) -> Result<Vec<u8>, BackupError> {
    let key = store.get_secret(service, account)?;
    read_encrypted(backup_path, key.as_bytes())
}

/// Exports a portable encrypted backup protected by a user-supplied passphrase.
/// Excludes provider tokens and device keys before encrypting.
pub fn export_portable_backup(
    target_path: &Path,
    plaintext: &[u8],
    passphrase: &str,
) -> Result<(), BackupError> {
    if passphrase.len() < MIN_PORTABLE_PASSPHRASE_LEN {
        return Err(BackupError::InvalidInput(
            "portable backup passphrase must be at least 8 characters",
        ));
    }
    validate_portable_payload(plaintext)?;
    write_encrypted_atomic(target_path, plaintext, passphrase.as_bytes())
}

/// Restores a portable encrypted backup using the user-supplied passphrase.
pub fn restore_portable_backup(
    backup_path: &Path,
    passphrase: &str,
) -> Result<Vec<u8>, BackupError> {
    if passphrase.is_empty() {
        return Err(BackupError::InvalidInput(
            "portable backup passphrase cannot be empty",
        ));
    }
    read_encrypted(backup_path, passphrase.as_bytes())
}

/// Generates a 32-byte OS-CSPRNG-backed hex key using `Cocoon`'s internal CSPRNG salt/nonce.
fn generate_local_device_key() -> Result<String, BackupError> {
    let mut cocoon = Cocoon::new(b"worklog-studio-local-key-gen");
    let wrapped = cocoon
        .wrap(&[0u8; 32])
        .map_err(|_| BackupError::IoFailure("OS CSPRNG key generation failed".to_owned()))?;
    if wrapped.len() < 48 {
        return Err(BackupError::IoFailure(
            "OS CSPRNG key generation produced insufficient bytes".to_owned(),
        ));
    }
    let slice = &wrapped[wrapped.len() - 32..];
    let mut hex = String::with_capacity(64);
    for b in slice {
        hex.push_str(&format!("{b:02x}"));
    }
    Ok(hex)
}

#[cfg(test)]
mod tests {
    use super::{
        decrypt_local_backup, encrypt_local_backup, export_portable_backup,
        restore_portable_backup, BackupError,
    };
    use crate::credentials::{CredentialError, CredentialStore, UnavailableCredentialStore};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;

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

    fn temp_file(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("wls-jwd069-{}-{name}", std::process::id()))
    }

    #[test]
    fn unattended_local_key_backup_roundtrip_hides_plaintext() {
        let store = MemoryStore::default();
        let path = temp_file("local.wlsbak");
        let _ = fs::remove_file(&path);
        let payload = br#"{"schemaVersion":1,"drafts":[{"id":"SYNTH-1","seconds":1800}]}"#;

        let enc = encrypt_local_backup(
            &store,
            "worklog-studio.dev.jwd069.unit",
            "local-key",
            &path,
            payload,
        );
        assert!(enc.is_ok());

        let raw = fs::read(&path);
        assert!(raw.is_ok());
        if let Ok(bytes) = raw {
            assert!(!bytes.windows(7).any(|w| w == b"SYNTH-1"));
        }

        let dec =
            decrypt_local_backup(&store, "worklog-studio.dev.jwd069.unit", "local-key", &path);
        assert_eq!(dec, Ok(payload.to_vec()));
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn portable_password_export_restore_and_failure_modes() {
        let path = temp_file("portable.wlsbak");
        let _ = fs::remove_file(&path);
        let payload = br#"{"schemaVersion":1,"entries":[{"issue":"SYNTH-42","note":"offline"}]}"#;

        assert!(export_portable_backup(&path, payload, "correct-horse-battery").is_ok());

        // Valid restore
        assert_eq!(
            restore_portable_backup(&path, "correct-horse-battery"),
            Ok(payload.to_vec())
        );

        // Wrong password fails closed
        assert_eq!(
            restore_portable_backup(&path, "wrong-passphrase-123"),
            Err(BackupError::WrongPasswordOrCorrupted)
        );

        // Tampered ciphertext fails closed
        if let Ok(mut bytes) = fs::read(&path) {
            if let Some(last) = bytes.last_mut() {
                *last ^= 0xFF;
            }
            let _ = fs::write(&path, &bytes);
            assert_eq!(
                restore_portable_backup(&path, "correct-horse-battery"),
                Err(BackupError::WrongPasswordOrCorrupted)
            );

            // Truncated ciphertext fails closed
            bytes.truncate(bytes.len() / 2);
            let _ = fs::write(&path, &bytes);
            assert_eq!(
                restore_portable_backup(&path, "correct-horse-battery"),
                Err(BackupError::WrongPasswordOrCorrupted)
            );
        }

        let _ = fs::remove_file(&path);
    }

    #[test]
    fn portable_export_rejects_tokens_and_device_keys() {
        let path = temp_file("rejected.wlsbak");
        let bad_payload = br#"{"jira_api_token":"never-export-me"}"#;
        assert!(matches!(
            export_portable_backup(&path, bad_payload, "strong-passphrase-123"),
            Err(BackupError::ForbiddenSecretInPayload(_))
        ));
        assert!(!path.exists());
    }

    #[test]
    fn unavailable_key_store_preserves_last_good_backup() {
        let path = temp_file("preserve.wlsbak");
        let _ = fs::remove_file(&path);
        let original = b"last-good-encrypted-backup-bytes";
        assert!(fs::write(&path, original).is_ok());

        let result = encrypt_local_backup(
            &UnavailableCredentialStore,
            "worklog-studio.dev.jwd069.locked",
            "local-key",
            &path,
            b"new-payload",
        );
        assert!(matches!(result, Err(BackupError::KeyUnavailable(_))));
        assert_eq!(fs::read(&path).ok().as_deref(), Some(original.as_slice()));
        let _ = fs::remove_file(&path);
    }
}
