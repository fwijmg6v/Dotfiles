hl.curve("instant_out", { type = "bezier", points = { { 0.1, 1.0 }, { 0.1, 1.0 } } })
hl.curve("linear", { type = "bezier", points = { { 0.0, 0.0 }, { 1.0, 1.0 } } })

-- Heavy springs (mass 1.2-1.4). Damping sets the bounce: windows and workspaces
-- overshoot by about 4 % (33 and 28 would stop it), pop by about 10 %, then settle.
hl.curve("cloud_pop", { type = "spring", mass = 1.2, stiffness = 220, dampening = 19 })
hl.curve("cloud_glide", { type = "spring", mass = 1.4, stiffness = 240, dampening = 26 })
hl.curve("cloud_slide", { type = "spring", mass = 1.3, stiffness = 190, dampening = 23 })
