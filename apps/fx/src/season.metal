#include <metal_stdlib>
using namespace metal;

// Same centre/bottom pivot and top-down texture convention as santaVertex.
struct Quad { float4 rect, paint, params; };
struct Varying { float4 position [[position]]; float2 uv; float4 paint, params; };

vertex Varying seasonVertex(uint v [[vertex_id]], uint instance [[instance_id]],
                            device const Quad *batch [[buffer(0)]], constant float2 &size [[buffer(1)]]) {
    Quad q = batch[instance];
    float2 corner = float2(v & 1u, v >> 1u);
    float2 delta = (corner - 0.5) * q.rect.zw;
    float c = cos(q.paint.x), s = sin(q.paint.x);
    float2 world = q.rect.xy + float2(0, q.rect.w * 0.5)
                 + float2(delta.x*c-delta.y*s,delta.x*s+delta.y*c);
    return {float4(world/size*2.0-1.0,0,1), float2(corner.x,1.0-corner.y),q.paint,q.params};
}

fragment float4 seasonFragment(Varying i [[stage_in]], texture2d<float> atlas [[texture(0)]]) {
    constexpr sampler nearest(coord::normalized, address::clamp_to_edge, filter::nearest);
    int style = int(round(i.paint.z));
    float opacity = i.paint.y;
    if (style == 0) {
        float tint = i.params.z;
        float v = i.uv.y + (tint >= 20.0 ? tint-21.0 : 0.0);
        if (v < 0.0) discard_fragment();
        float4 skin = atlas.sample(nearest, float2(mix(i.params.x,i.params.y,i.uv.x),v));
        if (skin.a <= 0.01) discard_fragment();
        if (tint >= 10.0 && tint < 18.0) {
            const float3 palette[] = {float3(.46,.86,.27),float3(.92,.33,.41),float3(1,.70,.2),
                float3(.3,.82,.74),float3(.38,.57,.91),float3(.72,.49,.87),float3(.9,.9,.82),float3(.4,.36,.45)};
            float mask = smoothstep(.04,.18,skin.g-max(skin.r,skin.b));
            skin.rgb = mix(skin.rgb,palette[int(tint)-10]*skin.g*1.13,mask*fract(tint)/.9);
        }
        return skin*opacity;
    }
    float2 p = i.uv*2.0-1.0;
    if (style >= 9) {
        float d = length(p);
        float3 rgb = float3(.94,.97,1.);
        float seed = i.params.w;
        if (style == 10 || style == 11) {
            d += .13*abs(p.x) + .1*sin(p.x*7.)*p.y;
            rgb = style == 10 ? mix(float3(.82,.19,.05),float3(1.,.79,.16),fract(seed*37.))
                              : mix(float3(1.,.51,.71),float3(1.,.93,.98),i.uv.y);
            rgb *= .84+.16*smoothstep(.01,.15,abs(p.y));
        }
        if (style == 12) {rgb = float3(.66,.84,1.); opacity *= .65*(1.-.7*i.uv.y);}
        if (style == 13) {
            d = 0.;
            if (seed == 1.) rgb = float3(.97,.51,.14);
            if (seed == 2.) rgb = float3(1.,.75,.84);
        }
        return float4(rgb,1.) * (opacity*(1.-smoothstep(.72,1.,d)));
    }
    // seasonFxFragment at neutral desktop light, including contact shadow and action sparks.
    float rr = dot(p,p);
    float mask = 1.0 - smoothstep(.60, .98, rr);
    if (style < 0.) return float4(.04,.035,.08,1.) * (.36 * exp(-3.8*rr) * mask * opacity);

    float t = i.params.w;
    float3 c = style==1 ? float3(1,.48,.12) : style==2 ? float3(.19,.89,1) :
               style==3 ? float3(1,.49,.79) : style==4 ? float3(.77,.94,1) :
               style==5 ? float3(1,.8,.21) : style==6 ? float3(1,.63,.23) :
               style==7 ? .62+.34*cos(t*1.6+float3(0,2,4)) : float3(.63,.51,1);
    float a = exp(-4.2*rr)*(.22+.055*sin(t*(style==8?5.:2.)));
    for(int j=0;j<5;j++){
        float f=fract(t*.52+j*.211);
        float angle=j*2.4+t*.84;
        float2 center=float2(.59*cos(angle),.47*sin(angle));
        if(style==2)center=float2(.73*(j-2)*.5,.57-2.6*f*(1.-f));
        if(style==4||style==3||style==1)center.y=1.38*f-.69;
        if(style==8)center=float2(.65*sin(angle),.55-f);
        float2 d=p-center;
        float2 q=abs(float2(d.x*cos(angle)-d.y*sin(angle),d.y*cos(angle)+d.x*sin(angle)));
        float shape;
        if(style==1||style==3)shape=length(q*float2(15.,29.));
        else if(style==2||style==8)shape=abs(length(q)-.045)*42.;
        else if(style==6)shape=(q.x*46.+q.y*10.);
        else shape=min(q.x*51.+q.y*10.,q.y*51.+q.x*10.);
        a+=(1.-smoothstep(.42,1.,shape))*sin(3.14159*f)*.9;
    }
    a=saturate(a)*mask*opacity;
    return float4(c,1.)*a;
}
