struct Globals {
    row0: vec4<f32>,
    row1: vec4<f32>,
    params: vec4<f32>,
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

fn to_linear(c: f32) -> f32 {
    if (c <= 0.04045) {
        return c / 12.92;
    }
    return pow((c + 0.055) / 1.055, 2.4);
}

fn to_linear3(c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(to_linear(c.r), to_linear(c.g), to_linear(c.b));
}

struct VsIn {
    @location(0) center: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) uv0: vec2<f32>,
    @location(3) uv1: vec2<f32>,
    @location(4) color: vec4<f32>,
    @location(5) rotation: f32,
    @location(6) clip: vec4<f32>,
};

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) @interpolate(flat) clip: vec4<f32>,
    @location(3) @interpolate(linear) ndc: vec2<f32>,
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
fn vs_main(@builtin(vertex_index) index: u32, input: VsIn) -> VsOut {
    let c = corner(index);
    let local = (c - vec2<f32>(0.5, 0.5)) * input.size;
    var world = input.center;
    if (input.rotation != 0.0) {
        let cs = cos(input.rotation);
        let sn = sin(input.rotation);
        world += vec2<f32>(local.x * cs - local.y * sn, local.x * sn + local.y * cs);
    } else {
        world += local;
    }

    var output: VsOut;
    output.pos = vec4<f32>(
        dot(g.row0.xy, world) + g.row0.z,
        dot(g.row1.xy, world) + g.row1.z,
        0.0,
        1.0,
    );
    output.uv = mix(input.uv0, input.uv1, c);
    output.color = input.color;
    output.clip = input.clip;
    output.ndc = output.pos.xy / output.pos.w;
    return output;
}

@fragment
fn fs_main(input: VsOut) -> @location(0) vec4<f32> {
    let ndc = input.ndc;
    if (ndc.x < input.clip.x || ndc.x > input.clip.z || ndc.y < input.clip.y || ndc.y > input.clip.w) {
        discard;
    }
    var color = input.color;
    if (g.params.x > 0.5) {
        color = vec4<f32>(to_linear3(color.rgb), color.a);
    }
    let rgba = textureSample(tex, samp, input.uv) * color;
    if (rgba.a <= 0.001) {
        discard;
    }
    return rgba;
}

@fragment
fn fs_main_noclip(input: VsOut) -> @location(0) vec4<f32> {
    var color = input.color;
    if (g.params.x > 0.5) {
        color = vec4<f32>(to_linear3(color.rgb), color.a);
    }
    let rgba = textureSample(tex, samp, input.uv) * color;
    if (rgba.a <= 0.001) {
        discard;
    }
    return rgba;
}