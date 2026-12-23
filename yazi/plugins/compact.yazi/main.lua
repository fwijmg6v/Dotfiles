--- @sync entry
-- Only the current directory, no parent or preview: yazi as a file list beside nvim.
--   plugin compact          toggle
--   plugin compact enter    switch it on (yazi/nvim-send, after sending a file)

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
		rt.mgr.ratio = { 0, ratio[2], 0 }
	end
	ya.emit("app:resize", {})
end

return { entry = entry }
