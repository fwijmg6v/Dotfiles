-- The layout stays "us": kanata (autostart.lua) turns the keys into Graphite.
hl.config({
	input = {
		kb_layout = "us",
		follow_mouse = 1,
		sensitivity = -0.6, -- -1.0 to 1.0
		accel_profile = "flat",
		touchpad = {
			natural_scroll = false,
		},
	},
})

hl.gesture({
	fingers = 3,
	direction = "horizontal",
	action = "workspace",
})
