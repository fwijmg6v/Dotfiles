-- nvim-treesitter's main branch: install() + vim.treesitter.start(), no setup()
return {
	"nvim-treesitter/nvim-treesitter",
	branch = "main",
	lazy = false,
	build = ":TSUpdate",
	config = function()
		local parsers = {
			"rust", "python", "sql", "lua", "luadoc",
			"toml", "yaml", "json", "openscad", "zig", "swift", "typst",
			"bash", "markdown", "markdown_inline",
			"diff", "vim", "vimdoc", "query",
		}
		require("nvim-treesitter").install(parsers)

		vim.api.nvim_create_autocmd("FileType", {
			callback = function(args)
				local language = vim.treesitter.language.get_lang(args.match)
				if not language or not vim.tbl_contains(parsers, language) then
					return
				end
				if not vim.treesitter.language.add(language) then -- not built yet
					return
				end
				vim.treesitter.start(args.buf, language)
				vim.wo.foldmethod = "expr"
				vim.wo.foldexpr = "v:lua.vim.treesitter.foldexpr()"
				vim.wo.foldenable = false -- start unfolded
			end,
		})
	end,
}
