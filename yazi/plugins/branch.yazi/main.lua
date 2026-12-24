--- @sync entry
-- The git branch in the status line, after the size, in the colours of nvim's git
-- segment (nvim/lua/config/statusline.lua). It reads .git/HEAD on every redraw
-- instead of running git, so it's instant; after a switch elsewhere the next redraw
-- (a key that moves, or files changing) has the new one.

local ICON = "\u{f418}"
local STYLE = ui.Style():fg("#05080B"):bg("#A4B9CB") -- ink on slate

local function first_line(path)
	local file = io.open(path)
	if not file then
		return nil
	end
	local line = file:read("*l") -- nil for a folder
	file:close()
	return line
end

-- what HEAD says in the repository around `folder`, nil outside of one
local function head_of(folder)
	while folder do
		local head = first_line(folder .. "/.git/HEAD")
		if head then
			return head
		end
		-- worktrees and submodules have a file there that points to the real one
		local link = (first_line(folder .. "/.git") or ""):match("^gitdir: (.+)")
		if link then
			return first_line((link:sub(1, 1) == "/" and link or folder .. "/" .. link) .. "/HEAD")
		end
		folder = folder:match("^(.*)/[^/]*$")
	end
end

local function branch()
	local cwd = cx.active.current.cwd
	if not (cwd.spec.is_regular or cwd.spec.is_search) then
		return nil -- a server or an archive
	end
	local head = head_of(tostring(cwd.path))
	-- without a branch (in a rebase, on a tag) the start of the commit
	return head and (head:match("^ref: refs/heads/(.+)") or head:sub(1, 7))
end

local length = Status.length

local function length_and_branch(self)
	local name = branch()
	if not name then
		return length(self)
	end
	local hovered = self._current.hovered
	local size = ya.readable_size(hovered and hovered.cha.len or 0)
	local alt, arrow = self:style().alt, th.status.sep_left.close
	return ui.Line {
		ui.Span(" " .. size .. " "):style(alt),
		ui.Span(arrow):fg(alt:bg()):bg(STYLE:bg()),
		ui.Span(" " .. ICON .. " " .. ui.printable(name) .. " "):style(STYLE),
		ui.Span(arrow):fg(STYLE:bg()),
	}
end

return { setup = function() Status.length = length_and_branch end }
