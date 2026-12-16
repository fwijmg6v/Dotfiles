# Mango port: what changed from hypr/

Branch `minimal`. Mango 0.19.16 (`mangowm` in Arch extra), docs at
https://mangowm.github.io. The config was checked against Mango's source (b98ae64,
2026-12-16): every key, rule field and bind command exists in its parser. It was
**not run** (no Mango on the box), so the first start on the PC is the real test:
`mango -p` checks the config without starting.

## Try it on the PC

1. `sudo pacman -S mangowm xdg-desktop-portal-wlr` (wlr does screenshots/screencasts,
   see `xdg-desktop-portal/mango-portals.conf`).
2. `cd <projects>/Dotfiles && git fetch && git switch minimal && stow .`
   (`hypr/` stays stowed: the wallpaper and kanata's Graphite.kbd are read from
   `~/.config/hypr/assets`).
3. `mango -p`, then start it from a TTY with `mango` (or pick it in the display manager).

Escapes: Super+P quits Mango; Ctrl+Alt+F1-F6 switch to a text console (Mango has
no built-in VT switch, binds.conf adds it).

## Differences

- **Workspaces → tags.** Mango can't pin a workspace to a monitor: every monitor has
  its own tags (`tag_num=4` for all). Super+1-4 / 5-8 / 9-0 still go to the sharp /
  main / colour screen (`viewcrossmon` / `tagcrossmon` in binds.conf), so the
  numbers work as before. The colour screen now has 4 tags (Amane's dock shows 4
  dots there); its tags 3-4 are reachable by clicking a dot only.
- **Scratchpad** = Mango's special tag (Super+R / Super+Shift+R as before). The
  terminal in it starts at login (class `ghostty.scratchpad`); Mango has no
  "workspace created" event, so after you close it, it only comes back on the next
  login.
- **Borders** are one colour (ice / charcoal); Hyprland's 45° gradients and the
  rotating border/shadow/glow animations don't exist.
- **Blur**: no "haze" variant; the same numbers on Mango's blur (scenefx), so it
  will look different: tune `blur_params_*` in look.conf. No `ignore_alpha`: the
  transparent margins around Amane's popups, fuzzel and mako get frosted too.
- **Animations**: béziers only, no springs; `pop` (open/move/tag) has a slight
  overshoot like cloud_pop, closing uses instant_out. Durations in animations.conf.
- **Dropped**: pseudo-tiling (Super+J, no Mango equivalent); the hyprshutdown
  fallback (Super+P is plain `quit`); `bitdepth = 8` on DP-1 (no option); the
  XWayland drag fix and hyprland-run rules (Hyprland-only); blur-try script.
- **ssh agent** socket: `~/.ssh/agent.sock` (Mango's `env=` expands `~/` but not
  `$XDG_RUNTIME_DIR`).
- **Amane**: the dock uses Amane's built-in Mango support (tags per monitor); the
  bar's app label now follows `mmsg watch focusing-client` on Mango
  (`amane/src/services/focus.rs`). `amane compile` after switching branches.
