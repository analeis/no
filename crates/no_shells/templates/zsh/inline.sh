__no_inline () {
    local no_corrected
    no_corrected=$(command {{binary}} --mode inline -- "$BUFFER")
    if [ -n "$no_corrected" ]; then
        BUFFER="$no_corrected"
        CURSOR=${#BUFFER}
    fi
    zle reset-prompt
}
zle -N __no_inline
bindkey '^X^X' __no_inline
