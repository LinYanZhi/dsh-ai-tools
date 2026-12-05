# Rust-first policy

Keywords:

```text
Rust-first
tool-first
磨刀不误砍柴工
99% work through ai-tool
```

## Rule

- Prefer an existing `ai-tool` subcommand.
- If missing, add a Rust subcommand/crate with tests.
- Do not write a new JS/Node/Python script for a repeatable task.
- A one-off script is allowed only when:
  - it runs once,
  - is not committed,
  - is not reused,
  - does not enter a scheduled/business flow.
- Any script that will be reused, scheduled, cross-session, or cross-machine must be registered in [JS-REGISTRY.md](JS-REGISTRY.md) and scheduled for Rust replacement.
- Company-specific logic stays in a private adapter/repo; the public toolbox stays generic.

## Build/verify loop

```text
edit on HOME2
build/test on HOME1 (Rust + MSVC)
copy exe back to HOME2
record size/hash
```

## New tool checklist

- [ ] JSON output
- [ ] dry-run for mutations
- [ ] `--yes` for real writes
- [ ] no arbitrary shell
- [ ] tests
- [ ] README/ROADMAP
- [ ] build on HOME1
- [ ] package/location record
