--- @sync entry
-- A folder tree in the current pane, for compact mode. Yazi has no tree view, but
-- a search view shows any files in any order: this fills one with the open
-- folders' files, depth first, and draws the depth as indentation.
--
-- compact.yazi calls start and stop; while it runs, every local folder you go to
-- is shown as a tree. Its keys are in keymap.toml (`plugin tree KEY`), and do
-- yazi's normal action where there is no tree.

local DOMAIN = "compact-tree" -- marks our search view: search://compact-tree//path
local INDENT = "  "
local OPEN_ICON = "\u{e5fe}" -- the open folder in theme.toml
local POLL_SECONDS = 2
local HOLD_SECONDS = 0.5 -- longest time an old frame may stand in for a rebuild

local M = {}

local running = false
local open = {} -- [folder path] = true
local listings = {} -- [folder path] = { stamp = ..., files = { ... } }
local sort_before = {} -- [tab id] = its sort order outside the tree
local last_root -- the folder the tree started from
local launch_folder -- where yazi was started, until the first folder shows
local came_from_tree -- whether the folder before this one was shown as a tree
local wanted -- path to put the cursor on after the next rebuild

-- what the last rebuild used, to notice when the filter or hidden files change
local built = {}
-- cursor, scroll position and hovered path when it started
local before
-- Copies of the last complete frame, shown while a rebuild is under way. Yazi can
-- show each only once, and a rebuild rarely lasts longer than one
local FRAME_COPIES = 4
local frames, frame_area, hold_until = {}, nil, nil

local entity_icon, entity_prefix = Entity.icon, Entity.prefix
local header_cwd, current_redraw = Header.cwd, Current.redraw

-- ---------------------------------------------------------------- the state

local function is_tree(url) return url.spec.is_search and url.spec.domain == DOMAIN end

local function tree_url(folder) return Url(folder):into_search(DOMAIN) end

local function in_tree() return running and is_tree(cx.active.current.cwd) end

local function path_of(url) return tostring(url.path) end

local function join(folder, name) return folder == "/" and "/" .. name or folder .. "/" .. name end

local function holding() return hold_until and ya.time() < hold_until end

local function hold()
	if not holding() then
		frames = {}
		if frame_area and in_tree() then
			for i = 1, FRAME_COPIES do
				frames[i] = current_redraw(Current:new(frame_area, cx.active))
			end
		end
	end
	hold_until = ya.time() + HOLD_SECONDS
end

-- natural order (2 before 10), ignoring case, folders first
local function sort_key(name)
	return (name:lower():gsub("%d+", function(digits)
		digits = digits:gsub("^0+", "")
		return string.format("%03d%s", #digits, digits)
	end))
end

local function by_folder_and_name(a, b)
	if a.is_dir ~= b.is_dir then
		return a.is_dir
	elseif a.key ~= b.key then
		return a.key < b.key
	end
	return a.name < b.name
end

-- calls visit(entry, relative path, full path) for every row, top to bottom
local function walk(root, show_hidden, visit)
	local function descend(folder, prefix)
		local listing = listings[folder]
		for _, entry in ipairs(listing and listing.files or {}) do
			if show_hidden or not entry.is_hidden then
				local path = join(folder, entry.name)
				visit(entry, prefix .. entry.name, path)
				if entry.is_dir and open[path] then
					descend(path, prefix .. entry.name .. "/")
				end
			end
		end
	end
	descend(root, "")
end

-- ---------------------------------------------------------------- rebuilding

-- Fill the view from `listings`. Yazi can only empty and refill it, so the last
-- frame is held until `place` has put the cursor and scroll position back.
local function fill()
	local current = cx.active.current
	local cwd, hovered = current.cwd, current.hovered
	built = { cwd = tostring(cwd), hidden = cx.active.pref.show_hidden, filter = tostring(current.files.filter) }

	local files = {}
	walk(path_of(cwd), built.hidden, function(entry, relative)
		local link_to = entry.link_to and Url(entry.link_to).path
		files[#files + 1] = File { url = cwd:join(relative), cha = entry.cha, link_to = link_to }
	end)

	hold()
	local id = ya.id("ft")
	ya.emit("update_files", { op = fs.op("part", { id = id, url = Url(cwd), files = {} }) })
	if #files > 0 then
		ya.emit("update_files", { op = fs.op("part", { id = id, url = Url(cwd), files = files }) })
	end
	local folder = File { url = Url(cwd), cha = Cha { mode = tonumber("40755", 8) } }
	ya.emit("update_files", { op = fs.op("done", { id = id, file = folder }) })

	local path = wanted or hovered and path_of(hovered.url) or ""
	wanted = nil
	before = { cursor = current.cursor, offset = current.offset, path = path }
	ya.emit("plugin", { "tree", "place" })
end

-- Put the cursor back on the same path, or on the same row if that is gone, at the
-- same height on the screen as before the rebuild.
local function place()
	local current = cx.active.current
	local total = #current.files
	local target = math.min(before.cursor, total - 1)
	for i = 1, total do
		if path_of(current.files[i].url) == before.path then
			target = i - 1
			break
		end
	end

	local height = frame_area and frame_area.h or 0
	local last_offset = math.max(0, total - height)
	local offset = ya.clamp(0, target - (before.cursor - before.offset), last_offset)
	if total > 0 and (current.cursor ~= target or current.offset ~= offset) then
		-- The offset can't be set, it only follows the cursor: go down until the
		-- end of the list shows, up until `offset` is the first row, then to target
		local margin = math.min(rt.mgr.scrolloff, math.floor(height / 2))
		local bottom = math.min(total - 1, math.max(last_offset + margin, height - margin))
		local cursor = 0
		ya.emit("arrow", { "top" })
		for _, row in ipairs { bottom, math.min(bottom, last_offset + margin), math.min(bottom, offset + margin), target } do
			if row ~= cursor then
				ya.emit("arrow", { row - cursor })
				cursor = row
			end
		end
	end
	ya.emit("plugin", { "tree", "show" })
end

-- The folder shown as a tree. None in visual mode: it counts rows, so they must
-- stay as they are until it ends
local root_to_update = ya.sync(function()
	-- a rebuild that never came must not leave an old frame standing
	if hold_until and not holding() then
		hold_until = nil
		ui.render()
	end
	if in_tree() and cx.active.mode.is_normal then
		return path_of(cx.active.current.cwd)
	end
end)

local fill_if = ya.sync(function(_, root)
	if in_tree() and path_of(cx.active.current.cwd) == root then
		fill()
	end
end)

-- Read a folder again if it changed since the last time. Returns whether it did.
local function reread(folder)
	local url = Url(folder)
	local cha = fs.cha(url, true)
	local stamp = cha and string.format("%f %f", cha.mtime or 0, cha.ctime or 0) or "gone"
	-- a folder that changed just now may change again without a new timestamp
	if cha and ya.time() - (cha.mtime or 0) < 0.1 then
		stamp = nil
	end
	local old = listings[folder]
	if old and old.stamp and old.stamp == stamp then
		return false
	end

	local files, names = {}, {}
	for i, file in ipairs(cha and fs.read_dir(url, { resolve = true }) or {}) do
		local name = file.url.name
		files[i] = {
			name = name,
			key = sort_key(name),
			cha = file.cha,
			link_to = file.link_to and tostring(file.link_to),
			is_dir = file.cha.is_dir,
			is_hidden = file.cha.is_hidden,
		}
	end
	table.sort(files, by_folder_and_name)
	for i, file in ipairs(files) do
		names[i] = file.name .. (file.is_dir and "//" or "/")
	end
	names = table.concat(names)
	listings[folder] = { stamp = stamp, files = files, names = names }
	return not old or old.names ~= names
end

-- Read the open folders that changed. Returns whether any did.
local function reread_open(root)
	local changed = reread(root)
	for _, entry in ipairs(listings[root].files) do
		local path = join(root, entry.name)
		if entry.is_dir and open[path] then
			changed = reread_open(path) or changed
		end
	end
	return changed
end

local updating = false
local asked -- nil: no update waiting, true: rebuild even if nothing changed

-- Bring the tree up to date with the disk
local function update(force)
	asked = asked or force or false
	if updating then
		return
	end
	updating = true
	ya.async(function()
		while asked ~= nil do
			local forced = asked
			asked = nil
			local root = root_to_update()
			if root then
				local ok, changed = pcall(reread_open, root)
				if not ok then
					ya.err("tree: " .. tostring(changed))
				end
				if forced or changed then
					fill_if(root)
				end
			end
		end
		updating = false
	end)
end

-- ---------------------------------------------------------------- drawing

local function filtered() return cx.active.current.files.filter ~= nil end

function Entity:icon()
	local file = self._file
	if not running or not is_tree(file.url) or filtered() then
		return entity_icon(self)
	end

	local prefix = file:prefix() or ""
	local _, slashes = prefix:gsub("/", "")
	local depth = prefix == "" and 0 or slashes + 1
	local icon = entity_icon(self)
	if file.cha.is_dir then
		-- the theme draws a hovered folder as open, here only an open one is
		local themed = th.icon:match(file, { hovered = false })
		local text = open[path_of(file.url)] and OPEN_ICON or themed and themed.text or ""
		icon = ui.Span(text .. " ")
		if themed and not file.is_hovered then
			icon = icon:style(themed.style)
		end
	end
	return ui.Line { INDENT:rep(depth), icon }
end

-- a filter hides parent folders, so then the path says more than indentation
function Entity:prefix()
	if running and is_tree(self._file.url) and not filtered() then
		return ""
	end
	return entity_prefix(self)
end

-- the folder's path, not the search view's
function Header:cwd()
	local cwd = self._current.cwd
	if not is_tree(cwd) then
		return header_cwd(self)
	end
	local flags = self:flags():gsub("search: " .. DOMAIN:gsub("%-", "%%-") .. ",? ?", ""):gsub("^ %(%)$", "")
	local max = math.max(0, self._area.w - self._right_width)
	return ui.Span(ui.truncate(ya.readable_path(path_of(cwd)) .. flags, { max = max, rtl = true })):style(th.mgr.cwd)
end

function Current:redraw()
	if not running then
		return current_redraw(self)
	end

	local cwd = self._folder.cwd
	if is_tree(cwd) then
		frame_area = self._area
		local stale = built.cwd == tostring(cwd)
			and (built.filter ~= tostring(self._folder.files.filter) or built.hidden ~= self._tab.pref.show_hidden)
		if stale and not holding() then
			ya.emit("plugin", { "tree", "refill" })
		end
	end
	if holding() and (is_tree(cwd) or cwd.spec.is_regular) then
		local held = table.remove(frames)
		if held or #self._folder.files == 0 then
			return held or {}
		end
	end
	return current_redraw(self)
end

-- ---------------------------------------------------------------- the keys

local function toggle(path)
	ya.emit("escape", { visual = true })
	open[path] = not open[path] or nil
	wanted = path
	if listings[path] or not open[path] then
		fill()
	end
	update()
end

local function hovered_folder()
	local hovered = cx.active.current.hovered
	return hovered and hovered.cha.is_dir and path_of(hovered.url)
end

local function to_parent_row(hovered)
	local parent = path_of(hovered.url.parent)
	local current = cx.active.current
	for i = current.cursor, 1, -1 do
		if path_of(current.files[i].url) == parent then
			return ya.emit("arrow", { i - 1 - current.cursor })
		end
	end
end

-- the folder that new files go to
local function target_folder()
	local current = cx.active.current
	local folder = hovered_folder()
	if folder and open[folder] then
		return folder
	end
	return path_of(current.hovered and current.hovered.url.parent or current.cwd)
end

local keys = {}

function keys.enter()
	local folder = hovered_folder()
	if folder then
		toggle(folder)
	end
end

function keys.open()
	local folder = hovered_folder()
	if folder and #cx.active.selected == 0 then
		toggle(folder)
	else
		ya.emit("open", {})
	end
end

local function root_up(cursor_on)
	local root = path_of(cx.active.current.cwd)
	if root ~= "/" then
		open[root] = true
		wanted = cursor_on or root
		hold()
		ya.emit("cd", { Url(root).parent })
	end
end

-- the root moves up one folder, the cursor stays where it is
function keys.back()
	local hovered = cx.active.current.hovered
	root_up(hovered and path_of(hovered.url))
end

-- the hovered folder, or the hovered file's, becomes the root
function keys.forward()
	local current = cx.active.current
	local folder = hovered_folder() or current.hovered and path_of(current.hovered.url.parent)
	if folder and folder ~= path_of(current.cwd) then
		wanted = path_of(current.hovered.url)
		last_root = folder
		hold()
		ya.emit("cd", { Url(folder) })
	end
end

function keys.leave()
	local current = cx.active.current
	local root = path_of(current.cwd)
	local folder = hovered_folder()
	if folder and open[folder] then
		toggle(folder)
	elseif current.hovered and path_of(current.hovered.url.parent) ~= root then
		to_parent_row(current.hovered)
	else
		root_up()
	end
end

-- yazi's last step is leaving the search view, which would only reload the tree
function keys.escape()
	local tab = cx.active
	if tab.finder or not tab.mode.is_normal or filtered() or #tab.selected > 0 then
		ya.emit("escape", {})
	end
end

function keys.create()
	local root, folder = path_of(cx.active.current.cwd), target_folder()
	local prefix = folder == root and "" or folder:sub(#join(root, "") + 1) .. "/"
	ya.async(function()
		local name, event = ya.input {
			title = "Create" .. (prefix == "" and "" or " in " .. prefix) .. ":",
			pos = { "top-center", y = 2, w = 50 },
		}
		if event == 1 and name ~= "" then
			local path = join(folder, "")
			for part in name:gmatch("([^/]+)/") do
				path = path .. part
				open[path], path = true, path .. "/"
			end
			ya.emit("create", { prefix .. name })
		end
	end)
end

function keys.paste(args)
	local cwd, folder = cx.active.current.cwd, target_folder()
	hold()
	running = false -- a short visit, not a new root
	ya.emit("cd", { Url(folder) })
	ya.emit("paste", { force = args.force })
	ya.emit("cd", { Url(cwd), source = "search" })
	ya.emit("plugin", { "tree", "resume" })
end

-- ---------------------------------------------------------------- start and stop

local function is_open_in(root, folder)
	while folder ~= root do
		local parent = open[folder] and Url(folder).parent
		if not parent then
			return false
		end
		folder = path_of(parent)
	end
	return true
end

local function show_as_tree(starting)
	local current = cx.active.current
	local cwd = current.cwd
	if is_tree(cwd) then
		last_root, came_from_tree = path_of(cwd), true
		update(true)
	elseif cwd.spec.is_regular then
		-- started on a file: the tree is of the launch folder, open down to the file
		if launch_folder and current.hovered then
			local folder = path_of(cwd)
			if folder == launch_folder or folder:sub(1, #join(launch_folder, "")) == join(launch_folder, "") then
				last_root = launch_folder
				while folder ~= launch_folder do
					open[folder] = true
					folder = path_of(Url(folder).parent)
				end
			end
		end
		launch_folder = nil
		-- yazi goes to the folder of a file it created or renamed: if that is open
		-- in the tree, stay there with the cursor on the file
		if not last_root or not is_open_in(last_root, path_of(cwd)) then
			last_root = path_of(cwd)
		end
		-- back at the root from a search, the tree still has its own cursor
		local returning = path_of(cwd) == last_root and not came_from_tree and not starting
		if current.hovered and (not returning or not cx.active:history(tree_url(last_root))) then
			wanted = wanted or path_of(current.hovered.url)
		end
		hold()
		ya.emit("cd", { tree_url(last_root), source = "search" })
	else
		came_from_tree = false
	end
end

-- a renamed folder stays open, with everything in it
local function rename_open(from, to)
	local renamed = {}
	for path in pairs(open) do
		if path == from or path:sub(1, #from + 1) == from .. "/" then
			renamed[path] = to .. path:sub(#from + 1)
		end
	end
	for old, new in pairs(renamed) do
		open[old], open[new] = nil, true
	end
end

local subscribed = false

local function subscribe()
	if subscribed then
		return
	end
	subscribed = true

	ps.sub("cd", function()
		if running then
			show_as_tree()
		end
	end)
	-- yazi applies the sort order again after every change
	local function keep_order(form)
		local id = cx.active.id.value
		if in_tree() then
			sort_before[id] = sort_before[id] or cx.active.pref.sort_by
			form.by = "none"
		elseif sort_before[id] then
			form.by, sort_before[id] = sort_before[id], nil
		end
		return form
	end
	ps.sub("ind-sort", keep_order)
	ps.sub("key-sort", keep_order)
	ps.sub("rename", function(change)
		if running then
			rename_open(path_of(change.from), path_of(change.to))
		end
	end)
	-- yazi's own changes: it adds new files at the end, so sort them in
	ps.sub("relay-update-files", function(form)
		if in_tree() then
			if is_tree(form.op.cwd) then
				hold()
			end
			update(is_tree(form.op.cwd))
		end
		return form
	end)
end

local generation = 0

function M.start()
	running = true
	generation = generation + 1
	local mine = generation
	subscribe()
	ya.async(function()
		while running and mine == generation do
			ya.sleep(POLL_SECONDS)
			update()
		end
	end)
	if cx then
		show_as_tree(true)
	else
		-- called from init.lua: the first folder comes as a cd event
		launch_folder = os.getenv("PWD")
	end
end

function M.stop()
	running = false
	local current = cx.active.current
	if is_tree(current.cwd) then
		if current.hovered then
			ya.emit("reveal", { Url(path_of(current.hovered.url)) })
		else
			ya.emit("cd", { Url(path_of(current.cwd)) })
		end
	end
end

function M:entry(job)
	local action = job.args[1]
	if action == "place" then
		place()
	elseif action == "show" then
		hold_until = nil
		ui.render()
	elseif action == "refill" then
		if in_tree() then
			fill()
		end
	elseif action == "resume" then
		running = true
		update(true)
	elseif in_tree() then
		keys[action](job.args)
	else
		ya.emit(action, { force = job.args.force })
	end
end

return M
