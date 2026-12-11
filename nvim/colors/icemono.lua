-- ice_mono for nvim (palette.toml names). Roles: steel comments, slate
-- identifiers, sky text, ice strings and accents, focus functions, magenta
-- keywords, yellow constants and types, coral errors.

vim.cmd("hi clear")
if vim.fn.exists("syntax_on") then
	vim.cmd("syntax reset")
end
vim.o.background = "dark"
vim.o.termguicolors = true
vim.g.colors_name = "icemono"

local palette = {
	ink = "#05080B",
	charcoal = "#0F151A", -- floats, cursorline
	border = "#161D23",
	inactive = "#262F36",
	steel = "#6C7D8B",
	slate = "#A4B9CB",
	secondary = "#C3D5E5", -- parameters, punctuation
	sky = "#E6F0F9",
	ice = "#BDE1FF",
	focus = "#E0F1FF",
	white = "#FFFFFF",
	coral = "#F7939B",
	soft_coral = "#FFB3B9",
	green = "#8AC77D",
	soft_green = "#ABDEA0",
	yellow = "#D7AE52",
	soft_yellow = "#ECC980",
	magenta = "#D19CE9",
	soft_magenta = "#E7BAFB",
}

local hl = vim.api.nvim_set_hl

-- Transparent: no editor background, so Ghostty's translucent ink (and
-- Hyprland's blur) shows through. false = solid ink. Floats stay charcoal.
local transparent = true
local canvas = transparent and "NONE" or palette.ink

-- Base editor
hl(0, "Normal",       { fg = palette.sky, bg = canvas })
hl(0, "NormalFloat",  { fg = palette.sky, bg = palette.charcoal })
hl(0, "NormalNC",     { fg = palette.sky, bg = canvas })
hl(0, "FloatBorder",  { fg = palette.border, bg = palette.charcoal })
hl(0, "FloatTitle",   { fg = palette.ice, bg = palette.charcoal, bold = true })
hl(0, "SignColumn",   { bg = canvas })
hl(0, "LineNr",       { fg = palette.steel })
hl(0, "CursorLineNr", { fg = palette.ice, bold = true })
hl(0, "CursorLine",   { bg = palette.charcoal })
hl(0, "CursorColumn", { bg = palette.charcoal })
hl(0, "ColorColumn",  { bg = palette.charcoal })
hl(0, "Visual",       { bg = palette.border })
hl(0, "VisualNOS",    { bg = palette.border })
hl(0, "Search",       { fg = palette.ink, bg = palette.soft_yellow })
hl(0, "IncSearch",    { fg = palette.ink, bg = palette.ice })
hl(0, "CurSearch",    { fg = palette.ink, bg = palette.ice, bold = true })
hl(0, "MatchParen",   { fg = palette.focus, bold = true, underline = true })
hl(0, "Pmenu",        { fg = palette.slate, bg = palette.charcoal })
hl(0, "PmenuSel",     { fg = palette.ink, bg = palette.ice, bold = true })
hl(0, "PmenuSbar",    { bg = palette.charcoal })
hl(0, "PmenuThumb",   { bg = palette.border })
hl(0, "StatusLine",   { fg = palette.sky, bg = palette.charcoal })
hl(0, "StatusLineNC", { fg = palette.steel, bg = palette.charcoal })
hl(0, "WinSeparator", { fg = palette.border })
hl(0, "VertSplit",    { fg = palette.border })
hl(0, "TabLine",      { fg = palette.steel, bg = palette.charcoal })
hl(0, "TabLineFill",  { bg = canvas })
hl(0, "TabLineSel",   { fg = palette.ink, bg = palette.ice, bold = true })
hl(0, "NonText",      { fg = palette.inactive })
hl(0, "Whitespace",   { fg = palette.inactive })
hl(0, "EndOfBuffer",  { fg = palette.ink })
hl(0, "FoldColumn",   { fg = palette.steel, bg = canvas })
hl(0, "Folded",       { fg = palette.slate, bg = palette.charcoal })
hl(0, "Directory",    { fg = palette.slate, bold = true })
hl(0, "Title",        { fg = palette.ice, bold = true })
hl(0, "ErrorMsg",     { fg = palette.coral })
hl(0, "WarningMsg",   { fg = palette.yellow })
hl(0, "Question",     { fg = palette.ice })
hl(0, "ModeMsg",      { fg = palette.slate })
hl(0, "MoreMsg",      { fg = palette.ice })

-- Syntax
hl(0, "Comment",       { fg = palette.steel, italic = true })
hl(0, "Constant",      { fg = palette.yellow })
hl(0, "String",        { fg = palette.ice })
hl(0, "Character",     { fg = palette.ice })
hl(0, "Number",        { fg = palette.yellow })
hl(0, "Boolean",       { fg = palette.yellow, bold = true })
hl(0, "Float",         { fg = palette.yellow })
hl(0, "Identifier",    { fg = palette.slate })
hl(0, "Function",      { fg = palette.focus, bold = true })
hl(0, "Statement",     { fg = palette.magenta })
hl(0, "Conditional",   { fg = palette.magenta })
hl(0, "Repeat",        { fg = palette.magenta })
hl(0, "Label",         { fg = palette.magenta })
hl(0, "Operator",      { fg = palette.sky })
hl(0, "Keyword",       { fg = palette.magenta, bold = true })
hl(0, "Exception",     { fg = palette.coral, bold = true })
hl(0, "PreProc",       { fg = palette.soft_magenta })
hl(0, "Include",       { fg = palette.magenta })
hl(0, "Define",        { fg = palette.magenta })
hl(0, "Macro",         { fg = palette.soft_magenta })
hl(0, "PreCondit",     { fg = palette.soft_magenta })
hl(0, "Type",          { fg = palette.yellow })
hl(0, "StorageClass",  { fg = palette.yellow, italic = true })
hl(0, "Structure",     { fg = palette.yellow })
hl(0, "Typedef",       { fg = palette.yellow })
hl(0, "Special",       { fg = palette.focus })
hl(0, "SpecialChar",   { fg = palette.focus })
hl(0, "Tag",           { fg = palette.magenta })
hl(0, "Delimiter",     { fg = palette.secondary })
hl(0, "SpecialComment", { fg = palette.steel, italic = true, bold = true })
hl(0, "Debug",         { fg = palette.coral })
hl(0, "Underlined",    { underline = true, fg = palette.ice })
hl(0, "Ignore",        { fg = palette.inactive })
hl(0, "Error",         { fg = palette.coral, bold = true })
hl(0, "Todo",          { fg = palette.ink, bg = palette.soft_yellow, bold = true })

-- Treesitter capture groups
hl(0, "@comment",             { link = "Comment" })
hl(0, "@string",              { link = "String" })
hl(0, "@string.escape",       { fg = palette.focus })
hl(0, "@number",               { link = "Number" })
hl(0, "@boolean",              { link = "Boolean" })
hl(0, "@function",             { link = "Function" })
hl(0, "@function.builtin",     { fg = palette.focus, italic = true })
hl(0, "@function.call",        { link = "Function" })
hl(0, "@function.method",      { link = "Function" })
hl(0, "@constructor",          { fg = palette.secondary })
hl(0, "@keyword",              { link = "Keyword" })
hl(0, "@keyword.function",     { fg = palette.magenta, italic = true })
hl(0, "@keyword.return",       { fg = palette.magenta, bold = true })
hl(0, "@keyword.operator",     { fg = palette.magenta })
hl(0, "@conditional",          { link = "Conditional" })
hl(0, "@repeat",               { link = "Repeat" })
hl(0, "@variable",             { fg = palette.sky })
hl(0, "@variable.builtin",     { fg = palette.slate, italic = true })
hl(0, "@variable.parameter",   { fg = palette.secondary })
hl(0, "@field",                { fg = palette.slate })
hl(0, "@property",             { fg = palette.slate })
hl(0, "@constant",             { link = "Constant" })
hl(0, "@constant.builtin",     { fg = palette.yellow, bold = true })
hl(0, "@type",                 { link = "Type" })
hl(0, "@type.builtin",         { fg = palette.yellow, italic = true })
hl(0, "@operator",             { link = "Operator" })
hl(0, "@punctuation.delimiter", { fg = palette.secondary })
hl(0, "@punctuation.bracket",  { fg = palette.secondary })
hl(0, "@punctuation.special",  { fg = palette.focus })
hl(0, "@tag",                  { link = "Tag" })
hl(0, "@tag.attribute",        { fg = palette.slate, italic = true })
hl(0, "@tag.delimiter",        { fg = palette.secondary })
hl(0, "@text.title",           { fg = palette.ice, bold = true })
hl(0, "@text.literal",         { fg = palette.slate })
hl(0, "@text.uri",             { fg = palette.ice, underline = true })
hl(0, "@markup.heading",       { fg = palette.ice, bold = true })
hl(0, "@markup.link",          { fg = palette.focus, underline = true })

-- Diagnostics
hl(0, "DiagnosticError", { fg = palette.coral })
hl(0, "DiagnosticWarn",  { fg = palette.yellow })
hl(0, "DiagnosticInfo",  { fg = palette.slate })
hl(0, "DiagnosticHint",  { fg = palette.steel })
hl(0, "DiagnosticOk",    { fg = palette.green })
hl(0, "DiagnosticUnderlineError", { undercurl = true, sp = palette.coral })
hl(0, "DiagnosticUnderlineWarn",  { undercurl = true, sp = palette.yellow })
hl(0, "DiagnosticUnderlineInfo",  { undercurl = true, sp = palette.slate })
hl(0, "DiagnosticUnderlineHint",  { undercurl = true, sp = palette.steel })
hl(0, "DiagnosticVirtualTextError", { fg = palette.coral, bg = palette.charcoal })
hl(0, "DiagnosticVirtualTextWarn",  { fg = palette.yellow, bg = palette.charcoal })
hl(0, "DiagnosticVirtualTextInfo",  { fg = palette.slate, bg = palette.charcoal })
hl(0, "DiagnosticVirtualTextHint",  { fg = palette.steel, bg = palette.charcoal })

-- Diff / Git
hl(0, "DiffAdd",    { fg = palette.green, bg = palette.charcoal })
hl(0, "DiffChange", { fg = palette.yellow, bg = palette.charcoal })
hl(0, "DiffDelete", { fg = palette.coral, bg = palette.charcoal })
hl(0, "DiffText",   { fg = palette.ice, bg = palette.border })
hl(0, "GitSignsAdd",    { fg = palette.green })
hl(0, "GitSignsChange", { fg = palette.yellow })
hl(0, "GitSignsDelete", { fg = palette.coral })

-- blink.cmp
hl(0, "BlinkCmpMenu",          { fg = palette.slate, bg = palette.charcoal })
hl(0, "BlinkCmpMenuBorder",    { fg = palette.border, bg = palette.charcoal })
hl(0, "BlinkCmpMenuSelection", { fg = palette.ink, bg = palette.ice, bold = true })
hl(0, "BlinkCmpDoc",           { fg = palette.sky, bg = palette.charcoal })
hl(0, "BlinkCmpDocBorder",     { fg = palette.border, bg = palette.charcoal })
hl(0, "BlinkCmpLabel",         { fg = palette.sky })
hl(0, "BlinkCmpLabelMatch",    { fg = palette.focus, bold = true })
hl(0, "BlinkCmpLabelDetail",   { fg = palette.steel })
hl(0, "BlinkCmpKind",          { fg = palette.slate })

-- snacks.nvim
-- Pickers and the file tree (<leader>t) sit on the editor background. Every
-- picker window links to SnacksPicker, which would otherwise be NormalFloat.
hl(0, "SnacksPicker",       { fg = palette.sky, bg = canvas })
hl(0, "SnacksPickerBorder", { fg = palette.border, bg = canvas })
hl(0, "SnacksPickerTitle",  { fg = palette.ice, bg = canvas, bold = true })
hl(0, "SnacksPickerFooter", { fg = palette.steel, bg = canvas })
hl(0, "SnacksNotifierInfo",  { fg = palette.slate })
hl(0, "SnacksNotifierWarn",  { fg = palette.yellow })
hl(0, "SnacksNotifierError", { fg = palette.coral })

-- dadbod-ui
hl(0, "db_ui_saved_query_name", { fg = palette.ice, bold = true })
hl(0, "db_ui_table",            { fg = palette.slate })
