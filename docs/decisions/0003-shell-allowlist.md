# 0003 — Shell is explicit and opt-in

Status: accepted

## Context

`ai-tool serve` is reachable over a public relay in some deployments. An unrestricted shell behind a token is a remote-code-execution surface.

## Decision

Keep `shell` as a direct/local command, but expose it through `serve` only when the operator passes `--allow-shell`. Default `serve` is allowlisted and refuses `shell`. The flag is visible in the startup JSON and in `install-result.json`.

## Alternatives considered

- Remove shell entirely: rejected; deployment and one-off diagnostics need it.
- Enable shell by default in `serve`: rejected; token leak would become full host compromise.
- Separate remote-shell binary: viable later, but more moving parts for the current sandbox test.

## Consequences

- `--allow-shell` must never be enabled on an untrusted/public endpoint without TLS and a strong token.
- Tests cover both allowed and denied paths.
