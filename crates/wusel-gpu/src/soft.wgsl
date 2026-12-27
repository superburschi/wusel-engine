// The end of sprite.wgsl and fine.wgsl: enlarged pictures without visible pixels.

/// `Inst.layer` of a picture that is there as a whole, of a part of one, and of one that is
/// stretched over a place (as in sprite.rs).
const WHOLE: u32 = 0xfffffffeu;
const STRETCHED: u32 = 0xffffffffu;

@vertex
fn vs_soft(@builtin(vertex_index) vi: u32, i: Inst) -> VsOut {
    // (its outline fades over half a pixel to each side)
    return placed(vi, i, select(0.0, 0.5, i.layer == WHOLE));
}

/// A pixel as the mean of the four around it, as they are shown: with linear light the bright ones
/// would eat the thin dark lines. Between two pictures the page is empty, so that nothing of a
/// neighbour is seen. What is not enlarged stays as it is without this.
fn soft(uv: vec2<f32>, edge: vec4<f32>, stretched: bool, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(tex));
    let wide = (abs(dx) + abs(dy)) * 4096.0;
    if (max(wide.x, wide.y) > 0.999) {
        if (any(uv < edge.xy) || any(uv > edge.zw)) { return vec4<f32>(0.0); }
        let k = 4096.0 / vec2<f32>(size);
        return textureSampleGrad(tex, samp, uv * k, dx * k, dy * k);
    }
    let place = uv * 4096.0 - 0.5;
    let first = floor(place);
    let part = place - first;
    let low = vec2<i32>(floor(edge.xy * 4096.0 + 0.01));
    let high = max(vec2<i32>(ceil(edge.zw * 4096.0 - 0.01)) - 1, low);
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let step = vec2<i32>(i & 1, i >> 1u);
        let share = mix(1.0 - part, part, vec2<f32>(step));
        var at = vec2<i32>(first) + step;
        if (stretched) { at = clamp(at, low, high); }
        // (a page may not have all its rows yet)
        if (any(at < vec2<i32>(0)) || any(at >= size)) { continue; }
        let c = textureLoad(tex, at, 0);
        // the colour of what is transparent does not count; the root is close to how light is shown
        sum += vec4<f32>(sqrt(c.rgb) * c.a, c.a) * share.x * share.y;
    }
    let shown = sum.rgb / max(sum.a, 0.0001);
    return vec4<f32>(shown * shown, sum.a);
}
