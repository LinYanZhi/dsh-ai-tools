# Security

## Scope

This is a local Windows tool. It is **not a sandbox** and must not be used as the only control for untrusted code or untrusted input.

## Trust boundaries

- `ai-tool serve` uses a bearer token and an allowlist. `--allow-shell` is a deliberate remote-code-execution capability; never expose it on an untrusted network without TLS and a strong token.
- `ai-tool update` trusts a caller-supplied URL plus SHA-256. The hash is mandatory; a compromised hash is a compromised update.
- `ai-tool-setup` may run with user/admin rights. Review the package before running it.
- `ai-tool-flclash` is read-only for now; it reads local FlClash configuration and never prints subscription URLs.

## Do not commit

```text
tokens or passwords
subscription URLs
private endpoints or internal IPs
.company/private business logic
```

The public repository intentionally contains no credentials or company data.

## Reporting

Use a private GitHub security advisory or contact the repository owner directly. Do not post secrets in an issue.

## Support

Windows 10/11 x64 only. The project is provided as-is; review the code and test in a disposable environment before using it on a production machine.
