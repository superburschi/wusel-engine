
// Small pictures of whole things from all sides: what is far away is only one of them

// So many sides in a row, and so many rows
const SIDES = 8u;

struct Stamp {
    // Middle and radius of a ball around the thing
    middle: vec3f,
    radius: f32,
}

// The sides on a square: its middle is seen from above, its edge from the horizon
fn side(cell: vec2u) -> vec3f {
    let p = vec2f(cell) / f32(SIDES - 1u) * 2.0 - 1.0;
    let at = vec2f(p.x + p.y, p.x - p.y) * 0.5;
    return normalize(vec3f(at.x, 1.0 - abs(at.x) - abs(at.y), at.y));
}

fn nearest(way: vec3f) -> vec2u {
    let up = max(way.y, 0.0);
    let at = way.xz / max(abs(way.x) + up + abs(way.z), 0.001);
    let p = vec2f(at.x + at.y, at.x - at.y);
    return vec2u(round(saturate(p * 0.5 + 0.5) * f32(SIDES - 1u)));
}

// To the right on the picture of a side
fn right_of(way: vec3f) -> vec3f {
    return normalize(vec3f(way.z, 0.0, -way.x));
}

// How they are made: a copy of the thing for each side

@group(0) @binding(0) var<uniform> stamped: Stamp;

@vertex
fn vs_stamping(given: Given, @builtin(instance_index) i: u32) -> Point {
    let in = read(given, Stood());
    let cell = vec2u(i % SIDES, i / SIDES);
    let way = side(cell);
    let right = right_of(way);
    let off = (in.place - stamped.middle) / stamped.radius;
    let at = (vec2f(cell) + 0.5 + 0.5 * vec2f(dot(off, right), -dot(off, cross(way, right)))) / f32(SIDES);
    var out: Point;
    out.at = vec4f(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.5 + 0.5 * dot(off, way), 1.0);
    out.world = in.place;
    out.normal = in.normal;
    out.uv = in.uv;
    out.uv2 = in.uv2;
    out.colour = in.colour * look.colour;
    return out;
}

// Everything times the part of a dot that is covered
struct Stamping {
    @location(0) colour: vec4f,
    // Its direction; alpha: the part of the light that goes through
    @location(1) normal: vec4f,
}

@fragment
fn fs_stamping(in: Point, @builtin(front_facing) front: bool) -> Stamping {
    let c = textureSample(colour_map, pictures, on(in, 0u)) * in.colour;
    let a = c.a * kept(on(in, 0u));
    let open = textureSample(shade_map, pictures, on(in, 3u)).r;
    if a < look.cut {
        discard;
    }
    let normal = normalize(in.normal) * select(-1.0, 1.0, front || look.through > 0.0);
    return Stamping(vec4f(c.rgb * mix(open, 1.0, 0.4), 1.0), vec4f(normal * 0.5 + 0.5, look.through));
}

@group(0) @binding(0) var larger_colour: texture_2d<f32>;
@group(0) @binding(1) var larger_normal: texture_2d<f32>;
@group(0) @binding(2) var larger: sampler;

struct Halved {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}

@vertex
fn vs_halved(@builtin(vertex_index) i: u32) -> Halved {
    let at = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0;
    return Halved(vec4f(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.0, 1.0), at);
}

@fragment
fn fs_halved(in: Halved) -> Stamping {
    return Stamping(textureSample(larger_colour, larger, in.uv), textureSample(larger_normal, larger, in.uv));
}

// How they are seen

@group(1) @binding(0) var<uniform> stamps: array<Stamp, 256>;
@group(1) @binding(1) var stamp_sampler: sampler;
@group(1) @binding(2) var stamp_colour: texture_2d_array<f32>;
@group(1) @binding(3) var stamp_normal: texture_2d_array<f32>;

// A corner of the picture of a thing that shows it from there
struct Corner {
    // To it from the middle of the thing, whose radius is 1
    to: vec3f,
    uv: vec2f,
    // To the right and up, from -1 to 1
    at: vec2f,
}

fn corner_of(i: u32, turn: f32, to_eye: vec3f) -> Corner {
    let at = vec2f(f32(0x32u >> (i % 6u) & 1u), f32(0x2cu >> (i % 6u) & 1u)) * 2.0 - 1.0;
    let cell = nearest(turned(to_eye, -turn));
    let way = side(cell);
    let right = right_of(way);
    let uv = (vec2f(cell) + 0.5 + 0.5 * vec2f(at.x, -at.y)) / f32(SIDES);
    return Corner(turned(at.x * right + at.y * cross(way, right), turn), uv, at);
}

struct Print {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
    // What comes from the sun; w: how much more of it comes through against it
    @location(1) sun: vec4f,
    // w: whether snow lies on it or it has withered
    @location(2) @interpolate(flat) tint: vec4f,
    // Where the sun is, as the thing stands
    @location(3) @interpolate(flat) to: vec3f,
    @location(4) @interpolate(flat) number: u32,
    @location(5) @interpolate(flat) air: vec2f,
}

@vertex
fn vs_stamp(in: Stood, @builtin(vertex_index) i: u32) -> Print {
    let turn = bitcast<f32>(in.more.x);
    let number = i / 6u;
    let stamp = stamps[number];
    let radius = stamp.radius * in.at.w;
    let middle = in.at.xyz + in.at.w * turned(stamp.middle, turn);
    let to_eye = normalize(frame.eye.xyz - middle * frame.eye.w);
    let corner = corner_of(i, turn, to_eye);
    let world = middle + radius * corner.to;

    // Its own shade is in the directions: only what others throw on it is looked for
    let lit = middle + radius * (vec3f(0.0, 0.5 * corner.at.y, 0.0) + 0.7 * frame.to.xyz);
    var out: Print;
    out.at = frame.matrix * vec4f(world, 1.0);
    out.uv = corner.uv;
    out.sun = vec4f(sunlight(lit, frame.to.xyz) * frame.sun.rgb, to_fourth(max(-dot(to_eye, frame.to.xyz), 0.0)) * 0.7);
    let tint = unpack4x8unorm(in.more.y);
    out.tint = vec4f(tint.rgb * (255.0 / 128.0), snowy(tint, 0.0));
    out.to = turned(frame.to.xyz, -turn);
    out.number = number;
    out.air = air(middle);
    return out;
}

@fragment
fn fs_stamp(in: Print) -> @location(0) vec4f {
    let c = textureSampleBias(stamp_colour, stamp_sampler, in.uv, in.number, -0.5);
    let map = textureSample(stamp_normal, stamp_sampler, in.uv, in.number);
    if c.a < max(EDGE, 0.1) {
        discard;
    }
    let normal = normalize(map.xyz * 2.0 - 1.0 + vec3f(0.0, 0.001, 0.0));
    let through = min(map.a / c.a, 1.0);
    let height = dot(normal, in.to);
    // As in `shine`
    var light = in.sun.rgb * (max(height, 0.0) + through * (max(-height, 0.0) * 0.6 + in.sun.w) * vec3f(1.25, 1.15, 0.5));
    light += mix(frame.ground.rgb, frame.sky.rgb * 1.1, normal.y * 0.5 + 0.5);
    light += through * frame.sun.rgb * vec3f(0.05, 0.07, 0.02);
    let seen = snowed(dried(c.rgb / c.a, in.tint.w) * in.tint.rgb, in.tint.w + normal.y) * light + 0.02 * frame.sky.rgb;
    return vec4f(kept_light(hazy(seen, in.air)), c.a);
}

// Their shadows

struct Shadow {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) number: u32,
}

@vertex
fn vs_stamp_shade(in: Stood, @builtin(vertex_index) i: u32) -> Shadow {
    let turn = bitcast<f32>(in.more.x);
    let stamp = stamps[i / 6u];
    let corner = corner_of(i, turn, sun.to.xyz);
    let world = in.at.xyz + in.at.w * (turned(stamp.middle, turn) + stamp.radius * corner.to);
    return Shadow(sun.matrix * vec4f(world, 1.0), corner.uv, i / 6u);
}

@fragment
fn fs_stamp_shade(in: Shadow) {
    if textureSample(stamp_colour, stamp_sampler, in.uv, in.number).a < 0.45 {
        discard;
    }
}
