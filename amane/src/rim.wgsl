// The glassy edge of cards, popups and the dock, like the rim of iOS icons: a thin
// line, bright where it faces up or down and faint at the sides, and a soft glow
// that falls inwards from the bright parts. The numbers come from `ui::rim_values`:
//   values[0]  colour (rgb), alpha of the line at the top and bottom
//   values[1]  corner radius, line thickness, alpha of the line at the sides
//   values[2]  alpha of the glow at the edge, how far in it reaches
// The dock adds its own (dock.rs), because Amane can't fill or trim a bent shape:
//   values[3]  fill
//   values[4]  room above the resting shape, height of the wave,
//              where its crest is (0 to 1), how far it reaches (0 to 1)
const PI = 3.14159265;

@fragment
fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let bright = values[0].a;
    let radius = values[1].x;
    let thickness = values[1].y;
    let faint = values[1].z;
    let glow = values[2].x;
    let reach = values[2].y;
    let fill = values[3];
    let room = values[4].x;
    let peak = values[4].y;
    let crest = values[4].z;
    let spread = values[4].w;

    // `size` is in logical pixels, the smoothing is one real pixel wide
    let real_pixel = fwidth(uv.x * size.x);

    // The wave stretches the resting shape up from its bottom edge: `Wave::at` in
    // dock.rs, a cosine bump. Undo that, and the rest is a plain rounded rectangle.
    let rest = vec2<f32>(size.x, size.y - room);
    var stretch = 1.0;
    var slope = 0.0; // of `stretch`, per pixel across
    let along = uv.x - crest;
    if peak > 0.0 && abs(along) < spread {
        let angle = PI * along / spread;
        stretch += peak * (1.0 + cos(angle)) / 2.0 / rest.y;
        slope = -peak * sin(angle) / 2.0 / rest.y * PI / spread / size.x;
    }
    let up = (1.0 - uv.y) * size.y;

    // one quarter is enough, the rim is the same in all four;
    // corner = where the pixel is from the centre of the corner's circle
    let point = vec2<f32>(uv.x * size.x, up / stretch) - rest / 2.0;
    let corner = abs(point) - (rest / 2.0 - radius);
    let flat_depth = radius - length(max(corner, vec2<f32>(0.0))) - min(max(corner.x, corner.y), 0.0);

    // which way the nearest edge faces, before and after the bend
    var normal = vec2<f32>(step(corner.y, corner.x), step(corner.x, corner.y));
    if corner.x > 0.0 && corner.y > 0.0 {
        normal = normalize(corner);
    }
    normal *= select(vec2<f32>(-1.0), vec2<f32>(1.0), point >= vec2<f32>(0.0));
    let bent = vec2<f32>(normal.x - normal.y * up * slope / (stretch * stretch), normal.y / stretch);
    let depth = flat_depth / length(bent);
    // how much it faces up or down: 1 there, 0 at the sides
    let facing = pow(normalize(bent).y, 2.0);

    let on_line = clamp((thickness - depth) / real_pixel + 0.5, 0.0, 1.0);
    let line = mix(faint, bright, facing) * on_line;
    let fade = clamp(1.0 - depth / reach, 0.0, 1.0);
    let light = glow * facing * fade * fade;
    let rim = line + light * (1.0 - line);

    if fill.a == 0.0 {
        return vec4<f32>(values[0].rgb, rim); // Amane fills and trims it
    }
    let inside = clamp(depth / real_pixel + 0.5, 0.0, 1.0);
    let alpha = rim + fill.a * (1.0 - rim);
    let colour = (values[0].rgb * rim + fill.rgb * fill.a * (1.0 - rim)) / alpha;
    return vec4<f32>(colour, alpha * inside);
}
