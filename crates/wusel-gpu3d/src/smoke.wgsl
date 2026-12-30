// SPDX-License-Identifier: GPL-3.0-or-later

// Smoke, fire, dust: the card finds out by itself where each puff of a cloud is and how old it is.
// (After `common.wgsl`)

// See `Effect` of the model crate
struct Effect {
    // w: seconds from one to the next
    place: vec4f,
    place_off: vec4f,
    // w: how long one lives
    speed: vec4f,
    speed_off: vec4f,
    colour: vec4f,
    colour_off: vec4f,
    // Left, upper, right and lower edge
    picture: vec4f,
    faster: vec4f,
    larger: vec4f,
    brighter: vec4f,
    denser: vec4f,
    // Side, and how much more or less; pictures beside each other; how it is lit
    size: vec4f,
    // How many; everyone only once; does it lie; how far the picture's size is from a pixel
    many: vec4f,
}

// As in `smoke.rs`
const EFFECTS = 64;
const BALL = 1.0;
const CLOUD = 2.0;
const GLOW = 3.0;
const FLAME = 4.0;

// The largest puffs are the faintest. Below this density there are fewer of them, but none is fainter: that looks the
// same, and a card has far less to paint. (`Care` tells)
const THIN = 0.05;

@group(1) @binding(0) var<uniform> effects: array<Effect, EFFECTS>;
@group(1) @binding(1) var puffs: texture_2d<f32>;
@group(1) @binding(2) var puffs_sampler: sampler;

struct Cloud {
    // w: how much larger than in its file
    @location(0) at: vec4f,
    // Turn; age; how old it was when nothing more came out; what part of the puffs is shown
    @location(1) how: vec4f,
    // Where the source goes, in units a second; w: size of a pixel at a distance of 1
    @location(2) way: vec4f,
    // Which effect, and by what its dice begin
    @location(3) effect: vec2u,
    @location(4) tint: vec3f,
}

struct Puff {
    @builtin(position) at: vec4f,
    // On this picture; of a flame: how much of its life is over, and its dice. From -1 to 1
    @location(0) uv_corner: vec4f,
    // How much of the sun comes there, as it is round
    @location(1) height: f32,
    // Light of the sun; how dense it is
    @location(2) @interpolate(flat) sun: vec4f,
    // Light from everywhere; does it hide what is behind it?
    @location(3) @interpolate(flat) around: vec4f,
    // Light of the haze before it; is it a flame?
    @location(4) @interpolate(flat) haze: vec4f,
    // Width of a picture if there is another after this; how much of that; which size of the picture
    @location(5) @interpolate(flat) how: vec3f,
}

var<private> dice_state: u32;

// From 0 to 1, the next one
fn roll() -> f32 {
    dice_state = dice_state * 747796405u + 2891336453u;
    let word = ((dice_state >> ((dice_state >> 28u) + 4u)) ^ dice_state) * 277803737u;
    return f32((word >> 22u) ^ word) / 4294967295.0;
}

fn off(by: f32) -> f32 {
    return (roll() * 2.0 - 1.0) * by;
}

fn off3(by: vec3f) -> vec3f {
    let x = off(by.x);
    let y = off(by.y);
    return vec3f(x, y, off(by.z));
}

fn curve(c: vec4f, t: f32) -> f32 {
    return c.x + t * (c.y + t * (c.z + t * c.w));
}

fn turned(p: vec3f, turn: f32) -> vec3f {
    let s = sin(turn);
    let c = cos(turn);
    return vec3f(p.x * c - p.z * s, p.y, p.x * s + p.z * c);
}

const NOWHERE = vec4f(0.0, 0.0, -1.0, 1.0);
const CORNERS = array(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));

@vertex
fn vs_puff(@builtin(vertex_index) index: u32, cloud: Cloud) -> Puff {
    let effect = effects[cloud.effect.x];
    let number = index / 6u;
    var out: Puff;
    out.at = NOWHERE;
    // Its life goes round with the same length: only the rest is new each time
    dice_state = u32(dice(vec2i(i32(number), i32(cloud.effect.y))));
    let long = max(effect.speed.w + off(effect.speed_off.w), 0.05);
    let born = f32(number + 1u) * max(effect.place.w + off(effect.place_off.w), 0.0);
    let age = cloud.how.y - born;
    let round = floor(age / long);
    if age < 0.0 || round * long + born > cloud.how.z || (effect.many.y > 0.0 && round > 0.0) {
        return out;
    }
    let old = age - round * long;
    let t = old / long;
    // Those with high numbers go first when it gets small
    let shown = smoothstep(0.0, 1.0, (cloud.how.w * (effect.many.x + 4.0) - f32(number)) / 4.0);
    if shown == 0.0 {
        return out;
    }

    dice_state ^= u32(round) * 0x9e3779b9u;
    let begin = effect.place.xyz + off3(effect.place_off.xyz);
    let speed = effect.speed.xyz + off3(effect.speed_off.xyz);
    let from_source = turned(begin + speed * curve(effect.faster, t) * old, cloud.how.x) * cloud.at.w;
    let world = cloud.at.xyz + from_source - cloud.way.xyz * old;
    let size = max(effect.size.x + off(effect.size.y), 0.0) * curve(effect.larger, t) * cloud.at.w;
    let tone = clamp(effect.colour.rgb + off3(effect.colour_off.rgb), vec3f(0.0), vec3f(1.0)) * cloud.tint;
    let dense = clamp((effect.colour.a + off(effect.colour_off.a)) * curve(effect.denser, t), 0.0, 1.0);
    // Colours of a screen in the file
    let bright = pow(clamp(tone * curve(effect.brighter, t), vec3f(0.0), vec3f(1.0)), vec3f(2.2));

    let to_eye = frame.eye.xyz - world * frame.eye.w;
    let away = max(length(to_eye), 0.001);
    let near = select(1.0, smoothstep(0.4, 1.4, away / max(size, 0.001)), frame.eye.w > 0.0);
    // Those that are left are denser when others are left out
    var seen = 1.0 - pow(1.0 - dense * near * shown, 1.0 / max(cloud.how.w, 0.05));
    if seen < THIN {
        seen = THIN * saturate(seen / THIN * 4.0 - f32(dice_state >> 16u) / 65536.0 * 3.0);
    }
    if size <= 0.0 || seen < 0.004 {
        return out;
    }

    // It looks at the eye, or lies
    let lit = effect.size.w;
    let lies = effect.many.z > 0.0;
    var towards = to_eye / away;
    var right = normalize(cross(vec3f(frame.matrix[0][1], frame.matrix[1][1], frame.matrix[2][1]), towards));
    if lies {
        towards = vec3f(0.0, 1.0, 0.0);
        right = turned(vec3f(1.0, 0.0, 0.0), cloud.how.x);
    }
    var up = cross(towards, right);
    // What has no upper side is turned any way, and goes on turning slowly
    if (lit == BALL || lit == CLOUD) && effect.size.z == 1.0 {
        let turn = roll() * 6.2832 + off(0.5) * old;
        let was = right;
        right = right * cos(turn) + up * sin(turn);
        up = up * cos(turn) - was * sin(turn);
    }
    var corners = CORNERS;
    let corner = corners[index % 6u];
    let place = world + (right * corner.x + up * corner.y) * size * 0.5;
    out.at = frame.matrix * vec4f(place, 1.0);

    let wide = effect.picture.zw - effect.picture.xy;
    let picture = t * effect.size.z;
    let part = min(floor(picture), effect.size.z - 1.0);
    // (half a pixel less, or its neighbours would be seen)
    out.uv_corner = vec4f(effect.picture.xy + vec2f(part * wide.x, 0.0) + wide * (0.5 + vec2f(corner.x, -corner.y) * 0.49), corner);
    let pixel = cloud.way.w * select(1.0, away, frame.eye.w > 0.0);
    let level = clamp(log2(wide.y * effect.many.w * pixel / size), 0.0, 3.0);
    let next = select(0.0, wide.x, part + 1.0 < effect.size.z);
    out.how = vec3f(next, picture - part, level);

    let clear = air(world);
    if lit == GLOW || lit == FLAME {
        out.sun.w = seen * clear.x;
        out.around = vec4f(bright, 0.0);
        if lit == FLAME {
            out.uv_corner = vec4f(t, roll() * 6.2832, corner);
            out.haze.w = 1.0;
        }
        return out;
    }
    // As a ball each, or as a part of the whole cloud; softly, light goes through
    let bulge = normalize(from_source - turned(effect.place.xyz, cloud.how.x) * cloud.at.w + towards * size * 0.5 + vec3f(0.0, 0.01, 0.0));
    let round_by = select(select(0.0, 1.0, lit == BALL), 0.45, lit == CLOUD);
    let base = select(select(0.55, 0.0, lit == BALL), dot(bulge, frame.to.xyz) * 0.7, lit == CLOUD);
    let to_sun = vec3f(dot(right, frame.to.xyz), dot(up, frame.to.xyz), dot(towards, frame.to.xyz));
    let reaches = between_clouds(world) * unshaded(world, vec3f(0.0, 1.0, 0.0));
    // (it comes towards the eye most where it is seen best)
    out.height = (dot(vec3f(corner, 0.9), to_sun) * round_by + base + 0.5) / 1.5;
    out.sun = vec4f(bright * frame.sun.rgb * reaches * clear.x, seen);
    out.around = vec4f(bright * mix(frame.ground.rgb, frame.sky.rgb, 0.7) * clear.x, 1.0);
    out.haze = vec4f(frame.haze.rgb * clear.y, 0.0);
    return out;
}

// A tongue of fire at this place in its square: colour, and how much it hides
fn flame(corner: vec2f, t: f32, turn: f32) -> vec4f {
    let up = corner.y * 0.5 + 0.5;
    // What runs upwards along its edges
    let sway = sin(up * 5.0 - t * 9.0 + turn) * 0.3 + sin(up * 12.0 - t * 17.0 + turn * 2.0) * 0.12;
    let wide = 0.9 * sqrt(up) * (1.0 - up);
    let hot = saturate(1.0 - abs(corner.x + sway * up) / max(wide, 0.001)) * (1.15 - 0.5 * up - 0.35 * t);
    let red = mix(vec3f(0.3, 0.008, 0.0), vec3f(1.0, 0.16, 0.004), smoothstep(0.0, 0.3, hot));
    let colour = mix(mix(red, vec3f(1.0, 0.55, 0.04), smoothstep(0.2, 0.5, hot)), vec3f(1.0, 0.9, 0.4), smoothstep(0.5, 0.9, hot));
    return vec4f(colour, smoothstep(0.0, 0.35, hot));
}

@fragment
fn fs_puff(in: Puff) -> @location(0) vec4f {
    if in.haze.w > 0.0 {
        let fire = flame(in.uv_corner.zw, in.uv_corner.x, in.uv_corner.y);
        let dense = fire.a * in.sun.w;
        return vec4f(kept_light(fire.rgb * in.around.rgb) * dense, dense * 0.8);
    }
    var texel = textureSampleLevel(puffs, puffs_sampler, in.uv_corner.xy, in.how.z);
    if in.how.x > 0.0 {
        let next = textureSampleLevel(puffs, puffs_sampler, in.uv_corner.xy + vec2f(in.how.x, 0.0), in.how.z);
        texel = mix(texel, next, in.how.y);
    }
    let dense = texel.a * in.sun.w;
    let light = texel.rgb * (in.sun.rgb * saturate(in.height) + in.around.rgb) + in.haze.rgb;
    return vec4f(kept_light(light) * dense, dense * in.around.w);
}
