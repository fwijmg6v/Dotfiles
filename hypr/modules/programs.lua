-- A global, not locals: each require()d module is its own Lua scope, and
-- autostart.lua and keybinds.lua need these.
Programs = {
	terminal = "ghostty",
	file_manager = "ghostty -e yazi",
	menu = "fuzzel",
	log_out = "~/.config/hypr/scripts/log-out", -- Amane's power menu runs it too
}
