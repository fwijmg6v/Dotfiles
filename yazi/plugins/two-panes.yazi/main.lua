--- @sync entry
-- Parent and current directory only, no preview: yazi as a file list beside nvim.
--   plugin two-panes          toggle
--   plugin two-panes enter    switch it on (yazi/nvim-send, after sending a file)

local function entry(state, job)
	if state.full then
		if job.args[1] == "enter" then
			return
		end
		rt.mgr.ratio = state.full
		state.full = nil
	else
		local ratio = rt.mgr.ratio
		state.full = { ratio[1], ratio[2], ratio[3] }
		rt.mgr.ratio = { ratio[1], ratio[2], 0 }
	end
	ya.emit("app:resize", {})
end

return { entry = entry }
