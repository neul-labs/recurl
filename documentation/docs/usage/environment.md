# Environment Variables

Configure recurl behavior through environment variables.

---

## Available Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `RECURL_STRICT` | Enable strict mode | (disabled) |
| `RECURL_DEBUG` | Enable debug output | (disabled) |
| `RECURL_DAEMON_IDLE_MS` | Daemon idle timeout in ms | `60000` |
| `RECURL_POOL_MIN` | Minimum browser pool size (daemon) | `1` |
| `RECURL_POOL_MAX` | Maximum browsers kept for reuse (daemon) | `3` |
| `RECURL_ENGINE_PATH` | Path to the curl engine binary | (see lookup order below) |
| `RECURL_VERSION` | Pin version for the install script | `latest` |
| `RECURL_INSTALL_DIR` | Override install prefix for the install script | (auto) |

---

## RECURL_STRICT

Enable strict mode (no fallback).

```bash
# Enable strict mode
export RECURL_STRICT=1

# All recurl commands now run in strict mode
recurl https://example.com
```

Equivalent to `--recurl-strict` flag.

### Values

- `1` or `true` (any case) - Enable
- Anything else, or unset - Disable

---

## RECURL_DEBUG

Enable debug output.

```bash
# Enable debug output
export RECURL_DEBUG=1

# See escalation steps
recurl https://protected-site.com
# [recurl] curl_engine: 403 Cloudflare
# [recurl] Escalating: impersonation
# ...
```

Equivalent to `--recurl-debug` flag.

### Values

- `1` or `true` (any case) - Enable
- Anything else, or unset - Disable

---

## RECURL_DAEMON_IDLE_MS

Set the daemon idle timeout in milliseconds.

```bash
# Keep daemon alive for 5 minutes
export RECURL_DAEMON_IDLE_MS=300000

# Run JS preflight requests
recurl --recurl-js https://example.com
```

The daemon shuts down after this period of inactivity.

### Default

- `60000` (60 seconds)

### Recommendations

| Use Case | Value |
|----------|-------|
| Interactive use | `60000` (default) |
| Batch processing | `300000` (5 minutes) |
| One-off requests | `10000` (10 seconds) |
| Long-running scripts | `600000` (10 minutes) |

---

## RECURL_POOL_MIN / RECURL_POOL_MAX

Control the headless Chromium pool size maintained by `recurld`. The daemon
launches `RECURL_POOL_MIN` browsers when it starts and keeps at most
`RECURL_POOL_MAX` for reuse. Both take a whole number; anything else is ignored
and the default is used.

```bash
# Launch two browsers at start, keep up to six for reuse
export RECURL_POOL_MIN=2
export RECURL_POOL_MAX=6
```

Defaults: `RECURL_POOL_MIN=1`, `RECURL_POOL_MAX=3`.

---

## RECURL_ENGINE_PATH

Run a specific curl engine binary. recurl looks for the engine in this order:

1. `RECURL_ENGINE_PATH` (an empty value counts as unset).
2. `bin/curl_engine` next to the `recurl` binary (`curl_engine.exe` on Windows).
3. `curl_engine` in the same directory as the `recurl` binary.
4. `curl` from `PATH`, which has no browser TLS fingerprint.

The value must name an existing file, executable on Unix. If it does not, recurl
exits with an error instead of falling back. The variable does not affect the
impersonation engines.

```bash
export RECURL_ENGINE_PATH=/opt/homebrew/bin/curl
recurl https://example.com
```

If no engine is found at all, recurl exits with an error suggesting that this
variable be set.

---

## RECURL_VERSION / RECURL_INSTALL_DIR

Used by the official `install.sh` / `install.ps1` shell installers:

- `RECURL_VERSION` – pin to a specific release tag (e.g. `v0.1.2`); defaults to
  `latest`.
- `RECURL_INSTALL_DIR` – override the install prefix (default is chosen based
  on whether the script is run as root).

```bash
RECURL_VERSION=v0.1.2 RECURL_INSTALL_DIR=/opt/recurl \
    curl -fsSL https://recurl.dev/install.sh | bash
```

---

## Usage Examples

### Shell Profile

Add to your shell profile for persistent configuration:

=== "Bash (~/.bashrc)"

    ```bash
    # recurl configuration
    export RECURL_DEBUG=0
    export RECURL_DAEMON_IDLE_MS=120000
    ```

=== "Zsh (~/.zshrc)"

    ```bash
    # recurl configuration
    export RECURL_DEBUG=0
    export RECURL_DAEMON_IDLE_MS=120000
    ```

=== "PowerShell ($PROFILE)"

    ```powershell
    # recurl configuration
    $env:RECURL_DEBUG = "0"
    $env:RECURL_DAEMON_IDLE_MS = "120000"
    ```

### Per-Command

Set for a single command:

```bash
# Debug this request only
RECURL_DEBUG=1 recurl https://example.com

# Strict mode for this request
RECURL_STRICT=1 recurl https://example.com
```

### Script Usage

```bash
#!/bin/bash

# Enable debug for the entire script
export RECURL_DEBUG=1

# Increase daemon timeout for batch processing
export RECURL_DAEMON_IDLE_MS=300000

# Multiple requests
for url in "${urls[@]}"; do
    recurl --recurl-js "$url" -o "output_$(basename $url).html"
done
```

---

## Priority

Command-line flags take priority over environment variables:

```bash
# RECURL_DEBUG=1 is set
# But --recurl-debug is not passed
recurl https://example.com  # Debug enabled (from env)

# Strict mode does not turn debug off
RECURL_DEBUG=1 recurl --recurl-strict https://example.com
```

---

## Checking Current Settings

```bash
# Show all recurl environment variables
env | grep RCURL

# Test with debug to see behavior
recurl --recurl-debug https://httpbin.org/get 2>&1 | head -5
```
