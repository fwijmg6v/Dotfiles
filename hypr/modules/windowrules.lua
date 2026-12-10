--------------------------------
---- WINDOWS AND WORKSPACES ----
--------------------------------

-- See https://wiki.hypr.land/Configuring/Basics/Window-Rules/
-- and https://wiki.hypr.land/Configuring/Basics/Workspace-Rules/

local suppressMaximizeRule = hl.window_rule({
	-- Ignore maximize requests from all apps. You'll probably like this.
	name = "suppress-maximize-events",
	match = { class = ".*" },

	suppress_event = "maximize",
})
-- suppressMaximizeRule:set_enabled(false)

hl.window_rule({
	-- Fix some dragging issues with XWayland
	name = "fix-xwayland-drags",
	match = {
		class = "^$",
		title = "^$",
		xwayland = true,
		float = true,
		fullscreen = false,
		pin = false,
	},

	no_focus = true,
})

-- Frosted glass behind the Amane shell (amane/src sets the amane-bar, amane-dock,
-- amane-power, amane-go and amane-cc namespaces). ignore_alpha skips the fully
-- transparent margins around the dock pill and the popups.
hl.layer_rule({
	name = "amane-blur",
	match = { namespace = "amane-(bar|dock|power|go|cc)" },
	blur = true,
	ignore_alpha = 0.3,
})

-- Amane's popups (power/Go menus, control center) and their click-away layer
-- (amane-scrim) appear and vanish instantly, like menus: no layersIn/Out
-- animation (it played as a slide from the corner).
hl.layer_rule({
	name = "amane-popups-instant",
	match = { namespace = "amane-(power|go|cc|scrim)" },
	no_anim = true,
})

-- Same frosted glass behind fuzzel (its layer namespace is "launcher").
hl.layer_rule({
	name = "fuzzel-blur",
	match = { namespace = "launcher" },
	blur = true,
	ignore_alpha = 0.3,
})

-- Layer rules also return a handle.
-- local overlayLayerRule = hl.layer_rule({
--     name  = "no-anim-overlay",
--     match = { namespace = "^my-overlay$" },
--     no_anim = true,
-- })
-- overlayLayerRule:set_enabled(false)

-- Hyprland-run windowrule
hl.window_rule({
	name = "move-hyprland-run",
	match = { class = "hyprland-run" },

	move = "20 monitor_h-120",
	float = true,
})
-- Force tearing window_rule
hl.window_rule({
	match = {
		class = "^(steam_app_1422450)$",
	},
	immediate = true,
})

-- Ghostty sets its own transparency (background-opacity 0.92, terminal area only),
-- so it skips the global active/inactive_opacity, which would also make the solid
-- tab header see-through (and since GTK 4.24, unblurred: Hyprland only blurs what
-- GTK announces, which for Ghostty is just the terminal area).
hl.window_rule({
	name = "ghostty-own-opacity",
	match = { class = "com\\.mitchellh\\.ghostty" },
	opacity = "1.0 override 1.0 override",
})

-- Firefox (ESR) more solid than the global 0.86/0.76, so pages stay readable:
-- 0.95 focused, 0.80 unfocused.
hl.window_rule({
	name = "firefox-opacity",
	match = { class = "^firefox(-esr)?$" },
	opacity = "0.95 override 0.80 override",
})

-- zathura stays solid: the global opacity makes it see-through but it never gets
-- blurred, so the transparency is just noise over a PDF.
hl.window_rule({
	name = "zathura-opaque",
	match = { class = "^org\\.pwmt\\.zathura$" },
	opacity = "1.0 override 1.0 override",
})

-- yazi file picker from xdg-desktop-portal-termfilechooser (class set in its config)
hl.window_rule({
	name = "filechooser",
	match = { class = "ghostty\\.filechooser" },
	float = true,
	size = { "monitor_w * 0.6", "monitor_h * 0.6" },
	center = true,
})
