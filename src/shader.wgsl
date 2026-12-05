struct Globals {
    row0: vec4<f32>,
    row1: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsIn {
    @builtin(vertex_index) vi: u32,
    @location(0) center: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) uv0: vec2<f32>,
    @location(3) uv1: vec2<f32>,
    @location(4) color: vec4<f32>,
    @location(5) radius: f32,
    @location(6) kind: f32,
    @location(7) border: f32,
    @location(8) rotation: f32,
    @location(9) clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) local: vec2<f32>,
    @location(3) @interpolate(flat) size: vec2<f32>,
    @location(4) @interpolate(flat) radius: f32,
    @location(5) @interpolate(flat) kind: f32,
    @location(6) @interpolate(flat) border: f32,
    @location(7) @interpolate(flat) tri0: vec2<f32>,
    @location(8) @interpolate(flat) tri1: vec2<f32>,
    @location(9) @interpolate(flat) tri2: vec2<f32>,
    @location(10) @interpolate(flat) clip: vec4<f32>,
};

fn corner(vi: u32) -> vec2<f32> {
    switch vi {
        case 0u: { return vec2<f32>(0.0, 0.0); }
        case 1u: { return vec2<f32>(1.0, 0.0); }
        case 2u: { return vec2<f32>(1.0, 1.0); }
        case 3u: { return vec2<f32>(0.0, 0.0); }
        case 4u: { return vec2<f32>(1.0, 1.0); }
        case 5u: { return vec2<f32>(0.0, 1.0); }
        default: { return vec2<f32>(0.0, 0.0); }
    }
}

@vertex
fn vs_main(input: VsIn) -> VsOut {
    let c = corner(input.vi);
    let local = (c - vec2<f32>(0.5, 0.5)) * input.size;
    let cs = cos(input.rotation);
    let sn = sin(input.rotation);
    let rotated = vec2<f32>(
        local.x * cs - local.y * sn,
        local.x * sn + local.y * cs,
    );
    let world = input.center + rotated;

    var output: VsOut;
    output.pos = vec4<f32>(
        dot(g.row0.xy, world) + g.row0.z,
        dot(g.row1.xy, world) + g.row1.z,
        0.0,
        1.0,
    );
    output.uv = mix(input.uv0, input.uv1, c);
    output.color = input.color;
    output.local = local;
    output.size = input.size;
    output.radius = input.radius;
    output.kind = input.kind;
    output.border = input.border;
    output.tri0 = input.uv0;
    output.tri1 = input.uv1;
    output.tri2 = vec2<f32>(input.radius, input.border);
    output.clip = input.clip;
    return output;
}

fn sd_round_box(p: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
    let rr = min(r, min(b.x, b.y));
    let q = abs(p) - b + vec2<f32>(rr, rr);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - rr;
}

fn fill_coverage(d: f32) -> f32 {
    if (g.params.y < 0.5) {
        return select(1.0, 0.0, d > 0.0);
    }
    let w = max(fwidth(d), 0.0005);
    return 1.0 - smoothstep(-w, w, d);
}

fn stroke_coverage(d: f32, border: f32) -> f32 {
    let w = max(fwidth(d), 0.0005);
    let e = abs(d + border * 0.5) - border * 0.5;
    if (g.params.y < 0.5) {
        return select(1.0, 0.0, e > 0.0);
    }
    return 1.0 - smoothstep(-w, w, e);
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3<f32>(2.2, 2.2, 2.2));
}

fn cross2(a: vec2<f32>, b: vec2<f32>) -> f32 {
    return a.x * b.y - a.y * b.x;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32> {
    let ndc = input.pos.xy / input.pos.w;
    if (ndc.x < input.clip.x || ndc.x > input.clip.z || ndc.y < input.clip.y || ndc.y > input.clip.w) {
        discard;
    }

    var color = input.color;
    if (g.params.x > 0.5) {
        color = vec4<f32>(to_linear(color.rgb), color.a);
    }

    let sampled = textureSample(tex, samp, input.uv);
    var rgba = sampled * color;

    let half_size = input.size * 0.5;
    if (input.kind > 0.5 && input.kind < 1.5) {
        let d = sd_round_box(input.local, half_size, input.radius);
        var a: f32;
        if (input.border > 0.0) {
            a = stroke_coverage(d, input.border);
        } else {
            a = fill_coverage(d);
        }
        rgba.a = rgba.a * a;
    } else if (input.kind > 1.5 && input.kind < 2.5) {
        let radius = min(half_size.x, half_size.y);
        let d = length(input.local) - radius;
        var a: f32;
        if (input.border > 0.0) {
            a = stroke_coverage(d, input.border);
        } else {
            a = fill_coverage(d);
        }
        rgba.a = rgba.a * a;
    } else if (input.kind > 3.5 && input.kind < 4.5) {
        let r = max(half_size, vec2<f32>(0.0001, 0.0001));
        let d = (length(input.local / r) - 1.0) * min(r.x, r.y);
        var a: f32;
        if (input.border > 0.0) {
            a = stroke_coverage(d, input.border);
        } else {
            a = fill_coverage(d);
        }
        rgba.a = rgba.a * a;
    }

    if (input.kind > 2.5) {
        let p = input.local / max(half_size, vec2<f32>(0.0001, 0.0001));
        var a = input.tri0;
        var b = input.tri1;
        var c = input.tri2;
        if (cross2(b - a, c - a) < 0.0) {
            let t = b;
            b = c;
            c = t;
        }
        let d = min(
            min(cross2(b - a, p - a), cross2(c - b, p - b)),
            cross2(a - c, p - c),
        );
        if (g.params.y < 0.5) {
            rgba.a = rgba.a * select(0.0, 1.0, d > 0.0);
        } else {
            let w = max(fwidth(d), 0.0005);
            rgba.a = rgba.a * smoothstep(-w, w, d);
        }
    }

    if (rgba.a <= 0.001) {
        discard;
    }
    return rgba;
}
