local map = vim.keymap.set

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
map({ "n", "x" }, "A", "K") -- keywordprg
map(motion_modes, "E", "L") -- screen bottom

-- windows: the same y h a e as movement and Hyprland
map("n", "<C-y>", "<C-w>h", { desc = "Go to left window" })
map("n", "<C-e>", "<C-w>l", { desc = "Go to right window" })
map("n", "<C-h>", "<C-w>j", { desc = "Go to lower window" })
map("n", "<C-a>", "<C-w>k", { desc = "Go to upper window" })
map({ "n", "x" }, "<C-k>", "<C-a>", { desc = "Increment number" }) -- displaced from <C-a>

-- keep the selection after indenting
map("v", "<", "<gv")
map("v", ">", ">gv")
