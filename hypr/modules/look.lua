hl.config({
	general = {
		gaps_in = 5,
		gaps_out = 12,
		border_size = 2,

		col = {
			active_border = { colors = { "rgba(E6F0F9ff)", "rgba(BDE1FFff)" }, angle = 45 },
			inactive_border = { colors = { "rgba(05080Bff)", "rgba(0F151Aff)" }, angle = 45 },
		},

		resize_on_border = false,
		allow_tearing = true, -- only where a window rule asks for it (immediate)

		layout = "dwindle",
		snap = {
			enabled = false,
			window_gap = 10,
			monitor_gap = 10,
			border_overlap = true,
			respect_gaps = true,
		},
	},

	decoration = {
		rounding = 8,
		rounding_power = 2, -- 2 = circular corners, higher = squircle

		-- every window; windowrules.lua overrides it per app. Firefox's glass
		-- (firefox/chrome/userChrome.css --ice-glass) uses the same two numbers.
		active_opacity = 0.86,
		inactive_opacity = 0.76,

		shadow = {
			enabled = true,
			range = 25,
			render_power = 4,
			color = "rgba(05080b77)",
			color_inactive = "rgba(00000055)",
		},

		blur = {
			enabled = true,
			size = 3,
			passes = 3,
			new_optimizations = true,

			-- try the other variants live with scripts/blur-try
			variant = "haze",
			haze = {
				intensity = 0,
				iridescence = 0,
			},
			vibrancy = 1,
			vibrancy_darkness = 0.0,
			brightness = 0.4,
			contrast = 1.2, -- 2 turned bright patches grey-green
			noise = 0.03, -- against banding on dark gradients

			popups = true, -- context menus and tooltips
			popups_ignorealpha = 0.4, -- below Ghostty's menu glass (0.45), above its shadow
			ignore_opacity = true, -- blur behind translucent windows too
		},
		motion_blur = {
			enabled = false,
			samples = 30,
		},
	},

	animations = {
		enabled = true,
	},
})
