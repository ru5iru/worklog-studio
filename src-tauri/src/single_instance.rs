//! Windows single-instance OS mutex and Named Pipe focus routing (JWD-089).
//!
//! Acquires an OS-kernel mutex before Tauri, SQLite, timers, or publishers start.
//! Duplicate launches signal the primary instance over a local Windows Named Pipe
//! (zero TCP/HTTP relay) and exit cleanly. Crash/kill releases both kernel objects.

use interprocess::local_socket::{prelude::*, GenericNamespaced, ListenerOptions, Stream};
use single_instance::SingleInstance;
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use worklog_core::instance::{validate_instance_scope, DEFAULT_INSTANCE_SCOPE};

const FOCUS_REQUEST: &[u8] = b"focus\n";
const FOCUS_ACK: &str = "focused";
const SCOPE_ENV_VAR: &str = "WORKLOG_STUDIO_INSTANCE_SCOPE";

/// Resolves the active instance scope (default in production; sanitized env override for isolated tests).
pub fn resolve_instance_scope() -> String {
    match std::env::var(SCOPE_ENV_VAR) {
        Ok(raw) => {
            validate_instance_scope(&raw).unwrap_or_else(|_| DEFAULT_INSTANCE_SCOPE.to_owned())
        }
        Err(_) => DEFAULT_INSTANCE_SCOPE.to_owned(),
    }
}

fn mutex_name(scope: &str) -> String {
    format!("Local\\cc.rusiru.worklogstudio.instance.{scope}")
}

fn pipe_name(scope: &str) -> String {
    format!("cc.rusiru.worklogstudio.focus.{scope}")
}

/// Result of attempting to acquire primary single-instance startup ownership.
pub enum StartupOwnership {
    /// This process owns the OS mutex and may initialize storage and UI.
    Primary(PrimaryInstanceGuard),
    /// Another process already owns the OS mutex; focus signal was sent (best-effort) and this process must exit.
    SecondarySignaled { delivered: bool },
}

/// RAII handle holding the OS-kernel single-instance mutex for the lifetime of the primary process.
pub struct PrimaryInstanceGuard {
    scope: String,
    _mutex: SingleInstance,
    stop: Arc<AtomicBool>,
}

impl PrimaryInstanceGuard {
    pub fn scope(&self) -> &str {
        &self.scope
    }

    /// Starts the local Named Pipe listener that routes duplicate-launch focus requests to `on_focus`.
    pub fn start_focus_listener<F>(&self, on_focus: F) -> Result<(), String>
    where
        F: Fn() + Send + 'static,
    {
        let ns_name = pipe_name(&self.scope)
            .to_ns_name::<GenericNamespaced>()
            .map_err(|err| format!("Failed to construct instance pipe name: {err}"))?;
        let listener = ListenerOptions::new()
            .name(ns_name)
            .create_sync()
            .map_err(|err| format!("Failed to bind instance focus pipe: {err}"))?;
        let stop_flag = Arc::clone(&self.stop);

        thread::Builder::new()
            .name("worklog-single-instance-pipe".to_owned())
            .spawn(move || {
                for incoming in listener.incoming() {
                    if stop_flag.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(stream) = incoming else {
                        continue;
                    };
                    let mut reader = BufReader::new(stream);
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_ok() && line.trim() == "focus" {
                        on_focus();
                        let _ = reader.get_mut().write_all(b"focused\n");
                        let _ = reader.get_mut().flush();
                    }
                }
            })
            .map_err(|err| format!("Failed to spawn instance focus thread: {err}"))?;

        Ok(())
    }
}

impl Drop for PrimaryInstanceGuard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Connect once to unblock any pending blocking accept() on shutdown.
        if let Ok(ns_name) = pipe_name(&self.scope).to_ns_name::<GenericNamespaced>() {
            let _ = Stream::connect(ns_name);
        }
    }
}

/// Acquires single-instance ownership or signals the existing primary process.
pub fn acquire_or_signal(scope: &str) -> Result<StartupOwnership, String> {
    let valid_scope = validate_instance_scope(scope).map_err(str::to_owned)?;
    let mutex = SingleInstance::new(&mutex_name(&valid_scope))
        .map_err(|err| format!("Failed to acquire single-instance OS mutex: {err}"))?;

    if mutex.is_single() {
        Ok(StartupOwnership::Primary(PrimaryInstanceGuard {
            scope: valid_scope,
            _mutex: mutex,
            stop: Arc::new(AtomicBool::new(false)),
        }))
    } else {
        let delivered = signal_primary_focus(&valid_scope);
        Ok(StartupOwnership::SecondarySignaled { delivered })
    }
}

fn signal_primary_focus(scope: &str) -> bool {
    for _ in 0..10 {
        let Ok(ns_name) = pipe_name(scope).to_ns_name::<GenericNamespaced>() else {
            return false;
        };
        if let Ok(stream) = Stream::connect(ns_name) {
            let mut reader = BufReader::new(stream);
            if reader.get_mut().write_all(FOCUS_REQUEST).is_ok() && reader.get_mut().flush().is_ok()
            {
                let mut reply = String::new();
                if reader.read_line(&mut reply).is_ok() && reply.trim() == FOCUS_ACK {
                    return true;
                }
            }
        }
        thread::sleep(Duration::from_millis(40));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{acquire_or_signal, StartupOwnership};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    #[test]
    fn primary_acquires_duplicate_signals_and_drop_releases_ownership() {
        let scope = format!("unit-jwd089-{}", std::process::id());
        let focus_hits = Arc::new(AtomicUsize::new(0));

        let first = acquire_or_signal(&scope);
        assert!(matches!(first, Ok(StartupOwnership::Primary(_))));
        if let Ok(StartupOwnership::Primary(guard)) = first {
            let counter = Arc::clone(&focus_hits);
            assert!(guard
                .start_focus_listener(move || {
                    counter.fetch_add(1, Ordering::SeqCst);
                })
                .is_ok());

            let second = acquire_or_signal(&scope);
            assert!(matches!(
                second,
                Ok(StartupOwnership::SecondarySignaled { delivered: true })
            ));
            assert_eq!(focus_hits.load(Ordering::SeqCst), 1);

            drop(guard);
        }

        // After primary guard drops (or process exits/crashes), ownership is safely released.
        let relaunch = acquire_or_signal(&scope);
        assert!(matches!(relaunch, Ok(StartupOwnership::Primary(_))));
    }
}
