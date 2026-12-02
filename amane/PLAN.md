# amane: replace the eww shell 1:1

Branch `testing` only (never `main`; the user merges). The loop is done by Claude directly,
no subagents. Approved plan: `/root/.claude/plans/get-started-on-a-melodic-cloud.md`.
Scope: exact parity with `eww/` (bar, workspace dock, power and Go menus, control center).
No tray, no extras.

## Ground truth
- Amane source: `/workspace/amane-src`, pinned to **main @ 544cbfc** (not the v0.1.2 tag:
  main adds Hyprland Lua-config dispatch, which this Hyprland needs, plus the reserve-margin
  fix for the dock and a GPU present fix). Read `src/` before using an API; don't guess.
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
- [ ] 0. Setup: build deps (done), Amane source pinned (done), `testing` worktree + scaffold +
  PLAN.md (done). Left: install the `amane` CLI (`cargo install --path cli --locked`), point
  `amane target` at the scaffold, prove `amane compile` builds headless, find how to run
  `cargo test` / `cargo clippy` on `~/.cache/amane/project`.
- [ ] 0b. Visual check harness: sway (headless, pixman), grim, mesa-vulkan-drivers (lavapipe),
  JetBrainsMono Nerd Font Mono; `/workspace/amane-src/tools/snap` runs the compiled shell on
  3 headless outputs, screenshots each, cleans up (trap, timeout, no stray processes).
- [ ] 1. Theme + empty windows: theme.rs, module skeleton, translucent bar (36px, top,
  reserve) and dock (bottom pill, margin 8, reserve) per monitor, namespaces `amane-*`.
- [ ] 2. Bar left: logo, focused-app service (socket2 via `amane::lines`, initial
  `hyprctl activewindow`), Go button, clock service.
- [ ] 3. Bar right: Mullvad / Tailscale / ethernet services + parsers, volume glyph
  (`Audio`), control-center button icon.
- [ ] 4. Dock: workspace dots from `Workspaces` (own monitor only), animated active pill,
  hover, click focus.
- [ ] 5. Menus: Menus service + IPC (`toggle-power`, `toggle-go`, `toggle-cc`), scrim window
  (click-away), Escape, power and Go menus with eww's exact actions.
- [ ] 6. Control center: panel and cards, connection rows + toggles, Slider widget, Sound,
  DDC Display (scripts/brightness, coalescing kept), Now Playing.
- [ ] 7. Polish to eww.scss: spacing, radii, hover/colour animations, icon sizes.
- [ ] 8. Hyprland switch (on `testing`): autostart `amane run`, blur rule `amane-.*`; eww
  files kept.
- [ ] 9. Self-review against rust-skills + Amane docs; fix; log.
- [ ] 10. Cutover, ONLY after the user OKs it on their PC: delete `eww/` on `testing`, push.
  The user merges into `main`.

## Blockers
- 2026-12-02: building third-party code is not permitted yet. `cargo install --path cli`
  (and so every `amane compile`) was denied by the permission check. Needs the user to
  allow it, e.g. a Bash allow rule for `cargo install --path cli --locked` and
  `amane compile` / `cargo test` / `cargo clippy` in `~/.cache/amane/project`, or to run
  the builds themselves.

## Log
- 2026-12-02 M0 (partial): apt dev headers installed; Amane cloned to /workspace/amane-src
  and pinned to main 544cbfc (see Ground truth for why not the tag); local `testing`
  fast-forwarded to main 45f2d4e; scaffold = the CLI's starter `main.rs` + `.gitignore`.
