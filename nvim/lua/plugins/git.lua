return {
	"lewis6991/gitsigns.nvim",
	event = { "BufReadPre", "BufNewFile" },
	opts = {
		signs = {
			add = { text = "│" },
			change = { text = "│" },
			delete = { text = "_" },
			topdelete = { text = "‾" },
			changedelete = { text = "~" },
			untracked = { text = "┆" },
		},
		current_line_blame = true,
		current_line_blame_opts = { delay = 500, virt_text_pos = "eol" },
		on_attach = function(buffer)
			local gitsigns = require("gitsigns")
			local function map(keys, action, desc)
				vim.keymap.set("n", keys, action, { buffer = buffer, desc = desc })
			end
			map("]h", gitsigns.next_hunk, "Next git hunk")
			map("[h", gitsigns.prev_hunk, "Previous git hunk")
			map("<leader>hp", gitsigns.preview_hunk, "Preview hunk")
			map("<leader>hs", gitsigns.stage_hunk, "Stage hunk")
			map("<leader>hr", gitsigns.reset_hunk, "Reset hunk")
		end,
	},
}
