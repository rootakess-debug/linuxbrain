# Contributing to Linux Brain

Thank you for considering a contribution.

## Principles

- Linux-only scope; do not add Windows or macOS support.
- Keep diagnostics local and read-only by default.
- Do not require root for ordinary diagnostics.
- Do not add telemetry, uploads, or external network calls without an explicit project decision and user opt-in design.
- Keep distribution-specific behavior isolated and document its requirements.
- Handle missing files, commands, permissions, and unsupported environments gracefully.
- Never silently modify services, packages, boot settings, drivers, filesystems, or user configuration.

## Before submitting

Run:

```bash
cargo fmt -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Include tests for parsing and edge cases. Test on a virtual machine when a change touches distribution-specific or system-level behavior.

## Bug reports

Include the Linux distribution and version, kernel release, command used, and relevant error output. Remove hostnames, MAC addresses, usernames, serial numbers, IP addresses, and other private details before posting diagnostic reports.

Never include passwords, private keys, access tokens, or other secrets.
