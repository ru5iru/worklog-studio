//! Provider adapter contract test suite (JWD-059).
//!
//! Runs the exact same contract assertions against BOTH a Jira-shaped fake adapter
//! and a non-Jira synthetic second provider (`synthetic-tracker`) with non-Jira IDs
//! and unsupported capabilities.

use worklog_core::contracts::{AppError, AppErrorCode, AppResult, ErrorGuidance};
use worklog_core::provider::{
    AssignedIssuesPage, ExternalWorkItem, ProviderCapabilities, ProviderDescriptor,
    ProviderMutationOutcome, ProviderRegistry, RemoteWorklogItem, VerifiedAccountIdentity,
    WorkItemTransition, WorklogProvider, WriteAuthorizationToken,
};

struct JiraShapedFakeProvider;

impl WorklogProvider for JiraShapedFakeProvider {
    fn provider_kind(&self) -> &'static str {
        "jira_cloud"
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_jql_search: true,
            supports_direct_lookup: true,
            supports_worklog_reads: true,
            supports_worklog_writes: true,
            supports_estimates: true,
            supports_transitions: true,
        }
    }

    fn verify_identity(&self) -> AppResult<VerifiedAccountIdentity> {
        Ok(VerifiedAccountIdentity {
            provider_kind: "jira_cloud".to_owned(),
            resource_id: "https://example.atlassian.net".to_owned(),
            verified_user_id: "acct-jira-1".to_owned(),
            display_name: "Jira Synthetic User".to_owned(),
            safe_email_hint: Some("u***@example.com".to_owned()),
        })
    }

    fn fetch_assigned_issues_page(
        &self,
        connection_id: &str,
        _jql_or_filter: &str,
        _page_token: Option<&str>,
    ) -> AppResult<AssignedIssuesPage> {
        Ok(AssignedIssuesPage {
            items: vec![ExternalWorkItem {
                connection_id: connection_id.to_owned(),
                item_key: "PROJ-42".to_owned(),
                summary: "Implement bounded transport".to_owned(),
                status_name: "In Progress".to_owned(),
                priority_name: Some("High".to_owned()),
                due_date: Some("2026-12-31".to_owned()),
                updated_at: Some("2026-12-26T10:00:00Z".to_owned()),
                assignee_name: Some("Jira Synthetic User".to_owned()),
                original_estimate_secs: Some(14_400),
                remaining_estimate_secs: Some(7_200),
                time_spent_secs: Some(7_200),
                browse_url: Some("https://example.atlassian.net/browse/PROJ-42".to_owned()),
            }],
            next_page_token: None,
            is_last: true,
        })
    }

    fn fetch_issue_by_key(
        &self,
        connection_id: &str,
        item_key: &str,
    ) -> AppResult<ExternalWorkItem> {
        Ok(ExternalWorkItem {
            connection_id: connection_id.to_owned(),
            item_key: item_key.to_owned(),
            summary: "Direct lookup item".to_owned(),
            status_name: "To Do".to_owned(),
            priority_name: None,
            due_date: None,
            updated_at: None,
            assignee_name: None,
            original_estimate_secs: None,
            remaining_estimate_secs: None,
            time_spent_secs: None,
            browse_url: Some(format!("https://example.atlassian.net/browse/{item_key}")),
        })
    }

    fn fetch_worklogs_page(
        &self,
        item_key: &str,
        _start_at: u32,
    ) -> AppResult<(Vec<RemoteWorklogItem>, bool)> {
        Ok((
            vec![RemoteWorklogItem {
                remote_worklog_id: "10001".to_owned(),
                item_key: item_key.to_owned(),
                author_id: "acct-jira-1".to_owned(),
                started_utc: "2026-12-26T09:00:00Z".to_owned(),
                duration_secs: 1800,
                description: "Synthetic remote worklog".to_owned(),
            }],
            true,
        ))
    }

    fn create_worklog(
        &self,
        _item_key: &str,
        _started_utc: &str,
        _duration_secs: u32,
        _description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::Confirmed {
            remote_worklog_id: "10002".to_owned(),
        })
    }

    fn update_worklog(
        &self,
        _item_key: &str,
        remote_worklog_id: &str,
        _started_utc: &str,
        _duration_secs: u32,
        _description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::Confirmed {
            remote_worklog_id: remote_worklog_id.to_owned(),
        })
    }

    fn delete_worklog(
        &self,
        _item_key: &str,
        remote_worklog_id: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::Confirmed {
            remote_worklog_id: remote_worklog_id.to_owned(),
        })
    }

    fn list_transitions(&self, _item_key: &str) -> AppResult<Vec<WorkItemTransition>> {
        Ok(vec![WorkItemTransition {
            transition_id: "31".to_owned(),
            name: "Done".to_owned(),
        }])
    }
}

/// Non-Jira synthetic second provider used strictly in contract tests (non-Jira IDs, no transitions/estimates).
struct SyntheticNonJiraProvider;

impl WorklogProvider for SyntheticNonJiraProvider {
    fn provider_kind(&self) -> &'static str {
        "synthetic_tracker"
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            supports_jql_search: false,
            supports_direct_lookup: true,
            supports_worklog_reads: true,
            supports_worklog_writes: true,
            supports_estimates: false,
            supports_transitions: false,
        }
    }

    fn verify_identity(&self) -> AppResult<VerifiedAccountIdentity> {
        Ok(VerifiedAccountIdentity {
            provider_kind: "synthetic_tracker".to_owned(),
            resource_id: "workspace://non-jira-org".to_owned(),
            verified_user_id: "usr_998877".to_owned(),
            display_name: "Non-Jira User".to_owned(),
            safe_email_hint: None,
        })
    }

    fn fetch_assigned_issues_page(
        &self,
        connection_id: &str,
        _jql_or_filter: &str,
        _page_token: Option<&str>,
    ) -> AppResult<AssignedIssuesPage> {
        Ok(AssignedIssuesPage {
            items: vec![ExternalWorkItem {
                connection_id: connection_id.to_owned(),
                item_key: "TRK/9001".to_owned(),
                summary: "Non-Jira item with slash ID".to_owned(),
                status_name: "Active".to_owned(),
                priority_name: None,
                due_date: None,
                updated_at: None,
                assignee_name: None,
                original_estimate_secs: None,
                remaining_estimate_secs: None,
                time_spent_secs: None,
                browse_url: None,
            }],
            next_page_token: None,
            is_last: true,
        })
    }

    fn fetch_issue_by_key(
        &self,
        connection_id: &str,
        item_key: &str,
    ) -> AppResult<ExternalWorkItem> {
        Ok(ExternalWorkItem {
            connection_id: connection_id.to_owned(),
            item_key: item_key.to_owned(),
            summary: "Direct non-Jira item".to_owned(),
            status_name: "Queued".to_owned(),
            priority_name: None,
            due_date: None,
            updated_at: None,
            assignee_name: None,
            original_estimate_secs: None,
            remaining_estimate_secs: None,
            time_spent_secs: None,
            browse_url: None,
        })
    }

    fn fetch_worklogs_page(
        &self,
        item_key: &str,
        _start_at: u32,
    ) -> AppResult<(Vec<RemoteWorklogItem>, bool)> {
        Ok((
            vec![RemoteWorklogItem {
                remote_worklog_id: "wl_abc_1".to_owned(),
                item_key: item_key.to_owned(),
                author_id: "usr_998877".to_owned(),
                started_utc: "2026-12-26T09:00:00Z".to_owned(),
                duration_secs: 900,
                description: "Non-Jira entry".to_owned(),
            }],
            true,
        ))
    }

    fn create_worklog(
        &self,
        _item_key: &str,
        _started_utc: &str,
        _duration_secs: u32,
        _description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::NeedsChecking {
            reason: "Synthetic network timeout after send".to_owned(),
        })
    }

    fn update_worklog(
        &self,
        _item_key: &str,
        _remote_worklog_id: &str,
        _started_utc: &str,
        _duration_secs: u32,
        _description: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::Rejected {
            error: AppError::new(
                AppErrorCode::Conflict,
                ErrorGuidance::ResolveConflict,
                "Synthetic remote conflict",
                None,
            ),
        })
    }

    fn delete_worklog(
        &self,
        _item_key: &str,
        remote_worklog_id: &str,
        auth: &WriteAuthorizationToken,
    ) -> AppResult<ProviderMutationOutcome> {
        auth.validate()?;
        Ok(ProviderMutationOutcome::Confirmed {
            remote_worklog_id: remote_worklog_id.to_owned(),
        })
    }
}

fn assert_provider_contract(provider: &dyn WorklogProvider, sample_key: &str) {
    let ident = provider.verify_identity();
    assert!(ident.is_ok());
    if let Ok(id) = ident {
        assert_eq!(id.provider_kind, provider.provider_kind());
        assert!(!id.resource_id.is_empty());
        assert!(!id.verified_user_id.is_empty());
    }

    let page = provider.fetch_assigned_issues_page("conn-1", "", None);
    assert!(page.is_ok());
    if let Ok(p) = page {
        assert!(p.is_last);
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.items[0].connection_id, "conn-1");
    }

    let direct = provider.fetch_issue_by_key("conn-1", sample_key);
    assert!(matches!(direct, Ok(ref item) if item.item_key == sample_key));

    let wl_page = provider.fetch_worklogs_page(sample_key, 0);
    assert!(matches!(wl_page, Ok((ref rows, true)) if !rows.is_empty()));

    // Missing write authorization must be rejected
    let bad_auth = WriteAuthorizationToken {
        local_id: "".to_owned(),
        expected_revision: 0,
        approval_hash: "".to_owned(),
        attempt_id: "".to_owned(),
    };
    assert!(provider
        .create_worklog(sample_key, "2026-12-26T09:00:00Z", 600, "test", &bad_auth)
        .is_err());

    let ok_auth = WriteAuthorizationToken {
        local_id: "wlg-1".to_owned(),
        expected_revision: 1,
        approval_hash: "sha256-ok".to_owned(),
        attempt_id: "att-1".to_owned(),
    };
    assert!(provider
        .create_worklog(sample_key, "2026-12-26T09:00:00Z", 600, "test", &ok_auth)
        .is_ok());

    // Capability-gated optional transitions
    let trans = provider.list_transitions(sample_key);
    if provider.capabilities().supports_transitions {
        assert!(trans.is_ok());
    } else {
        assert!(matches!(
            trans,
            Err(AppError {
                code: AppErrorCode::UnsupportedCapability,
                ..
            })
        ));
    }
}

#[test]
fn jira_and_non_jira_providers_pass_identical_contract_suite() {
    assert_provider_contract(&JiraShapedFakeProvider, "PROJ-42");
    assert_provider_contract(&SyntheticNonJiraProvider, "TRK/9001");

    let mut reg = ProviderRegistry::with_defaults();
    assert!(reg.get("jira_cloud").is_some());
    reg.register(ProviderDescriptor {
        kind: "synthetic_tracker",
        display_name: "Synthetic Tracker (Test Only)",
        capabilities: SyntheticNonJiraProvider.capabilities(),
    });
    assert_eq!(reg.list().len(), 2);
}
