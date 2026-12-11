hl.curve("instant_out", { type = "bezier", points = { { 0.1, 1.0 }, { 0.1, 1.0 } } })
hl.curve("linear", { type = "bezier", points = { { 0.0, 0.0 }, { 1.0, 1.0 } } })

-- Heavy springs (mass 1.2-1.4) with damping near 20: a slight overshoot, then settle.
hl.curve("cloud_pop", { type = "spring", mass = 1.2, stiffness = 220, dampening = 19 })
hl.curve("cloud_glide", { type = "spring", mass = 1.4, stiffness = 240, dampening = 21 })
hl.curve("cloud_slide", { type = "spring", mass = 1.3, stiffness = 190, dampening = 18 })
