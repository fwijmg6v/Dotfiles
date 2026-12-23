-- Numbered sockets, so yazi can send files to a running nvim (yazi/nvim-send).
-- Each nvim takes the first free number, 1 to 5, and gives it back on exit; the
-- statusline shows it. nvim itself clears a socket left behind by a crash.
local SLOTS = 5

local M = {
	number = nil, -- this nvim's slot; none if all are taken
}

local function claim()
	local runtime_dir = vim.env.XDG_RUNTIME_DIR
	if not runtime_dir or #vim.api.nvim_list_uis() == 0 then -- headless
		return
	end
	for number = 1, SLOTS do
		-- fails if another nvim listens there
		if pcall(vim.fn.serverstart, ("%s/nvim-%d.sock"):format(runtime_dir, number)) then
			M.number = number
			vim.cmd.redrawstatus()
			return
		end
	end
end

function M.setup()
	vim.api.nvim_create_autocmd("VimEnter", {
		desc = "Listen on the first free nvim slot",
		group = vim.api.nvim_create_augroup("slots", { clear = true }),
		callback = claim,
	})
end

return M
