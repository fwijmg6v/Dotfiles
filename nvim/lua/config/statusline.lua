-- ~/.config/nvim/lua/config/statusline.lua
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
local p = {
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
-- editor (icemono.lua is transparent). Use p.ink here for a solid bar.
local fill = "NONE"

-- name and text colour of the first segment (starship's $os spot)
local modes = {
	n = { "NORMAL", p.ice },
	i = { "INSERT", p.sky },
	v = { "VISUAL", p.slate },
	V = { "V-LINE", p.slate },
	["\22"] = { "V-BLOCK", p.slate }, -- <C-v>
	s = { "SELECT", p.slate },
	S = { "S-LINE", p.slate },
	["\19"] = { "S-BLOCK", p.slate }, -- <C-s>
	R = { "REPLACE", p.coral },
	c = { "COMMAND", p.ice },
	r = { "PROMPT", p.ice },
	["!"] = { "SHELL", p.ice },
	t = { "TERMINAL", p.sky },
}

-- same symbols as the starship language modules, plus zig, typst and lua
local ft_icons = {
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
	local d = vim.b[buf].gitsigns_status_dict
	if d then
		if (d.added or 0) > 0 then
			text = text .. " +" .. d.added
		end
		if (d.changed or 0) > 0 then
			text = text .. " ~" .. d.changed
		end
		if (d.removed or 0) > 0 then
			text = text .. " -" .. d.removed
		end
	end
	return esc(text)
end

local function lang_segment(buf)
	local ft = vim.bo[buf].filetype
	if ft == "" then
		return nil
	end
	local text = ft_icons[ft] and (ft_icons[ft] .. " " .. ft) or ft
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
	local n = vim.diagnostic.count(buf)
	local sev = vim.diagnostic.severity
	local parts = {}
	if (n[sev.ERROR] or 0) > 0 then
		parts[#parts + 1] = color(p.coral, p.border) .. " " .. n[sev.ERROR]
	end
	if (n[sev.WARN] or 0) > 0 then
		parts[#parts + 1] = color(p.sky, p.border) .. " " .. n[sev.WARN]
	end
	if #parts == 0 then
		return nil
	end
	return table.concat(parts, " ")
end

-- segments left to right; each arrow is drawn in the segment's colour on the
-- next segment's background (the editor background after the last one)
local function left(segs)
	local out = {}
	for i, s in ipairs(segs) do
		local next_bg = segs[i + 1] and segs[i + 1].bg or fill
		out[#out + 1] = color(s.fg, s.bg) .. " " .. s.text .. " " .. color(s.bg, next_bg) .. sep_right
	end
	return table.concat(out)
end

function M.render()
	-- %! expressions run in the current window; g:statusline_winid is the
	-- window whose statusline is being drawn
	local win = vim.g.statusline_winid or vim.api.nvim_get_current_win()
	local buf = vim.api.nvim_win_get_buf(win)

	local segs = {}
	local function add(bg, fg, text)
		if text then
			segs[#segs + 1] = { bg = bg, fg = fg, text = text }
		end
	end

	local mode = vim.api.nvim_get_mode().mode
	local m = modes[mode] or modes[mode:sub(1, 1)] or { mode, p.ice }
	add(p.charcoal, m[2], " " .. m[1]) -- Arch logo, as starship's [os]
	add(p.ice, p.charcoal, file_segment(buf))
	add(p.sky, p.charcoal, dir_segment(buf))
	add(p.slate, p.ink, git_segment(buf))
	add(p.steel, p.ink, lang_segment(buf))
	add(p.border, p.sky, diag_segment(buf))

	-- right end like starship's cmd_duration: ice block behind a 
	local right = color(p.ice, fill) .. sep_left .. color(p.charcoal, p.ice) .. " %l:%c  %p%% "

	return left(segs) .. color(p.sky, fill) .. "%=" .. right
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
