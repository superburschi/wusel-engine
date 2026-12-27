struct Globals { view: mat4x4<f32>, smoothed: vec4<f32> };
@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var pages: texture_2d_array<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) page: u32,
    @location(2) diffuse: vec3<f32>,
    @location(3) spec: vec3<f32>,
    @location(4) @interpolate(flat) smoothed: f32,
};

@vertex
fn vs(@location(0) p: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) page: u32,
      @location(3) diffuse: vec3<f32>, @location(4) spec: vec3<f32>) -> VsOut {
    var o: VsOut;
    o.pos = g.view * vec4<f32>(p, 0.0, 1.0);
    o.uv = uv;
    o.page = page;
    o.diffuse = diffuse;
    o.spec = spec;
    o.smoothed = g.smoothed.x;
    return o;
}

/// Linear light of a shown colour.
fn light(s: vec3<f32>) -> vec3<f32> {
    return select(pow((s + 0.055) / 1.055, vec3<f32>(2.4)), s / 12.92, s <= vec3<f32>(0.04045));
}

@fragment
fn fs(i: VsOut) -> @location(0) vec4<f32> {
    let dx = dpdx(i.uv);
    let dy = dpdy(i.uv);
    var uv = i.uv;
    let cell = i.page >> 8u;
    if cell > 0u {
        // The 16 hexagons of a page lie side by side: whoever reads at the edge of one stays so far
        // inside that nothing of the next one is mixed in (half a pixel of the page, and with smooth
        // ones as much as one of the screen covers).
        let size = f32(textureDimensions(pages).x);
        let covered = max(length(dx), length(dy)) * i.smoothed;
        let inside = min(max(0.5 / size, covered), 0.0625);
        let corner = vec2<f32>(f32((cell - 1u) & 3u), f32((cell - 1u) >> 2u)) * 0.25;
        uv = clamp(uv, corner + inside, corner + 0.25 - inside);
    }
    // pixel = clamp(texel × diffuse + specular), all of it shown values like the original's
    // 16-bit target
    let s = textureSampleGrad(pages, samp, uv, i.page & 255u, dx, dy).rgb;
    return vec4<f32>(light(clamp(s * i.diffuse + i.spec, vec3<f32>(0.0), vec3<f32>(1.0))), 1.0);
}
