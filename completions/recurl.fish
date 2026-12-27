# Fish completion for recurl: reuse curl's completion, add the recurl flags.
complete -c recurl -w curl

complete -c recurl -l recurl-strict -d 'Disable fallback, pure curl passthrough'
complete -c recurl -l recurl-debug -d 'Show escalation steps and diagnostics'
complete -c recurl -l recurl-impersonate -x -a 'chrome chrome119 chrome120 firefox ff firefox121 safari' -d 'Force impersonation profile'
complete -c recurl -l recurl-js -d 'Force JS preflight'
complete -c recurl -l recurl-js-rendered -d 'Return rendered DOM'
complete -c recurl -l recurl-js-wait -r -d 'Wait for selector before replay'
complete -c recurl -l recurl-js-timeout -x -d 'JS preflight timeout in milliseconds'
complete -c recurl -l recurl-daemon -x -a 'on off' -d 'Daemon mode'
