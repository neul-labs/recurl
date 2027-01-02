# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- A bad `RECURL_ENGINE_PATH` is now an error instead of silently falling back to the system `curl`.

### Fixed
- Block-page detection scans only the first 64 KiB of text responses.
- `docs/cli.md` lists the real `RECURL_*` variable names and impersonation profiles.
- README, `docs/cli.md` and the environment variables page give defaults, accepted values and the engine lookup order.

- Escalation no longer mistakes a curl option's value for the request URL.

## [0.1.2] - 2026-05-13

First public release.

### Added

- `recurl`: a drop-in `curl` replacement that runs real curl first, then retries with TLS fingerprint impersonation and finally a headless Chromium preflight when a request is blocked.
- `recurld` background daemon that keeps Chromium warm between requests.
- `--recurl-*` flags for strict passthrough, forced impersonation profiles, JS preflight, rendered DOM output and debugging.
- Prebuilt binaries for Linux (x86_64, aarch64), macOS (Intel, Apple Silicon) and Windows (x86_64).
- Packages for npm (`recurl-cli`), PyPI (`recurl-cli`), crates.io (`recurl`), Homebrew, Scoop and AUR, plus a Dockerfile.

[Unreleased]: https://github.com/neul-labs/recurl/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/neul-labs/recurl/releases/tag/v0.1.2
