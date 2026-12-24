-- Powerline statusline matching starship.toml: same ice_mono palette, same
-- segment order and  arrows, so the prompt and the editor look alike.
--
--   mode  file  dir  git  language + LSP  diagnostics   ...    line:col %
--
-- Plain Lua, no plugin: vim.o.statusline calls M.render(). Needs a Nerd Font
-- (ghostty uses JetBrainsMono Nerd Font). laststatus = 3 draws one bar along
-- the bottom instead of one per split, like the prompt line.

local M = {}

-- starship.toml [palettes.ice_mono]
local palette = {
	ice = "#BDE1FF",
	sky = "#E6F0F9",
	slate = "#A4B9CB",
	steel = "#6C7D8B",
	border = "#161D23",
	charcoal = "#0F151A",
	ink = "#05080B",
	coral = "#F7939B",
}

local sep_right = ""
local sep_left = ""

-- behind the bar's gaps: no colour, so the terminal shows through like in the
-- editor (icemono.lua is transparent). Use palette.ink here for a solid bar.
local fill = "NONE"

-- name and text colour of the first segment (starship's $os spot)
local modes = {
	n = { "NORMAL", palette.ice },
	i = { "INSERT", palette.sky },
	v = { "VISUAL", palette.slate },
	V = { "V-LINE", palette.slate },
	["\22"] = { "V-BLOCK", palette.slate }, -- <C-v>
	s = { "SELECT", palette.slate },
	S = { "S-LINE", palette.slate },
	["\19"] = { "S-BLOCK", palette.slate }, -- <C-s>
	R = { "REPLACE", palette.coral },
	c = { "COMMAND", palette.ice },
	r = { "PROMPT", palette.ice },
	["!"] = { "SHELL", palette.ice },
	t = { "TERMINAL", palette.sky },
}

-- same symbols as the starship language modules, plus zig, typst and lua
local filetype_icons = {
	c = "",
	cpp = "",
	rust = "",
	go = "",
	javascript = "",
	typescript = "",
	php = "",
	java = "",
	kotlin = "",
	haskell = "",
	python = "",
	swift = "",
	zig = "",
	typst = "",
	lua = "",
}

-- One highlight group per fg/bg pair, made on first use. :colorscheme runs
-- `hi clear`, so the ColorScheme autocmd in setup() empties the cache.
local made = {}
local function color(fg, bg)
	local name = "Sl" .. fg:gsub("#", "") .. "_" .. bg:gsub("#", "")
	if not made[name] then
		vim.api.nvim_set_hl(0, name, { fg = fg, bg = bg })
		made[name] = true
	end
	return "%#" .. name .. "#"
end

-- a literal % in a file or branch name would start a statusline item
local function esc(s)
	return (s:gsub("%%", "%%%%"))
end

local function file_segment(buf)
	local name = vim.api.nvim_buf_get_name(buf)
	local text = name == "" and "[No Name]" or vim.fn.fnamemodify(name, ":t")
	if vim.bo[buf].modified then
		text = text .. " ●"
	end
	if vim.bo[buf].readonly or not vim.bo[buf].modifiable then
		text = text .. " "
	end
	return esc(text)
end

local function dir_segment(buf)
	local name = vim.api.nvim_buf_get_name(buf)
	local dir = name ~= "" and vim.fn.fnamemodify(name, ":~:.:h") or "."
	if dir == "." then
		dir = vim.fn.fnamemodify(vim.fn.getcwd(), ":~")
	end
	-- last 3 parts only, like starship's truncation_length = 3
	local parts = vim.split(dir, "/", { plain = true, trimempty = true })
	if #parts > 3 then
		dir = "…/" .. table.concat(parts, "/", #parts - 2)
	end
	return " " .. esc(dir)
end

-- gitsigns.nvim sets these buffer variables (nvim/lua/plugins/git.lua)
local function git_segment(buf)
	local head = vim.b[buf].gitsigns_head
	if not head or head == "" then
		return nil
	end
	local text = " " .. head
	local status = vim.b[buf].gitsigns_status_dict
	if status then
		if (status.added or 0) > 0 then
			text = text .. " +" .. status.added
		end
		if (status.changed or 0) > 0 then
			text = text .. " ~" .. status.changed
		end
		if (status.removed or 0) > 0 then
			text = text .. " -" .. status.removed
		end
	end
	return esc(text)
end

local function lang_segment(buf)
	local filetype = vim.bo[buf].filetype
	if filetype == "" then
		return nil
	end
	local text = filetype_icons[filetype] and (filetype_icons[filetype] .. " " .. filetype) or filetype
	local names = {}
	for _, client in ipairs(vim.lsp.get_clients({ bufnr = buf })) do
		names[#names + 1] = client.name
	end
	if #names > 0 then
		text = text .. " · " .. table.concat(names, ",")
	end
	return esc(text)
end

local function diag_segment(buf)
	local counts = vim.diagnostic.count(buf)
	local severity = vim.diagnostic.severity
	local parts = {}
	if (counts[severity.ERROR] or 0) > 0 then
		parts[#parts + 1] = color(palette.coral, palette.border) .. " " .. counts[severity.ERROR]
	end
	if (counts[severity.WARN] or 0) > 0 then
		parts[#parts + 1] = color(palette.sky, palette.border) .. " " .. counts[severity.WARN]
	end
	if #parts == 0 then
		return nil
	end
	return table.concat(parts, " ")
end

-- segments left to right; each arrow is drawn in the segment's colour on the
-- next segment's background (the editor background after the last one)
local function left(segments)
	local out = {}
	for i, segment in ipairs(segments) do
		local next_bg = segments[i + 1] and segments[i + 1].bg or fill
		out[#out + 1] = color(segment.fg, segment.bg) .. " " .. segment.text .. " " .. color(segment.bg, next_bg) .. sep_right
	end
	return table.concat(out)
end

function M.render()
	-- %! expressions run in the current window; g:statusline_winid is the
	-- window whose statusline is being drawn
	local win = vim.g.statusline_winid or vim.api.nvim_get_current_win()
	local buf = vim.api.nvim_win_get_buf(win)

	local segments = {}
	-- in a narrow window the segment with the highest `drop` goes first
	local function add(bg, fg, text, drop)
		if text then
			segments[#segments + 1] = { bg = bg, fg = fg, text = text, drop = drop }
		end
	end

	local mode = vim.api.nvim_get_mode().mode
	local mode_info = modes[mode] or modes[mode:sub(1, 1)] or { mode, palette.ice }
	local number = require("config.slots").number -- for yazi's l 1 to l 5
	local slot = number and number .. " " or ""
	add(palette.charcoal, mode_info[2], " " .. slot .. mode_info[1]) -- Arch logo, as starship's [os]
	add(palette.ice, palette.charcoal, file_segment(buf))
	add(palette.sky, palette.charcoal, dir_segment(buf), 2)
	add(palette.slate, palette.ink, git_segment(buf), 1)
	add(palette.steel, palette.ink, lang_segment(buf), 3)
	add(palette.border, palette.sky, diag_segment(buf))

	-- right end like starship's cmd_duration: ice block behind a 
	local right = color(palette.ice, fill) .. sep_left .. color(palette.charcoal, palette.ice) .. " %l:%c  %p%% "

	for drop = 3, 1, -1 do
		local bar = vim.api.nvim_eval_statusline(left(segments) .. right, { winid = win, maxwidth = 1000 })
		if bar.width <= vim.o.columns then
			break
		end
		segments = vim.tbl_filter(function(segment)
			return segment.drop ~= drop
		end, segments)
	end
	return left(segments) .. color(palette.sky, fill) .. "%=" .. right
end

function M.setup()
	vim.o.laststatus = 3
	vim.o.showmode = false -- the mode is in the bar
	vim.o.statusline = "%!v:lua.require'config.statusline'.render()"

	local group = vim.api.nvim_create_augroup("statusline", { clear = true })
	vim.api.nvim_create_autocmd("ColorScheme", {
		group = group,
		callback = function()
			made = {}
		end,
	})
	vim.api.nvim_create_autocmd({ "ModeChanged", "DiagnosticChanged", "LspAttach", "LspDetach" }, {
		group = group,
		command = "redrawstatus",
	})
	vim.api.nvim_create_autocmd("User", {
		group = group,
		pattern = "GitSignsUpdate",
		command = "redrawstatus",
	})
end

return M
