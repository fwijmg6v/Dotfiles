local LAPTOP_SCALE = "1.6" -- HDMI-A-1, and the toolkits that need telling

hl.monitor({ output = "DP-2", mode = "2560x1440@180", position = "0x0", scale = "1" })
hl.monitor({ output = "DP-1", mode = "2560x1440@180", position = "2560x0", scale = "1", bitdepth = 8 })
hl.monitor({ output = "HDMI-A-1", mode = "2560x1600@120", position = "2560x1440", scale = LAPTOP_SCALE })
hl.config({ xwayland = { force_zero_scaling = true } })
hl.env("GDK_SCALE", LAPTOP_SCALE)
hl.env("STEAM_FORCE_DESKTOPUI_SCALING", LAPTOP_SCALE) -- doesn't work

-- What each screen is for, with its workspaces (pinned and always present; the
-- Amane dock shows a dot for each, the first is that screen's default). If a
-- role sits on the wrong screen, swap the two monitor names.
-- A global (like Programs): windowrules.lua opens apps on these screens.
Screens = {
	sharp = { monitor = "HDMI-A-1", from = 1, to = 4 }, -- laptop panel, ~2x PPI: terminals, one project each
	main = { monitor = "DP-1", from = 5, to = 8 }, -- 180 Hz: browser, everyday apps, games
	colour = { monitor = "DP-2", from = 9, to = 12 }, -- better colour accuracy: photos, video
}
for _, screen in pairs(Screens) do
	for workspace = screen.from, screen.to do
		hl.workspace_rule({
			workspace = tostring(workspace),
			monitor = screen.monitor,
			default = workspace == screen.from,
			persistent = true,
		})
	end
end
