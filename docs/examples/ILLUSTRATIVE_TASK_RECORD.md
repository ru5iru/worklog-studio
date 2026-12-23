# ILLUSTRATIVE — A native command input limit

> Illustrative example only. This is not a roadmap task, completed work, observed test result or evidence of a working native application.

Local acceptance: PENDING

## Objective and scope

Illustrate how a future task would document a bounded note-text command. Excludes implementation claims, real Jira data and task-state changes.

## Implementation

A real record would identify the exact Rust command and validator, its callers, the former behavior and the new error/success contract. This example intentionally names no fictitiously existing product symbols.

## Best practices followed

The expected practice is authoritative boundary validation in Rust, preventing forged IPC from bypassing a UI limit. A real record would cite the validator and boundary tests and explain the chosen byte/character metric.

## Decisions and alternatives

A simple bounded string check may be enough; a new schema library would need justification. The trade-off is the cost of extra dependencies versus reusable boundary contracts.

## Design patterns and principles

No pattern is required for one length rule. An existing command adapter delegates to a pure validator if that separation is already useful.

## Errors and vulnerabilities

Oversized note text could waste memory/storage. The proposed mitigation is an explicit native bound with at-limit/over-limit tests and safe errors. This is a hypothetical threat, not an observed vulnerability.

## Verification

NOT RUN. No native command or tests were executed for this illustrative example. A real record must list exact commands, environment, observed outputs and acceptance mapping.

## Exercised through

NOT RUN. A real task would enter valid and oversized notes through the native Notes UI, then send a forged IPC payload to verify server-side enforcement. It would record the actual entry point/input/output.

## Stand-ins introduced

This entire record is an explicitly labelled documentation illustration. It introduces no product stub, fake UI state or claimed feature.

## Documents affected

Only this example explains record quality. A real validator change would update INTERFACE_CONTRACTS.md and the owning task record.

## Transferable learning

Client validation improves feedback; native validation establishes the contract. Count the same unit on both sides and test multibyte text rather than assuming bytes equal characters.

## Risks and follow-ups

The actual limit, storage model and Unicode behavior must be decided by the real note task. Do not copy hypothetical PASS claims or mark a TODO task complete from this example.

## Handoff

Illustrative only; no branch, commit, approval or next-task eligibility is asserted.
