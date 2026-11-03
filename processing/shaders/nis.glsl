#version 450
#define NIS_GLSL 1
#define NIS_HLSL 0
#define NIS_SCALER 1
#define NIS_VIEWPORT_SUPPORT 1
#define NIS_CLAMP_OUTPUT 1
layout(set=0,binding=0) uniform const_buffer {
    float kDetectRatio; float kDetectThres; float kMinContrastRatio; float kRatioNorm;
    float kContrastBoost; float kEps; float kSharpStartY; float kSharpScaleY;
    float kSharpStrengthMin; float kSharpStrengthScale; float kSharpLimitMin; float kSharpLimitScale;
    float kScaleX; float kScaleY;
    float kDstNormX; float kDstNormY; float kSrcNormX; float kSrcNormY;
    uint kInputViewportOriginX; uint kInputViewportOriginY; uint kInputViewportWidth; uint kInputViewportHeight;
    uint kOutputViewportOriginX; uint kOutputViewportOriginY; uint kOutputViewportWidth; uint kOutputViewportHeight;
    float reserved0; float reserved1;
};
layout(set=0,binding=1) uniform sampler samplerLinearClamp;
layout(set=0,binding=2) uniform texture2D in_texture;
layout(rgba8,set=0,binding=3) uniform writeonly image2D out_texture;
layout(set=0,binding=4) uniform texture2D coef_scaler;
layout(set=0,binding=5) uniform texture2D coef_usm;
// VENDOR
layout(local_size_x=256) in;
void main() { NVScaler(gl_WorkGroupID.xy, gl_LocalInvocationID.x); }
