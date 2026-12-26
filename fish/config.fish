set -g fish_greeting ""

if status is-interactive
    # also set for the whole Mango session (mango/env.conf); this covers TTYs
    set -gx EDITOR nvim
    set -gx VISUAL nvim

    # vi mode; the Graphite remaps are in functions/fish_user_key_bindings.fish
    set -g fish_key_bindings fish_vi_key_bindings
    # cursor shows the mode: block = normal/visual, line = insert
    set -g fish_cursor_default block
    set -g fish_cursor_visual block
    set -g fish_cursor_insert line
    set -g fish_cursor_replace_one underscore
    set -g fish_cursor_replace underscore
end


# syntax colours (palette.toml)
set -l ink 05080B
set -l charcoal 0F151A
set -l line 1D252C
set -l inactive 262F36
set -l steel 6C7D8B
set -l ansi_blue 7C8B99
set -l slate A4B9CB
set -l secondary C3D5E5
set -l sky E6F0F9
set -l ice BDE1FF
set -l coral F7939B

set -g fish_color_normal $sky
set -g fish_color_command $ice --bold
set -g fish_color_keyword $secondary --bold
set -g fish_color_param $slate
set -g fish_color_option $slate
set -g fish_color_quote $ice
set -g fish_color_redirection $sky
set -g fish_color_operator $ice
set -g fish_color_escape $ice
set -g fish_color_comment $steel
set -g fish_color_error $coral
set -g fish_color_autosuggestion $steel
set -g fish_color_selection --background=$charcoal $ice
set -g fish_color_search_match --background=$charcoal $ice

set -g fish_pager_color_prefix $ice --bold
set -g fish_pager_color_completion $sky
set -g fish_pager_color_description $slate
set -g fish_pager_color_progress $ansi_blue --background=$ink

# fzf (fzf.fish pickers: ctrl-r history, ctrl-alt-f files ...; also zoxide zi and yazi)
# in the same roles as fuzzel and the fish pager: sky text, ice matches, charcoal
# selection, no grey gutter. Setting this turns off fzf.fish's built-in defaults
# (_fzf_wrapper only applies them when FZF_DEFAULT_OPTS is unset), so the first
# line repeats them.
set -gx FZF_DEFAULT_OPTS (string join ' ' -- \
    "--cycle --layout=reverse --height=90% --preview-window=wrap --marker='*'" \
    "--border=rounded --info=inline-right --pointer='❯' --separator='─' --scrollbar='│'" \
    "--color=fg:#$slate,fg+:#$sky,bg:-1,bg+:#$charcoal,gutter:-1,hl:#$ice:bold,hl+:#$ice:bold" \
    "--color=query:#$sky,prompt:#$ice,pointer:#$ice,marker:#$ice,info:#$steel,spinner:#$steel,header:#$steel,disabled:#$steel" \
    "--color=border:#$inactive,separator:#$line,scrollbar:#$inactive,label:#$steel,preview-border:#$inactive,preview-label:#$steel")
# fd colours its results by its built-in LS_COLORS (lime, green, a khaki README
# band); plain names instead, so the file picker reads like the history picker
set -g fzf_fd_opts --color=never


# aliases
if command -q eza
    # colours: eza/theme.yml (palette.toml); LS_COLORS / EZA_COLORS would override it
    set -l eza_options --icons --group-directories-first
    alias ls="eza $eza_options"
    alias ll="eza -lh $eza_options"
    alias la="eza -lah $eza_options"
    alias tree="eza --tree --icons"
else
    alias ls="ls --color=auto"
    alias ll="ls -lh"
    alias la="ls -lah"
end

alias bat="bat --paging=never"
alias ..="cd .."
alias ...="cd ../.."
alias mango-config="nvim ~/.config/mango/config.conf"
alias ghostty-config="nvim ~/.config/ghostty/config"
alias fish-config="nvim ~/.config/fish/config.fish"
alias eq="numbat -e"

function wl-yank --description 'pipe a file into clipboard'
      bat $argv | wl-copy
    end

# Make DEST an exact copy of SRC (deletes what SRC doesn't have).
# Guards: exactly 2 non-empty args, SRC must be a dir, refuses / and top-level
# dirs, $HOME and its parents, and SRC/DEST that are equal or nested.
# Always previews (dry run) and asks first; answering no changes nothing.
function mirror_dir --description 'Mirror SRC into DEST (rsync --delete) after a preview'
    if test (count $argv) -ne 2; or test -z "$argv[1]"; or test -z "$argv[2]"
        echo "usage: mirror_dir SRC DEST   (DEST becomes an exact copy of SRC)" >&2
        return 2
    end
    if not test -d "$argv[1]"
        echo "mirror_dir: source '$argv[1]' is not a directory" >&2
        return 1
    end
    set -l source (path resolve -- $argv[1])
    set -l destination (path resolve -- $argv[2])

    if test (count (string split -n / -- $destination)) -lt 2 # /, /etc, /home, /mnt ...
        or string match -q -- "$destination/*" "$HOME/" # $HOME or a parent of it
        or string match -q -- "$destination/*" "$source/" # DEST is SRC or contains it
        or string match -q -- "$source/*" "$destination/" # DEST is inside SRC
        echo "mirror_dir: refusing to mirror into '$destination'" >&2
        return 1
    end

    set -l plan (rsync -a --delete --dry-run --itemize-changes -- "$source/" "$destination/")
    or return
    if not set -q plan[1]
        echo "Already in sync: $destination"
        return 0
    end
    set -l deletions (string replace -rf '^\*deleting\s+' '' -- $plan)
    echo "$source/  ->  $destination/"
    echo (math (count $plan) - (count $deletions))" to copy/update, "(count $deletions)" to DELETE"
    if set -q deletions[1]
        printf '  - %s\n' $deletions | head -n 20
        test (count $deletions) -gt 20; and echo "  ... and "(math (count $deletions) - 20)" more"
    end

    read -l -P "Mirror now? [y/N] " answer
    string match -qir -- '^y(es)?$' "$answer"; or return 1
    rsync -avh --delete -- "$source/" "$destination/"
end


if command -q zoxide
    zoxide init fish | source
end

if command -q starship
    starship init fish | source
end

# pipx installs here
fish_add_path --global --append ~/.local/bin

# Logging in on this console starts Mango; quitting it (or a crash) lands back in the
# shell. The other consoles stay plain. Turn it off with: set -U MANGO_TTY ''
set -q MANGO_TTY; or set -gx MANGO_TTY /dev/tty1
if status is-login; and status is-interactive; and test "$(tty)" = "$MANGO_TTY"
    # Void has no session bus on a console login; mako, portals and KDE Connect need one
    if set -q DBUS_SESSION_BUS_ADDRESS
        mango
    else
        dbus-run-session mango
    end
end

# this shell is the split nvide just opened: become its nvim
if status is-interactive; and test -e "$XDG_RUNTIME_DIR/nvide-note"
    nvide --pane
end
