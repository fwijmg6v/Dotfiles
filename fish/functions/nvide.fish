# nvim with a narrow yazi on its right, in one Ghostty tab. Enter in that yazi
# opens files in this nvim; quitting nvim closes both and gives the prompt back.
#
# Ghostty has no scripting, so Hyprland (or on Mango wtype) presses the split key
# from ghostty/config.ghostty. The new pane always takes the focus, so it becomes
# nvim and this one yazi: the pane's fish finds the note left here (end of
# config.fish) and runs `nvide --pane`.
function nvide --description 'nvim with yazi beside it: nvide [FILE... | DIR]'
    set -l note $XDG_RUNTIME_DIR/nvide-note
    if test "$argv[1]" = --pane
        _nvide_pane $note
        return
    end

    set -l press
    if set -q HYPRLAND_INSTANCE_SIGNATURE
        set press hyprctl dispatch 'hl.dsp.send_shortcut({ mods = "CTRL SHIFT ALT SUPER", key = "bracketright" })'
    else if set -q MANGO_INSTANCE_SIGNATURE; and type -q wtype
        set press wtype -s 100 -M ctrl -M shift -M alt -M logo -k bracketright
    end
    if not set -q XDG_RUNTIME_DIR press[1]; or test "$TERM_PROGRAM" != ghostty
        nvim $argv
        return
    end

    # yazi starts on the first file, or in the folder a new file will go to
    set -l directory $PWD
    set -l start $PWD
    if test (count $argv) -eq 1; and test -d "$argv[1]"
        set directory (path resolve -- $argv[1])
        set start $directory
        set argv
    else if set -l existing (path filter -- $argv)
        set start (path resolve -- $existing[1])
    else if set -q argv[1]; and test -d (path dirname -- $argv[-1])
        set start (path resolve -- (path dirname -- $argv[-1]))
    end

    set -l yazi_id (random 1000000 999999999)
    set -l socket $XDG_RUNTIME_DIR/nvide-$yazi_id.sock
    string escape -- $directory $yazi_id $socket $argv >$note.new
    mv $note.new $note
    $press >/dev/null

    # the pane takes the note within 2 s, or there is no pane: then remove it, so
    # that the next terminal doesn't act on it
    for try in (seq 100)
        test -e $note; or break
        sleep 0.02
    end
    if rm $note 2>/dev/null
        echo "nvide: no split appeared, opening nvim alone" >&2
        nvim $argv
        return
    end

    NVIDE_SOCKET=$socket yazi --client-id $yazi_id $start
end

function _nvide_pane --argument-names note
    # only one shell can win the mv
    mv $note $note.$fish_pid 2>/dev/null; or return
    set -l lines (string unescape <$note.$fish_pid)
    rm $note.$fish_pid
    cd $lines[1]
    # exec: the pane closes with nvim, and takes its yazi along
    exec sh -c 'id=$1 socket=$2; shift 2
        nvim --listen "$socket" "$@"
        ya emit-to "$id" quit' nvide $lines[2..]
end
