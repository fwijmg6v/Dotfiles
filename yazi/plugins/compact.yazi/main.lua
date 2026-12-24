--- @sync entry
-- Only the current directory as a tree, no parent, preview or status line: yazi as
-- a file list beside nvim. `plugin compact` toggles it, init.lua starts in it for nvide.

local root_layout = Root.layout

-- the file list also gets the status line's row
local function layout_without_status(self)
	root_layout(self)
	local list, status = self._chunks[3], self._chunks[4]
	self._chunks[3] = ui.Rect { x = list.x, y = list.y, w = list.w, h = list.h + status.h }
	self._chunks[4] = ui.Rect { x = status.x, y = status.y + status.h, w = status.w, h = 0 }
end

local function shrink(state)
	local ratio = rt.mgr.ratio
	state.full_ratio = { ratio[1], ratio[2], ratio[3] }
	rt.mgr.ratio = { 0, ratio[2], 0 }
	Root.layout = layout_without_status
	require("tree").start()
end

local function expand(state)
	rt.mgr.ratio = state.full_ratio
	Root.layout = root_layout
	state.full_ratio = nil
	require("tree").stop()
end

local function entry(state)
	if state.full_ratio then
		expand(state)
	else
		shrink(state)
	end
	ya.emit("app:resize", {})
end

return { setup = shrink, entry = entry }
