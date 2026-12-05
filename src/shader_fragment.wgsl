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

    if (input.kind > 0.5) {
        let half_size = input.size * 0.5;

        if (input.kind > 4.5) {
            let p = input.local / max(half_size, vec2<f32>(0.0001, 0.0001));
            let a = input.tri0;
            let b = input.tri1;
            let c = input.tri2;
            let denom = cross2(b - a, c - a);
            if (abs(denom) > 0.000001) {
                let v0 = cross2(b - p, c - p) / denom;
                let v1 = cross2(c - p, a - p) / denom;
                let v2 = 1.0 - v0 - v1;
                let uv = input.tri_uv0 * v0 + input.tri_uv1 * v1 + input.tri_uv2 * v2;
                rgba = textureSample(tex, samp, uv) * color;
            }
        }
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

    }

    if (rgba.a <= 0.001) {
        discard;
    }
    return rgba;
}
