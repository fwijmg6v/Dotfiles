local CURSOR_SIZE = "24"
hl.env("XCURSOR_SIZE", CURSOR_SIZE)
hl.env("HYPRCURSOR_SIZE", CURSOR_SIZE)

-- for everything started in the session (scripts, git, sudoedit), not just fish
hl.env("EDITOR", "nvim")
hl.env("VISUAL", "nvim")

-- one ssh agent for the whole session (started in autostart.lua): git push works
-- in every tab and split, and zmx sessions pick it up too
hl.env("SSH_AUTH_SOCK", (os.getenv("XDG_RUNTIME_DIR") or "/tmp") .. "/ssh-agent.socket")
