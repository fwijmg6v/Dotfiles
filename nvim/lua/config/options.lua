vim.g.mapleader = " "
vim.g.maplocalleader = " "

local INDENT = 2
local opt = vim.opt

opt.clipboard = "unnamedplus"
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
