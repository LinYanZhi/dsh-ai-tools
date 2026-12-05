# 0005 — AI-tool GUI as a separate local console

Status: proposed

## Context

`ai-tool` is a headless CLI. Users want to see tool calls, permissions, switches and errors in one place. Putting a GUI into the core binary would add UI dependencies to every target and blur the execution contract.

Argus 0.7.0 shows a useful pattern: native Rust UI, immutable snapshots, read-only MCP, optional privileged service, and explicit permission states.

## Decision

Build `ai-tool-gui` as a separate Windows binary in the same workspace:

```text
ai-tool.exe        execution core + serve
ai-tool-gui.exe    local operator console
```

The GUI talks to `ai-tool serve` over loopback with a short-lived token, or reads a local event store when the daemon is not running. It does not execute shell commands directly.

First release is **read-only**:

```text
Overview: calls, success rate, latency, errors, uptime
Tools:    list, schema, last used, danger level
Calls:    live/history table, detail drawer, filters
Permissions: read-only status (no toggles yet)
Endpoints: serve/frpc/port/version status
Logs:     audit trail
```

Permission switches and restart/update controls come in a later phase, with typed confirmation and an audit record.

## UI stack

Use `egui`/`eframe` for the first implementation, in `crates/ai-tool-gui`.

Why: pure Rust, one binary, no Node/WebView at runtime, fast iteration. The UI is a separate crate, so it can be replaced by GPUI/Slint later without changing the event API.

## Event model

Add an event store (`rusqlite` or append-only JSONL) with one record per call:

```text
ts, caller, tool, args_redacted, duration_ms, exit_code, ok, error_class
```

Secrets and full paths are redacted. The GUI subscribes through `/events` (SSE) or polls the store.

## Alternatives considered

- Embed GUI into `ai-tool`: rejected; core must stay headless and portable.
- Tauri + web frontend: better visual ceiling, but adds WebView2 and a Node build chain; deferred.
- GPUI: closest to Argus, but high implementation cost; deferred.
- No GUI: rejected; permissions and audit visibility are becoming a real operational need.

## Consequences

- New crate and event schema; core gains a small event writer, not UI code.
- Read-only first avoids turning the GUI into a high-risk remote control.
- Controls require a separate auth/confirmation design.
