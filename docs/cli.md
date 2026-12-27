# CLI

recurl is a drop-in curl replacement. All standard curl flags work unchanged. Namespaced `--recurl-*` flags control recurl-specific behavior.

## Default behavior (smart mode)

By default, recurl automatically escalates through layers when blocked:

```bash
# Direct invocation
recurl https://example.com

# Via shell alias (if configured, see installation.md)
curl https://example.com
```

## Namespaced flags

### Mode control

| Flag | Description |
|------|-------------|
| `--recurl-strict` | Disable fallback, pure curl passthrough |
| `--recurl-debug` | Show escalation steps and diagnostic output |

### Layer control (force specific layers)

| Flag | Description |
|------|-------------|
| `--recurl-impersonate <profile>` | Force impersonation with profile (`chrome`, `chrome119`, `chrome120`, `firefox`, `ff`, `firefox121`, `safari`); unknown names try all profiles |
| `--recurl-js` | Force JS preflight (skip to Chromium) |
| `--recurl-js-rendered` | Return rendered DOM instead of curl replay |
| `--recurl-js-wait <selector>` | Wait for element before replay |
| `--recurl-js-timeout <ms>` | JS preflight timeout (default: 30000) |

### Daemon control

| Flag | Description |
|------|-------------|
| `--recurl-daemon on` | Force daemon usage |
| `--recurl-daemon off` | Disable daemon, run JS inline |

## Environment variables

| Variable | Default | Accepted values | Description |
|----------|---------|-----------------|-------------|
| `RECURL_STRICT` | off | `1` or `true` (any case) turns it on | Same as `--recurl-strict` |
| `RECURL_DEBUG` | off | `1` or `true` (any case) turns it on | Same as `--recurl-debug` |
| `RECURL_ENGINE_PATH` | unset (see lookup order) | path to an existing file, executable on Unix; empty counts as unset | curl engine binary to run |
| `RECURL_DAEMON_IDLE_MS` | `60000` | whole number of milliseconds | `recurld` shuts down after this long without a request |
| `RECURL_POOL_MIN` | `1` | whole number | Browsers `recurld` launches when it starts |
| `RECURL_POOL_MAX` | `3` | whole number | Most browsers `recurld` keeps for reuse |

The last three are read by `recurld`; a value that is not a whole number is ignored and the default is used.

recurl looks for its curl engine in this order:

1. `RECURL_ENGINE_PATH`. If it is set but does not point at a usable file, recurl exits with an error instead of falling back.
2. `bin/curl_engine` next to the `recurl` binary (`curl_engine.exe` on Windows).
3. `curl_engine` in the same directory as the `recurl` binary.
4. `curl` from `PATH`, which has no browser TLS fingerprint.

## Examples

```bash
# Normal usage (smart fallback)
recurl https://protected-site.com

# Force strict mode (no fallback)
recurl --recurl-strict https://example.com
RECURL_STRICT=1 recurl https://example.com

# Force impersonation (Linux/macOS only)
recurl --recurl-impersonate chrome https://example.com

# Force JS preflight
recurl --recurl-js https://spa-site.com

# Get rendered HTML instead of curl replay
recurl --recurl-js-rendered https://spa-site.com

# Debug: see what recurl is doing
recurl --recurl-debug https://protected-site.com
```

## Version and help

```bash
# Shows curl_engine version (identical to upstream curl)
recurl --version
recurl -V

# Shows both curl and recurl version info
recurl --recurl-debug --version
```
