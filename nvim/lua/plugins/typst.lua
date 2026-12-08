-- ~/.config/nvim/lua/plugins/typst.lua
-- Live Typst preview in the browser, scrolling along with the cursor.
-- The LSP (tinymist: completion, errors, typstyle formatting on save) is in lsp.lua,
-- the tree-sitter parser in treesitter.lua.

return {
	"chomosuke/typst-preview.nvim",
	ft = "typst",
	version = "1.*",
	opts = {
		-- reuse mason's tinymist (on PATH inside nvim) instead of downloading another;
		-- websocat is still fetched by the plugin (needs curl)
		dependencies_bin = { tinymist = "tinymist" },
	},
	keys = {
		{ "<leader>p", "<cmd>TypstPreviewToggle<cr>", ft = "typst", desc = "Typst preview" },
	},
}
