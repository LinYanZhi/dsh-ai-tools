# 0001 — Rust-first execution layer

Status: accepted

## Context

AI-generated scripts are fast to write but hard to audit, test and roll back. Repeating the same glue code causes drift and black-window/UX regressions.

## Decision

Use Rust for deterministic execution tools. Keep DSH's Node agent/runtime as the control plane. Prefer a subcommand over a generated script.

## Alternatives considered

- Continue writing JS/Python per task: rejected; no stable contract or audit trail.
- Rewrite DSH itself in Rust: rejected for now; too large and not required to get stable tools.
- Use a workflow engine without a local binary: rejected; target machines may have no Node/Python/Rust.

## Consequences

- New repeatable task must become a Rust command with tests.
- One-off scripts are still allowed but must not enter a scheduled/business flow.
- Builds require a Windows Rust toolchain.
