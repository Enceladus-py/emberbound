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

struct FragmentInput {
    @location(2) uv: vec2<f32>,
};

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let color = textureSample(stage_texture, stage_sampler, in.uv);
    var rgb = color.rgb;
    let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    // A touch more colour, and more contrast around mid grey.
    rgb = mix(vec3<f32>(luma), rgb, grade.x);
    rgb = (rgb - vec3<f32>(0.18)) * grade.y + vec3<f32>(0.18);
    // Lift: brighten the darks and mids, keep black and white where they
    // are (1 - (1 - c)^(1 + lift)).
    rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    rgb = vec3<f32>(1.0) - pow(vec3<f32>(1.0) - rgb, vec3<f32>(1.0 + grade.w));
    // Split light: the darks lean towards the cool sky, the lights towards
    // the warm sun.
    rgb = rgb + shade.rgb * shade.a * (1.0 - smoothstep(0.0, 0.35, luma));
    rgb = rgb + glow.rgb * glow.a * smoothstep(0.4, 0.9, luma);
    // The vignette sinks the edges into a deep violet, wider than tall
    // like the screen.
    let from_middle = (in.uv - vec2<f32>(0.5)) * vec2<f32>(1.0, 0.8);
    let edge = grade.z * smoothstep(0.25, 0.75, length(from_middle));
    rgb = mix(rgb, rgb * vec3<f32>(0.42, 0.34, 0.5), edge);
    return vec4<f32>(clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0)), color.a);
}
