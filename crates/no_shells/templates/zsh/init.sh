no () {
    local no_cmd
    NO_PREFIX="${(%%)PS1}" NO_HISTFILE="$HISTFILE" NO_SHELL=zsh NO_ALIAS={{alias}} NO_HISTORY="$(fc -ln -10)" NO_SHELL_ALIASES="$(alias)" \
        no_cmd=$(command {{binary}} {{placeholder}} "$@")
    unset NO_ERROR_MSG
    if [ -n "$no_cmd" ]; then
        eval "$no_cmd"
        {{history}}
    fi
}
