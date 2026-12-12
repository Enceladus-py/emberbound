// The finish pass over the 3D scene: a colour grade and a vignette, one
// texture read a texel. See `finish.rs`.

// x: saturation, y: contrast, z: vignette strength, w: lift.
@group(2) @binding(0) var<uniform> grade: vec4<f32>;
// rgb: a tint added to the darks, a: how much.
@group(2) @binding(1) var<uniform> shade: vec4<f32>;
@group(2) @binding(2) var stage_texture: texture_2d<f32>;
@group(2) @binding(3) var stage_sampler: sampler;
// rgb: a tint added to the lights, a: how much.
@group(2) @binding(4) var<uniform> glow: vec4<f32>;
// The realm's palette, shade to light; ramp_shade.a: how strongly muted
// colours lean to it.
@group(2) @binding(5) var<uniform> ramp_shade: vec4<f32>;
@group(2) @binding(6) var<uniform> ramp_base: vec4<f32>;
@group(2) @binding(7) var<uniform> ramp_mid: vec4<f32>;
@group(2) @binding(8) var<uniform> ramp_light: vec4<f32>;
// rgb: the tint of the pool of light round the hero, a: how bright.
@group(2) @binding(9) var<uniform> pool: vec4<f32>;

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

// The realm's palette at brightness `t` (0 to 1), in four even steps.
fn ramp(t: f32) -> vec3<f32> {
    let s = clamp(t, 0.0, 1.0) * 3.0;
    if s < 1.0 {
        return mix(ramp_shade.rgb, ramp_base.rgb, s);
    }
    if s < 2.0 {
        return mix(ramp_base.rgb, ramp_mid.rgb, s - 1.0);
    }
    return mix(ramp_mid.rgb, ramp_light.rgb, s - 2.0);
}

struct FragmentInput {
    @location(2) uv: vec2<f32>,
};

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let color = textureSample(stage_texture, stage_sampler, in.uv);
    var rgb = color.rgb;
    let luma = dot(rgb, LUMA);
    // A touch more colour, and more contrast around mid grey.
    rgb = mix(vec3<f32>(luma), rgb, grade.x);
    rgb = (rgb - vec3<f32>(0.18)) * grade.y + vec3<f32>(0.18);
    // Lift: brighten the darks and mids, keep black and white where they
    // are (1 - (1 - c)^(1 + lift)).
    rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    rgb = vec3<f32>(1.0) - pow(vec3<f32>(1.0) - rgb, vec3<f32>(1.0 + grade.w));
    // The realm's palette: muted colours lean to it at their own
    // brightness; vivid ones (the hero, embers, pickups) keep their own.
    let graded = dot(rgb, LUMA);
    let high = max(rgb.r, max(rgb.g, rgb.b));
    let vivid = (high - min(rgb.r, min(rgb.g, rgb.b))) / max(high, 0.001);
    let tone = ramp(sqrt(graded));
    let toned = tone * (graded / max(dot(tone, LUMA), 0.001));
    let lean = ramp_shade.a * (1.0 - smoothstep(0.45, 0.8, vivid));
    rgb = mix(rgb, clamp(toned, vec3<f32>(0.0), vec3<f32>(1.0)), lean);
    // Split light: the darks lean towards the cool sky, the lights towards
    // the warm sun.
    rgb = rgb + shade.rgb * shade.a * (1.0 - smoothstep(0.0, 0.35, luma));
    rgb = rgb + glow.rgb * glow.a * smoothstep(0.4, 0.9, luma);
    // The vignette sinks the edges into a deep violet, wider than tall
    // like the screen.
    let from_middle = (in.uv - vec2<f32>(0.5)) * vec2<f32>(1.0, 0.8);
    // A soft warm pool of light round the hero, who stands in the middle.
    let near = 1.0 - smoothstep(0.0, 0.2, length(from_middle));
    rgb = rgb * (vec3<f32>(1.0) + pool.rgb * pool.a * near);
    let edge = grade.z * smoothstep(0.25, 0.75, length(from_middle));
    rgb = mix(rgb, rgb * vec3<f32>(0.42, 0.34, 0.5), edge);
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), color.a);
}
