// The screen of Chill: the world goes pale and blue, and frost creeps in from the edges.
// The engine calls `effect` for every pixel; `scene` is the world's colour there, `scene_at`
// reads it elsewhere, `screen` holds the effect's colour, the size in pixels and the time.
fn effect(uv: vec2<f32>, scene: vec4<f32>) -> vec4<f32> {
    let grey = dot(scene.rgb, vec3<f32>(0.299, 0.587, 0.114));
    let pale = mix(scene.rgb, vec3<f32>(grey), 0.6) * mix(vec3<f32>(1.0), screen.color.rgb, 0.5);
    let wide = screen.size.x / screen.size.y;
    let from_middle = length((uv - 0.5) * vec2<f32>(wide, 1.0));
    let ripple = sin(uv.x * 80.0 + screen.time) * sin(uv.y * 60.0) * 0.02;
    let frost = smoothstep(0.45, 0.8, from_middle + ripple);
    return vec4<f32>(mix(pale, vec3<f32>(0.88, 0.95, 1.0), frost * 0.75), 1.0);
}
