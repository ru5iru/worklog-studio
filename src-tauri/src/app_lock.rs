//! Windows `UserConsentVerifier` adapter for optional OS-backed app lock (JWD-061).
//!
//! Uses official Microsoft `windows = "=0.101.0"` WinRT bindings with zero `unsafe` in our workspace.

use windows::core::HSTRING;
use windows::Security::Credentials::UI::{
    UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
};
use worklog_core::app_lock::{OsVerificationOutcome, OsVerifierAvailability, OsVerifierPort};

/// Genuine Windows Hello / OS credential verification adapter.
#[derive(Debug, Default, Clone, Copy)]
pub struct WindowsUserConsentVerifier;

fn map_availability(raw: UserConsentVerifierAvailability) -> OsVerifierAvailability {
    match raw {
        UserConsentVerifierAvailability::Available => OsVerifierAvailability::Available,
        UserConsentVerifierAvailability::DeviceNotPresent => {
            OsVerifierAvailability::DeviceNotPresent
        }
        UserConsentVerifierAvailability::NotConfiguredForUser => {
            OsVerifierAvailability::NotConfiguredForUser
        }
        UserConsentVerifierAvailability::DisabledByPolicy => {
            OsVerifierAvailability::DisabledByPolicy
        }
        UserConsentVerifierAvailability::DeviceBusy => OsVerifierAvailability::DeviceBusy,
        _ => OsVerifierAvailability::UnsupportedPlatform,
    }
}

impl OsVerifierPort for WindowsUserConsentVerifier {
    fn check_availability(&self) -> OsVerifierAvailability {
        match UserConsentVerifier::CheckAvailabilityAsync().and_then(|op| op.join()) {
            Ok(avail) => map_availability(avail),
            Err(_) => OsVerifierAvailability::UnsupportedPlatform,
        }
    }

    fn request_verification(&self, prompt: &str) -> OsVerificationOutcome {
        let message = HSTRING::from(prompt);
        match UserConsentVerifier::RequestVerificationAsync(&message).and_then(|op| op.join()) {
            Ok(UserConsentVerificationResult::Verified) => OsVerificationOutcome::Verified,
            Ok(UserConsentVerificationResult::Canceled) => OsVerificationOutcome::Canceled,
            Ok(UserConsentVerificationResult::DeviceNotPresent) => {
                OsVerificationOutcome::Unavailable(OsVerifierAvailability::DeviceNotPresent)
            }
            Ok(UserConsentVerificationResult::NotConfiguredForUser) => {
                OsVerificationOutcome::Unavailable(OsVerifierAvailability::NotConfiguredForUser)
            }
            Ok(UserConsentVerificationResult::DisabledByPolicy) => {
                OsVerificationOutcome::Unavailable(OsVerifierAvailability::DisabledByPolicy)
            }
            Ok(UserConsentVerificationResult::DeviceBusy) => {
                OsVerificationOutcome::Unavailable(OsVerifierAvailability::DeviceBusy)
            }
            Ok(UserConsentVerificationResult::RetriesExhausted) => {
                OsVerificationOutcome::RetriesExhausted
            }
            Ok(_) => {
                OsVerificationOutcome::Failed("Unknown Windows verification outcome.".to_owned())
            }
            Err(err) => OsVerificationOutcome::Failed(err.message().to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WindowsUserConsentVerifier;
    use worklog_core::app_lock::OsVerifierPort;

    #[test]
    fn windows_verifier_availability_probe_completes_without_panic() {
        let verifier = WindowsUserConsentVerifier;
        let avail = verifier.check_availability();
        // On hosted CI runners or PCs without Windows Hello, any valid enum variant is honest.
        assert!(!avail.as_str().is_empty());
        assert!(!avail.unavailable_guidance().is_empty());
    }
}
