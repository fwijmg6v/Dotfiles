return {
	"stevearc/conform.nvim",
	event = { "BufWritePre" },
	cmd = { "ConformInfo" },
	opts = {
		formatters_by_ft = {
			rust = { "rustfmt" },
			zig = { "zigfmt" },
			python = { "ruff_format", "ruff_organize_imports" },
			lua = { "stylua" },
			toml = { "taplo" },
			yaml = { "yamlfmt" },
			json = { "jq" },
			sql = { "sql_formatter" },
		},
		format_on_save = {
			timeout_ms = 1500,
			lsp_format = "fallback", -- the LSP formats what has no formatter above (typst)
		},
	},
}
