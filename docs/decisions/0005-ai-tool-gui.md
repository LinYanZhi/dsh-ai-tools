# 0005 — AI-tool GUI as a separate local console

Status: accepted

## Context

`ai-tool` is a headless CLI. Users want to see tool calls, permissions, switches and errors in one place. Putting a GUI into the core binary would add UI dependencies to every target and blur the execution contract.

Argus 0.7.0 shows a useful pattern: native Rust UI, immutable snapshots, read-only MCP, optional privileged service, and explicit permission states.

## Decision

Build `ai-tool-gui` as a separate Windows binary in the same workspace:

```text
ai-tool.exe        execution core + serve
ai-tool-gui.exe    local operator console
```

The GUI talks to `ai-tool serve` through a loopback `/events` memory ring. It does not execute shell commands directly and does not persist its own history.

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

Use **Tauri 2 + static HTML/CSS/JS** in `crates/ai-tool-gui`.

Why: the visual ceiling is close to a modern desktop console, the frontend is static (no Node/pnpm build), and the backend remains Rust. The final GUI is a single portable exe and uses the WebView2 runtime already present on Windows 10/11.

The earlier egui prototype was removed: it was fast to build but did not meet the visual bar.

## Data model

`serve` holds the latest 2,000 calls in memory and exposes `GET /events`. The GUI polls this endpoint and keeps only the current session in JS memory. `serve --no-event-file` disables the optional JSONL audit file.

## Alternatives considered

- egui: shipped as a prototype, rejected on visual quality.
- Tauri + Node frontend build: rejected for now; static assets avoid a Node build step.
- GPUI: closest to Argus, but high implementation cost; deferred.
- Embed GUI into `ai-tool`: rejected; core must stay headless and portable.

## Consequences

- New Tauri/WebView2 binary and static web assets.
- GUI requires a running `ai-tool serve`; auto-start is a later step.
- Controls require a separate auth/confirmation design.
