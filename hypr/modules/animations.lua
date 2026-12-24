-- Everything springs in with cloud_pop at one speed and leaves on instant_out;
-- change SPEED or the curves (curves.lua) to retime the whole desktop.
local SPEED = 6
local LOOP_SPEED = 30 -- border/shadow/glow gradient rotation

local function animation(leaf, motion, extra)
	local spec = { leaf = leaf, enabled = true }
	for key, value in pairs(motion) do
		spec[key] = value
	end
	for key, value in pairs(extra or {}) do
		spec[key] = value
	end
	hl.animation(spec)
end

local pop = { speed = SPEED, spring = "cloud_pop" }
local glide = { speed = 5.5, spring = "cloud_glide" }
local slide = { speed = 5, spring = "cloud_slide" }
-- instant_out is nearly done after a third of its time; the rest is a faint tail,
-- which shows as a ghost if the time (in tenths of a second) is long
local function exit(speed)
	return { speed = speed, bezier = "instant_out" }
end
local loop = { speed = LOOP_SPEED, bezier = "linear", style = "loop" }

animation("global", pop)

animation("windows", pop)
animation("windowsIn", pop, { style = "popin 50%" })
animation("windowsOut", exit(18), { style = "popin 80%" })
animation("windowsMove", glide)

animation("layers", pop)
animation("layersIn", pop, { style = "fade" })
animation("layersOut", exit(3), { style = "fade" })

animation("fade", pop)
animation("fadeIn", pop)
animation("fadeOut", exit(8))
animation("fadeSwitch", pop)
animation("fadeShadow", pop)
animation("fadeGlow", pop)
animation("fadeDim", pop)
animation("fadeLayers", pop)
animation("fadeLayersIn", pop)
animation("fadeLayersOut", exit(3))
animation("fadePopups", pop)
animation("fadePopupsIn", pop)
animation("fadePopupsOut", exit(16))
animation("fadeDpms", pop)

animation("border", { speed = 3, spring = "cloud_slide" })
animation("borderangle", loop)
animation("shadowangle", loop)
animation("glowangle", loop)

animation("workspaces", slide, { style = "slidefade 30%" })
animation("specialWorkspace", slide, { style = "slidevert" })
animation("specialWorkspaceIn", slide, { style = "slidevert" })
animation("specialWorkspaceOut", exit(16), { style = "slidevert" })

animation("zoomFactor", pop)
animation("monitorAdded", pop)
