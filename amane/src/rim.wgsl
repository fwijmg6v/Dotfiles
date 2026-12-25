// The glassy edge of cards and popups, like the rim of iOS icons: a thin line,
// bright where it faces up or down and faint at the sides, and a soft glow that
// falls inwards from the bright parts. The numbers come from `ui::rim`:
//   values[0]  colour (rgb), alpha of the line at the top and bottom
//   values[1]  corner radius, line thickness, alpha of the line at the sides
//   values[2]  alpha of the glow at the edge, how far in it reaches
@fragment
fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let bright = values[0].a;
    let radius = values[1].x;
    let thickness = values[1].y;
    let faint = values[1].z;
    let glow = values[2].x;
    let reach = values[2].y;

    // one quarter is enough, the rim is the same in all four;
    // corner = where the pixel is from the centre of the corner's circle
    let point = (uv - 0.5) * size;
    let corner = abs(point) - (size / 2.0 - radius);
    let depth = radius - length(max(corner, vec2<f32>(0.0))) - min(max(corner.x, corner.y), 0.0);

    // how much the nearest edge faces up or down: 1 there, 0 at the sides
    var facing = step(corner.x, corner.y);
    if corner.x > 0.0 && corner.y > 0.0 {
        facing = pow(normalize(corner).y, 2.0);
    }

    // `size` is in logical pixels, the smoothing is one real pixel wide
    let real_pixel = fwidth(point.x);
    let on_line = clamp((thickness - depth) / real_pixel + 0.5, 0.0, 1.0);
    let line = mix(faint, bright, facing) * on_line;
    let fade = clamp(1.0 - depth / reach, 0.0, 1.0);
    let light = glow * facing * fade * fade;

    return vec4<f32>(values[0].rgb, line + light * (1.0 - line));
}
