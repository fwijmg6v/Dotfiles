-- Cursor theme for Hyprland and for apps that draw their own (XWayland, some
-- GTK). Without one, a shape missing from the fallback (slurp's crosshair) came
-- out unscaled on the 1.6x panel. Adwaita is XCursor only (package
-- adwaita-cursors); Hyprland falls back to XCURSOR_THEME when no hyprcursor
-- theme of that name exists, so a hyprcursor theme later only changes this line.
local CURSOR_THEME = "Adwaita"
local CURSOR_SIZE = "24"
hl.env("XCURSOR_THEME", CURSOR_THEME)
hl.env("HYPRCURSOR_THEME", CURSOR_THEME)
hl.env("XCURSOR_SIZE", CURSOR_SIZE)
hl.env("HYPRCURSOR_SIZE", CURSOR_SIZE)

-- for everything started in the session (scripts, git, sudoedit), not just fish
hl.env("EDITOR", "nvim")
hl.env("VISUAL", "nvim")

-- one ssh agent for the whole session (started in autostart.lua): git push works
-- in every tab and split, and zmx sessions pick it up too
hl.env("SSH_AUTH_SOCK", (os.getenv("XDG_RUNTIME_DIR") or "/tmp") .. "/ssh-agent.socket")
