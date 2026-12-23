local lazy_path = vim.fn.stdpath("data") .. "/lazy/lazy.nvim"
if not (vim.uv or vim.loop).fs_stat(lazy_path) then
	vim.fn.system({
		"git",
		"clone",
		"--filter=blob:none",
		"https://github.com/folke/lazy.nvim.git",
		"--branch=stable",
		lazy_path,
	})
end
vim.opt.rtp:prepend(lazy_path)

-- options first: it sets the colorscheme the statusline builds on
require("config.options")
require("config.statusline").setup()
require("config.slots").setup()
require("config.autocmds")
require("config.keymaps")

-- every file in lua/plugins/ is a lazy.nvim spec
require("lazy").setup({
	spec = { { import = "plugins" } },
	checker = { enabled = true, notify = false },
	performance = {
		rtp = {
			disabled_plugins = { "gzip", "tarPlugin", "tohtml", "tutor", "zipPlugin" },
		},
	},
})
