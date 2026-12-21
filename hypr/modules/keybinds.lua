-- Kanata sends Graphite letters. Movement uses y h a e (vim's hjkl spot); the other
-- binds use the Graphite letter at the old QWERTY position (comment = QWERTY key).
local MOD = "SUPER"
local VOLUME_STEP = "5%"
local BRIGHTNESS_STEP = "5%"
local held = { locked = true, repeating = true } -- works on the lock screen, repeats

hl.bind(MOD .. " + B", hl.dsp.exec_cmd(Programs.terminal)) -- Q
hl.bind(MOD .. " + M", hl.dsp.window.close()) -- C
hl.bind(
	MOD .. " + P", -- M
	hl.dsp.exec_cmd("command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'")
)
hl.bind(MOD .. " + D", hl.dsp.exec_cmd(Programs.file_manager)) -- E
hl.bind(MOD .. " + C", hl.dsp.window.float({ action = "toggle" })) -- V
hl.bind(MOD .. " + SPACE", hl.dsp.exec_cmd(Programs.menu))
hl.bind(MOD .. " + J", hl.dsp.window.pseudo()) -- P
hl.bind(MOD .. " + G", hl.dsp.layout("togglesplit")) -- G, dwindle only

-- vim order: left down up right
hl.bind(MOD .. " + y", hl.dsp.focus({ direction = "left" }))
hl.bind(MOD .. " + h", hl.dsp.focus({ direction = "down" }))
hl.bind(MOD .. " + a", hl.dsp.focus({ direction = "up" }))
hl.bind(MOD .. " + e", hl.dsp.focus({ direction = "right" }))

-- MOD + 1..0 focuses workspace 1..10, with SHIFT moves the window there
for workspace = 1, 12 do
	local key = (workspace == 11) and "bracketleft" or (workspace == 12) and "bracketright" or (workspace % 10)
	hl.bind(MOD .. " + " .. key, hl.dsp.focus({ workspace = workspace }))
	hl.bind(MOD .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = workspace }))
end

-- scratchpad
local SCRATCHPAD_NAME = "magic"
local SCRATCHPAD = "special:" .. SCRATCHPAD_NAME
hl.bind(MOD .. " + R", hl.dsp.workspace.toggle_special(SCRATCHPAD_NAME)) -- S
hl.bind(MOD .. " + SHIFT + R", hl.dsp.window.move({ workspace = SCRATCHPAD })) -- S
-- opening it empty (first time, or after its last window closed) starts a terminal
-- (the old on_created_empty rule, now a Lua event)
hl.on("workspace.created", function(ws)
	if ws.is_empty and ws.addressable_name == SCRATCHPAD then
		hl.exec_cmd(Programs.terminal, { workspace = SCRATCHPAD .. " silent" })
	end
end)

hl.bind(MOD .. " + mouse_down", hl.dsp.focus({ workspace = "e+1" }))
hl.bind(MOD .. " + mouse_up", hl.dsp.focus({ workspace = "e-1" }))
hl.bind(MOD .. " + mouse:272", hl.dsp.window.drag(), { mouse = true })
hl.bind(MOD .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

hl.bind(
	"XF86AudioRaiseVolume",
	hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ " .. VOLUME_STEP .. "+"),
	held
)
hl.bind("XF86AudioLowerVolume", hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ " .. VOLUME_STEP .. "-"), held)
hl.bind("XF86AudioMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"), held)
hl.bind("XF86AudioMicMute", hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"), held)
hl.bind("XF86MonBrightnessUp", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set " .. BRIGHTNESS_STEP .. "+"), held)
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set " .. BRIGHTNESS_STEP .. "-"), held)

hl.bind("XF86AudioNext", hl.dsp.exec_cmd("playerctl next"), { locked = true })
hl.bind("XF86AudioPause", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPlay", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPrev", hl.dsp.exec_cmd("playerctl previous"), { locked = true })

-- Screenshots to the clipboard: MOD + S drags a region (Esc cancels), with SHIFT
-- the whole focused monitor. Pressing MOD + S again while a region is being
-- picked does nothing (no second slurp on top of the first). Overlay: ink 70 %,
-- border: ice.
hl.bind(
	MOD .. " + S",
	hl.dsp.exec_cmd(
		[[pidof -q slurp || { g=$(slurp -b '#05080BB3' -c '#BDE1FF' -w 2) && grim -g "$g" - | wl-copy --type image/png; }]]
	)
)
hl.bind(
	MOD .. " + SHIFT + S",
	hl.dsp.exec_cmd(
		[[grim -o "$(hyprctl -j monitors | jq -r '.[] | select(.focused) | .name')" - | wl-copy --type image/png]]
	)
)
