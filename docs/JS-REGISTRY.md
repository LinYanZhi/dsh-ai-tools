# JS / script registry

Every reusable or scheduled script must be listed here. One-off scripts are not listed.

Status values:

```text
replaced   native Rust command exists
candidate  should be replaced next
private    company-specific, keep out of public repo
external   third-party runtime, not ours
```

| Script / path | Purpose | Frequency | Status | Rust target |
|---|---|---|---|---|
| `my-skills/scripts/platforms/dsh/dsh-prompt.mjs` create/send/archive | create/send/archive DSH sessions | on demand | candidate | `ai-tool dsh create/send/archive` |
| `my-skills/scripts/platforms/dsh/dsh-schedules.mjs` | DSH schedules CRUD | on demand | candidate | `ai-tool dsh schedules` |
| `my-skills/scripts/platforms/dsh/dsh-sessions.mjs` list | DSH session inspection | daily | replaced for list | `ai-tool dsh list` |
| `my-skills/scripts/platforms/dsh/dsh-prompt.mjs` rename | DSH rename | on demand | replaced | `ai-tool dsh rename` |
| `dsh-mesh/scripts/mesh-delegate.mjs` | cross-machine delegation | daily | candidate | `ai-tool mesh delegate/status` |
| `dsh-mesh/tools/home2-bootstrap/*.mjs` | offline new-machine install | occasional | candidate | `ai-tool-setup` |
| `my-skills` memory migration scripts | SQLite import/audit | occasional | candidate | `ai-tool memory import/export/audit` |
| `dsh-mesh/scripts/self-update.mjs` | mesh update/verify | scheduled | candidate | `ai-tool mesh update/verify` |
| company business scripts (private) | Ozon/WB/Temu/Shopee flows | scheduled | private | private `ai-tool-business` |
| `browser-broker` plugin | browser profiles/CDP | daily | external | keep/reuse; do not rewrite until native browser is stable |

## Rule

- Adding a reusable script without adding a row here = incomplete work.
- A row moves to `replaced` only after the Rust command is tested and available.
- Keep secrets and company endpoints out of this file.
