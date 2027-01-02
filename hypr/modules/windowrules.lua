-- Amane layer namespaces (amane/src): the popups are power, go, cc, cal, volume,
-- osd (volume keys), leaving (countdown to a shutdown) and label (over the dock);
-- scrim is the invisible click-away layer under them.
local AMANE_POPUPS = "power|go|cc|cal|volume|osd|leaving|label"
-- alpha below which blur skips a layer's pixels: the transparent margins around
-- the dock pill and popups (Amane's fills must stay above this)
local BLUR_IGNORE_ALPHA = 0.3
local OPAQUE = "1.0 override 1.0 override"
local FIREFOX = "^firefox(-esr)?$"
local STEAM_GAMES = "^steam_app_.*$"
-- Java Minecraft's window (GLFW): its X11 class is the window title, e.g.
-- "Minecraft* 1.21.4"; native Wayland has only the title. The version number
-- keeps out browser tabs like "Minecraft Wiki".
local MINECRAFT = "^Minecraft\\*? \\d"

-- apps that belong on a screen (Screens in monitors.lua) open on its first workspace
hl.window_rule({
	name = "firefox-on-main",
	match = { class = FIREFOX },
	workspace = tostring(Screens.main.from),
})

hl.window_rule({
	name = "games-on-main",
	match = { class = STEAM_GAMES },
	workspace = tostring(Screens.main.from),
})

hl.window_rule({
	name = "suppress-maximize-events",
	match = { class = ".*" },
	suppress_event = "maximize",
})

hl.window_rule({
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

hl.layer_rule({
	name = "amane-blur",
	match = { namespace = "amane-(bar|dock|" .. AMANE_POPUPS .. ")" },
	blur = true,
	ignore_alpha = BLUR_IGNORE_ALPHA,
})

-- popups appear and vanish instantly, like menus (the layer animation played as
-- a slide from the corner)
hl.layer_rule({
	name = "amane-popups-instant",
	match = { namespace = "amane-(" .. AMANE_POPUPS .. "|scrim)" },
	no_anim = true,
})

hl.layer_rule({
	name = "fuzzel-blur",
	match = { namespace = "launcher" },
	blur = true,
	ignore_alpha = BLUR_IGNORE_ALPHA,
})

hl.layer_rule({
	name = "mako-blur",
	match = { namespace = "notifications" },
	blur = true,
	ignore_alpha = BLUR_IGNORE_ALPHA,
})

hl.window_rule({
	name = "move-hyprland-run",
	match = { class = "hyprland-run" },
	move = "20 monitor_h-120",
	float = true,
})

-- Tearing (general.allow_tearing in look.lua): Steam games and Minecraft. It
-- only happens while the game is fullscreen with nothing else on that screen;
-- `hyprctl monitors` shows tearingBlockedBy.
hl.window_rule({
	name = "tearing-steam",
	match = { class = STEAM_GAMES },
	immediate = true,
})

hl.window_rule({
	name = "tearing-minecraft-xwayland",
	match = { class = MINECRAFT },
	immediate = true,
})

hl.window_rule({
	name = "tearing-minecraft-wayland",
	match = { title = MINECRAFT },
	immediate = true,
})

-- Ghostty sets its own transparency (background-opacity, terminal area only).
-- The global opacity would also make its solid tab header see-through, and,
-- since GTK 4.24, unblurred: Hyprland only blurs what GTK announces.
hl.window_rule({
	name = "ghostty-own-opacity",
	match = { class = "com\\.mitchellh\\.ghostty" },
	opacity = OPAQUE,
})

-- Firefox draws its own glass (firefox/chrome/userChrome.css, needs
-- mozilla.widget.use-argb-visuals): see-through tabs and toolbars, opaque page.
-- Window opacity would fade the page too, so none here.
hl.window_rule({
	name = "firefox-own-opacity",
	match = { class = FIREFOX },
	opacity = OPAQUE,
})

-- zathura is never blurred, so see-through is just noise over a PDF
hl.window_rule({
	name = "zathura-opaque",
	match = { class = "^org\\.pwmt\\.zathura$" },
	opacity = OPAQUE,
})

-- yazi file picker from xdg-desktop-portal-termfilechooser (class set in its config)
hl.window_rule({
	name = "filechooser",
	match = { class = "ghostty\\.filechooser" },
	float = true,
	size = { "monitor_w * 0.6", "monitor_h * 0.6" },
	center = true,
})
