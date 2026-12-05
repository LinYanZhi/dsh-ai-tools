# Roadmap

## Phase 1 — Files (current)

- [x] `files find`
- [x] `files stat`
- [x] `files fingerprint` (FNV-1a, dedupe; SHA-256 later)
- [ ] `files hash --algorithm sha256`
- [ ] `files search` (content search)
- [ ] path allowlist + audit log

## Phase 2 — Download

- [ ] resumable HTTP download
- [ ] checksum verification
- [ ] progress events
- [ ] safe temp-file + atomic rename

## Phase 3 — Memory

- [ ] local SQLite memory store
- [ ] tags: `aud:*`, `org:*`, `dept:*`, `topic:*`, `sensitivity:*`
- [ ] search by tag and keyword
- [ ] backup/export/import
- [ ] no plaintext credentials; pointers only

## Phase 4 — OCR / Desktop

- [ ] window list and screenshot
- [ ] local OCR (Rust ONNX or system OCR)
- [ ] UIA element lookup and verified actions
- [ ] coordinate/DPI normalization

## Phase 5 — Browser

- [ ] CDP wrapper
- [ ] reuse existing browser profile
- [ ] no arbitrary JS by default
- [ ] tab/screenshot/navigation primitives

## Phase 6 — Business adapters

Private repository only. Public repo must stay generic.
