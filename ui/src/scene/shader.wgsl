// Textured, tinted quads. Positions arrive already in clip space (computed on
// the CPU from the duel camera), so the GPU only interpolates
// perspective-correctly and samples.

struct VertexIn {
    @location(0) clip: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) tint: vec4<f32>,
    @location(3) edge: vec2<f32>,
};

struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
    @location(2) edge: vec2<f32>,
};

@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

@vertex
fn vs_main(v: VertexIn) -> VertexOut {
    var o: VertexOut;
    o.pos = v.clip;
    o.uv = v.uv;
    o.tint = v.tint;
    o.edge = v.edge;
    return o;
}

@fragment
fn fs_main(v: VertexOut) -> @location(0) vec4<f32> {
    var c = textureSample(tex, samp, v.uv) * v.tint;
    // Outlines fade over their last pixel (edge.y = half width); everything
    // else (edge = 0) keeps hard edges.
    if (v.edge.y > 0.0) {
        c.a *= clamp(v.edge.y + 0.5 - abs(v.edge.x), 0.0, 1.0);
    }
    return c;
}
