[vk::constant_id(0)] const uint W = RENDER_WIDTH;
[vk::constant_id(1)] const uint H = RENDER_HEIGHT;

[vk::binding(0, 0)]
[format("rgba8")]
WTexture2D<float4> image_out;

[shader("compute")]
[numthreads(16, 16, 1)]
void main(uint3 tid : SV_DispatchThreadID)
{
    uint2 p = tid.xy;
    if (any(p >= uint2(W, H))) return;

    image_out.Store(p, float4(0.75, 0.15, 0.50, 1.0));
}
