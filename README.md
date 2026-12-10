# Linux Brain

**A local-first, read-only system diagnostics assistant for Linux.**

Linux Brain collects useful facts about a Linux computer and presents them in a readable text report or machine-readable JSON. Its diagnostic core uses Linux system interfaces and avoids tying the application to one distribution or package manager.

> **Project status: early development.** Version 0.3.0 expands the diagnostic foundation. It is not a repair tool, and broad compatibility still requires testing on real distributions and hardware.

## What this version collects

- Distribution name, hostname, kernel release, architecture, and uptime.
- CPU model, logical processor count, and system load averages.
- RAM and swap totals and availability.
- Mounted filesystem capacity and usage (using the optional `df` utility).
- Network interface state, MAC address, MTU, and byte counters.
- Service-manager detection and running systemd service names when systemd is available.
- PCI graphics devices and their bound kernel drivers.
- Text and JSON reports, printed to the terminal or saved to a path you choose.

Unavailable data is reported as unavailable rather than treated as a fatal error. Some fields depend on `/proc`, `/sys`, permissions, or optional system utilities.

## Safety and privacy

- The diagnostic modules are designed for read-only inspection.
- Linux Brain does not install packages, load kernel modules, change boot settings, modify services, edit configuration, or repair filesystems.
- It does not require root privileges for its normal diagnostic run. Running as root is not recommended.
- No telemetry, cloud reporting, or network upload is implemented.
- Reports may expose hardware identifiers, hostnames, mount points, MAC addresses, and service names. Review reports before sharing them.
- Filesystem information is queried through `df`; service information is queried through `systemctl` only when a systemd runtime is detected. Both are read-only queries.

## Linux-only support

Linux Brain is intended for Linux operating systems only, not Windows or macOS. It uses common Linux interfaces such as `/etc/os-release`, `/proc`, and `/sys`. Optional utilities and service managers vary by distribution. The application must not claim a distribution is fully supported until it has been tested there.

## Requirements

- A Linux distribution.
- Rust toolchain with Cargo (Rust 1.70 or newer is the intended baseline).
- Optional: `df` for filesystem usage; `systemctl` for listing running systemd services.

There are no third-party Rust crate dependencies.

## Build and run

```bash
cargo build --release
./target/release/linux-brain
```

JSON output:

```bash
./target/release/linux-brain --json
```

Save a text report:

```bash
./target/release/linux-brain --output system-report.txt
```

Save JSON:

```bash
./target/release/linux-brain --json --output system-report.json
```

Show help and version:

```bash
./target/release/linux-brain --help
./target/release/linux-brain --version
```

## Project structure

```text
linux-brain/
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── report.rs
│   └── diagnostics/
│       ├── mod.rs
│       ├── system.rs
│       ├── cpu.rs
│       ├── memory.rs
│       ├── storage.rs
│       ├── network.rs
│       ├── services.rs
│       └── gpu.rs
├── tests/
├── Cargo.toml
├── LICENSE
└── CONTRIBUTING.md
```

Each diagnostic module is independent. New collectors should return structured data, handle missing interfaces gracefully, avoid shell invocation where a standard Linux interface is sufficient, and never perform system changes.

## Development checks

Run these checks on a Linux development machine:

```bash
cargo fmt -- --check
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

Test distribution-specific behavior in disposable virtual machines where possible. A compatibility claim must be based on recorded test results, not assumptions.

## Open source

Linux Brain is released under the MIT License. See [LICENSE](LICENSE). Contributions should include clear documentation and tests, preserve read-only defaults, avoid unnecessary dependencies, and never introduce silent privileged or destructive actions.

## Roadmap

1. Stabilize and test the diagnostic data model and report format.
2. Add distribution capability detection and a documented test matrix.
3. Add more read-only diagnostics, such as battery, sensors, boot logs, and package-manager status, where safe and portable.
4. Improve report filtering and export formats.
5. Consider optional recovery workflows only after diagnostics are reliable and recovery safety has been designed and reviewed.

**Linux Brain: understand the problem before trying to fix it.**
