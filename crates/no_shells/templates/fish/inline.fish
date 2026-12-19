function __no_inline
    set -l no_corrected (command {{binary}} --mode inline -- (commandline -b))
    if test -n "$no_corrected"
        commandline -r -- $no_corrected
        commandline -C (string length -- $no_corrected)
    end
end
bind \cx\cx __no_inline
