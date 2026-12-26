// The ground from far away, see far_ground.rs.
struct Globals {
    view: mat4x4<f32>,
    /// The last point of the map.
    last: vec2<u32>,
    pad: vec2<u32>,
};
@group(0) @binding(0) var<uniform> g: Globals;
/// A dot for each cell: its colour, and how high its point is.
@group(0) @binding(1) var land: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32, @location(0) corner: vec2<u32>) -> VsOut {
    let p = min(corner + vec2<u32>(i % 17u, i / 17u) * 4u, g.last);
    let high = floor(textureLoad(land, p, 0).a * 255.0 + 0.5);
    let at = vec2<f32>(p);
    var o: VsOut;
    // (as `landscape::point_pos`)
    o.pos = g.view * vec4<f32>((at.x - at.y * 0.5) * 24.0, at.y * 12.0 - floor(high * 1.2375), 0.0, 1.0);
    o.uv = at / vec2<f32>(textureDimensions(land));
    return o;
}

@fragment
fn fs(i: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(textureSample(land, samp, i.uv).rgb, 1.0);
}
