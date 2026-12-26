-- Servers use nvim 0.11's vim.lsp.config()/enable(); nvim-lspconfig only
-- supplies its default configs.
return {
	{
		"williamboman/mason.nvim",
		opts = {},
	},
	{
		"WhoIsSethDaniel/mason-tool-installer.nvim",
		dependencies = { "williamboman/mason.nvim" },
		opts = {
			ensure_installed = {
				-- servers
				"rust-analyzer",
				"basedpyright",
				"ruff",
				"lua-language-server",
				"taplo",
				"yaml-language-server",
				"json-lsp",
				"openscad-lsp",
				"tinymist", -- also used by typst-preview.nvim (typst.lua)
				"harper-ls",
				-- formatters (conform.lua)
				"stylua",
				"yamlfmt",
				"sql-formatter",
			},
		},
	},
	{
		"neovim/nvim-lspconfig",
		dependencies = {
			"WhoIsSethDaniel/mason-tool-installer.nvim",
			"saghen/blink.cmp",
		},
		config = function()
			local capabilities = require("blink.cmp").get_lsp_capabilities()

			local servers = {
				rust_analyzer = {
					settings = {
						["rust-analyzer"] = {
							check = { command = "clippy" },
							cargo = { allFeatures = true },
						},
					},
				},
				basedpyright = {
					settings = {
						basedpyright = {
							analysis = { typeCheckingMode = "standard" },
						},
					},
				},
				ruff = {}, -- Python lint + format; basedpyright does the types
				lua_ls = {
					settings = {
						Lua = {
							diagnostics = { globals = { "vim" } },
							workspace = { checkThirdParty = false },
						},
					},
				},
				taplo = {}, -- TOML
				yamlls = {},
				jsonls = {},
				openscad_lsp = {},
				-- zls comes from pacman with zig, not mason: it must match the zig version
				zls = {},
				-- part of the Swift toolchain (swift-bin from the AUR), not in mason; it
				-- would take C and C++ too. Formats on save through conform's LSP fallback
				sourcekit = {
					filetypes = { "swift" },
				},
				-- Typst; formats on save through conform's LSP fallback
				tinymist = {
					settings = { formatterMode = "typstyle" },
				},
				-- English grammar and spelling (local, no network), next to tinymist on
				-- Typst; only prose files, not code comments
				harper_ls = {
					filetypes = { "markdown", "typst" },
				},
			}

			for name, server in pairs(servers) do
				server.capabilities = vim.tbl_deep_extend("force", {}, capabilities, server.capabilities or {})
				vim.lsp.config(name, server)
				vim.lsp.enable(name)
			end
		end,
	},
}
