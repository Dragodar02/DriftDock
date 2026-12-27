#include <metal_stdlib>
using namespace metal;

// Same centre/bottom pivot and top-down texture convention as santaVertex.
struct Quad { float4 rect, paint, params; };
struct Varying { float4 position [[position]]; float2 uv, size; float4 paint, params; };

vertex Varying seasonVertex(uint v [[vertex_id]], uint instance [[instance_id]],
                            device const Quad *batch [[buffer(0)]], constant float2 &size [[buffer(1)]]) {
    Quad q = batch[instance];
    float2 corner = float2(v & 1u, v >> 1u);
    float2 delta = (corner - 0.5) * q.rect.zw;
    float c = cos(q.paint.x), s = sin(q.paint.x);
    float2 world = q.rect.xy + float2(0, q.rect.w * 0.5)
                 + float2(delta.x*c-delta.y*s,delta.x*s+delta.y*c);
    return {float4(world/size*2.0-1.0,0,1), float2(corner.x,1.0-corner.y),q.rect.zw,q.paint,q.params};
}

// Procedural passes shared with shaders.hlsl. Keep the 48-byte instance ABI:
// params = (span.x, span.y, ground, time), paint.y = opacity.
// Geometry in points makes the glow independent of backing scale.
float4 over(float4 top, float4 under) { return top + under * (1.0 - top.a); }
float iceHash(float2 p) {
    p = fract(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float4 garlandFragment(float2 uv, float2 size, float2 signSpan, float signGround, float time) {
    float x = (uv.x * size.x);

    float dy = uv.y * size.y;
    if (dy < -1.0 || dy > size.y + 1.0) return float4(0.0);

    float span = 168.0;
    float arch = floor(x / span);
    float u = fract(x / span);
    float sag = 4.0 * u * (1.0 - u);
    float wireY = 2.0 + sag * 12.5;

    float wireDist = abs(dy - wireY);
    float wireAlpha = (1.0 - smoothstep(0.35, 1.35, wireDist)) * 0.78;
    float3 rgb = float3(0.11, 0.14, 0.19) * wireAlpha;
    float alpha = wireAlpha;

    float stepX = 42.0;
    float baseIdx = floor(x / stepX);
    float3 glowSum = float3(0.0, 0.0, 0.0);
    float glowAlpha = 0.0;
    for (int off = -1; off <= 1; off++) {
        float idx = baseIdx + float(off);
        float bx = (idx + 0.5) * stepX;
        if (bx < 12.0 || bx > size.x - 12.0) continue;
        float bu = fract(bx / span);
        float bWireY = 2.0 + 4.0 * bu * (1.0 - bu) * 12.5;
        float by = bWireY + 3.4;

        float2 sd = float2(x - bx, dy - (bWireY + 1.1));
        float sock = (1.0 - smoothstep(0.7, 1.6, length(sd * float2(1.0, 0.9))));
        rgb = mix(rgb, float3(0.16, 0.18, 0.22), sock * 0.9);
        alpha = max(alpha, sock * 0.85);

        uint ci = uint(abs(idx)) % 7;
        float pal = signSpan.x;
        float3 col = float3(1.00, 0.82, 0.42);
        if (pal > 0.5 && pal < 1.5) {

            col = float3(1.00, 0.66, 0.18);
            if (ci == 1 || ci == 4) col = float3(0.95, 0.38, 0.16);
            else if (ci == 2 || ci == 5) col = float3(1.00, 0.84, 0.44);
            else if (ci == 6) col = float3(0.86, 0.24, 0.22);
        } else if (pal >= 1.5 && pal < 2.5) {

            col = float3(0.99, 0.72, 0.86);
            if (ci == 1 || ci == 4) col = float3(1.00, 0.92, 0.96);
            else if (ci == 2 || ci == 5) col = float3(1.00, 0.82, 0.72);
            else if (ci == 6) col = float3(0.86, 0.74, 0.98);
        } else if (pal >= 2.5) {

            col = float3(0.98, 0.94, 0.54);
            if (ci == 1 || ci == 4) col = float3(0.38, 0.84, 0.98);
            else if (ci == 2 || ci == 5) col = float3(0.45, 0.94, 0.72);
        } else {

            if (ci == 1) col = float3(1.00, 0.64, 0.28);
            else if (ci == 2) col = float3(0.84, 0.94, 1.00);
            else if (ci == 4) col = float3(1.00, 0.36, 0.42);
            else if (ci == 6) col = float3(0.38, 0.88, 0.62);
        }

        float phase = idx * 1.73 + arch * 0.5;
        float breath = 0.76 + 0.24 * sin(time * 1.55 + phase);
        float wave = 0.88 + 0.12 * sin(time * 0.85 - bx * 0.008);
        float bright = breath * wave;

        float2 d = float2(x - bx, (dy - by) * 0.88);
        float r = length(d);

        float halo = exp(-r * r / 62.0) * 0.34 * bright;
        glowSum += col * halo;
        glowAlpha = max(glowAlpha, halo * 0.65);

        float bulb = (1.0 - smoothstep(1.45, 2.65, r));
        float core = (1.0 - smoothstep(0.2, 1.45, length(d + float2(0.3, 0.4))));
        float3 bulbCol = mix(col * (0.85 + 0.25 * bright), float3(1.0, 0.99, 0.94), core * 0.8);
        rgb = rgb * (1.0 - bulb) + bulbCol * bulb;
        alpha = max(alpha, bulb * 0.96);
    }

    rgb += glowSum * (1.0 - alpha * 0.6);
    alpha = saturate(alpha + glowAlpha * (1.0 - alpha));
    if (alpha <= 0.004) return float4(0.0);
    return float4(rgb, alpha);
}

float4 auroraFragment(float2 uv, float2 size, float2 signSpan, float signGround, float time) {

    float v = saturate((uv.y * size.y) / max(size.y, 1.0));
    float u = (uv.x * size.x) / max(size.x, 1.0);

    if (signSpan.y >= 2.5) {
        float3 sumRgb = float3(0.0, 0.0, 0.0);
        float sumA = 0.0;
        for (int k = 0; k < 14; k++) {
            float fk = float(k);
            float fx = fract(0.07 + fk * 0.1731 + 0.025 * sin(time * (0.22 + 0.03 * fk) + fk * 2.1));
            float fy = 0.16 + 0.64 * fract(0.21 + fk * 0.3917) + 0.08 * cos(time * (0.45 + 0.05 * fk) + fk * 1.7);
            float2 d = float2((u - fx) * size.x, (v - fy) * size.y);
            float r2 = dot(d, d);
            float pulse = 0.25 + 0.75 * pow(saturate(0.5 + 0.5 * sin(time * (1.4 + 0.21 * fk) + fk * 3.7)), 2.2);
            float halo = exp(-r2 / 95.0) * 0.42 * pulse;
            float core = exp(-r2 / 6.5) * 0.95 * pulse;
            float3 fcol = (k % 3 == 0) ? float3(0.66, 0.98, 0.56) : float3(1.00, 0.93, 0.46);
            sumRgb += fcol * (halo + core);
            sumA = max(sumA, saturate((halo * 0.65 + core) * (signSpan.x * 4.5)));
        }
        float env = smoothstep(0.0, 0.08, u) * (1.0 - smoothstep(0.92, 1.0, u)) * (1.0 - smoothstep(0.72, 1.0, v));
        float a = saturate(sumA * env);
        if (a <= 0.003) return float4(0.0);
        return float4(sumRgb * env * min(1.0, signSpan.x * 4.5), a);
    }

    float envX = smoothstep(0.0, 0.14, u) * (1.0 - smoothstep(0.86, 1.0, u));
    float envY = smoothstep(0.0, 0.14, v) * exp(-v * 2.55);

    float wave1 = sin(u * 9.5 + time * 0.22 + sin(u * 3.8 - time * 0.14) * 1.3);
    float wave2 = sin(u * 15.0 - time * 0.17 + cos(u * 5.2 + time * 0.11) * 1.1);
    float curtain1 = pow(saturate(0.5 + 0.5 * wave1), 2.2);
    float curtain2 = pow(saturate(0.5 + 0.5 * wave2), 2.6);

    float streaks = 0.72 + 0.28 * sin(u * 42.0 + wave1 * 2.0 + time * 0.35);
    float intensity = (curtain1 * 0.68 + curtain2 * 0.48) * streaks * envX * envY;

    float3 emerald = float3(0.24, 0.92, 0.66);
    float3 cyan    = float3(0.30, 0.76, 0.96);
    float3 violet  = float3(0.62, 0.44, 0.92);
    float3 col = mix(emerald, cyan, saturate(0.5 + 0.5 * sin(u * 6.0 - time * 0.12)));
    col = mix(col, violet, saturate((1.0 - v) * curtain2 * 0.45));

    float a = saturate(intensity * signSpan.x);
    if (a <= 0.002) return float4(0.0);
    return float4(col * a, a);
}

float4 santaAuraFragment(float2 uv, float2 size, float2 signSpan, float signGround, float time) {

    float intensity = saturate(signSpan.x);
    if (intensity <= 0.005) return float4(0.0);
    float burst = saturate(signSpan.y);
    int pal = int(floor(signGround / 100.0 + 0.01));
    float seed = fmod(signGround, 100.0);

    float2 p = float2((uv.x - 0.5) * 2.0, (0.5 - uv.y) * 2.0);
    float r2 = dot(p, p);

    if (r2 >= 0.96 * 0.96) return float4(0.0);
    float edgeFade = 1.0 - smoothstep(0.58, 0.96, sqrt(r2));

    float halo = exp(-r2 * (3.1 - burst * 0.9)) * (0.13 + burst * 0.14) * intensity;
    float3 hA = float3(0.49, 0.83, 0.99);
    float3 hB = float3(1.00, 0.88, 0.52);
    if (pal == 1) { hA = float3(0.38, 0.82, 1.00); hB = float3(0.86, 0.96, 1.00); }
    else if (pal == 2) { hA = float3(1.00, 0.78, 0.28); hB = float3(1.00, 0.94, 0.68); }
    else if (pal == 3) { hA = float3(0.24, 0.92, 0.68); hB = float3(0.68, 0.48, 1.00); }
    else if (pal == 4) { hA = float3(0.98, 0.62, 0.82); hB = float3(1.00, 0.88, 0.94); }
    float3 haloCol = mix(hA, hB, 0.45 + 0.35 * sin(time * 1.4 + seed));
    float4 aura = float4(haloCol, 1.0) * (halo * 0.85);
    for (int k = 0; k < 10; k++) {
        float fk = float(k);
        float baseAng = fk * 0.6283185 + seed * 1.7;
        float speed = 0.42 + 0.09 * fmod(fk, 4.0);
        float ang = baseAng + time * speed * (k % 2 == 0 ? 1.0 : -0.75);
        float rad = mix(0.32, 0.78, fract(fk * 0.37 + 0.19)) + burst * 0.14 * sin(time * 5.0 + fk);
        float driftY = 0.10 * sin(time * (1.2 + fk * 0.17) + fk * 2.1);
        float2 center = float2(cos(ang) * rad, sin(ang) * rad * 0.82 + 0.08 + driftY);

        float2 d = p - center;
        float rot = (k % 2 == 0) ? (time * 0.6 + fk) : (-time * 0.5 + 0.7854);
        float cr = cos(rot);
        float sr = sin(rot);
        float2 q = float2(d.x * cr - d.y * sr, d.x * sr + d.y * cr);

        float twinkle = pow(saturate(0.35 + 0.65 * sin(time * (3.2 + fk * 0.55) + fk * 4.3 + seed * 3.0)), 2.2);
        float sz = mix(0.11, 0.20, fract(fk * 0.61 + 0.13)) * (0.72 + 0.45 * twinkle + burst * 0.25);
        float2 s = q / max(sz, 0.01);

        float rayH = exp(-abs(s.x) * 2.2 - abs(s.y) * 14.0);
        float rayV = exp(-abs(s.y) * 2.2 - abs(s.x) * 14.0);
        float core = exp(-dot(s, s) * 18.0);
        float star = saturate(rayH * 0.85 + rayV * 0.85 + core * 1.25) * twinkle * intensity;

        float3 scol = float3(1.00, 0.90, 0.55);
        if (pal == 1) {
            scol = (k % 3 == 0) ? float3(0.45, 0.88, 1.00) : (k % 3 == 1 ? float3(0.80, 0.95, 1.00) : float3(1.00, 1.00, 1.00));
        } else if (pal == 2) {
            scol = (k % 3 == 0) ? float3(1.00, 0.82, 0.34) : (k % 3 == 1 ? float3(1.00, 0.93, 0.65) : float3(1.00, 0.99, 0.92));
        } else if (pal == 3) {
            scol = (k % 3 == 0) ? float3(0.28, 0.96, 0.74) : (k % 3 == 1 ? float3(0.44, 0.82, 1.00) : float3(0.80, 0.62, 1.00));
        } else if (pal == 4) {
            scol = (k % 3 == 0) ? float3(1.00, 0.68, 0.86) : (k % 3 == 1 ? float3(1.00, 0.86, 0.78) : float3(1.00, 0.97, 0.99));
        } else {
            if (k % 4 == 1) scol = float3(0.55, 0.89, 1.00);
            else if (k % 4 == 2) scol = float3(1.00, 0.99, 0.96);
            else if (k % 4 == 3) scol = float3(0.86, 0.74, 1.00);
        }

        float3 litStar = mix(scol, float3(1.0, 1.0, 1.0), core * 0.75);
        aura = over(float4(litStar, 1.0) * (star * 0.95), aura);
    }

    aura *= edgeFade;
    if (aura.a <= 0.004) return float4(0.0);
    return aura;
}

float4 snowballFragment(float2 uv, float2 size, float2 signSpan, float signGround, float time) {

    float roll = signSpan.x;
    float crack = saturate(signSpan.y);
    float growth = saturate(signGround);

    float2 p = float2((uv.x - 0.5) * 2.70, (0.5 - uv.y) * 2.70);
    float ca = cos(roll);
    float sa = sin(roll);

    float2 q = float2(p.x * ca + p.y * sa, -p.x * sa + p.y * ca);

    float2 shD = float2(p.x / 0.86, (p.y + 0.96) / 0.20);
    float sh = exp(-dot(shD, shD) * 2.2) * 0.43;
    float4 snow = float4(0.0, 0.0, 0.0, sh);

    float2 hp = q - float2(0.0, 0.92);
    float hatMask = 0.0;
    float3 hatCol = float3(0.84, 0.14, 0.18);
    if (hp.y > -0.10 && hp.y < 0.34) {
        float halfW = mix(0.22, 0.02, saturate((hp.y + 0.05) / 0.34));
        float dx = abs(hp.x - sin(hp.y * 5.0) * 0.05);
        hatMask = (1.0 - smoothstep(halfW - 0.02, halfW + 0.03, dx))
                * smoothstep(-0.10, 0.0, hp.y) * (1.0 - smoothstep(0.26, 0.34, hp.y));
        hatCol = mix(float3(0.68, 0.10, 0.14), float3(0.95, 0.22, 0.24), saturate(0.5 - p.x * 0.4 + p.y * 0.4));
    }

    float pom = 1.0 - smoothstep(0.075, 0.115, length(q - float2(0.04, 1.18)));
    if (hatMask > 0.01) {
        snow = over(float4(hatCol, 1.0) * hatMask, snow);
    }
    if (pom > 0.01) {
        float3 pomCol = mix(float3(0.84, 0.90, 0.97), float3(1.0, 1.0, 1.0), saturate(0.6 + p.y * 0.3));
        snow = over(float4(pomCol, 1.0) * pom, snow);
    }
    for (int b = 0; b < 2; b++) {
        float bx = (b == 0) ? -0.17 : 0.17;
        float2 bp = q - float2(bx, -0.98);
        float boot = 1.0 - smoothstep(0.80, 1.05, length(bp / float2(0.11, 0.16)));
        float toe = 1.0 - smoothstep(0.80, 1.05, length((bp - float2(bx * 0.35, -0.09)) / float2(0.12, 0.08)));
        float bMask = max(boot, toe);
        float cuff = 1.0 - smoothstep(0.78, 1.05, length((bp - float2(0.0, 0.09)) / float2(0.125, 0.065)));
        if (bMask > 0.01) {
            float3 bCol = mix(float3(0.11, 0.12, 0.16), float3(0.26, 0.28, 0.35), saturate(0.5 - p.x * 0.3 + p.y * 0.3));
            snow = over(float4(bCol, 1.0) * bMask, snow);
        }
        if (cuff > 0.01) {
            snow = over(float4(0.95, 0.97, 1.0, 1.0) * cuff, snow);
        }
    }

    float angQ = dot(q, q) > 0.0 ? atan2(q.y, q.x) : 0.0;
    float lumps = 0.038 * sin(3.0 * angQ + 0.6)
                + 0.024 * sin(5.0 * angQ + 1.9)
                + 0.015 * sin(8.0 * angQ - 0.7);
    float ballR = (0.94 + lumps * (0.65 + 0.55 * growth)) * (1.0 + crack * 0.06 * sin(time * 42.0));
    float dist = length(p);
    float ballA = 1.0 - smoothstep(ballR - 0.035, ballR + 0.045, dist);

    if (ballA > 0.004) {
        float2 np = p / max(ballR, 0.1);
        float nz = sqrt(max(0.04, 1.0 - saturate(dot(np, np))));
        float3 N = normalize(float3(np.x, np.y, nz));
        float3 L = normalize(float3(-0.46, 0.68, 0.56));
        float diff = saturate(dot(N, L));
        float rimF = pow(1.0 - nz, 2.2);

        float swirl = 0.5 + 0.5 * sin(q.x * 6.8 + sin(q.y * 5.2) * 1.15);
        float dents = 0.5 + 0.5 * sin(q.y * 10.5 - cos(q.x * 8.0) * 0.9);
        float tex = (swirl * 0.6 + dents * 0.4) * 0.16;

        float3 hiSnow = float3(0.985, 0.992, 1.00);
        float3 midSnow = float3(0.88, 0.93, 0.985);
        float3 shSnow = float3(0.58, 0.70, 0.86);
        float3 col = mix(shSnow, midSnow, smoothstep(0.05, 0.58, diff + tex * 0.5));
        col = mix(col, hiSnow, smoothstep(0.45, 0.96, diff) * 0.85 + rimF * 0.35);

        float coatPeek = smoothstep(0.68, 0.95, sin(q.x * 4.5 + 0.8) * cos(q.y * 4.2 - 0.5)) * (1.0 - growth * 0.65) * 0.20;
        col = mix(col, float3(0.92, 0.34, 0.38), coatPeek);

        float glintSeed = iceHash(floor(q * 18.0) + 17.3);
        if (glintSeed > 0.94) {
            float tw = pow(saturate(sin(time * 4.5 + glintSeed * 60.0)), 14.0);
            col = mix(col, float3(1.0, 1.0, 1.0), tw * 0.75);
        }

        if (crack > 0.01) {
            float ray = abs(sin(angQ * 3.0 + sin(dist * 7.0) * 0.45));
            float lineMask = (1.0 - smoothstep(0.015, 0.09 + crack * 0.05, ray))
                           * (1.0 - smoothstep(0.15, 0.95, dist / max(ballR, 0.1)));
            float glowBoost = crack * (0.28 + 0.25 * sin(time * 36.0));
            col = mix(col, float3(0.68, 0.95, 1.0), lineMask * crack * 0.95);
            col += float3(0.32, 0.62, 0.85) * glowBoost * 0.45;
        }

        float rim = smoothstep(0.83, 1.0, dist / ballR);
        col = mix(col, float3(0.38, 0.54, 0.76), rim * 0.72);

        snow = over(float4(saturate(col), 1.0) * ballA, snow);
    }

    if (snow.a <= 0.004) return float4(0.0);
    return snow;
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
    if (style == 14) return garlandFragment(i.uv, i.size, i.params.xy, i.params.z, i.params.w) * opacity;
    if (style == 15) return auroraFragment(i.uv, i.size, i.params.xy, i.params.z, i.params.w) * opacity;
    if (style == 16) return santaAuraFragment(i.uv, i.size, i.params.xy, i.params.z, i.params.w) * opacity;
    if (style == 17) return snowballFragment(i.uv, i.size, i.params.xy, i.params.z, i.params.w) * opacity;
    if (style >= 9) {
        float d = length(p);
        float3 rgb = float3(.94,.97,1.);
        float seed = i.params.w;
        if (style == 9 && seed > 0.) rgb = mix(rgb, i.params.xyz, saturate(seed));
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
