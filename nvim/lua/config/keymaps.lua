local map = vim.keymap.set
local sql_filetypes = require("config.filetypes").sql

-- Graphite layout. Letters keep their vim meaning, except: movement on y h a e
-- (QWERTY hjkl spot), append on n (mirrors i), and whatever those displace moves
-- to the freed j k l.
local motion_modes = { "n", "x", "o" }
map(motion_modes, "y", "h")
map(motion_modes, "h", "j")
map(motion_modes, "a", "k")
map(motion_modes, "e", "l")
-- displaced commands
map(motion_modes, "j", "y") -- yank (jj = yank line)
map("n", "J", "y$")
map("x", "J", "Y")
map(motion_modes, "k", "n") -- search next/prev (k sits where QWERTY n was)
map(motion_modes, "K", "N")
map(motion_modes, "l", "e") -- end of word/WORD
map(motion_modes, "L", "E")
map("n", "n", "a") -- append / append at end of line
map("n", "N", "A")
map({ "x", "o" }, "n", "a") -- "around" text objects: dnw, cn( (mirrors i = inner)
map("x", "N", "A")
-- shifted movement keys do what shifted hjkl did
map(motion_modes, "Y", "H") -- screen top
map({ "n", "x" }, "H", "J") -- join lines
map({ "n", "x" }, "A", "K") -- keywordprg; LSP hover set below
map(motion_modes, "E", "L") -- screen bottom

vim.api.nvim_create_autocmd("LspAttach", {
	desc = "LSP hover on A (Graphite shift-up)",
	group = vim.api.nvim_create_augroup("graphite-lsp", { clear = true }),
	callback = function(event)
		map("n", "A", vim.lsp.buf.hover, { buffer = event.buf, desc = "LSP hover" })
		map("n", "K", "N", { buffer = event.buf }) -- keep K = search prev over the LSP default
	end,
})

-- <leader>r runs the current file: the SQL query (dadbod), or the script/crate
-- in a terminal split
local function run_in_split(command)
	vim.cmd("w")
	vim.cmd("split | terminal " .. command)
	vim.cmd("startinsert")
end
map({ "n", "v" }, "<leader>r", function()
	local filetype = vim.bo.filetype
	if vim.tbl_contains(sql_filetypes, filetype) then
		vim.cmd("DB")
	elseif filetype == "python" then
		run_in_split("python3 " .. vim.fn.expand("%"))
	elseif filetype == "rust" then
		run_in_split("cargo run")
	else
		print("No runner configured for filetype: " .. filetype)
	end
end, { silent = true, desc = "Run code / SQL query" })

-- windows: the same y h a e as movement and Hyprland
map("n", "<C-y>", "<C-w>h", { desc = "Go to left window" })
map("n", "<C-e>", "<C-w>l", { desc = "Go to right window" })
map("n", "<C-h>", "<C-w>j", { desc = "Go to lower window" })
map("n", "<C-a>", "<C-w>k", { desc = "Go to upper window" })
map({ "n", "x" }, "<C-k>", "<C-a>", { desc = "Increment number" }) -- displaced from <C-a>

-- keep the selection after indenting
map("v", "<", "<gv")
map("v", ">", ">gv")

map("n", "[d", vim.diagnostic.goto_prev, { desc = "Previous diagnostic" })
map("n", "]d", vim.diagnostic.goto_next, { desc = "Next diagnostic" })
map("n", "<leader>e", vim.diagnostic.open_float, { desc = "Show diagnostic" })

-- snacks.picker; guarded so this file loads before the plugin is installed
local function snacks_pick(picker)
	return function()
		local ok, snacks = pcall(require, "snacks")
		if ok then
			snacks.picker[picker]()
		end
	end
end

map("n", "<leader>ff", snacks_pick("files"), { desc = "Find files" })
map("n", "<leader>fg", snacks_pick("grep"), { desc = "Grep in project" })
map("n", "<leader>fb", snacks_pick("buffers"), { desc = "Find buffers" })
map("n", "<leader>fr", snacks_pick("recent"), { desc = "Recent files" })
map("n", "<leader>fs", snacks_pick("lsp_symbols"), { desc = "Document symbols" })
map("n", "<leader>fd", snacks_pick("diagnostics"), { desc = "Diagnostics" })
