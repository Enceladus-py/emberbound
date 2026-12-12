// The finish pass over the 3D scene: a light colour grade and a soft
// vignette, one texture read a texel. See `finish.rs`.

// x: saturation, y: contrast, z: vignette strength, w: lift.
@group(2) @binding(0) var<uniform> grade: vec4<f32>;
// rgb: a tint added to the darks, a: how much.
@group(2) @binding(1) var<uniform> shade: vec4<f32>;
@group(2) @binding(2) var stage_texture: texture_2d<f32>;
@group(2) @binding(3) var stage_sampler: sampler;

struct FragmentInput {
    @location(2) uv: vec2<f32>,
};

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    let color = textureSample(stage_texture, stage_sampler, in.uv);
    var rgb = color.rgb;
    let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    // A touch more colour, and a touch more contrast around mid grey.
    rgb = mix(vec3<f32>(luma), rgb, grade.x);
    rgb = (rgb - vec3<f32>(0.18)) * grade.y + vec3<f32>(0.18);
    // Lift: brighten the darks and mids, keep black and white where they
    // are (1 - (1 - c)^(1 + lift)).
    rgb = clamp(rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    rgb = vec3<f32>(1.0) - pow(vec3<f32>(1.0) - rgb, vec3<f32>(1.0 + grade.w));
    // Cool shade: the darks lean towards the sky's colour.
    rgb = rgb + shade.rgb * shade.a * (1.0 - smoothstep(0.0, 0.3, luma));
    // A soft vignette, wider than tall like the screen.
    let from_middle = (in.uv - vec2<f32>(0.5)) * vec2<f32>(1.0, 0.8);
    rgb = rgb * (1.0 - grade.z * smoothstep(0.3, 0.75, length(from_middle)));
    return vec4<f32>(max(rgb, vec3<f32>(0.0)), color.a);
}
