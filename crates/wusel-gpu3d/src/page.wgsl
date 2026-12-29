// SPDX-License-Identifier: GPL-3.0-or-later

// The ground as it is seen in any light, drawn once for a page and then only looked at.

struct Page {
    @builtin(position) at: vec4f,
    // Spot of its left upper corner (without the edge), fields from there to the right one, size
    // of a dot in the world
    @location(0) @interpolate(flat) start: vec4f,
    // How far the map is moved; dots of the edge, and between the edges
    @location(1) @interpolate(flat) more: vec4f,
}

@vertex
fn vs_page(@builtin(vertex_index) i: u32, @location(0) start: vec4f, @location(1) more: vec4f) -> Page {
    return Page(vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0, 0.0, 1.0), start, more);
}

struct Baked {
    // As light, 1 / 1.6 of it; alpha: how close the middle of a crack with lava is
    @location(0) colour: vec4f,
    // Where it looks to the east and the south, roughness, openness
    @location(1) face: vec4f,
}

// The painted picture is never turned: its strokes lie from left to right
fn paint(uv: vec2f, dx: vec2f, dy: vec2f, layer: i32) -> vec3f {
    let c = corners(uv);
    var colour = vec3f(0.0);
    var sum = 0.0;
    for (var i = 0; i < 3; i++) {
        if c.much[i] > 0.04 {
            colour += c.much[i] * textureSampleGrad(painted, pictures, uv + c.shift[i], layer, dx, dy).rgb;
            sum += c.much[i];
        }
    }
    return colour / sum;
}

// From above, or from the side on a cliff, where it would be stretched: how much of each of three ways
fn sides_of(normal: vec3f, layer: i32) -> vec3f {
    if look.layers[layer].w > 0.5 {
        return vec3f(0.0, 1.0, 0.0);
    }
    var sides = pow(abs(normal), vec3f(5.0));
    sides *= step(vec3f(0.08), sides / (sides.x + sides.y + sides.z));
    return sides / (sides.x + sides.y + sides.z);
}

// To the right and down on a picture that is seen from there
fn right_of(side: i32) -> vec3f {
    return select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 0.0, 1.0), side == 0);
}

fn down_of(side: i32) -> vec3f {
    return select(vec3f(0.0, -1.0, 0.0), vec3f(0.0, 0.0, 1.0), side == 1);
}

// The place and its neighbours on the ground's picture as seen from a side
struct Seen {
    uv: vec2f,
    dx: vec2f,
    dy: vec2f,
}

struct Where {
    p: vec3f,
    px: vec3f,
    py: vec3f,
    normal: vec3f,
}

fn seen_from(here: Where, side: i32) -> Seen {
    let u = right_of(side);
    let v = down_of(side);
    return Seen(vec2f(dot(here.p, u), dot(here.p, v)), vec2f(dot(here.px, u), dot(here.px, v)), vec2f(dot(here.py, u), dot(here.py, v)));
}

// How high ground number `layer` stands out there
fn height_of(here: Where, layer: i32) -> f32 {
    let often = look.layers[layer].x;
    let sides = sides_of(here.normal, layer);
    var height = 0.0;
    for (var i = 0; i < 3; i++) {
        if sides[i] > 0.0 {
            let s = seen_from(here, i);
            height += sides[i] * textureSampleGrad(colours, pictures, s.uv * often, layer, s.dx * often, s.dy * often).a;
        }
    }
    return height;
}

struct Layer {
    colour: vec3f,
    // Which way the bumps lean in the world
    lean: vec3f,
    rough: f32,
    open: f32,
}

fn on_ground(here: Where, layer: i32, fine: f32) -> Layer {
    let stuff = look.layers[layer];
    let across = look.paint[layer].xy;
    let sides = sides_of(here.normal, layer);
    var out = Layer(vec3f(0.0), vec3f(0.0), 0.0, 0.0);
    for (var i = 0; i < 3; i++) {
        if sides[i] > 0.0 {
            let s = seen_from(here, i);
            let c = textureSampleGrad(colours, pictures, s.uv * stuff.x, layer, s.dx * stuff.x, s.dy * stuff.x).rgb;
            let b = textureSampleGrad(bumps, pictures, s.uv * stuff.x, layer, s.dx * stuff.x, s.dy * stuff.x);
            let grain = clamp(dot(c, vec3f(0.3, 0.6, 0.1)) / stuff.z, 0.25, 2.2);
            out.colour += sides[i] * paint(s.uv * across, s.dx * across, s.dy * across, layer) * mix(1.0, grain, fine * look.paint[layer].z);
            let rise = (b.xy * 2.0 - 1.0) * vec2f(-1.0, 1.0);
            out.lean += sides[i] * (right_of(i) * rise.x + down_of(i) * rise.y);
            out.rough += sides[i] * b.z;
            out.open += sides[i] * b.w;
        }
    }
    out.lean *= stuff.y * (0.35 + 0.65 * fine);
    return out;
}

// How much there is of each kind of ground
struct Kinds {
    a: vec4f,
    b: vec4f,
    c: vec4f,
}

fn most_of(v: vec4f) -> f32 {
    return max(max(v.x, v.y), max(v.z, v.w));
}

fn least_of(v: vec4f) -> f32 {
    return min(min(v.x, v.y), min(v.z, v.w));
}

struct Taken {
    layer: i32,
    height: f32,
    // Of what is higher more is seen
    much: f32,
}

// Takes away the kind there is most of
fn take(left: ptr<function, Kinds>, here: Where) -> Taken {
    const NUMBERS = vec4f(0.0, 1.0, 2.0, 3.0);
    const NONE = vec4f(99.0);
    let k = *left;
    let most = max(most_of(k.a), max(most_of(k.b), most_of(k.c)));
    if most <= 0.03 {
        return Taken(0, 1.0, 0.0);
    }
    let number = min(least_of(select(NONE, NUMBERS, k.a == vec4f(most))),
        min(least_of(select(NONE, NUMBERS + 4.0, k.b == vec4f(most))), least_of(select(NONE, NUMBERS + 8.0, k.c == vec4f(most)))));
    *left = Kinds(select(k.a, vec4f(0.0), NUMBERS == vec4f(number)), select(k.b, vec4f(0.0), NUMBERS + 4.0 == vec4f(number)),
        select(k.c, vec4f(0.0), NUMBERS + 8.0 == vec4f(number)));
    let layer = i32(number);
    let height = height_of(here, layer);
    return Taken(layer, height, most * (0.35 + height));
}

// How trodden the ground is there; `dot`: size of a dot in fields
fn worn(spot: vec2f, dot: f32) -> f32 {
    let at = (home(spot) + 0.5 / look.net.w) * look.net.w / vec2f(textureDimensions(roads));
    return textureSampleLevel(roads, pictures, at, log2(max(dot * look.net.w, 1.0))).r;
}

// Cracks through which lava glows: how close their middle is
fn veins(p: vec2f, size: f32) -> f32 {
    let q = p / look.shallow.w;
    let at = q + 1.6 * vec2f(hills_of(q * 0.6 + 3.0, size - 0.7).x, hills_of(q.yx * 0.6 + 47.0, size - 0.7).x)
        + 0.4 * vec2f(hills_of(q * 2.3, size + 1.2).x, hills_of(q.yx * 2.3 + 11.0, size + 1.2).x);
    let turned = mat2x2f(0.8, 0.6, -0.6, 0.8) * at;
    let crack = min(abs(hills_of(at * 0.21, size - 2.2).x - 0.5), abs(hills_of(turned * 0.33 + 19.0, size - 1.6).x - 0.5) * 1.5);
    return saturate(1.0 - crack / 0.08);
}

// The border between two kinds, where there is something of both
fn ragged(much: vec4f, rag: vec4f) -> vec4f {
    let torn = max(much + 2.2 * much * (1.0 - much) * rag, vec4f(0.0));
    return select(much, torn, (much > vec4f(0.01)) & (much < vec4f(0.99)));
}

@fragment
fn fs_page(in: Page) -> Baked {
    let spot = in.start.xy + (in.at.xy - in.more.z) / in.more.w * in.start.z;
    let ground = stands(spot);
    let flat_place = place_of(spot) + in.more.xy;
    let p = vec3f(flat_place.x, ground.x, flat_place.y);
    let px = dpdx(p);
    let py = dpdy(p);
    let on_it = on_net(spot);
    let face = textureSampleLevel(faces, pictures, on_it, 0.0);
    let flat = vec3f(face.x, sqrt(max(1.0 - dot(face.xy, face.xy), 0.01)), face.y);
    let mix_a = textureSampleLevel(mixes, pictures, on_it, 0, 0.0);
    let mix_b = textureSampleLevel(mixes, pictures, on_it, 1, 0.0);
    let mix_c = textureSampleLevel(mixes, pictures, on_it, 2, 0.0);
    var a = mix_a;
    var b = mix_b;
    // (y: the path; z and w, the floor of a wood and the cliff, are only made here)
    var c = vec4f(mix_c.xy, 0.0, 0.0);
    // How large a dot is there: the finer, the more is seen of the fine picture
    let pixel = in.start.w;
    let fine = 1.0 - 0.75 * smoothstep(0.008, 0.06, pixel);
    let size = log2(pixel / look.shallow.w);

    let on = worn(spot, pixel / look.grid.x);
    // (on bare earth a road is the darker track)
    let track = on * smoothstep(0.2, 0.6, c.y);
    a *= 1.0 - on;
    b *= 1.0 - on;
    c = vec4f(c.xy * (1.0 - on) + vec2f(0.0, on), 0.0, 0.0);
    // Borders are ragged
    let q = p.xz / look.shallow.w;
    let rag = vec2f(hills_of(q * 0.8, size - 0.3).x * 0.9 + hills_of(q * 2.3, size + 1.2).x * 0.7 + hills_of(q * 6.1, size + 2.6).x * 0.4,
        hills_of(q.yx * 0.7 + 31.0, size - 0.5).x * 0.9 + hills_of(q.yx * 2.1, size + 1.1).x * 0.7 + hills_of(q.yx * 5.7, size + 2.5).x * 0.4) - 1.0;
    a = ragged(a, rag.xyxy);
    b = ragged(b, rag.xyxy);
    c = ragged(c, rag.xyxy);
    let below_trees = mix_c.z;
    let wood = smoothstep(0.25, 0.8, below_trees + 0.25 * rag.x) * 0.8;
    c.z = a.x * wood;
    a.x -= c.z;
    // Darker grass in patches, and earth where feet or rain took it
    if a.x > 0.0 {
        let dark = hills_of(q * vec2f(0.13, 0.19) + 17.0, size - 2.6).x * 0.62 + hills_of(q * vec2f(0.5, 0.8), size - 0.6).x * 0.38 + 0.08 * rag.y;
        let other = a.x * smoothstep(0.62, 0.78, dark) * 0.45;
        a.x -= other;
        c.z += other;
        let bare_spot = hills_of(q * vec2f(0.27, 0.42) + 71.0, size - 1.5).x * 0.75 + hills_of(q * 0.07 + 13.0, size - 3.8).x * 0.35 + 0.08 * rag.x;
        let bald = a.x * smoothstep(0.915, 0.94, bare_spot);
        a.x -= bald;
        c.y += bald;
    }
    let world_size = log2(pixel);
    if b.y > 0.0 {
        let cliff = smoothstep(0.35, 0.65, hills_of(p.xz * 0.13 + p.y * 0.09, world_size - 2.9).x + 0.15 * rag.y);
        c.w = b.y * cliff;
        b.y -= c.w;
    }
    // Where a meadow is too steep, rock is seen
    let bare = a.x * smoothstep(0.72, 0.55, flat.y + 0.08 * rag.x) * 0.8;
    a.x -= bare;
    b.y += bare;

    // What is higher lies over the rest: stones stand out of the sand between them. More than four
    // kinds are not seen in one place
    let here = Where(p, px, py, flat);
    var left = Kinds(a, b, c);
    let first = take(&left, here);
    let second = take(&left, here);
    let third = take(&left, here);
    let fourth = take(&left, here);
    let layers = vec4i(first.layer, second.layer, third.layer, fourth.layer);
    let heights = vec4f(first.height, second.height, third.height, fourth.height);
    let taken = vec4f(first.much, second.much, third.much, fourth.much);
    let much = max(taken - 0.7 * most_of(taken), vec4f(0.0));
    var colour = vec3f(0.0);
    var lean = vec3f(0.0);
    var rough = 0.0;
    var open = 0.0;
    var glow = 0.0;
    var grassy = 0.0;
    let sum = dot(much, vec4f(1.0));
    let green = tone(p.xz, size);
    let grey = 0.9 + 0.2 * hills_of(p.xz / 11.0 + p.y * 0.05, world_size - 3.5).x;
    for (var i = 0; i < 4; i++) {
        let m = much[i];
        if m > 0.0 {
            let number = layers[i];
            let layer = on_ground(here, number, fine);
            let grass = number < 2 || number == WOOD;
            colour += m * layer.colour * select(vec3f(grey), green, grass);
            lean += m * layer.lean;
            rough += m * layer.rough;
            open += m * layer.open;
            grassy += select(0.0, m, grass);
            if number == LAVA {
                glow = m * veins(p.xz, size);
            }
        }
    }
    let part = 1.0 / max(sum, 1e-4);
    colour *= part;
    open *= part;
    // Turf ends with an edge that throws a little shade
    let turf = grassy * part;
    colour *= 1.0 - 0.5 * smoothstep(0.0, 0.25, turf) * smoothstep(0.85, 0.3, turf);

    colour *= 1.0 - 0.5 * track;

    // Wet ground, as high as a wave comes, is darker and shines; so does what stands in the hollows
    // of a swamp
    let moist = saturate(1.0 - (ground.x - ground.y) / max(0.12 * look.grid.x, 0.25));
    let wet = moist * moist;
    let height = least_of(select(vec4f(1.0), heights, (layers == vec4i(2)) & (taken > vec4f(0.0))));
    let puddle = smoothstep(0.42, 0.3, height) * mix_a.z;
    colour *= mix(1.0, 0.62, max(wet, puddle));
    // (a meadow is no mirror: its blades stand)
    rough = mix(mix(max(rough * part, 0.6), 1.0, turf), 0.15, max(wet * 0.5, puddle));
    // From far away slopes are painted steeper than they are
    let more = mix(0.9, 1.5, smoothstep(0.01, 0.055, pixel));
    let steep = normalize(flat * vec3f(more, 1.0, more));
    let bent = normalize(steep - (lean - flat * dot(lean, flat)) * part * (1.0 - 0.9 * puddle));

    open = (0.45 + 0.55 * open) * face.w * (1.0 - 0.2 * smoothstep(0.2, 0.9, below_trees));
    return Baked(vec4f(colour / 1.6, glow * part), vec4f(bent.xz * 0.5 + 0.5, rough, open));
}

// A page at half its size

@group(0) @binding(0) var large_colour: texture_2d<f32>;
@group(0) @binding(1) var large_face: texture_2d<f32>;
@group(0) @binding(2) var soft: sampler;

@vertex
fn vs_half(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(vec2f(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs_half(@builtin(position) at: vec4f) -> Baked {
    let uv = at.xy * 2.0 / vec2f(textureDimensions(large_colour));
    return Baked(textureSampleLevel(large_colour, soft, uv, 0.0), textureSampleLevel(large_face, soft, uv, 0.0));
}
