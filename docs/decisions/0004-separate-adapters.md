# 0004 — Product-specific adapters are separate binaries

Status: accepted

## Context

FlClash is a specialized desktop product with its own config layout and UI. Embedding it in the generic tool adds dependencies, product assumptions and maintenance burden to every target.

## Decision

Keep the core generic:

```text
ai-tool.exe          files/download/memory/ocr/desktop/browser/archive/proxy/dsh/serve/update
ai-tool-flclash.exe  FlClash-specific status/subscriptions/nodes
```

Adapters share the CLI/JSON conventions but are not linked into the core binary.

## Alternatives considered

- Put everything in `ai-tool`: rejected; violates generic-core goal.
- Generate a new JS script per product: rejected for reusable functionality.
- One universal plugin runtime: deferred; adapters are simpler and independently versionable.

## Consequences

- Install only the adapters the machine needs.
- Adapter output changes do not force a core release.
- Public core remains useful on machines without FlClash.
