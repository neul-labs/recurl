# Bash completion for recurl: curl completion plus the --recurl-* flags.
# Load curl's completion first, then source this file.
if ! declare -F _curl >/dev/null 2>&1; then
    if [ -f /usr/share/bash-completion/completions/curl ]; then
        . /usr/share/bash-completion/completions/curl
    fi
fi

_complete_recurl() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local prev="${COMP_WORDS[COMP_CWORD-1]}"
    local profiles="chrome chrome119 chrome120 firefox ff firefox121 safari"

    case "$prev" in
        --recurl-impersonate)
            COMPREPLY=( $(compgen -W "$profiles" -- "$cur") )
            return 0
            ;;
        --recurl-daemon)
            COMPREPLY=( $(compgen -W "on off" -- "$cur") )
            return 0
            ;;
    esac

    if [[ "$cur" == --recurl-* ]]; then
        COMPREPLY=( $(compgen -W "--recurl-strict --recurl-debug --recurl-impersonate --recurl-js --recurl-js-rendered --recurl-js-wait --recurl-js-timeout --recurl-daemon" -- "$cur") )
        return 0
    fi

    if declare -F _curl >/dev/null 2>&1; then
        _curl "$@"
    fi
}

complete -o default -F _complete_recurl recurl
