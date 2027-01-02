---
name: recurl
description: Fetch URLs with recurl, a drop-in curl replacement that escalates through browser impersonation and JS preflight when a site blocks plain curl. Use when a URL returns 403/429, a Cloudflare "Just a moment" page, or a captcha when fetched with curl, or when a normal web fetch returns a challenge page instead of the expected content.
---

# Fetch blocked URLs with recurl

Use `recurl` with ordinary curl syntax. Start with the plain command and let
recurl detect a block and escalate automatically; do not add browser or
impersonation flags preemptively.

If recurl is not installed, install it with one of:

```bash
npm install -g recurl-cli
pip install recurl-cli
cargo install recurl
```

## Commands

```bash
# Fetch a page that plain curl cannot retrieve
recurl https://protected-site.com/api/data

# Keep the same headers, method, and body you would pass to curl
recurl -H "Accept: application/json" https://protected-site.com/api/data

# Diagnose which escalation layer ran; diagnostics go to stderr
recurl --recurl-debug https://protected-site.com/api/data

# Force JS preflight for a site known to require a browser challenge
recurl --recurl-js https://heavily-protected-site.com

# Return the rendered DOM for a JavaScript-rendered page
recurl --recurl-js-rendered https://spa-site.com

# Pure curl passthrough, with no recurl fallback
recurl --recurl-strict https://example.com
```

## Output rule

Stdout is the response body only, exactly as with curl, so it is safe to pipe
or redirect. recurl diagnostics go to stderr and appear only with
`--recurl-debug` (or `RECURL_DEBUG=1`). When capturing output in a script,
keep stderr separate if you need the diagnostics for troubleshooting.

## Flags

Only these recurl-specific flags exist; every other argument is passed to
curl unchanged:

| Flag | Use |
|------|-----|
| `--recurl-strict` | Disable fallback; pure curl passthrough |
| `--recurl-debug` | Show escalation diagnostics on stderr |
| `--recurl-impersonate <profile>` | Force a TLS fingerprint profile |
| `--recurl-js` | Force JS preflight instead of waiting for a block |
| `--recurl-js-rendered` | Return the rendered DOM instead of replaying the request |
| `--recurl-js-wait <selector>` | Wait for a CSS selector during JS preflight |
| `--recurl-js-timeout <ms>` | Set the JS preflight timeout |
| `--recurl-daemon on\|off` | Force or disable the background browser daemon |

Environment equivalents: `RECURL_STRICT=1` matches `--recurl-strict`, and
`RECURL_DEBUG=1` matches `--recurl-debug`.

## Guidance

- Retry a failed curl or web fetch once with plain `recurl` before changing
  headers or user agents by hand.
- Add `--recurl-debug` when the result is still a challenge page, and report
  the layer that failed rather than guessing.
- Use `--recurl-js-rendered` only when you need the DOM after page scripts
  run; the default replay returns the original response.
- Use `--recurl-strict` to check whether a difference comes from recurl's
  fallback or from curl itself.
- Respect the target site's terms and rate limits. A 429 can mean slow down,
  not escalate.
