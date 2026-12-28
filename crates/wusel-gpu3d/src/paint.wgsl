// SPDX-License-Identifier: GPL-3.0-or-later

// The finished picture into the pass of the caller

@group(0) @binding(0) var done: texture_2d<f32>;
@group(0) @binding(1) var done_sampler: sampler;
// The target makes screen colours of what it gets: undo that before
override linear: bool = false;
struct Laid {
    // So many pixels of the picture are drawn on, from its corner
    part: vec2f,
    // How large it is
    sheet: vec2f,
    // How vivid the colours are
    vivid: f32,
    // 1 if there are fewer pixels than in the window
    smaller: f32,
}
@group(0) @binding(2) var<uniform> laid: Laid;

// As in `common.wgsl`
const MOST_LIGHT = 2.5;

// Light into a colour of the screen: as it is, only what is too bright is pressed together
fn screen(light: vec3f) -> vec3f {
    const FROM = 0.8;
    let most = max(light.r, max(light.g, light.b));
    var c = light;
    if most > FROM {
        let pressed = 1.0 - (1.0 - FROM) * (1.0 - FROM) / (most + 1.0 - 2.0 * FROM);
        // And what is far too bright loses its colour
        c = mix(c * pressed / most, vec3f(pressed), 1.0 - 1.0 / (0.15 * (most - pressed) + 1.0));
    }
    let high = 1.055 * pow(max(c, vec3f(0.0031308)), vec3f(1.0 / 2.4)) - 0.055;
    let real = select(high, c * 12.92, c <= vec3f(0.0031308));
    // As painted: darker shade, brighter light, stronger colours
    let strong = mix(real, real * real * (3.0 - 2.0 * real), 0.6 * laid.vivid);
    let grey = dot(strong, vec3f(0.3, 0.6, 0.1));
    return saturate(mix(vec3f(grey), strong, 1.0 + 0.1 * laid.vivid));
}

struct Corner {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs_paint(@builtin(vertex_index) i: u32) -> Corner {
    let uv = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0;
    return Corner(vec4f(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0), uv);
}

// The picture at a place given in its pixels
fn drawn(at: vec2f) -> vec3f {
    return textureSampleLevel(done, done_sampler, clamp(at, vec2f(0.5), laid.part - 0.5) / laid.sheet, 0.0).rgb;
}

// Larger than it was drawn, without getting blurred: Catmull and Rom's curve through four pixels each
// way. The two in the middle are read at once, and the corners are left out.
fn enlarged(at: vec2f) -> vec3f {
    let middle = floor(at - 0.5) + 0.5;
    let f = at - middle;
    let before = f * (-0.5 + f * (1.0 - 0.5 * f));
    let first = 1.0 + f * f * (-2.5 + 1.5 * f);
    let second = f * (0.5 + f * (2.0 - 1.5 * f));
    let after = f * f * (-0.5 + 0.5 * f);
    let both = first + second;
    let between = middle + second / both;
    let parts = array<f32, 5>(both.x * before.y, before.x * both.y, both.x * both.y, after.x * both.y, both.x * after.y);
    let all = parts[0] * drawn(vec2f(between.x, middle.y - 1.0))
        + parts[1] * drawn(vec2f(middle.x - 1.0, between.y))
        + parts[2] * drawn(between)
        + parts[3] * drawn(vec2f(middle.x + 2.0, between.y))
        + parts[4] * drawn(vec2f(between.x, middle.y + 2.0));
    return max(all / (parts[0] + parts[1] + parts[2] + parts[3] + parts[4]), vec3f(0.0));
}

@fragment
fn fs_paint(in: Corner) -> @location(0) vec4f {
    let at = in.uv * laid.part;
    var kept: vec3f;
    if laid.smaller > 0.0 {
        kept = enlarged(at);
    } else {
        kept = drawn(at);
    }
    let c = screen(kept * kept * MOST_LIGHT);
    if linear {
        let low = c / 12.92;
        let high = pow((c + 0.055) / 1.055, vec3f(2.4));
        return vec4f(select(high, low, c <= vec3f(0.04045)), 1.0);
    }
    return vec4f(c, 1.0);
}
