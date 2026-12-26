return {
	"saghen/blink.cmp",
	lazy = false,
	dependencies = { "rafamadriz/friendly-snippets" },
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
		},
	},
	opts_extend = { "sources.default" },
}
