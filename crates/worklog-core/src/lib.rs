//! UI-independent application core boundary.
//!
//! This starter contains metadata only. Jira, worklog, timer, storage and
//! reporting behavior are specified in docs/TASKS.json and not implemented.

/// Where the future authoritative application rules execute.
pub const BUSINESS_LOGIC_RUNTIME: &str = "rust";

/// Explicitly identifies the current pre-development state.
pub const STARTER_KIND: &str = "starter";
