__no_inline () {
    local no_corrected
    no_corrected=$(command {{binary}} --mode inline -- "$READLINE_LINE")
    if [ -n "$no_corrected" ]; then
        READLINE_LINE="$no_corrected"
        READLINE_POINT=${#READLINE_LINE}
    fi
}
bind -x '"\C-x\C-x":__no_inline'
