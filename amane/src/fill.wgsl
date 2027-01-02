// The filled part of a bar: `values[0]` at its start to `values[1]` at its end.
// A shader, because a gradient fill goes through Amane's slow renderer.
@fragment
fn main(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return mix(values[0], values[1], uv.x);
}
