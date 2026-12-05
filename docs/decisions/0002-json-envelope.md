# 0002 — JSON envelope and stable exit codes

Status: accepted

## Context

Agents need to parse results without screenshots or prose. Different commands returning different shapes makes orchestration fragile.

## Decision

Every tool returns one JSON object on stdout. Use exit code 0 for success, 1 for runtime error, 2 for usage, 3 for not found. Errors go to stderr. A future `--json` flag is reserved for compatibility.

## Alternatives considered

- Free-form text: rejected; impossible to branch reliably.
- One JSON schema per tool with no common envelope: rejected; makes cross-tool orchestration harder.
- Exit 0 with `ok:false`: rejected; masks failures in scripts.

## Consequences

- Output changes are breaking and need `docs/TOOL-CONTRACT.md` updates.
- Tests should assert both JSON shape and exit code.
