//! Optional OS-backed application lock state machine and command authorization (JWD-061).
//!
//! No hosted identity and no custom local password database.
//! Extensible `CommandAuthClass` preserves background Rust timer continuity (`JWD-019`).

/// Mandatory truthful disclosure shown alongside app lock controls (FR-022, NFR-013).
pub const LIVE_DB_DISCLOSURE: &str =
    "Optional app lock restricts application commands using Windows verification, \
     but does not encrypt the live SQLite database on disk.";

/// Stable error code returned when a business command is invoked while locked.
pub const PROFILE_LOCKED_ERROR: &str =
    "PROFILE_LOCKED: application is locked; verify with Windows to access workspace data.";

/// Availability reported by the operating system user-verification API.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsVerifierAvailability {
    Available,
    DeviceNotPresent,
    NotConfiguredForUser,
    DisabledByPolicy,
    DeviceBusy,
    UnsupportedPlatform,
}

impl OsVerifierAvailability {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::DeviceNotPresent => "device_not_present",
            Self::NotConfiguredForUser => "not_configured_for_user",
            Self::DisabledByPolicy => "disabled_by_policy",
            Self::DeviceBusy => "device_busy",
            Self::UnsupportedPlatform => "unsupported_platform",
        }
    }

    pub const fn is_available(self) -> bool {
        matches!(self, Self::Available)
    }

    pub const fn unavailable_guidance(self) -> &'static str {
        match self {
            Self::Available => "Windows verification is available.",
            Self::DeviceNotPresent => {
                "Windows Hello / OS verification device is not present on this PC; app lock cannot be enabled."
            }
            Self::NotConfiguredForUser => {
                "Windows Hello / PIN verification is not configured for this Windows account; configure it in Windows Settings before enabling app lock."
            }
            Self::DisabledByPolicy => {
                "Windows verification is disabled by system policy; app lock cannot be enabled."
            }
            Self::DeviceBusy => "Windows verification device is currently busy; try again.",
            Self::UnsupportedPlatform => {
                "OS user verification is not supported on this platform; app lock cannot be enabled."
            }
        }
    }
}

/// Outcome of an OS user-verification prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsVerificationOutcome {
    Verified,
    Canceled,
    Unavailable(OsVerifierAvailability),
    RetriesExhausted,
    Failed(String),
}

/// Narrow port implemented by the Windows `UserConsentVerifier` adapter in `src-tauri`.
pub trait OsVerifierPort {
    fn check_availability(&self) -> OsVerifierAvailability;
    fn request_verification(&self, prompt: &str) -> OsVerificationOutcome;
}

/// Authorization class for native commands while the app is locked.
/// `BackgroundTimerSafe` keeps authorization extensible for `JWD-019` Rust timer continuity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandAuthClass {
    PublicStatus,
    BusinessData,
    BackgroundTimerSafe,
}

/// Sanitized snapshot of optional app lock status safe for main-window presentation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLockSnapshot {
    pub enabled: bool,
    pub locked: bool,
    pub availability: OsVerifierAvailability,
    pub availability_detail: &'static str,
    pub live_db_disclosure: &'static str,
}

/// Authoritative Rust state governing optional Windows app lock and command authorization.
#[derive(Debug, Clone)]
pub struct AppLockState {
    enabled: bool,
    locked: bool,
    last_availability: OsVerifierAvailability,
}

impl Default for AppLockState {
    fn default() -> Self {
        Self {
            enabled: false,
            locked: false,
            last_availability: OsVerifierAvailability::UnsupportedPlatform,
        }
    }
}

impl AppLockState {
    /// State at application start from the stored preference: enabled means locked (JWD-155).
    pub fn restored(enabled: bool) -> Self {
        Self {
            enabled,
            locked: enabled,
            ..Self::default()
        }
    }

    /// Turns app lock on or off after OS verification and stores the choice. If verification
    /// or storing fails, neither the running state nor the stored preference changes.
    pub fn change_enabled(
        &mut self,
        enabled: bool,
        verifier: &dyn OsVerifierPort,
        persist: impl FnOnce(bool) -> Result<(), String>,
    ) -> Result<AppLockSnapshot, String> {
        let mut next = self.clone();
        let snapshot = if enabled {
            next.enable(verifier)?
        } else {
            next.disable(verifier)?
        };
        persist(enabled)?;
        *self = next;
        Ok(snapshot)
    }

    pub fn snapshot(&mut self, availability: OsVerifierAvailability) -> AppLockSnapshot {
        self.last_availability = availability;
        AppLockSnapshot {
            enabled: self.enabled,
            locked: self.locked,
            availability,
            availability_detail: availability.unavailable_guidance(),
            live_db_disclosure: LIVE_DB_DISCLOSURE,
        }
    }

    pub fn is_locked(&self) -> bool {
        self.locked
    }

    /// Authorizes a command class against the current lock state.
    pub fn authorize(&self, class: CommandAuthClass) -> Result<(), &'static str> {
        if !self.locked {
            return Ok(());
        }
        match class {
            CommandAuthClass::PublicStatus | CommandAuthClass::BackgroundTimerSafe => Ok(()),
            CommandAuthClass::BusinessData => Err(PROFILE_LOCKED_ERROR),
        }
    }

    /// Enables app lock only after genuine OS availability check AND OS verification succeed.
    pub fn enable(&mut self, verifier: &dyn OsVerifierPort) -> Result<AppLockSnapshot, String> {
        let availability = verifier.check_availability();
        self.last_availability = availability;
        if !availability.is_available() {
            self.enabled = false;
            self.locked = false;
            return Err(availability.unavailable_guidance().to_owned());
        }
        match verifier
            .request_verification("Verify your Windows identity to enable Worklog Studio app lock.")
        {
            OsVerificationOutcome::Verified => {
                self.enabled = true;
                self.locked = false;
                Ok(self.snapshot(availability))
            }
            OsVerificationOutcome::Canceled => {
                Err("Windows verification was canceled; app lock remains disabled.".to_owned())
            }
            OsVerificationOutcome::Unavailable(avail) => {
                self.enabled = false;
                self.locked = false;
                Err(avail.unavailable_guidance().to_owned())
            }
            OsVerificationOutcome::RetriesExhausted => {
                Err("Windows verification retries exhausted; app lock remains disabled.".to_owned())
            }
            OsVerificationOutcome::Failed(reason) => {
                Err(format!("Windows verification failed: {reason}"))
            }
        }
    }

    /// Locks the application when app lock is enabled.
    pub fn lock(
        &mut self,
        availability: OsVerifierAvailability,
    ) -> Result<AppLockSnapshot, String> {
        if !self.enabled {
            return Err(
                "App lock is not enabled; enable it with Windows verification first.".to_owned(),
            );
        }
        self.locked = true;
        Ok(self.snapshot(availability))
    }

    /// Unlocks the application only after genuine OS verification succeeds.
    pub fn unlock(&mut self, verifier: &dyn OsVerifierPort) -> Result<AppLockSnapshot, String> {
        let availability = verifier.check_availability();
        if !self.locked {
            return Ok(self.snapshot(availability));
        }
        match verifier
            .request_verification("Verify your Windows identity to unlock Worklog Studio.")
        {
            OsVerificationOutcome::Verified => {
                self.locked = false;
                Ok(self.snapshot(availability))
            }
            OsVerificationOutcome::Canceled => {
                Err("Windows verification was canceled; application remains locked.".to_owned())
            }
            OsVerificationOutcome::Unavailable(avail) => Err(format!(
                "Application remains locked: {}",
                avail.unavailable_guidance()
            )),
            OsVerificationOutcome::RetriesExhausted => Err(
                "Windows verification retries exhausted; application remains locked.".to_owned(),
            ),
            OsVerificationOutcome::Failed(reason) => Err(format!(
                "Application remains locked; verification failed: {reason}"
            )),
        }
    }

    /// Disables app lock only after genuine OS verification succeeds.
    pub fn disable(&mut self, verifier: &dyn OsVerifierPort) -> Result<AppLockSnapshot, String> {
        let availability = verifier.check_availability();
        if !self.enabled {
            return Ok(self.snapshot(availability));
        }
        match verifier.request_verification(
            "Verify your Windows identity to disable Worklog Studio app lock.",
        ) {
            OsVerificationOutcome::Verified => {
                self.enabled = false;
                self.locked = false;
                Ok(self.snapshot(availability))
            }
            OsVerificationOutcome::Canceled => {
                Err("Windows verification was canceled; app lock remains enabled.".to_owned())
            }
            OsVerificationOutcome::Unavailable(avail) => {
                Err(avail.unavailable_guidance().to_owned())
            }
            OsVerificationOutcome::RetriesExhausted => {
                Err("Windows verification retries exhausted; app lock remains enabled.".to_owned())
            }
            OsVerificationOutcome::Failed(reason) => {
                Err(format!("Windows verification failed: {reason}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        AppLockState, CommandAuthClass, OsVerificationOutcome, OsVerifierAvailability,
        OsVerifierPort, LIVE_DB_DISCLOSURE, PROFILE_LOCKED_ERROR,
    };

    struct StubVerifier {
        availability: OsVerifierAvailability,
        outcome: OsVerificationOutcome,
    }

    impl OsVerifierPort for StubVerifier {
        fn check_availability(&self) -> OsVerifierAvailability {
            self.availability
        }
        fn request_verification(&self, _prompt: &str) -> OsVerificationOutcome {
            self.outcome.clone()
        }
    }

    #[test]
    fn unavailable_os_verifier_cannot_enable_lock() {
        let mut state = AppLockState::default();
        let unavail = StubVerifier {
            availability: OsVerifierAvailability::DeviceNotPresent,
            outcome: OsVerificationOutcome::Unavailable(OsVerifierAvailability::DeviceNotPresent),
        };
        let err = state.enable(&unavail);
        assert!(err.is_err());
        let snap = state.snapshot(unavail.check_availability());
        assert!(!snap.enabled);
        assert!(!snap.locked);
        assert_eq!(snap.live_db_disclosure, LIVE_DB_DISCLOSURE);
    }

    #[test]
    fn enable_lock_blocks_business_commands_allows_timer_and_cancel_stays_locked() {
        let mut state = AppLockState::default();
        let ok_verifier = StubVerifier {
            availability: OsVerifierAvailability::Available,
            outcome: OsVerificationOutcome::Verified,
        };
        let cancel_verifier = StubVerifier {
            availability: OsVerifierAvailability::Available,
            outcome: OsVerificationOutcome::Canceled,
        };

        assert!(state.enable(&ok_verifier).is_ok());
        assert!(state.lock(OsVerifierAvailability::Available).is_ok());
        assert!(state.is_locked());

        // Business data denied; public status & background timer allowed
        assert_eq!(
            state.authorize(CommandAuthClass::BusinessData),
            Err(PROFILE_LOCKED_ERROR)
        );
        assert!(state.authorize(CommandAuthClass::PublicStatus).is_ok());
        assert!(state
            .authorize(CommandAuthClass::BackgroundTimerSafe)
            .is_ok());

        // Canceled unlock keeps app locked
        assert!(state.unlock(&cancel_verifier).is_err());
        assert!(state.is_locked());

        // Verified unlock restores access
        assert!(state.unlock(&ok_verifier).is_ok());
        assert!(!state.is_locked());
        assert!(state.authorize(CommandAuthClass::BusinessData).is_ok());
    }

    #[test]
    fn the_preference_is_stored_only_after_verification_and_restores_locked() {
        let verified = StubVerifier {
            availability: OsVerifierAvailability::Available,
            outcome: OsVerificationOutcome::Verified,
        };
        let canceled = StubVerifier {
            availability: OsVerifierAvailability::Available,
            outcome: OsVerificationOutcome::Canceled,
        };
        let mut stored = Vec::new();
        let mut state = AppLockState::default();
        let mut change = |state: &mut AppLockState, on, verifier: &StubVerifier| {
            state.change_enabled(on, verifier, |value| {
                stored.push(value);
                Ok(())
            })
        };
        assert!(change(&mut state, true, &canceled).is_err());
        assert!(change(&mut state, true, &verified).is_ok());
        assert!(change(&mut state, false, &canceled).is_err());
        assert!(change(&mut state, false, &verified).is_ok());
        assert_eq!(stored, [true, false]);

        // A failed write leaves the running state as it was.
        assert!(state
            .change_enabled(true, &verified, |_| Err("disk full".to_owned()))
            .is_err());
        assert!(!state.snapshot(OsVerifierAvailability::Available).enabled);

        assert!(AppLockState::restored(true).is_locked());
        assert!(!AppLockState::restored(false).is_locked());
    }
}
