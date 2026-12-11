local CURSOR_SIZE = "24"
hl.env("XCURSOR_SIZE", CURSOR_SIZE)
hl.env("HYPRCURSOR_SIZE", CURSOR_SIZE)

-- for everything started in the session (scripts, git, sudoedit), not just fish
hl.env("EDITOR", "nvim")
hl.env("VISUAL", "nvim")
