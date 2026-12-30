// SPDX-License-Identifier: GPL-3.0-or-later

// The finished picture into the pass of the caller

@group(0) @binding(0) var done: texture_2d<f32>;
@group(0) @binding(1) var done_sampler: sampler;
struct Laid {
    // How large the picture is
    part: vec2f,
    // 1 if there are fewer pixels than in the window
    smaller: f32,
}
@group(0) @binding(2) var<uniform> laid: Laid;

// The colour of the screen for each of the picture, see `tone.rs`
@group(0) @binding(3) var tones: texture_3d<f32>;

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
    return textureSampleLevel(done, done_sampler, at / laid.part, 0.0).rgb;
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
    let north = both.x * before.y;
    let west = before.x * both.y;
    let here = both.x * both.y;
    let east = after.x * both.y;
    let south = both.x * after.y;
    let all = north * drawn(vec2f(between.x, middle.y - 1.0))
        + west * drawn(vec2f(middle.x - 1.0, between.y))
        + here * drawn(between)
        + east * drawn(vec2f(middle.x + 2.0, between.y))
        + south * drawn(vec2f(between.x, middle.y + 2.0));
    return all / (north + west + here + east + south);
}

// What the screen shows for a colour of the picture. (What is darker or brighter than the cube is as its edge.)
fn shown(kept: vec3f) -> vec4f {
    let side = f32(textureDimensions(tones).x);
    return vec4f(textureSampleLevel(tones, done_sampler, (kept * (side - 1.0) + 0.5) / side, 0.0).rgb, 1.0);
}

// How much of what sets a pixel off from those around it is added once more
const SHARPER = 0.6;

// The colours of the screen for a picture that is smaller than the window, for a card that takes long for
// each pixel of the window: it gets sharper here, because after that it is only enlarged.
@fragment
fn fs_finish(in: Corner) -> @location(0) vec4f {
    let at = vec2i(in.at.xy);
    let last = vec2i(laid.part) - 1;
    let here = textureLoad(done, at, 0).rgb;
    let west = textureLoad(done, vec2i(max(at.x - 1, 0), at.y), 0).rgb;
    let east = textureLoad(done, vec2i(min(at.x + 1, last.x), at.y), 0).rgb;
    let north = textureLoad(done, vec2i(at.x, max(at.y - 1, 0)), 0).rgb;
    let south = textureLoad(done, vec2i(at.x, min(at.y + 1, last.y)), 0).rgb;
    let darkest = min(min(min(west, east), min(north, south)), here);
    let brightest = max(max(max(west, east), max(north, south)), here);
    let sharp = here + (here - (west + east + north + south) * 0.25) * SHARPER;
    // (nothing gets darker or brighter than something next to it)
    return shown(clamp(sharp, darkest, brightest));
}

// That picture, enlarged
@fragment
fn fs_finished(in: Corner) -> @location(0) vec4f {
    return vec4f(textureSampleLevel(done, done_sampler, in.uv, 0.0).rgb, 1.0);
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
    return shown(kept);
}
