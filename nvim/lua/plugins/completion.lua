local sql_filetypes = require("config.filetypes").sql

-- dadbod completion knows the live database schema; it's an nvim-cmp source,
-- so it goes through blink.compat
local per_filetype = {}
for _, filetype in ipairs(sql_filetypes) do
	per_filetype[filetype] = { "dadbod", "lsp", "buffer" }
end

return {
	"saghen/blink.cmp",
	lazy = false,
	dependencies = {
		"rafamadriz/friendly-snippets",
		{ "saghen/blink.compat", version = "*", lazy = true, opts = {} },
	},
	version = "v0.*", -- release with the prebuilt Rust matcher, no source build
	opts = {
		keymap = { preset = "default" }, -- Ctrl-y accept, Ctrl-n/p or arrows navigate, Ctrl-Space open
		appearance = {
			nerd_font_variant = "mono",
		},
		completion = {
			documentation = { auto_show = true, auto_show_delay_ms = 200 },
			menu = {
				border = "single",
				draw = {
					columns = { { "kind_icon" }, { "label", "label_description", gap = 1 } },
				},
			},
		},
		signature = { enabled = true, window = { border = "single" } },
		sources = {
			default = { "lsp", "path", "snippets", "buffer" },
			per_filetype = per_filetype,
			providers = {
				dadbod = {
					name = "vim-dadbod-completion", -- must match the name the plugin registers
					module = "blink.compat.source",
				},
			},
		},
	},
	opts_extend = { "sources.default" },
}
