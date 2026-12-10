# Changelog

## 0.3.0 — Diagnostic engine expansion

- Added CPU model, logical processor count, and load averages.
- Added RAM and swap information from `/proc/meminfo`.
- Added mounted filesystem capacity and usage through read-only `df` queries.
- Added network interface state, MAC address, MTU, and byte counters.
- Added service-manager detection and running systemd service listing.
- Expanded text and JSON reports to include all diagnostic modules.
- Kept the application local-first, dependency-free, and read-only.
- Updated documentation and contributor guidance.

**Validation note:** The source archive structure was checked. Rust formatting, compilation, tests, and Clippy still need to be run on a Linux machine with the Rust toolchain installed.
