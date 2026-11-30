-- ~/.config/nvim/lua/plugins/oil.lua
-- Minimal file browser: a directory opens as a normal buffer. Move with the
-- usual keys, <CR> opens, - goes up a directory, and editing lines then :w
-- renames / creates / deletes files. g? lists the rest.

return {
	"stevearc/oil.nvim",
	lazy = false, -- `nvim .` opens oil instead of netrw
	keys = {
		{ "-", "<cmd>Oil<cr>", desc = "Open parent directory" },
	},
	opts = {
		default_file_explorer = true,
		columns = {}, -- names only (no icon plugin installed); dirs end in /
		skip_confirm_for_simple_edits = true,
		view_options = { show_hidden = true }, -- dotfiles visible; g. toggles
		keymaps = {
			-- oil's default <C-h> (horizontal split) would shadow the
			-- <C-h> window move from keymaps.lua; split moves to <C-x>
			["<C-h>"] = false,
			["<C-x>"] = { "actions.select", opts = { horizontal = true } },
		},
	},
}
