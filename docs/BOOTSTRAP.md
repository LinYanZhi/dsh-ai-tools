# Bootstrap / zero-touch setup

## Existing tool

`dsh-mesh/tools/home2-bootstrap/` is the current new-machine package:

- offline USB package
- bundled Node runtime (no Node on target)
- double-click `.cmd` + UAC
- local state machine, retries, self-check
- preconfigured mesh tokens
- estimated package: 4.6 GB raw, 1.1–1.4 GB compressed

It is **not** part of `ai-tool` and is not a public-network auto-deployer.

## Decision

Use a **separate** binary:

```text
ai-tool-setup.exe    one-time bootstrap, requires admin
ai-tool.exe          daily tool, no admin
```

Reasons:

- least privilege: daily tool never needs admin
- setup can be signed and shipped separately
- setup can be replaced/re-run without touching the daily tool
- the public repo stays generic; company payload stays private

## What "strong" means

We will implement:

```text
one UAC prompt
visible progress
signed binary (or pinned SHA-256 for offline use)
allowlisted actions
TLS enrollment token
audit log
uninstall
```

We will **not** implement:

```text
hiding from the user
AV evasion
credential theft
silent persistence
unrestricted remote shell
```

That is malware behavior, not a deployment tool.

## Target flow

```text
double-click ai-tool-setup.exe
  -> UAC once
  -> preflight (OS, arch, disk, network, admin)
  -> download/verify manifest + payload
  -> install ai-tool.exe + config
  -> register service or scheduled task
  -> enroll with relay using one-time token
  -> self-check
  -> report success/failure
  -> uninstall entry
```

If online enrollment fails:

```text
fall back to offline package (home2-bootstrap)
or show a one-time enrollment code
```

## Required server side

```text
relay endpoint (HTTPS)
device enrollment token (one-time, short TTL)
manifest with SHA-256 per artifact
revocation / re-enroll
audit log
```

The target initiates outbound TLS only; no inbound port.

## Status

- [x] architecture decision
- [x] `ai-tool-setup plan`
- [x] `ai-tool-setup preflight`
- [x] `ai-tool serve` (token-authenticated, allowlisted subcommands)
- [x] `ai-tool-setup install` (copy exes + token + frpc.toml + agent up + logon autostart)
- [ ] service mode (not needed: logon autostart + loopback serve)
- [ ] relay enrollment
- [ ] updater/uninstaller
- [ ] code signing
