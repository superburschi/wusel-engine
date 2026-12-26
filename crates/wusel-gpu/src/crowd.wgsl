// Very many small pictures that stay where they are, see crowd.rs.
struct Globals {
    view: mat4x4<f32>,
    /// Pixels of the screen for one of the land.
    zoom: f32,
    tick: u32,
    pad: vec2<u32>,
};
@group(0) @binding(0) var<uniform> g: Globals;
/// Two texels for each picture: where it is on the sheet (left, top, width and height) and how it
/// lies around its place.
@group(0) @binding(1) var table: texture_2d<f32>;
@group(0) @binding(2) var sheet: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

const ONCE: u32 = 0x80000000u;
/// Pixels of the land for one of the sheet.
const SMALLER: f32 = 4.0;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) tint: vec4<f32>,
};

@vertex
fn vs(@builtin(vertex_index) vi: u32, @location(0) place: vec2<f32>, @location(1) tint: vec4<f32>,
      @location(2) pictures: u32, @location(3) since: u32) -> VsOut {
    let count = max((pictures >> 16u) & 0x7fffu, 1u);
    var n = (g.tick + since) % count;
    if ((pictures & ONCE) != 0u) {
        n = min(g.tick - since, count - 1u);
    }
    let entry = ((pictures & 0xffffu) + n) * 2u;
    let wide = u32(textureDimensions(table).x);
    let on_sheet = textureLoad(table, vec2<u32>(entry % wide, entry / wide), 0);
    let beside = textureLoad(table, vec2<u32>(entry % wide + 1u, entry / wide), 0).xy;
    let corner = vec2<f32>(f32(vi & 1u), f32((vi >> 1u) & 1u));
    // (on whole pixels of the screen, as near)
    let begin = floor((place + beside) * g.zoom + 0.5) / g.zoom;
    var o: VsOut;
    o.pos = g.view * vec4<f32>(begin + corner * on_sheet.zw * SMALLER, 0.0, 1.0);
    o.uv = (on_sheet.xy + corner * on_sheet.zw) / vec2<f32>(textureDimensions(sheet));
    o.tint = tint;
    return o;
}

@fragment
fn fs(i: VsOut) -> @location(0) vec4<f32> {
    // (its colours are multiplied by its alpha already)
    let c = textureSample(sheet, samp, i.uv);
    return vec4<f32>(c.rgb * i.tint.rgb * i.tint.a, c.a * i.tint.a);
}
