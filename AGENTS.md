# AGENTS.md

Notes for coding agents (and humans) working on recurl, a curl-compatible HTTP client that falls back to browser impersonation or a headless-browser preflight when a site blocks plain curl.

## Commands

These match `.github/workflows/ci.yml`.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build --release                                  # recurl
cargo build --release --bin recurld --features daemon  # daemon (Unix)
cargo test --bin recurl --bin recurld                  # unit tests
RECURL_PATH=./target/release/recurl cargo test --test conformance -- --test-threads=2
```

The conformance tests compare `recurl --recurl-strict` with system `curl`. They send their requests to a local httpbin stand-in that the test binary starts on 127.0.0.1 (`tests/httpbin/mod.rs`), so they do not need the network. If a new test needs an httpbin endpoint the stand-in lacks, add it there. Unit tests do not need the network either.

## Layout

- `src/main.rs`: the `recurl` binary; chooses between strict passthrough, smart mode and JS-preflight-only.
- `src/config.rs`: parses `--recurl-*` flags and `RECURL_*` environment variables, and passes everything else to curl.
- `src/escalation.rs`: the escalation state machine (curl, then impersonation, then JS preflight) and helpers such as `extract_url_from_args` and `extract_status_code`.
- `src/detection/`: decides whether a response is a block or challenge page (status codes and body patterns).
- `src/impersonation/`, `src/js_preflight/`: the two fallback stages.
- `src/daemon/`: `recurld`, which keeps a browser pool for the JS stage (built with the `daemon` feature). `src/daemon_client.rs` and `src/protocol.rs` are the client side and wire protocol.
- `tests/conformance.rs`, `tests/browser_integration.rs`: integration tests.
- `docs/`: CLI reference (`cli.md`), architecture, daemon notes. `documentation/`: the mkdocs site.
- `packages/` (npm, PyPI, Homebrew, AUR, Scoop), `scripts/`, `Dockerfile`: distribution.

## Conventions

- Every recurl-specific flag starts with `--recurl-`. Everything else is passed through to curl unchanged; do not add flags that could clash with curl's.
- `--recurl-strict` must behave exactly like curl: same output, same exit code. The conformance tests check this.
- recurl's own diagnostics go to stderr, never stdout, because users pipe curl output. Debug messages are prefixed with `[recurl]` and printed only when `--recurl-debug` / `RECURL_DEBUG` is set.
- When adding or changing a `--recurl-*` flag, update `src/config.rs` (with a test) and `docs/cli.md` together.

## Do not touch

- `README.md` claims and badges; they are being revised separately.
- `.github/workflows/release.yml`, `scripts/update-release.sh` and `packages/` unless the issue is about releases; publishing uses maintainer secrets.

## Picking work

- Look for issues labelled [`agent-ready`](https://github.com/neul-labs/recurl/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready): they name the files involved and list "Done when" criteria.
- All open work is on the roadmap board: https://github.com/orgs/neul-labs/projects/1
- Comment on the issue to claim it, keep the PR to one issue, and link it with `Fixes #N`.
- See `CONTRIBUTING.md` for the PR flow.
