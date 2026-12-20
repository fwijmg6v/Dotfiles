# amane: replace the eww shell 1:1

Branch `testing` only (never `main`; the user merges). The loop is done by Claude directly,
no subagents. Approved plan: `/root/.claude/plans/get-started-on-a-melodic-cloud.md`.
Scope: exact parity with `eww/` (bar, workspace dock, power and Go menus, control center).
No tray, no extras.

## Ground truth
- Amane source: `/workspace/amane-src`, pinned to **main @ 544cbfc** (not the v0.1.2 tag:
  main adds Hyprland Lua-config dispatch, which this Hyprland needs, plus the reserve-margin
  fix for the dock and a GPU present fix). Read `src/` before using an API; don't guess.
  Plus one local patch on top, `patches/hyprland-special-null-id.patch` (box: branch
  `hyprland-special-null-id` in amane-src); apply it on any new install (see the 2026-12-15 Log line).
- Guide: `/workspace/amane-src/docs.txt` (the whole book as text; also `docs/src/*.md`).
  The cheat sheet near the top lists every builder method.
- Template used for the scaffold: `amane-src/cli/template/main.rs`; a fuller example
  lives in `cli/template/example/`.
- The thing being replaced: `eww/eww.yuck`, `eww/eww.scss`, `eww/scripts/*`, `eww/icons/`.
  Colours: `palette.toml`. Blur: `hypr/modules/windowrules.lua` (layer rule, ns regex).

## Rules
- Only `amane` + std (Amane generates Cargo.toml; no other crates). Helper commands print
  plain lines; parse them in `parse.rs` with `#[cfg(test)]` tests on real samples.
- Paths are absolute, built from `$HOME` (Amane doesn't expand `~`).
- No polling faster than eww did (clock 5s, volume via Audio, eth 5s, mullvad 3s,
  tailscale 5s, ddc 60s); prefer `listen()` + `amane::lines` for event streams.
- Follow `~/.claude/skills/rust-skills`.
- Resources (claude-box has no memory cap): `CARGO_BUILD_JOBS=2`, `nice -n 10`; check
  `free -m` before every build or harness run, and don't start below 5 GiB available.
  One heavy thing at a time. If available drops below 2 GiB, kill the build and retry
  with 1 job.
- Each milestone: `amane compile` + unit tests + clippy `-D warnings` green, `snap` visual
  check, then commit (~two words, no attribution) and push `testing`. Tick it and add a Log
  line with a "PC check" list for the user. If blocked, record it under Blockers and
  continue with something independent.

## Milestones
- [x] 0. Setup: build deps, Amane source pinned, `testing` worktree + scaffold + PLAN.md,
  `amane` CLI installed, `amane target` → the worktree's `amane/`, headless compile, tests and
  clippy all work (commands under Log).
- [x] 0b. Visual check harness: sway (headless, pixman), grim, mesa-vulkan-drivers (lavapipe),
  JetBrainsMono Nerd Font Mono; `/workspace/amane-src/tools/snap` runs the compiled shell on
  3 headless outputs, screenshots each, cleans up (trap, timeout, no stray processes).
- [x] 1. Theme + empty windows: theme.rs, module skeleton, translucent bar (36px, top,
  reserve) and dock (bottom pill, margin 8, reserve) per monitor, namespaces `amane-*`.
- [x] 2. Bar left: logo, focused-app service (socket2 via `amane::lines`, initial
  `hyprctl activewindow`), Go button, clock service.
- [x] 3. Bar right: Mullvad / Tailscale / ethernet services + parsers, volume glyph
  (`Audio`), control-center button icon.
- [x] 4. Dock: workspace dots from `Workspaces` (own monitor only), animated active pill,
  hover, click focus.
- [x] 5. Menus: Menus service + IPC (`toggle-power`, `toggle-go`, `toggle-cc`), scrim window
  (click-away), Escape, power and Go menus with eww's exact actions.
- [x] 6. Control center: panel and cards, connection rows + toggles, Slider widget, Sound,
  DDC Display (scripts/brightness, coalescing kept), Now Playing.
- [x] 7. Polish to eww.scss: spacing, radii, hover/colour animations, icon sizes.
- [x] 8. (reverted 2026-12-03 after the soft-lock, redone at the cutover) Hyprland switch (on `testing`): autostart `amane run`, blur rule `amane-.*`; eww
  files kept.
- [x] 9. Self-review against rust-skills + Amane docs; fix; log.
- [x] 10. Cutover, ONLY after the user OKs it on their PC: delete `eww/` on `testing`, push.
  The user merges into `main`.

## Blockers
- 2026-12-03 SOFT-LOCK on the user's PC (Hyprland, real GPU): after M8 autostarted
  `amane run`, the popups were on screen from the start and couldn't be closed; the user
  had to switch to a TTY, edit autostart.lua and reboot. What made it a lock was my design:
  popups had `Keyboard::Exclusive` (no keys reached Hyprland) and the full-screen
  click-away scrim (every click hit it). Fixed (commit "fix softlock"): popups/CC use
  `Keyboard::OnDemand`, the scrim is gone, and M8 is reverted (hypr/ == main again: eww
  autostart + eww blur rule). STILL UNKNOWN: why the hidden popups were shown at all. In
  the box (headless sway, lavapipe Vulkan) they start hidden and open/close correctly
  (snapped: default, opened, opened→close-menus). Amane's source only commits a layer
  surface when its view is visible (layer.rs create, update.rs, redraw.rs). Suspect: the
  PC's GPU path (GL/EGL present, Amane commit 2bbd8e9) committing hidden surfaces, or a
  Hyprland difference; needs the user's details (GPU, what exactly showed).
- 2026-12-03 later: the user (RTX 3060 Ti, NVIDIA) confirmed all popups showed and stayed
  even with nothing open; killed with `pkill -x amane-shell` from a TTY. Amane gives every
  window (hidden ones too) a wgpu surface at creation (graphics/gpu.rs Gpu::new), so the
  NVIDIA present path is the prime suspect. Defence in depth (commit "inert popups"): a
  closed popup now returns `ui::closed_popup` = 1×1, transparent, click_through,
  Keyboard::None, visible(false); even if a driver maps it there's nothing to see or hit.
  Next: user tests `WGPU_BACKEND=vulkan amane dev` vs `WGPU_BACKEND=gl amane dev`
  (InstanceDescriptor::new_with_display_handle_from_env honours it) to find the trigger.
  Hyprland now (user's call): no bar autostarted (eww launch commented out, Amane not added),
  blur rules for both eww-.* and amane-(bar|dock|power|go|cc).
- RULE from now on: Amane is only tried with `amane dev` in a terminal (Ctrl+C /
  `pkill amane-shell` always gets out), never from autostart, until the user signs off.
- (resolved 2026-12-03: the build-permission blocker; the user allowed `cargo *`,
  `nice -n 10 cargo *` and `amane *` and set CARGO_BUILD_JOBS=2 in ~/.claude/settings.json)

## Log
- 2026-12-02 M0 (partial): apt dev headers installed; Amane cloned to /workspace/amane-src
  and pinned to main 544cbfc (see Ground truth for why not the tag); local `testing`
  fast-forwarded to main 45f2d4e; scaffold = the CLI's starter `main.rs` + `.gitignore`.
- 2026-12-03 M0 (done): `cargo install -j 2 --locked --path /workspace/amane-src/cli`
  (5m21s; this compiles the whole library, wgpu and vello included).
  `amane target /workspace/Dotfiles/.claude/worktrees/testing/amane`. The generated project
  `~/.cache/amane/project/Cargo.toml` builds our `amane/src/main.rs` in place, so:
  - build: `amane compile` (first 7m52s; output `~/.cache/amane/amane-shell`)
  - tests: `nice -n 10 cargo test -j 2 --manifest-path ~/.cache/amane/project/Cargo.toml`
  - lint: `nice -n 10 cargo clippy -j 2 --manifest-path ~/.cache/amane/project/Cargo.toml -- -D warnings`
  Memory: available never went below ~12.8 GiB with 2 jobs (15.5 GiB total), so 2 jobs is safe.
  Amane writes an editor `Cargo.toml` into `amane/` (gitignored, as intended).
  PC check: nothing yet (the starter bar is Amane's blue "hello world").
- 2026-12-03 M0b (snap harness): apt sway, grim, mesa-vulkan-drivers, fonts-jetbrains-mono;
  JetBrainsMono Nerd Font (Mono) from the nerd-fonts release into ~/.local/share/fonts.
  `/workspace/amane-src/tools/snap [-t SECONDS] [-c "ipc-name args"]...`: headless sway
  (pixman), outputs HEADLESS-1 2560x1600 + HEADLESS-2/3 2560x1440 side by side, background
  #4a6a8a so translucency shows. The shell runs on lavapipe ("drawing with llvmpipe ... Cpu").
  Writes `snaps/HEADLESS-N.png` plus 120 px `-top`/`-bottom` strips (bar/dock) and
  sway/shell logs. Refuses below 5 GiB available or if sway/amane-shell is already running;
  timeouts + trap cleanup, no strays left. No PIL/ImageMagick, so crops come from grim -g.
  Verified: the starter bar renders on HEADLESS-1. Sway has no blur, so the Hyprland
  frosting can only be checked on the PC.
- 2026-12-03 M1 (theme + windows): `theme.rs` (palette + eww.scss values as `#rrggbbaa`;
  `#![allow(dead_code)]` until the rest is used, to be removed in M9), `bar.rs` (Full × 36,
  top, Layer::Top, Zone::Reserve, ns `amane-bar`), `dock.rs` (window = pill size from
  `pill_size(&[bool])`, tested; bottom-middle, margin 8, Reserve, radius 14, 2px charcoal
  border, padding 9/14, ns `amane-dock`). Layer windows can be resized from the view (Amane
  diffs the settings), so the dock grows with its dots. Snap: bar strip and empty 32×30 pill
  on every output.
  PC check: (`amane dev` with eww killed) a frosted 36px bar on all 3 monitors; windows tile
  below it; a small empty frosted pill bottom-centre on each monitor, ~8px above the edge.
  Blur needs the M8 layer-rule change (`amane-.*`), so until then the bar is plain translucent.
- 2026-12-03 M2 (bar left + clock): `parse.rs` (app_name like eww, socket2
  `activewindow>>` and `hyprctl activewindow` parsers; tested), `hover.rs` (one hover slot
  (monitor, item) as a Service; `is()` + `track()` handler that only clears its own item),
  `ui.rs` (`text_width` = chars × 0.6 em, since JetBrains Mono is monospace and Amane has no
  public text measuring; `pill_button` = eww `.item`), `services/clock.rs` (date, 5s),
  `services/focus.rs` (`hyprctl activewindow` once, then `amane::lines(socat socket2)`;
  falls back to "Desktop" outside Hyprland). Bar = three Parent thirds (docs' three-part
  bar). Logo/Go clicks are no-ops until M5. Rectangles need explicit sizes, hence the
  computed widths. Snap: logo, "Desktop", "Go", clock "Thu 3 Dec  07:54".
  PC check: the focused app name follows focus changes instantly (Ghostty → "Ghostty",
  Nautilus → "Nautilus", empty workspace → "Desktop"); logo and Go get a faint pill on
  hover; the clock matches eww's format and ticks over on the minute (5s poll).
- 2026-12-03 M3 (bar right): `amane/icons/` = eww's 4 symbolic SVGs recoloured
  (`fill` on the root `<svg>`): `NAME.svg` sky #E6F0F9 for the bar, `NAME-ink.svg` #05080B
  for M6's lit bubbles. `ui::icons_dir()` comes from `file!()`: the generated project
  compiles src/ in place with absolute paths, so icons resolve to `~/.config/amane/icons`
  on the PC and to the worktree here (tested). `services/net.rs`: Mullvad (`mullvad status`
  first word, 3s), Tailscale (eww's `tailscale status --json | jq -r .BackendState`, 5s),
  Wired (nmcli -t first ethernet with `\:` unescaping, 5s); parsers tested. Volume glyph
  from Amane's `Audio` (f026/f027/f028 like eww). `pill_button` takes any widget. Snap
  (box: no mullvad/tailscale/nmcli/pulse): dim ethernet, volume-off glyph, control icon,
  clock.
  PC check: the Mullvad and Tailscale icons appear within ~3-5s of connecting and disappear
  on disconnect; ethernet is bright when connected; the volume glyph follows wpctl/keys
  instantly (Audio listens, no poll); the control-center button gets a hover pill.
- 2026-12-03 M4 (dock): dots = `Workspaces` filtered to `output() == monitor` and id > 0
  (eww's select(.id > 0)). `services/dock_anim.rs`: Animation targets may only change outside
  views and `Workspaces` has no change hook, so it reads `Workspaces` every 50 ms (memory read,
  no command) and calls `.to(8|24)` with 150 ms (eww transition) when a dot's active state
  flips; frames only run while moving. The dock window width = `pill_size(widths)` from the
  animated widths, so the pill grows/shrinks smoothly. Hover keys are now Strings ("ws-ID").
  Click = `Workspaces::focus(id)` (Hyprland Lua dispatch at the pinned main). Eww's
  "Workspace N" tooltip is dropped (Amane has no tooltips). Snap: sway keeps one workspace
  per output, so each pill shows a single active ice pill (56 px frame); dots/hover/switch
  animation need the PC.
  PC check: each monitor's pill lists only its own workspaces; switching (keys or clicks)
  slides the active pill to the new dot within ~0.2 s and the pill resizes smoothly when
  workspaces are created or destroyed; hovering a dot lightens it; clicking switches. A
  special workspace (Super+R scratchpad) doesn't appear as a dot.
- 2026-12-03 M5 (menus): `state.rs` Menus service (open = (Menu, monitor), go_x set on open;
  toggle closes others like eww's single focused popup) + IPC `toggle-power|toggle-go|
  toggle-cc [MONITOR]` (default: monitor of the focused workspace) and `close-menus`.
  `menus.rs`: power + Go dropdowns as data (`Entry::Item(label, cmd) | Separator`, heights
  tested), Layer::Overlay, Keyboard::Exclusive + Escape closes. Checked in Amane's source that
  `visible(false)` detaches the buffer (unmaps), so a hidden menu can't hold the keyboard.
  Items close the menu, then `amane::spawn` the eww command; hover = ice with ink text.
  Click-away: `scrim` = Full×Full transparent layer (Layer::Top, Zone::Ignore, ns
  `amane-scrim`), visible on every monitor while any popup is open; its click closes it
  (replaces eww :unfocus-close; Amane has no focus-lost event). `bar::go_menu_x(app)`
  replaces eww's 57 + 8·len with real widths (tested). The bar's logo/Go/CC toggle.
  Window registration order: scrim before popups. snap gained `-r "x,y WxH"` region crops.
  Snap: power menu under the logo and Go menu under "Go" (via IPC), layout as eww.
  M8 note: keep the scrim out of the blur rule (regex `amane-(bar|dock|power|go|cc)`).
  PC check: clicking the logo or Go opens its menu under the button and again closes it;
  clicking anywhere else (other monitor, desktop, a window, the bar) closes it; Escape
  closes it; hovering an item turns it ice with dark text; each item works (Sleep, Restart,
  Shut Down, Log Out; Projects/Downloads/Documents open yazi in Ghostty);
  `amane ipc call toggle-power` toggles on the focused monitor. Opening a menu takes the
  keyboard until it closes (by design, like eww menus).
- 2026-12-03 M6 (control center; loop restarted 18:45 after a session restart had dropped
  the 08:08 wake-up): `cc.rs` = panel (320 wide, top-right, margin 6/8, Overlay, Exclusive +
  Escape, ns `amane-cc`) of cards that each return their height (from `ui::line_height`,
  i.e. `Text::height_in` with the UI font), so the window is exactly as tall as its cards.
  Connections card: eww conn-rows (bubble ice + `*-ink.svg` when on; nmcli / mullvad /
  tailscale toggles via `amane::spawn`). Display card: `services/ddc.rs` (`new()` = the
  hardcoded 3 monitors at 50% like eww's :initial, because new() runs on the draw thread and
  ddcutil takes seconds; `listen()` queries right away, then every 60s; `ddc::set` updates at
  once and spawns `scripts/brightness set`). `amane/scripts/brightness` = eww's script with
  `get` printing `NAME BUS MODEL VALUE MAX` lines (parser tested), lock dir `amane-ddc`.
  Sound card: mute button (`Audio::toggle_mute`) + slider (`Audio::set_volume`). Now Playing
  (`Media`): "artist - title" elided, prev / play-pause / next; hidden without a title.
  `ui::slider`: 10px track, sky fill, no knob; `on_drag` fires on press and keeps reporting
  after leaving, so click and drag set value = x / width (clamped, tested). This replaces the
  eww 0–98 slider hack (no GTK scale, no clamp bug). Snap (fake ddcutil on PATH, 70/100):
  connection rows, 3 brightness sliders at 70%, Sound card; panel height fits the cards.
  PC check: the CC button / `amane ipc call toggle-cc` opens it top-right; Ethernet, Mullvad
  and Tailscale rows show the right state, turn ice when on, and a click toggles them (state
  follows within 3-5 s); brightness sliders move smoothly and the monitors follow (DDC is
  slow, the script coalesces drags); the sound slider and mute button work and stay in sync
  with keys/wpctl; Now Playing appears while something plays and its buttons work; click
  outside / Escape closes it.
- 2026-12-03 M7 (polish): hover now fades like eww's `transition: background-color 120ms`.
  `hover.rs` keeps one `Animation` (0→1, 120 ms) per (monitor, item); `track()` retargets it
  from on_hover (allowed: a handler, not a view); `amount()` reads it in views and keeps
  frames coming only while it moves. `ui::mix(from, to, t)` blends #rrggbb(aa) per channel
  incl. alpha (Color has no channel getters, so it parses the theme's hex; tested). Used by
  pill buttons, CC rows, dock dots (rest .35 ↔ hover .6) and menu items (clear → ice; text
  flips to ink past halfway). Media buttons get eww's 8px radius. `hover::is` removed.
  Resting look unchanged (snap matches M6). Polling stays at eww's intervals; the only
  faster one is DockAnim's 50 ms memory read (no command).
  PC check: hovering bar items, CC rows, media buttons and dock dots fades in/out smoothly
  (~0.12 s), menu items fade to ice; `AMANE_FRAMES=1 amane dev` prints frames while
  hovering/animating and goes quiet when you leave the shell alone (no idle redraws).
- 2026-12-03 M8 (Hyprland switch, `testing` only): `hypr/modules/autostart.lua` starts
  `~/.cargo/bin/amane run` (full path: ~/.cargo/bin may not be on Hyprland's PATH); the eww
  launch line stays as a comment. `hypr/modules/windowrules.lua`: layer rule `amane-blur`
  for `amane-(bar|dock|power|go|cc)` (named, so `amane-scrim` is never blurred), same
  ignore_alpha 0.3. eww files untouched. No shell code changed (M7 checks stand). No Lua
  interpreter in the box: edits are string/comment changes only.
  PC setup (one time):
    1. Amane CLI from the SAME pin as the box (main @ 544cbfc, not the v0.1.2 tag, which
       lacks Hyprland Lua dispatch): `git clone https://github.com/MystiaFin/amane ~/src/amane
       && cd ~/src/amane && git checkout 544cbfc && ./install.sh` (pacman deps + cargo install)
    2. `cd <projects>/Dotfiles && git fetch && git switch testing && git pull && stow .`
       (`amane/` lands at ~/.config/amane, Amane's default folder; no `amane target` needed)
    3. `amane compile` (first build: several minutes)
    4. `eww kill; amane run` (or log out and in: autostart now starts Amane)
    Back to eww: `pkill amane-shell; ~/.config/eww/scripts/launch`, or `git switch main`.
  PC check: after `hyprctl reload` the bar, dock and popups are frosted (blur), the clicks-away
  layer is not; all earlier PC-check lists (M1-M7) now apply to the real session.
- 2026-12-03 M9 (self-review, no subagents): removed theme.rs' `#![allow(dead_code)]`
  (nothing was unused). rust-skills `anti-stringly-typed`: Mullvad / Tailscale states are
  now enums `parse::Vpn {Connected, Connecting, Off}` / `parse::Tailnet {Running,
  NeedsLogin, Off}` instead of strings compared in 3 files (tests updated). Bug fix: with
  no ethernet adapter the Ethernet row no longer runs `nmcli device connect ''` (eww did).
  `lint-pedantic-selective`: one pedantic pass gave 20 lints; applied map_unwrap_or (4) and
  doc_markdown (2) via `clippy --fix`; left 14 cast lints (usize/u32 → f32 counts, f32 →
  u8/u32/i32 after clamp/round on bounded values: no precision or sign loss possible).
  rustfmt over all shell sources. Reviewed lock use: views only read services and drop
  guards before calling into others (dots: DockAnim then Workspaces, same order as the
  DockAnim thread); handlers only write. 18 tests + clippy -D warnings green; regression
  snaps (CC, power menu) identical to M6/M5.
  Known limits, all on the PC-check lists: blur, hover fades, workspace switching, real
  DDC/audio/media/VPN data can't be exercised headless. Service `new()`s for clock / focus
  / mullvad / tailscale / nmcli run one short command on the draw thread at first use
  (startup only; ddc deliberately doesn't).
- 2026-12-03 M10 (cutover; the user tested on the PC and asked for it): after the soft-lock
  fixes ("fix softlock", "inert popups", "anchor closed popups", Hyprland `no_anim` rule for
  the popups) it worked on the user's RTX 3060 Ti. Autostart = `~/.cargo/bin/amane run`
  (escape: `pkill -x amane-shell`); `eww/` deleted, the eww blur rule removed, and comments
  elsewhere that named eww point to amane now. `testing` fast-forwarded into `main` at the
  user's request. Still open: why hidden popups mapped on NVIDIA (WGPU_BACKEND test not run).
- 2026-12-15 (framework fix): the dock's active pill stopped moving once the scratchpad
  existed (it always does since `hypr/modules/keybinds.lua` starts a terminal in it). The
  user's Lua-config Hyprland reports `"id":null` for `special:magic` in `hyprctl -j
  workspaces`; Amane's `compositor/hyprland.rs::parse` read the id with `?` before skipping
  specials, so every refresh returned None and `Workspaces` kept the first list. Fix (in the
  framework, so a local patch): check the name first, and skip an unreadable id instead of
  dropping the list; test built from the user's real replies. Sway was fine (headless test at
  scale 1 and 1.6). PC: `cd ~/src/amane && git apply <projects>/Dotfiles/amane/patches/hyprland-special-null-id.patch
  && cargo install --path cli && amane compile`, then `pkill -x amane-shell; ~/.cargo/bin/amane run &`.
  PC check: with a terminal in the scratchpad, switching workspaces moves the pill.
  Applied on the PC and confirmed working the same day. Not sent upstream as a PR (the user
  doesn't submit code they haven't read); the user files an issue instead.
  (`<projects>`: the user's projects folder, where the PC's Dotfiles checkout lives.)
- 2026-12-20 (calendar popup, on `testing`; the user asked for read-only + Taskwarrior,
  Proton Calendar left out: no official API, only unofficial bridges): clicking the clock
  (now a hover pill, text in the same spot) or `amane ipc call toggle-calendar [MONITOR]`
  opens `calendar.rs` (ns `amane-cal`, top right like the CC, OnDemand keys, closes like the
  other popups). Month grid (Monday first, always 6 weeks), today in ice, selected day
  outlined, a dot under days with pending tasks due; below, the selected day's tasks (today
  also lists overdue ones, dated in ice), max 8 lines then "+N more". Months: arrows, wheel
  over the grid, Left/Right or y/e; the title or Home = today. Data: `scripts/tasks` =
  `task ... status:pending due.any: export | jq` → `DATE<TAB>TIME<TAB>PROJECT<TAB>DESC` in
  local time (jq strflocaltime, DST-correct; checked with TZ=Europe/Berlin), read-only
  (rc.hooks/recurrence/gc off, so new recurring instances appear after a normal `task`
  run). Loaded on a thread each time the popup opens, no polling. `date.rs` = date math
  (Hinnant day numbers, tested); `ui::popup_box` + `ui::dim` now shared by menus/CC/calendar
  (snaps of CC and power menu unchanged); `theme::FADED` shared by ethernet-off and other-month
  days. Hyprland: `cal` added to AMANE_POPUPS (blur + no_anim). Box: taskwarrior 2.6.2 added
  to ~/.claude/box/packages for samples (PC: 3.x, same export format). 35 tests + clippy
  green; snaps: closed state empty, clock text unmoved (its hover pill's left padding is
  ITEM_PAD_X 10 instead of 6, so the CC button and status icons sit 4 px further left),
  open calendar with sample tasks.
  PC (try it by hand first, autostart keeps the old build until you compile):
    `cd <projects>/Dotfiles && git switch testing && git pull && stow .`, then
    `pkill -x amane-shell; amane dev` in a terminal (Ctrl+C stops it).
    Back: Ctrl+C, `git switch main`, `amane compile`, `~/.cargo/bin/amane run &`.
  PC check: `task` and `jq` installed; clicking the clock opens the calendar under it and
  again closes it; clicking elsewhere / Escape closes it; days with due tasks have dots and
  match `task due.any: list`; times are local; clicking a day lists its tasks; clicking a
  faded day jumps to its month; arrows / wheel / Left-Right / y-e change month, title or Home
  goes back; opening it after `task add X due:today` shows X; the popup is frosted.
- 2026-12-20 (judge review of 71d95bc "calendar popup", independent subagent: 8.5/10; correctness 8.5,
  safety 9.5, style 9, tests 8, UX 7.5). Fixed: today's own tasks now come before the
  overdue ones (a backlog of 8+ overdue hid them; test added); `scripts/tasks` forces
  `rc.json.array=on` (a taskrc with it off gave silently empty output) and prints
  `error<TAB>MESSAGE` (no task/jq, export failed), shown instead of "Nothing due";
  `date` and the load run on the loader thread (only the first `new()` asks `date` on the
  draw thread), and a load counter stops an older load from overwriting a newer one; the
  day title shows the year when it isn't this year's; `month_name` no longer hides bad
  months behind `% 12`. Kept: `today` refreshes only on opening (documented). 37 tests +
  clippy green; snaps of the reordered list and the error note.
