#compdef recurl

# Reuse curl's completion for every standard flag.
compdef recurl=curl 2>/dev/null || true

_recurl_extra() {
    local -a recurl_flags
    recurl_flags=(
        '--recurl-strict[Disable fallback, pure curl passthrough]'
        '--recurl-debug[Show escalation steps and diagnostics]'
        '--recurl-impersonate[Force impersonation profile]:profile:(chrome chrome119 chrome120 firefox ff firefox121 safari)'
        '--recurl-js[Force JS preflight]'
        '--recurl-js-rendered[Return rendered DOM]'
        '--recurl-js-wait[Wait for selector before replay]:selector:'
        '--recurl-js-timeout[JS preflight timeout in ms]:ms:'
        '--recurl-daemon[Daemon control]:mode:(on off)'
    )
    _describe 'recurl options' recurl_flags
}

# Wrap the curl completion: offer --recurl-* flags first, then delegate.
_compdef_curl_recurl() {
    _recurl_extra
    _curl "$@" 2>/dev/null || true
}

compdef _compdef_curl_recurl recurl
