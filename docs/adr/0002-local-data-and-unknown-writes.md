# ADR-0002 — Local SQLite state and explicit unknown Jira outcomes

Status: Proposed implementation design.
Date: 2026-12-23.
Owner approval: stack direction accepted; detailed recovery and retention UX require task-gate review.

## Context

Local conveniences and timer need restart persistence. Jira mutations can commit before a response is lost. Split uses multiple remote steps. A local transaction cannot atomically commit with Jira.

## Options

Browser storage violates the native business/storage boundary. Flat JSON is simple for tiny preferences but complicates scoped cache/journal/migration transactions. SQLite fits structured local state. An automatic offline queue adds replay ambiguity and is deferred.

## Decision and rationale

Use rusqlite/SQLite behind native repositories; OS store holds tokens. Namespace data by account and model assigned membership separately from entities. Journal prepared/sending/confirmed/rejected/unknown outcomes, including known split IDs. Require explicit reconciliation of unknown writes. Completion markers require all requests to succeed and generation checks guard erasure/account changes.

## Consequences

Adds migrations/recovery work but makes interrupted state inspectable. Logical erasure is not forensic deletion. Journaling improves recoverability but cannot guarantee exactly-once Jira writes. Account scoping and DST handling refine reference behavior and need explicit product review.

## Verification and review

JWD-007/JWD-013/JWD-024/JWD-030/JWD-044/JWD-048 exercise temporary databases, lost responses and recovery. No database feature exists in the starter.
