-- Live Typst preview in the browser, following the cursor (LSP in lsp.lua)
return {
	"chomosuke/typst-preview.nvim",
	ft = "typst",
	version = "1.*",
	opts = {
		-- mason's tinymist instead of a second download; the plugin still fetches
		-- websocat (needs curl)
		dependencies_bin = { tinymist = "tinymist" },
	},
	keys = {
		{ "<leader>p", "<cmd>TypstPreviewToggle<cr>", ft = "typst", desc = "Typst preview" },
	},
}
