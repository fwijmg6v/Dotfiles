vim.g.mapleader = " "
vim.g.maplocalleader = " "

local INDENT = 2
local opt = vim.opt

opt.clipboard = "unnamedplus"
-- A server has no clipboard tool, so yanks go to the terminal as OSC 52 and land in
-- the clipboard of the PC you SSH from. p pastes the last yank of this nvim: asking the
-- terminal for its clipboard prompts or hangs, so use the terminal's own paste for that.
local osc52 = require("vim.ui.clipboard.osc52")
local last_yank = { { "" }, "v" }
local function copy(register)
	local send = osc52.copy(register)
	return function(lines, regtype)
		last_yank = { lines, regtype }
		send(lines)
	end
end
local function paste()
	return last_yank
end
vim.g.clipboard = {
	name = "OSC 52, copy only",
	copy = { ["+"] = copy("+"), ["*"] = copy("*") },
	paste = { ["+"] = paste, ["*"] = paste },
}
opt.number = true
opt.relativenumber = true
opt.signcolumn = "yes"
opt.cursorline = true
opt.scrolloff = 8
opt.termguicolors = true

opt.shiftwidth = INDENT
opt.tabstop = INDENT
opt.softtabstop = INDENT
opt.expandtab = true
opt.smartindent = true

opt.ignorecase = true
opt.smartcase = true

opt.splitright = true
opt.splitbelow = true

opt.undofile = true
opt.swapfile = false
opt.updatetime = 250

opt.completeopt = { "menu", "menuone", "noselect" }

vim.cmd.colorscheme("icemono")
