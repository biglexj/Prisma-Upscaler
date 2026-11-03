#version 450
#define A_GPU 1
#define A_GLSL 1
#define FSR_EASU_F 1
#define FSR_RCAS_F 1
// TYPES
layout(set=0,binding=0) uniform constants { uvec4 con0; uvec4 con1; uvec4 con2; uvec4 con3; uvec4 dimensions; };
layout(set=0,binding=1) uniform sampler linearClamp;
layout(set=0,binding=2) uniform texture2D sourceTexture;
layout(rgba8,set=0,binding=3) uniform writeonly image2D resultTexture;
vec4 fetchClamp(ivec2 p) { return texelFetch(sampler2D(sourceTexture,linearClamp),clamp(p,ivec2(0),textureSize(sourceTexture,0)-1),0); }
float channelValue(vec4 color,int channel) {
    if(channel==0) return color.r;
    if(channel==1) return color.g;
    return color.b;
}
// GLSL gather component order: bottom-left, bottom-right, top-right, top-left.
vec4 gatherChannel(vec2 uv,int channel) {
    ivec2 p=ivec2(floor(uv*vec2(textureSize(sourceTexture,0))-0.5));
    return vec4(channelValue(fetchClamp(p+ivec2(0,1)),channel),channelValue(fetchClamp(p+ivec2(1,1)),channel),
        channelValue(fetchClamp(p+ivec2(1,0)),channel),channelValue(fetchClamp(p),channel));
}
vec4 FsrEasuRF(vec2 p) { return gatherChannel(p,0); }
vec4 FsrEasuGF(vec2 p) { return gatherChannel(p,1); }
vec4 FsrEasuBF(vec2 p) { return gatherChannel(p,2); }
vec4 FsrRcasLoadF(ivec2 p) { return texelFetch(sampler2D(sourceTexture,linearClamp),clamp(p,ivec2(0),textureSize(sourceTexture,0)-1),0); }
void FsrRcasInputF(inout float r,inout float g,inout float b) {}
// VENDOR
layout(local_size_x=8,local_size_y=8) in;
void main() {
    uvec2 p=gl_GlobalInvocationID.xy;
    if (any(greaterThanEqual(p,dimensions.xy))) return;
    vec3 color;
    if(dimensions.z == 0u) FsrEasuF(color,p,con0,con1,con2,con3);
    else {
        float r; float g; float b;
        FsrRcasF(r,g,b,p,con0);
        color=vec3(r,g,b);
    }
    vec2 uv=(vec2(p)+0.5)/vec2(dimensions.xy);
    float alpha=textureLod(sampler2D(sourceTexture,linearClamp),uv,0).a;
    imageStore(resultTexture,ivec2(p),vec4(clamp(color,0.0,1.0),alpha));
}
