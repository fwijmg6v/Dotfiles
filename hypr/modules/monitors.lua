local LAPTOP_SCALE = "1.6" -- HDMI-A-1, and the toolkits that need telling

hl.monitor({ output = "DP-2", mode = "2560x1440@180", position = "0x0", scale = "1" })
hl.monitor({ output = "DP-1", mode = "2560x1440@180", position = "2560x0", scale = "1", bitdepth = 8 })
hl.monitor({ output = "HDMI-A-1", mode = "2560x1600@120", position = "2560x1440", scale = LAPTOP_SCALE })
hl.config({ xwayland = { force_zero_scaling = true } })
hl.env("GDK_SCALE", LAPTOP_SCALE)
hl.env("STEAM_FORCE_DESKTOPUI_SCALING", LAPTOP_SCALE) -- doesn't work

-- Workspaces pinned to monitors and always present (the Amane dock shows a dot
-- for each); the first of each range is that monitor's default.
local workspaces_per_monitor = {
	{ monitor = "DP-2", from = 1, to = 4 },
	{ monitor = "DP-1", from = 5, to = 8 },
	{ monitor = "HDMI-A-1", from = 9, to = 10 },
}
for _, range in ipairs(workspaces_per_monitor) do
	for workspace = range.from, range.to do
		hl.workspace_rule({
			workspace = tostring(workspace),
			monitor = range.monitor,
			default = workspace == range.from,
			persistent = true,
		})
	end
end
