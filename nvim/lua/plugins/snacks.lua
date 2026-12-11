local function terminal()
	Snacks.terminal()
end

return {
	"folke/snacks.nvim",
	priority = 1000,
	lazy = false,
	keys = {
		-- VS Code-style project tree on the right; press again to close
		{ "<leader>t", function() Snacks.explorer() end, desc = "File tree" },
		-- shell in a bottom split, also from inside it; a real terminal, unlike
		-- :!cmd, so programs keep their colours. Some terminals send <c-_> for Ctrl+/
		{ "<c-/>", terminal, mode = { "n", "t" }, desc = "Terminal" },
		{ "<c-_>", terminal, mode = { "n", "t" }, desc = "Terminal" },
	},
	opts = {
		explorer = { enabled = true },
		terminal = {
			win = {
				-- editor background (transparent in icemono), not the charcoal
				-- that snacks windows use by default
				wo = { winhighlight = "Normal:Normal,NormalNC:Normal,WinBar:SnacksWinBar,WinBarNC:SnacksWinBarNC" },
			},
		},
		picker = {
			enabled = true,
			sources = {
				explorer = {
					layout = { layout = { position = "right" } },
					win = {
						list = {
							-- y h a e = left down up right, as everywhere (keymaps.lua);
							-- the keys they displace move to their Graphite spots
							keys = {
								["y"] = "explorer_close", -- fold dir / go to parent
								["h"] = "list_down",
								["a"] = "list_up",
								["e"] = "confirm", -- open file / unfold dir
								["n"] = "explorer_add", -- new file or dir/ (was a)
								["j"] = { "explorer_yank", mode = { "n", "x" } }, -- copy path (was y)
								["<c-a>"] = false, -- keep <C-a> = window up, not select all
							},
						},
					},
				},
			},
		},
		notifier = { enabled = true, timeout = 3000 },
		bigfile = { enabled = true },
		quickfile = { enabled = true },
		statuscolumn = { enabled = true },
		words = { enabled = true }, -- highlight references under the cursor
		dashboard = {
			enabled = true,
			sections = {
				{ section = "header" },
				{ section = "keys", gap = 1, padding = 1 },
				{ section = "recent_files", limit = 8, padding = 1 },
				{ section = "startup" },
			},
		},
	},
}
