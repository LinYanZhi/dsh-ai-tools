# Roadmap

## Phase 1 — Files (current)

- [x] `files find`
- [x] `files stat`
- [x] `files fingerprint` (FNV-1a, dedupe; SHA-256 later)
- [x] `files search` (text substring, bounded/skips binary)
- [ ] `files hash --algorithm sha256`
- [ ] path allowlist + audit log

## Phase 2 — Download (current)

- [x] HTTP download to temp file
- [x] SHA-256 verification
- [x] atomic rename
- [x] `download hash`
- [ ] resumable download
- [ ] progress events

## Phase 3 — Memory (current)

- [x] local SQLite store
- [x] `memory add`
- [x] `memory search`
- [x] `memory list`
- [x] `memory archive`
- [x] tags: `aud:*`, `org:*`, `dept:*`, `topic:*`, `sensitivity:*` (stored as strings)
- [ ] backup/export/import
- [ ] no plaintext credentials enforcement

## Phase 4 — OCR / Desktop (current)

- [x] `ocr read --window` via local desktop-vision sidecar
- [x] `ocr read --image` via native Windows OCR
- [x] `desktop windows` native Win32 enumeration
- [x] `desktop screenshot` native GDI capture to PNG
- [x] `desktop focus` native restore/foreground
- [x] `desktop uia` native UIA tree snapshot
- [x] `desktop uia-click` name-based UIA click (dry-run by default)
- [x] `desktop click` guarded (dry-run by default, `--yes` to execute)
- [x] text + coordinates output
- [ ] OCR window backend native (replace sidecar)
- [ ] UIA action (invoke/toggle/set-value)
- [ ] coordinate/DPI normalization

## Phase 5 — Browser (current)

- [x] `browser tabs --port`
- [x] `browser open --port --url`
- [x] `browser navigate --port --tab --url`
- [x] `browser screenshot --port --tab --out`
- [x] `browser click --port --tab --x --y [--yes]`
- [ ] reuse broker profiles without arbitrary JS
- [ ] DOM-based element find

## Phase 6 — DSH local RPC

- [x] `dsh list` (session/list)
- [x] `dsh rename` (session/rename, dry-run by default)
- [ ] dsh create/send/archive
- [ ] dsh schedules
- [ ] native cookie auth fallback for remote homes

## Phase 7 — Proxy / archive

- [x] `ai-tool proxy status` (WinINET/system proxy, PAC)
- [x] `ai-tool archive zip/unzip`
- [ ] browser launch helper with `--no-proxy-server` / bypass
- [ ] detect inherited sandbox/host proxy before browser automation
- [ ] never assume proxy is reachable from the target

## Phase 10 — GUI console

- [x] `ai-tool-gui` separate Tauri/WebView2 binary (P0 read-only, memory-only)
- [x] serve in-memory event ring + `/events` + `--no-event-file`
- [ ] permission toggles with typed confirmation + audit
- [ ] service restart / update controls
- [ ] history charts/alerts

## Phase 9 — Specialized adapters

- [x] `ai-tool-flclash` (separate binary, read-only subscriptions/nodes/status)
- [ ] `ai-tool-flclash` node select / speedtest / core on-off / subscription update (UI automation)
- [ ] adapter discovery/version contract
- [ ] keep adapters out of the generic `ai-tool` binary

## Phase 8 — Business adapters

Private repository only. Public repo must stay generic.
