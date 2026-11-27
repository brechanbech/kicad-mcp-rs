# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `KICAD_CLI` environment variable: the path of the `kicad-cli` to run, for installs that
  don't put it on `PATH` (macOS app bundle, Windows, Linux Flatpak). Unset or empty means
  `kicad-cli` from `PATH`, as before. The server logs its choice at startup and warns when
  `KICAD_CLI` does not name a file.
- `KicadCli::program()` in `kicad-access`, returning the program a handle runs.

### Fixed

- Errors from a tool now include their cause. A `kicad-cli` that could not be started used
  to report only "kicad-cli invocation failed". It now names the program and the OS
  error, for example `could not start \`/x/kicad-cli\`: No such file or directory`.
- Nothing was logged under the default filter. It named the crates, but every event uses
  an explicit `kicad_mcp.*` or `kicad.*` target. The default is now
  `kicad_mcp=info,kicad.=info,kicad_access=info`; `RUST_LOG` still overrides it.

### Changed

- `rmcp` 3.12 (from 3.11), built with `default-features = false`. chrono, which is
  unmaintained (RUSTSEC-2026-0543), is no longer in the dependency tree, with any feature
  set. Tools and protocol behaviour are unchanged.
- README: the protocol-version section described `rmcp` 1.7 and MCP `2025-11-25`. It now
  describes `rmcp` 3 and MCP `2026-07-28`.

## [0.1.0] - 2026-06-14

First working release — an MCP server for inspecting and validating KiCad PCB designs,
validated end-to-end against KiCad 10.0.3.

### Added

- **MCP server** over stdio (`rmcp` 1.7), speaking MCP `2025-11-25` and negotiating down
  to `2025-06-18` / `2025-03-26` / `2024-11-05` for older clients.
- **Three-crate workspace**: `kicad-access` (KiCad backends), `kicad-checks` (pure
  validation logic — no I/O, no KiCad dependency), `kicad-mcp-server` (rmcp wiring).
- **Tools**: `run_drc` and `quality_gate` (default/`cli` build), `summarize_board`
  (`--features files`), `kicad_version` (`--features ipc`).
- **`files` backend** (`kiutils-rs`, headless): board summary (footprints, nets, copper
  layers) and fab geometry (min trace width, drill, annular ring).
- **`cli` backend** (`kicad-cli`): DRC (JSON report) and Gerber export.
- **`ipc` backend** (`kicad-ipc-rs`): live connection to a running KiCad 10 GUI and a
  version query.
- **`kicad-checks`**: DFM gates (`MinTraceWidth`, `MinDrill`, `MinAnnularRing`), a typed
  DRC-report model that folds findings into gate outcomes, and an aggregated pass/fail
  `QualityReport`.

### Security

- `unsafe` forbidden workspace-wide; client-supplied board paths validated before they
  reach `kicad-cli`; subprocess arguments passed without a shell. See [`SECURITY.md`](SECURITY.md)
  for the trust model and the prompt-injection boundary.

### Infrastructure

- Forgejo Actions CI and a matching local pre-push hook (fmt, clippy `-D warnings`,
  tests, `cargo deny`); licenses and advisories enforced by `cargo deny`.

[0.1.0]: https://codeberg.org/brechanbech/kicad-mcp-rs/releases/tag/v0.1.0
