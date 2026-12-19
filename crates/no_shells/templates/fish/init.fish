function no -d "Correct your previous command"
    set -l no_command $history[1]
    env NO_PREFIX="$PS1" NO_SHELL=fish NO_ALIAS={{alias}} command {{binary}} $no_command {{placeholder}} $argv | read -l no_cmd
    if test -n "$no_cmd"
        eval $no_cmd
        {{history}}
    end
end
