cbuffer Uniforms : register(b0) {
    float2 viewSize;
    float scale;
    float time;
    float columnWidth;
    int columnCount;
    float pileTop;
    int occluderCount;
    float2 origin;
    float pileBottom;
    int heightOffset;
    float4 light;
    float4 shadowTint;
    float4 rim;
    // The cursor's glow: where it is, how far it reaches and how bright it is.
    float4 lantern;
    // How far everything is jolted: x and y.
    float4 shake;
    // The pumpkins' candles: where each burns, how far its light reaches and how bright it is.
    float4 pumpkins[3];
    // The New Year's garland round the tree's foot, or the fireworks' bursts: where each light is, how far it reaches and
    // how bright it is; and its colour.
    float4 garland[3];
    float4 garlandColors[3];
    float4 occluders[16];
    // One while leaves fall instead of snow.
    float autumn;
    // One while the leaves are cherry blossom petals.
    float blossom;
    // One while fallen leaves wither away.
    float wilt;
    float debugQuads;
    // Local dock magnification arch: (hover_x, amount 0..1, max_lift, radius).
    float4 dockHover;
    // Dock cutout for the ground pile: (cut_left, cut_right, taper_px, active).
    float4 dockRect;
    // Santa's recent boot prints: (world_x, age_secs, dir_and_side, strength).
    float4 footprints[32];
    int footprintCount;
    float snowballOpacity;
    float2 fpPad;
};

Buffer<float> heights : register(t0);

static const float3 candle = float3(1.0, 0.62, 0.26);

float hash(float2 p) {
    p = frac(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return frac(p.x * p.y);
}

float smoothNoise(float x) {
    float i = floor(x);
    float f = frac(x);
    return lerp(hash(float2(i, 0.0)), hash(float2(i + 1.0, 0.0)), f * f * (3.0 - 2.0 * f));
}

// Blush, soft pink, pink or nearly white, a little lighter or darker.
float3 petalColor(float seed) {
    // A digitized flower's colour half way out along its petals, a little lighter or darker.
    return PETAL_RINGS[petalTone(seed) * 3 + 1] * (0.94 + 0.08 * frac(seed * 31.7));
}

// The tan a fallen petal turns as it withers.
float3 withered(float seed) {
    return float3(0.78, 0.6, 0.49) * (0.86 + 0.18 * frac(seed * 17.3));
}

// Fallen leaves lying every which way, `petals` of them petals and only `density` of them there at all: the topmost
// at each point shows, the gaps between them in shadow. Alpha is one where a leaf lies, zero in a gap.
float4 litterAt(float2 at, float petals, float density) {
    // The grid holds still across a heap: it changes only where the heap turns from mostly leaves to mostly petals.
    float spacing = petals > 0.5 ? 4.6 : 6.5;
    float2 cell = floor(at / spacing);
    float top = -1.0;
    float margin = 0.0;
    bool petal = petals > 0.5;
    float3 color = lerp(float3(0.34, 0.19, 0.08), float3(0.86, 0.68, 0.74), petals);
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            for (int k = 0; k < 3; k++) {
                float2 c = cell + float2(i, j) + float(k) * 0.37;
                if (hash(c + 13.7) >= density) continue;
                bool p = hash(c + 17.3) < petals;
                float2 d = at - (cell + float2(i, j) + float2(hash(c + 7.1), hash(c + 3.3))) * spacing;
                float angle = hash(c + 11.7) * 6.2832;
                float2 q = float2(cos(angle) * d.x + sin(angle) * d.y, -sin(angle) * d.x + cos(angle) * d.y);
                float size = p ? 3.2 + 1.6 * hash(c + 2.9) : 3.8 + 2.4 * hash(c + 2.9);
                float t = q.x / size;
                float inside = (1.0 - t * t) * size * 0.62 - abs(q.y);
                // A leaf is one of those cut from photos, in its own colours from the middle out. Most cells' leaves
                // lie too far off to cover this point: a glance at the distance spares looking their outlines up.
                int kind = 0;
                float2 l = float2(0.0, 0.0);
                float reach = 1.0;
                if (!p) {
                    inside = -1.0;
                    if (dot(q, q) < size * size * LEAF_BOUND) {
                        kind = leafKind(hash(c + 0.5));
                        l = q / size - float2(LEAF_FRAME[kind].x, 0.0);
                        float far = length(l);
                        if (far < LEAF_EXTENT[kind].x) {
                            reach = leafReach(kind, atan2(l.y, l.x));
                            inside = (reach - far) * size;
                        }
                    }
                }
                float z = hash(c + 5.9);
                if (inside > 0.0 && z > top) {
                    top = z;
                    margin = inside;
                    petal = p;
                    float outward = saturate(length(l) / max(reach, 1e-3));
                    float3 middle = LEAF_RINGS[kind * 3], halfway = LEAF_RINGS[kind * 3 + 1], rim = LEAF_RINGS[kind * 3 + 2];
                    float3 leaf = (outward < 0.5 ? lerp(middle, halfway, outward * 2.0) : lerp(halfway, rim, outward * 2.0 - 1.0))
                        * (0.86 + 0.26 * frac(hash(c + 0.5) * 31.7));
                    color = p ? petalColor(hash(c + 0.5)) : leaf;
                    // Petals that have lain a while are withering.
                    if (p && hash(c + 9.1) < 0.35 * wilt) {
                        color = lerp(color, withered(hash(c + 0.5)), 0.3 + 0.6 * hash(c + 4.4));
                    }
                }
            }
        }
    }
    return float4(color * (petal ? 0.8 + 0.2 * smoothstep(0.0, 0.3, margin) : 0.7 + 0.3 * smoothstep(0.0, 0.7, margin)), top >= 0.0 ? 1.0 : 0.0);
}

float3 litter(float2 at) {
    return litterAt(at, blossom, 1.0).rgb;
}

// A cherry blossom petal, as `leafAt` draws a leaf, its outline smoothed over `edge`: narrow at its base, broadest near
// its rounded tip, which is notched in the middle, and pinker toward the base. It browns from its edges in as it
// withers by `wither`.
float4 petalAt(float2 r, float seed, float flip, float alpha, float warm, float wither, float edge) {
    float t = (r.x + 0.9) / 1.8;
    float width = 0.84 * (0.9 + 0.2 * frac(seed * 5.3));
    float halfWidth = width * pow(saturate(t), 0.5) * sqrt(saturate(1.0 - pow(saturate(t), 5.0)));
    // Its tip, from one of the petals digitized from photos, notched, uneven, a little lopsided: how far it reaches
    // from the petal's base in each direction, as it was measured from the middle of its flower.
    float2 fromBase = r - float2(-0.9, 0.0);
    float tip = 1.8 * petalEdge(petalShape(seed), atan2(fromBase.y, fromBase.x) / 0.55) - length(fromBase);
    float inside = min(min(halfWidth - abs(r.y), tip), t * 0.5);
    float a = smoothstep(-edge, edge, inside) * alpha;
    int tone = petalTone(seed);
    float3 color = t < 0.5 ? lerp(PETAL_RINGS[tone * 3], PETAL_RINGS[tone * 3 + 1], saturate(t * 2.0))
                         : lerp(PETAL_RINGS[tone * 3 + 1], PETAL_RINGS[tone * 3 + 2], saturate(t * 2.0 - 1.0));
    color *= 0.94 + 0.08 * frac(seed * 31.7);
    color *= 0.9 + 0.1 * smoothstep(0.0, 0.12, inside);
    // Its fine veins show only where the petal is drawn big enough to hold them; small, they only blur it.
    float detail = (1.0 - smoothstep(0.012, 0.03, edge));
    float vein = 0.5 + 0.5 * cos(atan2(r.y, r.x + 0.9) * 26.0);
    color *= 1.0 - 0.035 * vein * smoothstep(0.1, 0.5, t) * detail;
    // A slightly darker line a pixel wide all round: the outline reads crisp however small the petal.
    color = lerp(color, color * 0.86, 1.0 - smoothstep(edge * 0.6, edge * 1.6, inside));
    float rim = 1.0 - smoothstep(0.0, 0.35, inside);
    color = lerp(color, withered(seed) * (0.85 + 0.15 * smoothstep(0.0, 0.2, inside)), saturate(wither * (0.6 + rim)) * 0.9);
    if (flip < 0.0) {
        color = lerp(color, float3(0.98, 0.9, 0.92), 0.25) * 0.94;
    }
    // Turned to the light for a moment as it tumbles, the thin petal glows pink with the daylight through it.
    float through = pow(saturate((-flip - 0.75) / 0.25), 2.0) * (1.0 - wither) * dot(light.rgb, float3(0.333, 0.333, 0.333));
    color = lerp(color, float3(1.0, 0.6, 0.76), through * 0.5) * (1.0 + 0.12 * through);
    color *= (0.86 + 0.14 * abs(flip)) * lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4);
    color = lerp(color, candle, warm * 0.45);
    return float4(color * a, a);
}

// Lays `top` over `under`, both premultiplied.
float4 over(float4 top, float4 under) {
    return top + under * (1.0 - top.a);
}

// A cherry blossom petal tumbling about its length, `r` running along it from base to tip and across it on the screen,
// `px` points of it to a pixel. It curves across like a spoon: turned edge on it shows as a bowed sliver, and turned
// further, the inside of the curve. `sense` is which way it is tumbling, and so which way the curve bows.
float4 curledPetalAt(float2 r, float seed, float turn, float flip, float sense, float alpha, float warm, float wither, float px) {
    const float curl = 0.35;
    float c = flip >= 0.0 ? max(flip, 0.2) : min(flip, -0.2);
    float s = sense * sqrt(saturate(1.0 - c * c));
    // The point `y` across the petal shows at y c - curl y² s: find the points that show here, nearest first.
    float A = curl * s;
    float disc = c * c - 4.0 * A * r.y;
    float root = sqrt(max(disc, 0.0));
    float2 ys = abs(A) > 1e-4 ? float2(c + root, c - root) / (2.0 * A) : float2(r.y / c, 1e3);
    float2 depth = ys * s + curl * ys * ys * c;
    ys = depth.y > depth.x ? ys.yx : ys;
    float4 color = float4(0.0, 0.0, 0.0, 0.0);
    [unroll]
    for (int i = 0; i < 2; i++) {
        float y = i == 0 ? ys.x : ys.y;
        // Which side of the petal shows there, and how squarely: across it, a pixel spans that much more of it.
        float facing = clamp(c - 2.0 * curl * y * s, -1.0, 1.0);
        float edge = px * (0.5 + 0.5 / max(abs(facing), 0.2));
        float hit = step(0.0, disc) * step(abs(y), 1.2);
        float4 piece = petalAt(float2(r.x, y), seed, facing, alpha, warm, wither, edge);
        // The side turned to the light is brighter, the other in shade, and the light moves over it as it tumbles;
        // lit from behind, the thin petal glows pink.
        float across = -2.0 * curl * y * c - s;
        float3 normal = normalize(float3(across * float2(-sin(turn), cos(turn)), c - 2.0 * curl * y * s));
        float lit = dot(normal.z >= 0.0 ? normal : -normal, normalize(float3(-0.35, 0.75, 0.55)));
        piece.rgb *= lerp(float3(0.88, 0.78, 0.86), float3(1.06, 1.04, 1.05), saturate(lit));
        piece.rgb = lerp(piece.rgb, float3(1.0, 0.62, 0.78) * piece.a, saturate(-lit) * 0.3);
        color = over(color, piece * hit);
    }
    return color;
}

// One side of a whole cherry blossom's cup, at `uv` across it, `px` of it to a pixel: a petal, or on its face the deep
// pink heart, pink stamens and orange anthers, on its back the calyx; lit by how the cup there turns to the light.
float4 blossomAt(float2 uv, float3 normal, float seed, float spin, float nz, float alpha, float warm, float wither, float px) {
    float2 l = float2(cos(spin) * uv.x + sin(spin) * uv.y, -sin(spin) * uv.x + cos(spin) * uv.y);
    float a = atan2(l.y, l.x);
    float k = round(a / 1.2566);
    float2 q = float2(cos(k * 1.2566) * l.x + sin(k * 1.2566) * l.y, -sin(k * 1.2566) * l.x + cos(k * 1.2566) * l.y);
    float front = normal.z >= 0.0 ? 1.0 : -1.0;
    float4 color = petalAt((q - float2(0.5, 0.0)) * float2(2.5, 2.0), seed, front * abs(nz), alpha, warm, wither, px * 2.25);
    float facing = dot(normal * front, normalize(float3(-0.35, 0.75, 0.55)));
    // Deep in the cup, round the heart, little light reaches; where light comes through from behind, it glows.
    color.rgb *= (0.74 + 0.36 * saturate(facing)) * (0.82 + 0.18 * smoothstep(0.1, 0.55, length(uv)));
    color.rgb = lerp(color.rgb, float3(1.0, 0.62, 0.78) * color.a, saturate(-facing) * 0.35);

    float d = length(l);
    float3 lit = (0.86 + 0.14 * abs(nz)) * lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4);
    if (front > 0.0) {
        float ray = cos(a * 16.0 + seed * 13.0);
        float stamens = smoothstep(0.75, 1.0, ray) * (1.0 - smoothstep(0.3, 0.38, d)) * smoothstep(0.06, 0.1, d) * 0.7 * alpha;
        color = over(float4(lerp(float3(0.93, 0.46, 0.62), float3(0.66, 0.42, 0.36), wither) * lit * stamens, stamens), color);
        float tip = 0.3 + 0.1 * frac(sin(floor(a * 16.0 / 6.2832 + 0.5) * 12.9898 + seed * 78.2) * 43758.5);
        float anthers = smoothstep(0.92, 1.0, ray) * (1.0 - smoothstep(0.02, 0.05, abs(d - tip))) * alpha;
        color = over(float4(lerp(float3(0.97, 0.62, 0.22), float3(0.66, 0.5, 0.32), wither) * lit * anthers, anthers), color);
    }
    float heart = (1.0 - smoothstep(-px, px, d - (front > 0.0 ? 0.1 : 0.14))) * alpha;
    float3 middle = front > 0.0 ? lerp(float3(0.78, 0.2, 0.42), float3(0.55, 0.3, 0.26), wither) : float3(0.5, 0.18, 0.2);
    return over(float4(lerp(middle * lit, candle, warm * 0.45) * heart, heart), color);
}

// A whole cherry blossom on its stalk, `p` running across it from -1 to 1, `px` of it to a pixel. Its five petals curve
// up into a cup, tilted so its face looks `face` toward us, below zero away, with the face's normal pointing
// `direction` on the screen; `spin` turns it about that normal. Through the gaps between the near petals the far side
// of the cup shows.
float4 flowerAt(float2 p, float seed, float spin, float face, float direction, float alpha, float warm, float wither, float px) {
    float nz = face >= 0.0 ? max(face, 0.12) : min(face, -0.12);
    float side = sqrt(saturate(1.0 - nz * nz));
    float2 along = float2(cos(direction), sin(direction));
    float2 across = float2(-along.y, along.x);
    float3 n = float3(along * side, nz);
    float3 e1 = float3(across, 0.0);
    float3 e2 = float3(-nz * along, side);
    float3 lit = (0.86 + 0.14 * abs(nz)) * lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4);

    // Where the line of sight here meets the cup, nearest first: its height above the face's plane is `cup` times
    // the square of how far out from the middle it is.
    const float cup = 0.42;
    float s = dot(p, along);
    float u = dot(p, across);
    float A = cup * side * side;
    float B = -(2.0 * cup * nz * s * side + nz);
    float C = cup * (u * u + nz * nz * s * s) - side * s;
    float disc = B * B - 4.0 * A * C;
    float root = sqrt(max(disc, 0.0));
    float2 ts = A > 1e-4 ? float2(-B + root, -B - root) / (2.0 * A) : float2(-C / B, 1e3);
    // Tilted away, a pixel spans more of the cup.
    float spread = 1.2 * px * (0.5 + 0.5 / abs(nz));
    float4 color = float4(0.0, 0.0, 0.0, 0.0);
    [unroll]
    for (int i = 0; i < 2; i++) {
        float2 uv = float2(u, -nz * s + side * (i == 0 ? ts.x : ts.y));
        float3 normal = normalize(-2.0 * cup * uv.x * e1 - 2.0 * cup * uv.y * e2 + n);
        float hit = step(0.0, disc) * step(dot(uv, uv), 1.0);
        color = over(color, blossomAt(uv, normal, seed, spin, nz, alpha, warm, wither, spread) * hit);
    }

    // The stalk runs back from the calyx, bending a little: behind the flower while its face is toward us.
    float2 end = -n.xy * 0.75 + across * 0.08;
    float2 bend = -n.xy * 0.4;
    float stalk = 1e3;
    float2 previous = float2(0.0, 0.0);
    [unroll]
    for (int j = 1; j <= 4; j++) {
        float t = float(j) / 4.0;
        float2 knot = 2.0 * t * (1.0 - t) * bend + t * t * end;
        float2 segment = knot - previous;
        float h = saturate(dot(p - previous, segment) / max(dot(segment, segment), 1e-6));
        stalk = min(stalk, length(p - previous - segment * h));
        previous = knot;
    }
    float stem = (1.0 - smoothstep(0.06 - 1.2 * px, 0.06 + 1.2 * px, stalk)) * alpha * smoothstep(0.02, 0.15, length(end));
    float4 stalkColor = float4(lerp(lerp(float3(0.66, 0.24, 0.28), float3(0.5, 0.34, 0.26), wither) * lit, candle, warm * 0.45) * stem, stem);
    return nz > 0.0 ? over(color, stalkColor) : over(stalkColor, color);
}

float leafNoise(float2 x) {
    float2 i = floor(x), f = frac(x);
    float2 u = f * f * (3.0 - 2.0 * f);
    return lerp(lerp(hash(i), hash(i + float2(1.0, 0.0)), u.x), lerp(hash(i + float2(0.0, 1.0)), hash(i + float2(1.0, 1.0)), u.x), u.y);
}

// One side of a leaf at `q` in its own coordinates, tip toward +x, its outline smoothed over `edge`: the blade of a leaf
// cut from a photo, its colour from the photo's, mottled, darker at the edge and along its veins; `facing` below zero
// shows its paler back.
float4 bladeAt(float2 q, float seed, int kind, float facing, float alpha, float edge, float pixel) {
    float4 frame = LEAF_FRAME[kind];
    float2 d = q - float2(frame.x, 0.0);
    float dist = length(d);
    float stalk = 0.03 - max(abs(q.y), max(frame.y - 0.3 - q.x, q.x - frame.x));
    // Past the blade's furthest reach only the stalk can show there: its outline isn't looked up.
    [branch] if (dist > LEAF_EXTENT[kind].x + edge && stalk < -edge) return float4(0.0, 0.0, 0.0, 0.0);
    float reach = leafReach(kind, atan2(d.y, d.x));
    float inside = reach - dist;
    float shape = max(inside, stalk);
    float a = smoothstep(-edge, edge, shape) * alpha;
    [branch] if (a <= 0.0) return float4(0.0, 0.0, 0.0, 0.0);

    float t = saturate(dist / max(reach, 1e-3));
    float3 middle = LEAF_RINGS[kind * 3], halfway = LEAF_RINGS[kind * 3 + 1], rim = LEAF_RINGS[kind * 3 + 2];
    float3 color = t < 0.5 ? lerp(middle, halfway, t * 2.0) : lerp(halfway, rim, t * 2.0 - 1.0);
    color *= 0.86 + 0.26 * frac(seed * 31.7);
    // Mottling and freckles show only where the leaf is drawn big enough to hold them; at the size it shows on the
    // desktop, a pixel or two across a freckle, they only blur it, and aren't worked out at all.
    float detail = (1.0 - smoothstep(0.012, 0.03, pixel));
    [branch] if (detail > 0.0) {
        color *= 1.0 + detail * (0.2 * leafNoise(q * 7.0 + seed * 41.0) - 0.1);
        float2 cell = floor(q * 16.0 + seed * 9.0);
        float freckle = step(0.93, hash(cell + 3.1)) * (1.0 - smoothstep(0.12, 0.32, length(frac(q * 16.0 + seed * 9.0) - 0.5)));
        color = lerp(color, color * 0.55, freckle * 0.6 * detail);
    }
    color = lerp(color, color * 0.6, (1.0 - smoothstep(0.0, 0.05, inside)) * 0.45);
    // A darker line a pixel wide all round: the outline reads crisp however small the leaf.
    color = lerp(color, color * 0.84, 1.0 - smoothstep(pixel * 0.6, pixel * 1.6, inside));

    // The veins: the midrib, then those spreading from the base to a palmate leaf's lobes, or branching off a
    // pinnate leaf's midrib toward its edge. Never thinner than a pixel, or they only smudge.
    float width = max(0.012 + 0.012 * (1.0 - t), pixel * 0.8);
    float vein = (1.0 - smoothstep(width * 0.5, width, abs(q.y))) * step(frame.y, q.x) * step(q.x, frame.x + LEAF_EXTENT[kind].y * 0.92);
    [branch] if (frame.z > 0.5) {
        float phase = (d.x - abs(d.y) * 0.85) * 7.0;
        float lateral = 1.0 - smoothstep(0.0, 0.07, abs(frac(phase + 0.5) - 0.5));
        vein = max(vein, lateral * 0.7 * smoothstep(0.02, 0.05, abs(q.y)) * smoothstep(0.0, 0.08, inside));
    } else {
        [loop]
        for (int k = 0; k < 6; k++) {
            float2 dir = LEAF_VEINS[kind * 6 + k];
            if (dir.x == 0.0 && dir.y == 0.0) break;
            float along = dot(d, dir);
            float off = abs(d.x * dir.y - d.y * dir.x);
            float w = max(0.008 + 0.012 * (1.0 - saturate(along / 0.8)), pixel * 0.9);
            vein = max(vein, (1.0 - smoothstep(w * 0.5, w, off)) * step(0.0, along) * smoothstep(0.0, 0.1, inside));
        }
    }
    float3 veined = facing >= 0.0 ? color * 0.72 : color * 1.12;
    color = lerp(color, veined, vein * 0.6);
    // A touch more colour than the photos have, so the leaf holds its own against the wallpaper.
    float grey = dot(color, float3(0.3, 0.59, 0.11));
    color = lerp(float3(grey, grey, grey), color, 1.15);
    // The back is paler and duller.
    if (facing < 0.0) color = lerp(color, float3(0.8, 0.72, 0.56) * dot(color, float3(0.33, 0.33, 0.33)) * 1.6, 0.35);
    return float4(color * a, a);
}

/// A leaf tumbling about its length, curved across like a dry leaf: turned edge on it shows as a bowed sliver, turned
/// further, the inside of the curve, lit where it turns to the light. `px` of it is a pixel.
float4 curledLeafAt(float2 r, float seed, float turn, float flip, float sense, float alpha, float warm, float px) {
    const float curl = 0.22;
    int kind = leafKind(seed);
    float c = flip >= 0.0 ? max(flip, 0.2) : min(flip, -0.2);
    float s = sense * sqrt(saturate(1.0 - c * c));
    float A = curl * s;
    float disc = c * c - 4.0 * A * r.y;
    float root = sqrt(max(disc, 0.0));
    float2 ys = abs(A) > 1e-4 ? float2(c + root, c - root) / (2.0 * A) : float2(r.y / c, 1e3);
    float2 depth = ys * s + curl * ys * ys * c;
    ys = depth.y > depth.x ? ys.yx : ys;
    float4 color = float4(0.0, 0.0, 0.0, 0.0);
    [unroll]
    for (int i = 0; i < 2; i++) {
        float y = i == 0 ? ys.x : ys.y;
        float hit = step(0.0, disc) * step(abs(y), 1.2);
        // The far side of the curve shows only through what the near side leaves uncovered.
        if (hit <= 0.0 || color.a >= 0.999) continue;
        float facing = clamp(c - 2.0 * curl * y * s, -1.0, 1.0);
        float edge = px * (0.6 + 0.6 / max(abs(facing), 0.2));
        float4 piece = bladeAt(float2(r.x, y), seed, kind, facing, alpha, edge, px);
        if (piece.a <= 0.0) continue;
        float across = -2.0 * curl * y * c - s;
        float3 normal = normalize(float3(across * float2(-sin(turn), cos(turn)), c - 2.0 * curl * y * s));
        float lit = dot(normal.z >= 0.0 ? normal : -normal, normalize(float3(-0.35, 0.75, 0.55)));
        piece.rgb *= lerp(0.72, 1.08, saturate(lit));
        // Lit from behind, the thin blade glows in its own colour.
        piece.rgb = lerp(piece.rgb, piece.rgb * 1.35, saturate(-lit) * 0.3);
        piece.rgb *= lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4);
        piece.rgb = lerp(piece.rgb, candle * piece.a, warm * 0.45);
        color = over(color, piece);
    }
    return color;
}

// A leaf at one moment: its colour, premultiplied. A cherry blossom petal or flower, `petal`, `px` of the leaf to a
// pixel, browns as it withers by `wither`; a flower's face points `direction` on the screen, and a petal curves the way
// it tumbles, `sense`.
float4 leafAt(float2 p, float seed, float turn, float flip, float alpha, float warm, float wither, float direction, float sense, float px,
              float petal) {
    [branch] if (petal > 0.5 && frac(seed * 23.3) < 0.035) {
        return flowerAt(p * 2.0, seed, turn, flip, direction, alpha, warm, wither, px * 2.0);
    }
    float2 r = float2(cos(turn) * p.x + sin(turn) * p.y, -sin(turn) * p.x + cos(turn) * p.y) * 2.0;
    // A pixel in `r`, as the Mac and Linux take it from fwidth, which can't be had in the loop drawing the exposure.
    float pixel = max(2.0 * px * (abs(cos(turn)) + abs(sin(turn))), 1e-4);
    [branch] if (petal > 0.5) {
        return curledPetalAt(r, seed, turn, flip, sense, alpha, warm, wither, pixel);
    }
    return curledLeafAt(r, seed, turn, flip, sense, alpha, warm, pixel);
}

float flicker(float seed) {
    return 0.86 + 0.08 * sin(time * 11.0 + seed * 2.1) + 0.06 * sin(time * 29.0 + 1.3 + seed * 4.3);
}

// The New Year's garland's light on the snow round the tree's foot.
float3 garlandGlow(float2 at) {
    float3 sum = float3(0.0, 0.0, 0.0);
    for (int k = 0; k < 3; k++) {
        float4 bulb = garland[k];
        if (bulb.w <= 0.0) continue;
        float2 d = at - bulb.xy;
        sum += garlandColors[k].rgb * (bulb.w * exp(-dot(d, d) / (bulb.z * bulb.z)));
    }
    return sum;
}

// How much candlelight reaches a point: the cursor's, and the pumpkins' in the snow.
float candlelight(float2 at) {
    float2 d = at - lantern.xy;
    float glow = lantern.w * flicker(0.0) * exp(-dot(d, d) / (lantern.z * lantern.z));
    for (int k = 0; k < 3; k++) {
        float4 pumpkin = pumpkins[k];
        if (pumpkin.w <= 0.0) continue;
        float2 e = at - pumpkin.xy;
        glow += pumpkin.w * flicker(float(k + 1)) * exp(-dot(e, e) / (pumpkin.z * pumpkin.z));
    }
    return min(glow, 1.0);
}

struct SpriteIn {
    float2 position : POSITION;
    float2 velocity : VELOCITY;
    // Size, alpha, softness and tint amount in one input: vs_4_0 takes at most 16, SV_VertexID among them.
    float4 body : BODY;
    float3 tintColor : TINTCOLOR;
    float lump : LUMP;
    float4 ghost : GHOST;
    float4 pose : POSE;
    float2 mood : MOOD;
    float3 leaf : LEAF;
    float2 spin : SPIN;
    float2 rain : RAIN;
    float4 drop : DROP;
    // One for a cherry blossom petal; then, in the wallpaper's picture, how near it is there, below zero for anything
    // else, and how much of the picture's light it takes.
    float3 petal : PETAL;
    uint vid : SV_VertexID;
};

struct SpriteOut {
    float4 position : SV_Position;
    float2 coord : TEXCOORD0;
    float alpha : ALPHA;
    float soft : SOFT;
    float4 tint : TINT;
    float2 streak : STREAK;
    float radius : RADIUS;
    float lump : LUMP;
    float spin : SPIN;
    float warm : WARM;
    // A ghost's seed, the drift's surface in its own sizes from its middle, how far its eyes are open and how far it
    // has taken shape; its paws as the sprite has them; its dab and anger, then its size in points.
    nointerpolation float4 ghost : GHOST;
    nointerpolation float4 pose : POSE;
    nointerpolation float4 mood : MOOD;
    // A leaf's seed, which way it points and how much of its face shows, then how many moments of the exposure it is
    // drawn at; how much wider the sprite is than the leaf, and how far the leaf turns and tumbles over the exposure;
    // one for a cherry blossom petal or flower.
    nointerpolation float4 leaf : LEAF;
    nointerpolation float4 smear : SMEAR;
    nointerpolation float petal : PETAL;
    // Rain: a raindrop's streak or a droplet it throws up (one), a drop running down the glass or a bead (two), one
    // hanging under an edge (three), spray on the glass (four) or a piece of a running drop's film (five); how far
    // along a hanging one is; the sprite's size and its quad's, in pixels.
    nointerpolation float4 rain : RAIN;
    // A drop on the glass: its outline's seed, how it has turned as it ran, how far it bulges forward, held back, and
    // how far it is squashed or stretched.
    nointerpolation float4 drop : DROPSHAPE;
    // The picture's light on a flake falling in it.
    float3 sceneLight : SCENELIGHT;
};

// A drop hanging under an edge, in radii of the drop, from where it clings. Up to one along, it fills: a small one is
// a flat cap under the edge, and the more water it holds the further it sags, its sides straightening, its foot
// round. Where it meets the edge it flares out into it, as water wetting the edge does. From one to two it lets go,
// stretching down for an instant before it falls. Its width and height radii, and how far below the edge its middle is.
float3 hangingShape(float along) {
    float fill = saturate(along), pull = saturate(along - 1.0);
    float2 axes = float2(lerp(1.2, 0.9, fill) * (1.0 - 0.15 * pull), lerp(0.6, 1.25, fill) * (1.0 + 0.5 * pull));
    return float3(axes, -axes.y * lerp(0.15, 0.8, fill) - 0.3 * pull);
}

// How far it flares out into the edge.
float hangingFlare(float along) {
    return lerp(0.8, 0.6, saturate(along));
}

// How far above and below where it clings it reaches.
float2 hangingReach(float along) {
    float3 shape = hangingShape(along);
    return float2(0.05, shape.z - shape.y);
}

// A raindrop in the air shows as the whole streak it draws over a 1/35 s exposure, the sprite at its head; a drop on
// the glass draws out a tail behind it as it runs, and smears back along its path over a 1/40 s exposure, as a leaf
// does, so a fast one glides instead of hopping; one hanging under an edge clings at its position.
SpriteOut rainVertex(SpriteIn s, float2 corner) {
    [branch] if (s.rain.x > 4.5) {
        // A piece of the film a running drop leaves behind: `velocity` from one end to the other, `size` wide.
        float thick = max(s.body.x * scale, 1.0);
        float2 piece = s.velocity * scale;
        float span = length(piece) + thick + 2.0;
        SpriteOut f = (SpriteOut)0;
        float2 at = (s.position + shake.xy) / viewSize * 2.0 - 1.0;
        f.position = float4(at + (corner - 0.5) * span * 2.0 / (viewSize * scale), 0.0, 1.0);
        f.coord = float2(corner.x, 1.0 - corner.y);
        f.streak = piece / span;
        f.radius = thick / span * 0.5;
        f.alpha = s.body.y;
        f.rain = float4(s.rain.x, 0.0, thick, span);
        return f;
    }
    float pixels = max(s.body.x * scale, 1.5);
    bool glass = s.rain.x > 1.5;
    float speed = length(s.velocity);
    float tail = min(speed * 0.08, s.body.x * 0.9);
    float smear = speed * 0.024;
    float2 travel = s.velocity * 0.028;
    if (glass) {
        travel = speed > 0.0 ? -s.velocity / speed * (tail + smear) : float2(0.0, 0.0);
    }
    float2 streak = travel * scale;
    // A running drop or a bead reaches past its outline into the field the glass is drawn from.
    float reach = s.rain.x > 1.5 && s.rain.x < 2.5 ? 2.2 : glass ? 1.4 : 1.0;
    float extent = max(pixels * reach + length(streak) + (glass ? 2.0 : 0.0), 2.0);
    float2 middle = s.position - (glass ? -travel : travel) * 0.5;
    if (s.rain.x > 2.5 && s.rain.x < 3.5) {
        float2 reach = hangingReach(s.rain.y) * pixels * 0.5;
        float3 shape = hangingShape(s.rain.y);
        extent = max(reach.x - reach.y, 2.0 * (shape.x + 1.5 * hangingFlare(s.rain.y)) * pixels * 0.5) + 4.0;
        middle = s.position + float2(0.0, (reach.x + reach.y) * 0.5) / scale;
        streak = float2(0.0, 0.0);
    }
    float2 offset = (corner - 0.5) * extent;
    // A raindrop in the air is a thin line: its quad lies along it rather than squaring it.
    [branch] if (s.rain.x < 1.5 && length(streak) > 0.0) {
        float2 axis = normalize(streak);
        float wide = pixels * 1.2 + 2.0;
        offset = (corner.x - 0.5) * (length(streak) + wide) * axis + (corner.y - 0.5) * wide * float2(-axis.y, axis.x);
    }
    SpriteOut o = (SpriteOut)0;
    float2 center = (middle + shake.xy) / viewSize * 2.0 - 1.0;
    o.position = float4(center + offset * 2.0 / (viewSize * scale), 0.0, 1.0);
    o.coord = float2(0.5 + offset.x / extent, 0.5 - offset.y / extent);
    o.streak = streak / extent;
    o.radius = pixels / extent * 0.5;
    o.alpha = s.body.y * min(pixels / 1.5, 1.0);
    o.soft = s.body.z;
    // For a running drop, in place of how far along a hanging one is: the share of it from its head back that is its
    // smear.
    float blur = s.rain.x < 2.5 && tail + smear > 0.0 ? smear / (tail + smear) : s.rain.y;
    o.rain = float4(s.rain.x, glass ? blur : s.rain.y, pixels, extent);
    o.drop = s.drop;
    return o;
}

// The lens shading of a drop: dark toward its rim, a bright crescent along its foot, a glint near its top.
float4 lensColor(float darkA, float lightA, float inside, float alpha) {
    float3 dark = float3(0.03, 0.04, 0.06);
    float3 bright = float3(0.93, 0.96, 1.0) * light.rgb;
    float a = (darkA + lightA - darkA * lightA) * inside * alpha;
    return float4((dark * darkA * (1.0 - lightA) + bright * lightA) * inside * alpha, a);
}

// A drop in the air works as a ball lens: what is above it, the lit window it hangs from, shows upside down in its
// lower part, and what is below, darker, in its upper part; the light catches its outline only where it curves away
// underneath, and glints near its top.
float4 hangingAt(SpriteOut i, float2 p) {
    float radius = i.radius;
    float along = i.rain.y;
    float3 shape = hangingShape(along);
    float2 reach = hangingReach(along);
    float2 q = p / radius + float2(0.0, (reach.x + reach.y) * 0.5);
    float2 e = (q - float2(0.0, shape.z)) / shape.xy;
    float squareness = lerp(2.0, 2.6, saturate(along));
    float head = (pow(pow(abs(e.x), squareness) + pow(abs(e.y), squareness), 1.0 / squareness) - 1.0) * min(shape.x, shape.y);
    // The edge itself, everything above where it clings: the drop runs into it in a smooth hollow curve, and nothing
    // of it shows above.
    float k = hangingFlare(along);
    float above = 0.05 - q.y;
    float h = saturate(0.5 + 0.5 * (above - head) / k);
    float flared = lerp(above, head, h) - k * h * (1.0 - h);
    float body = max(flared, q.y - 0.05) + 1.0;
    // Smoothed over a pixel, worked out from the drop's size: no gradients in a branch.
    float aa = 1.2 / max(radius * i.rain.w, 0.5);
    float inside = 1.0 - smoothstep(1.0 - aa, 1.0, body);
    if (inside < 0.002) return float4(0.0, 0.0, 0.0, 0.0);
    float rim = smoothstep(0.45, 1.0, body);
    float tiny = 1.0 - smoothstep(3.0, 9.0, i.rain.z);
    float darkA = 0.07 + 0.38 * rim * (0.55 + 0.45 * saturate(-e.y)) + 0.22 * tiny;
    float crescent = (1.0 - smoothstep(0.55, 0.92, length(e))) * (1.0 - smoothstep(-0.7, -0.05, e.y)) * (1.0 - smoothstep(0.2, 0.75, abs(e.x))) * 0.5;
    float2 g = e - float2(-0.3, 0.38);
    float glint = exp(-dot(g, g) / 0.035) * 0.95;
    float sheen = smoothstep(0.7, 0.97, body) * 0.22 * lerp(0.3, 1.0, (1.0 - smoothstep(-0.6, 0.2, e.y)));
    return lensColor(darkA, saturate(crescent + glint + sheen), inside, i.alpha);
}

// How far a drop's outline reaches, at the angle whose cosine and sine from the way it runs are `c` and `s`: never
// quite round, its edge held to the glass in places, bulging forward while it is held back, and squashed or stretched
// for a moment after a jolt.
float outline(SpriteOut i, float c, float s) {
    if (i.drop.x == 0.0) return 1.0;
    float a = atan2(s, c);
    float seed = i.drop.x * 6.2832;
    float wobble = 0.07 * cos(2.0 * a + seed * 3.0 + i.drop.y) + 0.045 * cos(3.0 * a + seed * 7.0 - i.drop.y * 1.3);
    return 1.0 + wobble + i.drop.z * max(c, 0.0) * max(c, 0.0) + i.drop.w * cos(2.0 * a);
}

float smoothUnion(float a, float b, float k) {
    float h = saturate(0.5 + 0.5 * (b - a) / k);
    return lerp(b, a, h) - k * h * (1.0 - h);
}

// How far out a drop on the glass `p` is, from its middle at zero to its outline at one: its head, round but for its
// outline's quirks, and the tail it draws out behind it as it runs, `run` long along `axis`.
float dropDistance(SpriteOut i, float2 p, float2 head, float2 axis, float run) {
    float along = run > 0.001 ? clamp(dot(p - head, axis) / run, 0.0, 1.0) : 0.0;
    float width = i.radius * lerp(1.0, 0.3, along);
    float2 r = (p - head) / max(i.radius, 0.001);
    float reach = length(r);
    float c = reach > 0.0 ? dot(r, -axis) / reach : 1.0;
    float s = reach > 0.0 ? (r.x * axis.y - r.y * axis.x) / reach : 0.0;
    float body = reach / outline(i, c, s);
    return along > 0.0 ? smoothUnion(body, length(p - head - axis * along * run) / max(width, 0.001), 0.2) : body;
}

// A drop on the glass works as a little lens: darker toward its rim, most of all along its foot, where it bends the
// light from above into a bright crescent, and a glint near its top. Its head leads, at `head`; the tail it draws out
// behind it as it runs, `run` long along `axis`, narrows away.
float4 glassDropAt(SpriteOut i, float2 p, float2 head, float2 axis, float run) {
    float along = run > 0.001 ? clamp(dot(p - head, axis) / run, 0.0, 1.0) : 0.0;
    float width = i.radius * lerp(1.0, 0.3, along);
    float d = dropDistance(i, p, head, axis, run);
    float aa = 1.2 / max(width * i.rain.w, 0.5);
    float inside = 1.0 - smoothstep(1.0 - aa, 1.0, d);
    if (inside < 0.002) return float4(0.0, 0.0, 0.0, 0.0);
    float2 q = (p - head) / max(i.radius, 0.001);
    float rim = smoothstep(0.45, 1.0, d);
    // A bead only a few pixels across shows mostly as its dark rim and its glint; drawn as faint as a big drop, a
    // trail of them would vanish.
    float tiny = 1.0 - smoothstep(3.0, 9.0, i.rain.z);
    // Spray is finer still: its glint shows on a dark window, its rim hardly on a light one.
    float rimmed = i.rain.x > 3.5 ? 0.4 : 1.0;
    float darkA = (0.07 + 0.38 * rim * (0.55 + 0.45 * saturate(-q.y)) + 0.22 * tiny) * (1.0 - along * 0.5) * rimmed;
    float crescent = (1.0 - smoothstep(0.55, 0.92, d)) * (1.0 - smoothstep(-0.7, -0.05, q.y)) * (1.0 - smoothstep(0.2, 0.75, abs(q.x))) * 0.5;
    float2 g = q - float2(-0.3, 0.38);
    float glint = exp(-dot(g, g) / 0.035) * 0.95;
    return lensColor(darkA, saturate(crescent * (1.0 - along) + glint), inside, i.alpha);
}

// The film of water a running drop leaves on the glass: all but clear, but for its edges, where it bends the light,
// and a sheen along the side the light comes from. A piece ends square, so where one meets the next nothing doubles.
float4 filmAt(SpriteOut i, float2 p) {
    float2 half_ = i.streak * 0.5;
    float reach = length(half_);
    float2 axis = reach > 0.0 ? half_ / reach : float2(0.0, -1.0);
    if (abs(dot(p, axis)) > reach) return float4(0.0, 0.0, 0.0, 0.0);
    float side = dot(p, float2(-axis.y, axis.x)) / max(i.radius, 0.001);
    float d = abs(side);
    float aa = 1.2 / max(i.rain.z * 0.5, 0.5);
    float inside = 1.0 - smoothstep(1.0 - aa, 1.0, d);
    if (inside < 0.002) return float4(0.0, 0.0, 0.0, 0.0);
    float darkA = 0.04 + 0.16 * smoothstep(0.5, 1.0, d);
    float sheen = 0.22 * exp(-(side + 0.6) * (side + 0.6) / 0.05);
    return lensColor(darkA, saturate(0.06 * (1.0 - d * d) + sheen), inside, i.alpha);
}

float4 rainAt(SpriteOut i, float2 p) {
    [branch] if (i.rain.x > 4.5) {
        return filmAt(i, p);
    }
    [branch] if (i.rain.x > 2.5 && i.rain.x < 3.5) {
        return hangingAt(i, p);
    }
    float2 half_ = i.streak * 0.5;
    float span = dot(half_, half_);
    [branch] if (i.rain.x < 1.5) {
        // Water in the air shows what is brightest around it: a bright thread against a dark backdrop, a darker one
        // against a light one. Not knowing which is behind it, a raindrop is drawn as both, a bright core in a grey
        // sheath, faint and brightest at its head. Its sheath reaches a little past the square the Mac draws it in,
        // which cuts it off there.
        if (max(abs(p.x), abs(p.y)) > 0.5) return float4(0.0, 0.0, 0.0, 0.0);
        float t = span > 0.0 ? clamp(dot(p, half_) / span, -1.0, 1.0) : 0.0;
        float r = length(p - half_ * t) / max(i.radius, 0.001);
        float head = span > 0.0 ? 0.25 + 0.75 * pow(t * 0.5 + 0.5, 2.0) : 1.0;
        float strength = i.alpha * head;
        float sheath = (1.0 - smoothstep(lerp(0.5, 0.0, i.soft), 1.15, r)) * strength;
        float core = (1.0 - smoothstep(0.0, 0.7, r)) * strength;
        float a = sheath + core - sheath * core;
        if (a < 0.002) return float4(0.0, 0.0, 0.0, 0.0);
        return float4(float3(0.22, 0.26, 0.32) * sheath * (1.0 - core) + float3(0.86, 0.9, 0.97) * light.rgb * core, a);
    }
    // A running drop or a bead is drawn with the glass, from the field.
    [branch] if (i.rain.x < 2.5) {
        return float4(0.0, 0.0, 0.0, 0.0);
    }
    // The drop at every moment of the exposure, from where it is back to where it was, each with its tail, close
    // enough together that its glint draws a line rather than a row of dots.
    float2 axis = span > 0.0 ? half_ / sqrt(span) : float2(0.0, 1.0);
    float total = 2.0 * sqrt(span);
    float smear = total * i.rain.y;
    int moments = clamp(int(ceil(smear * i.rain.w / 0.75)), 1, 16);
    float4 sum = float4(0.0, 0.0, 0.0, 0.0);
    [loop]
    for (int k = 0; k < moments; k++) {
        float back = moments > 1 ? float(k) / float(moments - 1) : 0.0;
        sum += glassDropAt(i, p, -half_ + axis * smear * back, axis, total - smear);
    }
    return sum / float(moments);
}

// A leaf's sprite, this corner of it. About a 1/40 s exposure: at 30 frames a second a falling leaf smears most of the
// way to where the next frame shows it, so it glides instead of hopping. The sprite sits midway along the smear.
SpriteOut leafVertex(SpriteIn s, float2 corner) {
    float exposure = 0.024;
    float pixels = max(s.body.x * scale, 2.0);
    float2 travel = s.velocity * exposure;
    float extent = pixels + length(travel) * scale;
    float2 middle = (s.position - travel * 0.5 + shake.xy) / viewSize * 2.0 - 1.0;
    SpriteOut o = (SpriteOut)0;
    o.position = float4(middle + (corner - 0.5) * extent * 2.0 / (viewSize * scale), 0.0, 1.0);
    o.coord = float2(corner.x, 1.0 - corner.y);
    o.streak = travel / max(s.body.x, 0.001);
    float turnSmear = s.spin.x * exposure;
    float flipSmear = s.spin.y * exposure;
    // Enough moments along the smear that no copy of the leaf stands apart from the next.
    float motion = length(travel) * scale + (abs(turnSmear) + abs(flipSmear)) * pixels * 0.5;
    o.leaf = float4(s.leaf, clamp(ceil(motion / 1.2), 1.0, 8.0));
    // The last is a pixel, in the leaf's own size.
    o.smear = float4(extent / pixels, turnSmear, flipSmear, 1.0 / pixels);
    o.alpha = s.body.y;
    o.warm = candlelight(s.position);
    o.tint = float4(0.0, 0.0, 0.0, s.body.w);
    o.pose = s.pose;
    o.petal = s.petal.x;
    return o;
}

// A sprite left out of a pass: every corner on one point, outside the screen, so no pixel of it is drawn.
SpriteOut culled() {
    SpriteOut o = (SpriteOut)0;
    o.position = float4(2.0, 2.0, 0.0, 1.0);
    return o;
}

// The wallpaper's air for the flakes falling in its picture: its light, and how near what stands there is, by the
// screen's points from its top left.
Texture2D<float4> airTexture : register(t9);
SamplerState airSampler : register(s2);

SpriteOut spriteVertex(SpriteIn s) {
    float2 corner = float2(float(s.vid & 1), float(s.vid >> 1));
    [branch] if (s.leaf.x != 0.0) {
        return leafVertex(s, corner);
    }
    [branch] if (s.rain.x > 0.0) {
        // A running drop or a bead is drawn with the glass, from the field.
        [branch] if (s.rain.x > 1.5 && s.rain.x < 2.5) {
            return culled();
        }
        return rainVertex(s, corner);
    }
    float pixels = s.body.x * scale;
    // About a 1/55 s exposure, capped so even the fastest grain stays a short smear and never reads as rain.
    float2 travel = s.velocity * 0.018;
    float smear = min(length(travel), s.body.x * (s.lump > 0.0 ? 1.2 : 2.2));
    float2 streak = smear > 0.25 ? normalize(travel) * smear * scale : float2(0.0, 0.0);
    // A lump's ragged edge reaches past its nominal size.
    float reach = s.lump > 0.0 ? 1.3 : 1.0;
    float extent = max(pixels * reach + length(streak), 2.0);
    SpriteOut o;
    float2 center = (s.position + shake.xy) / viewSize * 2.0 - 1.0;
    o.position = float4(center + (corner - 0.5) * extent * 2.0 / (viewSize * scale), 0.0, 1.0);
    o.coord = float2(corner.x, 1.0 - corner.y);
    o.streak = streak / extent;
    o.radius = pixels / extent * 0.5;
    // A streak spreads the same flake over more pixels, so each is fainter.
    o.alpha = s.body.y * min(pixels / 2.0, 1.0) * pixels / max(pixels + length(streak) * 0.6, 0.001);
    o.soft = s.body.z;
    o.tint = float4(s.tintColor, s.body.w);
    o.lump = s.lump;
    o.spin = s.lump > 0.0 ? time * (s.lump - 0.5) * 9.0 + s.lump * 40.0 : 0.0;
    o.warm = candlelight(s.position);
    o.ghost = s.ghost;
    o.pose = s.pose;
    o.mood = float4(s.mood, s.body.x, 0.0);
    o.leaf = float4(0.0, 0.0, 0.0, 0.0);
    o.smear = float4(0.0, 0.0, 0.0, 0.0);
    o.rain = float4(0.0, 0.0, 0.0, 0.0);
    o.petal = 0.0;
    o.sceneLight = float3(1.0, 1.0, 1.0);
    if (s.ghost.x > 0.0) {
        o.spin = time + s.ghost.x * 40.0;
        o.ghost.y = (s.ghost.y - s.position.y) / max(s.body.x, 0.001);
    }
    // A flake in the wallpaper's picture takes the picture's light where it falls, and fades out behind whatever stands
    // nearer there than it is.
    [branch] if (s.petal.y >= 0.0) {
        float4 here = airTexture.SampleLevel(airSampler, float2(s.position.x / viewSize.x, 1.0 - s.position.y / viewSize.y), 0.0);
        o.alpha *= smoothstep(-0.02, 0.02, s.petal.y - here.a);
        o.sceneLight = lerp(float3(1.0, 1.0, 1.0), here.rgb, s.petal.z);
    }
    return o;
}

// How far inside a ghost a point is, in its own sizes. Snow from the drift heaps up and takes the ghost's shape: a sheet
// over a tall round head that flares into swaying folds and runs into the drift through a skirt of snow. Gives back the
// point moved with its swaying body, how far the sheet reaches out at that height and how much a paw covers its face.
float ghostShape(float2 p, float t, float4 ghost, float4 pose, float2 mood, out float2 q, out float side, out float cover) {
    float ground = ghost.y;
    float paws = pose.x, hold = pose.y, armAngle = pose.z, wave = pose.w;
    float dab = mood.x, anger = mood.y;
    float heap = 0.3 * smoothstep(0.0, 0.5, ghost.w);
    float shaped = smoothstep(0.4, 1.0, ghost.w);
    // A wave passing through its middle bobs it up and down; a dab ducks it a little.
    q = float2(p.x - sin(t * 1.2 + p.y * 3.5) * 0.02 * (0.22 - p.y) * shaped, p.y - wave * 0.025 * sin(t * 6.0));
    q += dab * float2(0.015, 0.02);
    // A cross one shakes with rage, and throws its whole body into a throw: back as it winds up, forward as it lets go.
    q.x += anger * shaped * 0.01 * sin(t * 57.0);
    float lean = anger * hold * clamp((armAngle - 0.5) / 1.25, -0.6, 1.0);
    q.x += lean * 0.14 * max(q.y - ground, 0.0);
    side = 0.17 + pow(max(0.22 - q.y, 0.0), 1.3) * 0.35;
    float sheet = q.y > 0.22 ? 0.17 - length(q - float2(0.0, 0.22)) : side - abs(q.x);
    float skirt = ground + 0.07 * (1.0 - smoothstep(0.0, 0.45, abs(p.x))) - p.y;
    float meld = max(0.05 - abs(sheet - skirt), 0.0) / 0.05;
    float formed = max(sheet, skirt) + meld * meld * 0.05 * 0.25;
    // Paws hang tucked into its sides until it throws them up to say boo, holds one out for a sign or a throw,
    // spreads both for a wave that runs in at one paw, through its shoulders and out at the other, or dabs:
    // one paw flung up and out, the other bent across its face.
    cover = 0.0;
    for (int h = 0; h < 2; h++) {
        float hand = float(h) * 2.0 - 1.0;
        float up = max(max(paws, wave), dab);
        float angle = lerp(-1.35, 0.6 + 0.12 * sin(t * 9.0 + hand), paws);
        if (h == 1) {
            angle = lerp(angle, armAngle, hold);
            up = max(up, hold);
        }
        float2 joint = float2(hand * 0.17, 0.1);
        for (int k = 1; k <= 3; k++) {
            float2 straight = float2(hand * 0.17, 0.1) + float2(hand * cos(angle), sin(angle)) * (0.057 * float(k));
            float x = hand * (0.17 + 0.07 * float(k));
            float2 next = lerp(straight, float2(x, 0.12 + 0.045 * sin(t * 6.0 - x * 12.0)), wave);
            float2 bent = k == 1 ? float2(-0.1, 0.17) : (k == 2 ? float2(-0.02, 0.24) : float2(0.07, 0.3));
            float2 dabbed = h == 1 ? float2(0.17, 0.1) + float2(cos(0.75), sin(0.75)) * (0.06 * float(k)) : bent;
            next = lerp(next, dabbed, dab);
            float2 bone = next - joint;
            float along = saturate(dot(q - joint, bone) / max(dot(bone, bone), 1e-5));
            float radius = 0.045 * (0.4 + 0.6 * up) * (1.0 - 0.08 * float(k - 1) - 0.08 * along);
            float paw = radius - length(q - joint - bone * along);
            if (h == 0) {
                cover = max(cover, smoothstep(-0.005, 0.005, paw) * dab);
            }
            float join = max(0.03 - abs(formed - paw), 0.0) / 0.03;
            formed = max(formed, paw) + join * join * 0.03 * 0.25;
            joint = next;
        }
    }
    return lerp(ground + heap * (1.0 - smoothstep(0.0, 0.34, abs(p.x))) - p.y, formed, shaped);
}

// A ghost's colour where `ghostShape` put this pixel `inside` it, `slope` being how that changes across the screen.
float4 ghostColor(SpriteOut i, float2 p, float2 q, float side, float cover, float inside, float2 slope) {
    float t = i.spin;
    float ground = i.ghost.y;
    float shaped = smoothstep(0.4, 1.0, i.ghost.w);
    float anger = i.mood.y;
    // Its middle reaches down into the drift, hiding the drift's bright edge where the two meet, and fades out
    // lower down and to the sides.
    float under = ground - p.y;
    float sunk = (1.0 - smoothstep(0.05, 0.11, under)) * (1.0 - smoothstep(0.25, 0.45, abs(p.x)));
    float a = smoothstep(0.0, 0.02, inside) * max(1.0 - smoothstep(-0.015, 0.0, under), sunk);
    if (a < 0.002) discard;

    // Lit as the drifts are: bright at its surface, shaded deeper in and on the sides turned from the light.
    float depth = max(inside, 0.0) * i.mood.z;
    float lit = length(slope) > 0.0 ? dot(normalize(-slope), normalize(float2(-0.5, 1.0))) : 1.0;
    float folds = (0.5 + 0.5 * sin(q.x / side * 7.5 + sin(q.y * 5.0 + t * 0.9) * 0.8)) * (1.0 - smoothstep(-0.2, 0.18, q.y)) * shaped;
    float shade = (1.0 - exp(-depth / 30.0)) * 0.32 + (1.0 - lit) * 0.6 * exp(-depth / 5.0) + folds * 0.18;
    float3 shadow = lerp(float3(0.72, 0.78, 0.88), shadowTint.rgb, shadowTint.a);
    float3 surface = lerp(float3(0.925, 0.94, 0.965), min(shadowTint.rgb * 1.18, float3(1.0, 1.0, 1.0)), shadowTint.a * 0.2);
    float3 color = lerp(surface, shadow, saturate(shade));
    color = lerp(color, float3(0.975, 0.982, 0.995), exp(-depth * 0.9) * 0.6);
    // Down in the drift it takes on the drift's own colour at that depth, so no seam shows where it fades.
    float below = max(under, 0.0) * i.mood.z;
    float3 drift = lerp(surface, shadow, saturate((1.0 - exp(-below / 30.0)) * 0.32 + 0.064 * exp(-below / 5.0)));
    color = lerp(color, lerp(drift, float3(0.975, 0.982, 0.995), exp(-below * 0.9) * 0.6), smoothstep(1.0, 4.0, below));
    [branch] if (autumn > 0.5) {
        float2 world = float2(i.position.x / scale, viewSize.y - i.position.y / scale);
        color = litter(world) * (1.0 - saturate(shade) * 0.6);
    }
    color += (hash(floor(i.position.xy)) - 0.5) * 0.02;
    float glint = autumn > 0.5 ? 0.0 : hash(floor(i.position.xy * 0.5) + 31.7);
    if (glint > 0.992) {
        float twinkle = pow(saturate(sin(time * (0.6 + glint * 1.8) + glint * 90.0)), 28.0);
        color = lerp(color, float3(1.0, 1.0, 1.0), twinkle * exp(-depth / 7.0));
    }
    color *= autumn > 0.5 ? lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4) : light.rgb;
    color = lerp(color, rim.rgb, rim.a * exp(-depth / 2.5) * (1.0 - autumn));
    color = lerp(color, candle, i.warm * (0.35 + 0.65 * exp(-depth / 14.0)) * 0.55);

    // Two dark hollows for eyes, blinking now and then; a cross one glares under brows slanting down inward, embers
    // glowing in its eyes, and scowls with its teeth bared.
    float blink = step(frac(t * 0.29 + i.ghost.x * 7.0), 0.035) * (1.0 - anger);
    float2 eye = float2(0.03, 0.042 * (1.0 - 0.85 * blink));
    float eyes = 0.0;
    float embers = 0.0;
    for (int n = 0; n < 2; n++) {
        float s = float(n) * 2.0 - 1.0;
        float2 e = q - float2(s * 0.065, 0.24);
        float glare = lerp(1.0, (1.0 - smoothstep(-0.004, 0.004, e.y - (0.006 + 0.7 * s * e.x))), anger);
        eyes = max(eyes, (1.0 - smoothstep(0.75, 1.0, length(e / eye))) * glare);
        float2 from = float2(s * 0.02, 0.266);
        float2 brow = float2(s * 0.105, 0.302) - from;
        float along = saturate(dot(q - from, brow) / dot(brow, brow));
        eyes = max(eyes, (1.0 - smoothstep(0.008, 0.013, length(q - from - brow * along))) * anger);
        embers = max(embers, 1.0 - smoothstep(0.008, 0.016, length(q - float2(s * 0.062, 0.232))));
    }
    float2 m = q - float2(0.0, 0.152);
    float scowl = (1.0 - smoothstep(0.0, 0.006, max(abs(m.x) - 0.05, abs(m.y) - 0.016 - 0.006 * cos(m.x * 20.0)))) * anger;
    float teeth = step(0.016 - 0.016 * abs(frac(m.x * 25.0) * 2.0 - 1.0), m.y + 0.004)
        + step(m.y - 0.004, -0.016 + 0.016 * abs(frac(m.x * 25.0 + 0.5) * 2.0 - 1.0));
    eyes = max(eyes, scowl * (1.0 - saturate(teeth)));
    eyes *= i.ghost.z * (1.0 - cover);
    embers *= anger * i.ghost.z;
    float paws = i.pose.x;
    float mouth = paws > 0.05 ? 1.0 - smoothstep(0.75, 1.0, length((q - float2(0.0, 0.135)) / (float2(0.026, 0.036) * max(paws, 0.05)))) : 0.0;
    color = lerp(color, float3(0.06, 0.06, 0.09), max(eyes, mouth * i.ghost.z));
    color = lerp(color, float3(1.0, 0.38, 0.1) * (0.85 + 0.15 * sin(t * 13.0)), embers);
    return float4(color * a, a);
}

// The leaf over the exposure, from where it was to where it is now, turning and tumbling on the way.
float4 leafSmear(SpriteOut i, float2 p) {
    int n = int(i.leaf.w);
    float4 sum = float4(0.0, 0.0, 0.0, 0.0);
    [loop]
    for (int k = 0; k < n; k++) {
        float along = (float(k) + 0.5) / float(n) - 0.5;
        float back = along - 0.5;
        sum += leafAt(p * i.smear.x - i.streak * along, i.leaf.x, i.leaf.y + i.smear.y * back,
                      clamp(i.leaf.z + i.smear.z * back, -1.0, 1.0), i.alpha, i.warm, i.tint.a, i.pose.y,
                      i.smear.z > 0.0 ? -1.0 : 1.0, i.smear.w, i.petal);
    }
    sum /= float(n);
    if (sum.a < 0.002) discard;
    return sum;
}

// DRIFTDOCK_DEBUG_QUADS=1 makes the original geometry visible before any discard.
bool quadBorder(float2 uv) {
    return any(min(uv, 1.0 - uv) < fwidth(uv));
}

float4 spriteFragment(SpriteOut i) : SV_Target {
    if (debugQuads > 0.0 && i.ghost.x <= 0.0 && i.leaf.x == 0.0 && i.rain.x <= 0.0 && quadBorder(i.coord))
        return float4(0.0, 1.0, 1.0, 1.0);
    // Quad coordinates run down the screen; velocities run up.
    float2 p = float2(i.coord.x - 0.5, 0.5 - i.coord.y);
    float2 q = p;
    float side = 1.0;
    float cover = 0.0;
    float inside = 0.0;
    [branch] if (i.ghost.x > 0.0) {
        inside = ghostShape(p, i.spin, i.ghost, i.pose, i.mood.xy, q, side, cover);
    }
    // Gradients are taken outside any branch, where every graphics card has them for all four pixels of a block.
    // A sprite's pixels all take the same branch, so a ghost's are its own.
    float2 slope = float2(ddx(inside), -ddy(inside));
    [branch] if (i.ghost.x > 0.0) {
        return ghostColor(i, p, q, side, cover, inside, slope);
    }
    [branch] if (i.leaf.x != 0.0) {
        return leafSmear(i, p);
    }
    [branch] if (i.rain.x > 0.0) {
        float4 water = rainAt(i, p);
        if (water.a < 0.002) discard;
        return water;
    }
    float2 half_ = i.streak * 0.5;
    float span = dot(half_, half_);
    float t = span > 0.0 ? clamp(dot(p, half_) / span, -1.0, 1.0) : 0.0;
    float2 d = p - half_ * t;
    float r = length(d) / max(i.radius, 0.001);
    float shading = 0.0;
    if (i.lump > 0.0) {
        float angle = (dot(d, d) > 0.0 ? atan2(d.y, d.x) : 0.0) + i.spin;
        r /= 1.0 + 0.14 * sin(3.0 * angle) + 0.08 * sin(5.0 * angle + i.lump * 21.0) + 0.05 * sin(2.0 * angle + i.lump * 9.0);
        shading = saturate(dot(d / max(i.radius, 0.001), float2(0.45, -0.6))) * 0.4;
    }
    // Brighter at the head, where the flake is now, than at the tail, where it was.
    float head = span > 0.0 ? 0.15 + 0.85 * pow(t * 0.5 + 0.5, 1.5) : 1.0;
    float a = (1.0 - smoothstep(lerp(0.6, 0.0, i.soft), 1.0, r)) * i.alpha * head;
    if (a < 0.002) discard;
    float3 core = float3(0.965, 0.975, 0.995);
    float3 edge = float3(0.62, 0.67, 0.77);
    float3 color = lerp(core, edge, saturate(smoothstep(0.35, 1.0, r) * 0.65 + shading));
    color = lerp(color, i.tint.rgb, i.tint.a) * light.rgb * i.sceneLight;
    color = lerp(color, candle, i.warm * 0.7);
    a = min(1.0, a * (1.0 + i.warm * 0.8));
    return float4(color * a, a);
}

// Only running drops and beads add up into the field.
SpriteOut fieldVertex(SpriteIn s) {
    [branch] if (s.leaf.x != 0.0 || s.rain.x < 1.5 || s.rain.x > 2.5) {
        return culled();
    }
    return rainVertex(s, float2(float(s.vid & 1), float(s.vid >> 1)));
}

// A running drop or a bead as a smooth bump in the field the glass is drawn from, reaching half as far again as its
// outline: where drops come close, their bumps add up and they run together into one, as water does. The bump is the
// field's first channel, and the bump times how big the drop is, how high the water stands, its second.
float4 fieldFragment(SpriteOut i) : SV_Target {
    if (i.rain.x < 1.5 || i.rain.x > 2.5) discard;
    float2 p = float2(i.coord.x - 0.5, 0.5 - i.coord.y);
    float2 half_ = i.streak * 0.5;
    float span = dot(half_, half_);
    float2 axis = span > 0.0 ? half_ / sqrt(span) : float2(0.0, 1.0);
    float total = 2.0 * sqrt(span);
    float smear = total * i.rain.y;
    int moments = clamp(int(ceil(smear * i.rain.w / 0.75)), 1, 16);
    float bump = 0.0;
    [loop]
    for (int k = 0; k < moments; k++) {
        float back = moments > 1 ? float(k) / float(moments - 1) : 0.0;
        float d = dropDistance(i, p, -half_ + axis * smear * back, axis, total - smear);
        float q = saturate(1.0 - d * d / 2.25);
        bump += q * q;
    }
    bump *= i.alpha / float(moments);
    if (bump < 0.001) discard;
    return float4(bump, bump * i.rain.z * 0.5 / scale, 0.0, 0.0);
}

Texture2D<float2> field : register(t4);

struct GlassOut {
    float4 position : SV_Position;
};

GlassOut glassVertex(uint vid : SV_VertexID) {
    float2 p = float2(float((vid << 1) & 2), float(vid & 2));
    GlassOut o;
    o.position = float4(p * 2.0 - 1.0, 0.0, 1.0);
    return o;
}

// The drops on the glass and their beads, drawn from the field they make together as Liquid Glass is drawn: all but
// clear inside, lit along the rim on the side the light comes from and faintly on the other, a glint near the top, a
// faint crescent of light gathered at the foot, and a soft shadow just below.
float4 glassFragment(GlassOut i) : SV_Target {
    // The field at a lone drop's outline: a bump reaches 1.5 times as far, and (1 - 1/1.5^2)^2 is about this.
    const float threshold = 0.3086;
    uint w, h;
    field.GetDimensions(w, h);
    int2 last = int2(w, h) - 1;
    int2 c = int2(i.position.xy);
    float f = field.Load(int3(c, 0)).r;
    // Gradients are taken before any branch.
    float edge = max(fwidth(f), 0.002);
    float above = field.Load(int3(clamp(c - int2(0, max(1, int(2.0 * scale + 0.5))), int2(0, 0), last), 0)).r;
    if (max(f, above) < threshold * 0.55) discard;

    float gl = field.Load(int3(clamp(c - int2(1, 0), int2(0, 0), last), 0)).g;
    float gr = field.Load(int3(clamp(c + int2(1, 0), int2(0, 0), last), 0)).g;
    float gu = field.Load(int3(clamp(c - int2(0, 1), int2(0, 0), last), 0)).g;
    float gd = field.Load(int3(clamp(c + int2(0, 1), int2(0, 0), last), 0)).g;
    // Screen space, y down: the slope points away from the drop's crest, toward its rim.
    float2 slope = -float2(gr - gl, gd - gu) * 0.5 * scale * 1.1;
    float3 n = normalize(float3(slope, 1.0));
    float2 toward = normalize(float2(-0.55, -0.83));
    float tilt = saturate(length(n.xy) / 0.72);
    float side = dot(n.xy, toward) / 0.72;

    float mask = smoothstep(threshold - edge, threshold + edge, f);
    float shadow = smoothstep(threshold * 0.55, threshold * 1.2, above) * (1.0 - mask) * 0.1;
    float rim = smoothstep(0.62, 1.0, tilt);
    float rimLight = rim * (0.1 + 0.6 * pow(saturate(side), 1.5) + 0.3 * pow(saturate(-side), 1.5));
    float3 halfway = normalize(float3(toward * 0.5, 0.87));
    float specular = pow(saturate(dot(n, halfway)), 80.0) * 0.8;
    float crescent = 0.16 * saturate(-side) * smoothstep(0.25, 0.8, tilt) * (1.0 - rim);
    // Its rim bends the darker world around it in, most of all along its foot.
    float shade = 0.04 + 0.32 * rim * rim * (0.6 + 0.4 * saturate(-side));

    float glow = (rimLight + specular + crescent + 0.01) * mask;
    float alpha = shade * mask + shadow;
    return float4(float3(0.95, 0.975, 1.0) * light.rgb * min(glow, 1.0), alpha);
}

struct PileOut {
    float4 position : SV_Position;
    float2 local : TEXCOORD0;
};

PileOut pileVertex(uint vid : SV_VertexID) {
    float2 corner = float2(float(vid & 1), float(vid >> 1));
    float2 p = float2(corner.x * float(columnCount) * columnWidth, lerp(pileBottom, pileTop, corner.y));
    PileOut o;
    o.position = float4((p + origin + shake.xy) / viewSize * 2.0 - 1.0, 0.0, 1.0);
    o.local = p;
    return o;
}

float heightAt(int start, float x) {
    float f = x / columnWidth - 0.5;
    float base = floor(f);
    int i = clamp(int(base), 0, columnCount - 1);
    int j = min(i + 1, columnCount - 1);
    return lerp(heights[start + i], heights[start + j], saturate(f - base));
}

float4 pileFragment(PileOut i) : SV_Target {
    float2 world = i.local + origin;
    [loop]
    for (int k = 0; k < occluderCount; k++) {
        float4 o = occluders[k];
        if (world.x >= o.x && world.x < o.z && world.y >= o.y && world.y < o.w) discard;
    }

    float x = i.local.x;
    float ledgeMode = shake.w;
    bool isDock = ledgeMode > 0.75;
    bool isWindow = ledgeMode > 0.25 && !isDock;
    bool isGround = !isDock && !isWindow;
    if (isGround && dockRect.w > 0.5 && world.x > dockRect.x && world.x < dockRect.y) {
        discard;
    }
    float lift = 0.0;
    float liftSlope = 0.0;
    if (isDock && dockHover.y > 0.001) {
        float dx = world.x - dockHover.x;
        float radius = max(dockHover.w, 1.0);
        float t = saturate(1.0 - abs(dx) / radius);
        float bell = t * t * (3.0 - 2.0 * t);
        lift = bell * dockHover.y * dockHover.z;
        if (t > 0.0 && t < 1.0) {
            float dbell = 6.0 * t * (1.0 - t);
            liftSlope = dbell * (-sign(dx) / radius) * dockHover.y * dockHover.z;
        }
    }
    float ly = i.local.y - lift;
    // Where along the heap itself: it stays put as the window's left edge is dragged under it. A pile's shake.z is
    // how far along its window the heap has drifted.
    float2 grain = float2(x - shake.z, ly);
    float level = heightAt(heightOffset, x);
    float bed = heightAt(heightOffset + columnCount, x);
    if (isGround && dockRect.w > 0.5) {
        float distToDock = max(dockRect.x - world.x, world.x - dockRect.y);
        level = lerp(bed, level, smoothstep(0.0, max(dockRect.z, 1.0), distToDock));
    }
    // How much of the heap is leaves, and how much of those petals: snow and leaves fallen together lie mixed.
    float leaves = heightAt(heightOffset + 2 * columnCount, x);
    float petals = heightAt(heightOffset + 3 * columnCount, x);
    // The leaves on top are drawn one by one, the heap under them as a mass with a ragged top; a leaf or two lie on their own.
    if (leaves > 0.0) {
        level -= 2.5 * leaves;
        level += (smoothNoise(grain.x * 0.4) - 0.5) * 2.4 * saturate((level - bed) / 4.0) * leaves;
    }
    float baseThickness = max(0.0, level - bed);
    if ((isDock || isWindow) && baseThickness > 0.5 && leaves < 0.5) {
        // Soft, pillowy contour noise (avoid jagged high-frequency spikes).
        float topNoise = (smoothNoise(grain.x * 0.030 + 7.2) - 0.5) * 3.0
            + (smoothNoise(grain.x * 0.082 + 19.4) - 0.5) * 1.4;
        level += topNoise * smoothstep(1.5, 8.0, baseThickness) * (isDock ? 1.0 : 0.65);
    }
    float thickness = max(0.0, level - bed);
    float overhang = 0.0;
    if ((isDock || isWindow) && thickness > 0.8 && leaves < 0.5) {
        float o1 = smoothNoise(grain.x * 0.011 + 5.7);
        float o2 = smoothNoise(grain.x * 0.029 + 23.1);
        float o3 = smoothNoise(grain.x * 0.068 + 61.8);
        float drape = 0.44 * o1 + 0.36 * o2 + 0.20 * o3;
        float lobe = pow(saturate(drape * 1.15 - 0.08), 1.45);
        float drip = smoothstep(0.68, 0.90, smoothNoise(grain.x * 0.048 + 14.9)) * smoothstep(7.0, 15.0, thickness);
        if (isDock) {
            float deep = smoothstep(9.0, 22.0, thickness);
            float baseOverhang = smoothstep(1.2, 8.0, thickness) * (3.2 + lobe * 7.8 + drip * 3.2);
            float deepOverhang = deep * (4.5 + lobe * 7.2 + drip * 3.0);
            overhang = min(baseOverhang + deepOverhang, 22.0);
        } else {
            float deep = smoothstep(9.0, 22.0, thickness);
            overhang = min(smoothstep(1.0, 7.0, thickness) * (1.2 + lobe * 3.8 + drip * 1.8) + deep * (1.2 + lobe * 1.6), 7.5);
        }
    }
    float bottomEdge = bed - overhang;
    float depth = level - ly;
    float coverage = saturate(depth * scale + 0.5)
        * saturate((ly - bottomEdge) * scale + 0.5)
        * saturate(thickness / 0.75);
    if (coverage <= 0.0) {
        if ((isDock || isWindow) && ly < bottomEdge && thickness > 1.0 && leaves < 0.5) {
            float dist = bottomEdge - ly;
            float sa = (isDock ? 0.42 : 0.26) * exp(-dist / (isDock ? 3.4 : 2.4)) * smoothstep(1.0, 7.0, thickness);
            if (sa > 0.005) return float4(0.0, 0.0, 0.0, sa);
        }
        discard;
    }

    float slope = (heightAt(heightOffset, x + 2.0) - heightAt(heightOffset, x - 2.0)) * 0.25 + liftSlope;
    float lit = dot(normalize(float2(-slope, 1.0)), normalize(float2(-0.5, 1.0)));

    float3 color = float3(0.0, 0.0, 0.0);
    [branch] if (leaves < 1.0) {
        float3 shadow = lerp(float3(0.72, 0.78, 0.88), shadowTint.rgb, shadowTint.a);
        float3 surface = lerp(float3(0.925, 0.94, 0.965), min(shadowTint.rgb * 1.18, float3(1.0, 1.0, 1.0)), shadowTint.a * 0.2);
        float shade = (1.0 - exp(-depth / 30.0)) * 0.32 + (1.0 - lit) * 0.6 * exp(-depth / 5.0);
        color = lerp(surface, shadow, saturate(shade));
        color = lerp(color, float3(0.975, 0.982, 0.995), exp(-depth * 0.9) * 0.6);
        if (isDock || isWindow) {
            float puff = (smoothNoise(grain.x * 0.09 + 13.7) - 0.5) * 0.14;
            color = lerp(color, float3(0.97, 0.985, 1.0), saturate((isDock ? 0.28 : 0.18) + puff));
            float lip = (1.0 - smoothstep(bottomEdge, bottomEdge + (isDock ? 7.5 : 5.0), ly));
            color = lerp(color, float3(0.72, 0.80, 0.92), lip * (isDock ? 0.40 : 0.28));
            if (isDock && footprintCount > 0 && thickness > 2.0) {
                float inBounds = smoothstep(0.0, 1.0, level - ly) * smoothstep(0.0, 1.0, ly - bottomEdge);
                if (inBounds > 0.01) {
                    [loop]
                    for (int f = 0; f < footprintCount; f++) {
                        float4 fp = footprints[f];
                        float fdx = world.x - fp.x;
                        if (abs(fdx) > 10.0) continue;
                        float fade = (1.0 - smoothstep(14.0, 24.0, fp.y)) * fp.w * inBounds;
                        if (fade <= 0.01) continue;
                        float dir = fp.z >= 0.0 ? 1.0 : -1.0;
                        bool nearBoot = abs(fp.z) < 1.5;
                        float py = nearBoot ? (bed - 0.6) : (bed + 2.4);
                        float2 p = float2(fdx * dir, ly - py);
                        float ang = nearBoot ? -0.14 : 0.14;
                        float ca = cos(ang);
                        float sa2 = sin(ang);
                        float2 q = float2(p.x * ca - p.y * sa2, p.x * sa2 + p.y * ca);
                        float dFore = length((q - float2(1.8, 0.0)) / float2(3.4, 1.95)) - 1.0;
                        float dHeel = length((q - float2(-2.6, 0.0)) / float2(2.1, 1.65)) - 1.0;
                        float d = min(dFore, dHeel);
                        float inside = (1.0 - smoothstep(-0.32, 0.20, d)) * fade;
                        float shadeBias = saturate(0.65 + 0.35 * (q.y / 2.0) - 0.20 * (q.x * dir / 4.0));
                        color = lerp(color, float3(0.44, 0.57, 0.75), inside * shadeBias * 0.74);
                        float rimMask = (1.0 - smoothstep(0.08, 0.55, abs(d - 0.12))) * saturate(-q.y * 0.7 + 0.3) * fade;
                        color = lerp(color, float3(0.99, 0.995, 1.0), rimMask * 0.36);
                    }
                }
            }
        }
        color += (hash(floor(i.position.xy)) - 0.5) * 0.02;

        float seed = hash(floor(i.position.xy * 0.5) + 31.7);
        if (seed > 0.992) {
            float twinkle = pow(saturate(sin(time * (0.6 + seed * 1.8) + seed * 90.0)), 28.0);
            color = lerp(color, float3(1.0, 1.0, 1.0), twinkle * exp(-depth / 7.0));
        }
    }
    // Where leaves are, a leaf shows where one lies; mostly leaves, the gaps between them are the heap's shadow too.
    float leafy = 0.0;
    [branch] if (leaves > 0.0) {
        float4 fallen = litterAt(grain, petals, leaves);
        leafy = max(fallen.a, smoothstep(0.55, 0.95, leaves));
        // Deeper in the heap the leaves lie in shadow.
        float3 deep = lerp(float3(0.62, 0.54, 0.5), float3(0.8, 0.66, 0.72), petals);
        float3 leaf = lerp(fallen.rgb, fallen.rgb * deep, saturate(1.0 - exp(-depth / 18.0)) * 0.6) * (0.84 + 0.2 * lit);
        color = lerp(color, leaf, leafy);
    }

    // Night dims fallen leaves without draining their colour.
    color *= lerp(light.rgb, lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.4), leafy);
    color = lerp(color, rim.rgb, rim.a * exp(-depth / 2.5) * (1.0 - leafy));
    color = lerp(color, candle, candlelight(world) * (0.35 + 0.65 * exp(-depth / 14.0)) * 0.55);
    color += garlandGlow(world) * (0.35 + 0.65 * exp(-depth / 14.0)) * (1.0 - leafy);
    return float4(color * coverage, coverage);
}

// The sign being drawn: its stick's foot, its size in points, how far it is turned and the drift's surface it stands in.
cbuffer Placement : register(b1) {
    float2 signAnchor;
    float2 signSize;
    float signAngle;
    float signGround;
    float2 signSpan;
};

Texture2D<float4> picture : register(t1);
SamplerState clamped : register(s0);

struct SignOut {
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
    float2 world : TEXCOORD1;
};

SignOut signVertex(uint vid : SV_VertexID) {
    float2 corner = float2(float(vid & 1), float(vid >> 1));
    float2 local = float2((corner.x - 0.5) * signSize.x, corner.y * signSize.y);
    float c = cos(signAngle);
    float s = sin(signAngle);
    float2 world = signAnchor + float2(local.x * c - local.y * s, local.x * s + local.y * c);
    SignOut o;
    o.position = float4((world + shake.xy) / viewSize * 2.0 - 1.0, 0.0, 1.0);
    o.uv = float2(corner.x, 1.0 - corner.y);
    o.world = world;
    return o;
}

float4 signFragment(SignOut i) : SV_Target {
    float4 color = picture.Sample(clamped, i.uv);
    // It comes up out of the snow: nothing shows below the drift's surface.
    color *= smoothstep(signGround - 1.0, signGround + 1.0, i.world.y);
    // The moonlight only half dims it, so it stays orange.
    color.rgb *= lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.5);
    color.rgb = lerp(color.rgb, candle * color.a, candlelight(i.world) * 0.3);
    return color;
}

SignOut santaVertex(uint vid : SV_VertexID) {
    float2 corner = float2(float(vid & 1), float(vid >> 1));
    float2 pivot = float2(0.0, signSize.y * 0.5);
    float2 local = float2((corner.x - 0.5) * signSize.x, corner.y * signSize.y) - pivot;
    float c = cos(signAngle);
    float s = sin(signAngle);
    float2 world = signAnchor + pivot + float2(local.x * c - local.y * s, local.x * s + local.y * c);
    SignOut o;
    o.position = float4((world + shake.xy) / viewSize * 2.0 - 1.0, 0.0, 1.0);
    // Keep procedural effects on the full quad. They use signSpan for
    // animation parameters, not UVs (e.g. roll angle can be negative).
    o.uv = float2(corner.x, 1.0 - corner.y);
    o.world = world;
    return o;
}

// Seasonal companions only. A negative style selects the dock contact shadow.
float4 seasonFxFragment(SignOut i) : SV_Target {
    if(signGround >= 20.) {
        float v=i.uv.y+(signGround-21.);
        if (v<0.) discard;
        float4 peek=picture.Sample(clamped,float2(lerp(signSpan.x,signSpan.y,i.uv.x),v));
        return peek*float4(lerp(1.,light.rgb,.35),1.);
    }
    if(signGround >= 10.) {
        float4 skin=picture.Sample(clamped,float2(lerp(signSpan.x,signSpan.y,i.uv.x),i.uv.y));
        int index=(int)signGround-10;
        float3 tint=index==0?float3(.46,.86,.27):index==1?float3(.92,.33,.41):
                    index==2?float3(1,.70,.2):index==3?float3(.3,.82,.74):
                    index==4?float3(.38,.57,.91):index==5?float3(.72,.49,.87):
                    index==6?float3(.9,.9,.82):float3(.4,.36,.45);
        float mask=smoothstep(.04,.18,skin.g-max(skin.r,skin.b));
        skin.rgb=lerp(skin.rgb,tint*skin.g*1.13,mask*frac(signGround)/.9);
        skin.rgb*=lerp(1.,light.rgb,.35);
        return skin;
    }
    float2 p = i.uv * 2.0 - 1.0;
    float rr = dot(p,p);
    float mask = 1.0 - smoothstep(.60, .98, rr);
    if (signGround < 0.) return float4(.04,.035,.08,1.) * (.36 * exp(-3.8*rr) * mask * signSpan.y);
    int id = (int)signGround;
    float t = signSpan.x;
    float3 c = id==1 ? float3(1,.48,.12) : id==2 ? float3(.19,.89,1) :
               id==3 ? float3(1,.49,.79) : id==4 ? float3(.77,.94,1) :
               id==5 ? float3(1,.8,.21) : id==6 ? float3(1,.63,.23) :
               id==7 ? .62+.34*cos(t*1.6+float3(0,2,4)) : float3(.63,.51,1);
    float a = exp(-4.2*rr)*(.22+.055*sin(t*(id==8?5.:2.)));
    [unroll] for(int j=0;j<5;j++){
        float f=frac(t*.52+j*.211);
        float angle=j*2.4+t*.84;
        float2 center=float2(.59*cos(angle),.47*sin(angle));
        if(id==2)center=float2(.73*(j-2)*.5,.57-2.6*f*(1.-f));
        if(id==4||id==3||id==1)center.y=1.38*f-.69;
        if(id==8)center=float2(.65*sin(angle),.55-f);
        float2 d=p-center;
        float2 q=abs(float2(d.x*cos(angle)-d.y*sin(angle),d.y*cos(angle)+d.x*sin(angle)));
        float shape;
        if(id==1||id==3)shape=length(q*float2(15.,29.));
        else if(id==2||id==8)shape=abs(length(q)-.045)*42.;
        else if(id==6)shape=(q.x*46.+q.y*10.);
        else shape=min(q.x*51.+q.y*10.,q.y*51.+q.x*10.);
        a+=(1.-smoothstep(.42,1.,shape))*sin(3.14159*f)*.9;
    }
    a=saturate(a)*mask*signSpan.y;
    return float4(c*lerp(1.,light.rgb,.24),1.)*a;
}

float4 santaFragment(SignOut i) : SV_Target {
    float2 atlasUV = float2(lerp(signSpan.x, signSpan.y, i.uv.x), i.uv.y);
    float4 color = picture.Sample(clamped, atlasUV);
    if (color.a <= 0.01) discard;
    color.rgb *= lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.35);
    // Only the rolling Santa sprite sets signGround to the incoming snow layer's opacity.
    return color * (1.0 - signGround);
}

// Delicate festive fairy-light garland draping smoothly under the top MuelleMenuBar.
// Drawn over a full-width strip (height ~36 DIP) just beneath the bar; auto-hides whenever the bar hides.
float4 garlandFragment(SignOut i) : SV_Target {
    float x = i.world.x;
    // Distance downward from the bottom rim of MuelleMenuBar (top of this strip = signAnchor.y + signSize.y)
    float dy = (signAnchor.y + signSize.y) - i.world.y;
    if (dy < -1.0 || dy > signSize.y + 1.0) discard;

    // Gentle catenary sag repeating every 168 DIP across the menu bar
    float span = 168.0;
    float arch = floor(x / span);
    float u = frac(x / span); // 0..1 across each swag
    float sag = 4.0 * u * (1.0 - u); // 0 at pins, 1 at lowest center of arch
    float wireY = 2.0 + sag * 12.5;

    // Anti-aliased thin dark-slate wire with crisp winter glint
    float wireDist = abs(dy - wireY);
    float wireAlpha = (1.0 - smoothstep(0.35, 1.35, wireDist)) * 0.78;
    float3 rgb = float3(0.11, 0.14, 0.19) * wireAlpha;
    float alpha = wireAlpha;

    // 4 fairy bulbs neatly spaced along each 168 DIP arch (every 42 DIP)
    float stepX = 42.0;
    float baseIdx = floor(x / stepX);
    float3 glowSum = float3(0.0, 0.0, 0.0);
    float glowAlpha = 0.0;

    [unroll]
    for (int off = -1; off <= 1; off++) {
        float idx = baseIdx + float(off);
        float bx = (idx + 0.5) * stepX;
        if (bx < 12.0 || bx > viewSize.x - 12.0) continue;
        float bu = frac(bx / span);
        float bWireY = 2.0 + 4.0 * bu * (1.0 - bu) * 12.5;
        float by = bWireY + 3.4;

        // Tiny dark brass socket right where bulb meets wire
        float2 sd = float2(x - bx, dy - (bWireY + 1.1));
        float sock = (1.0 - smoothstep(0.7, 1.6, length(sd * float2(1.0, 0.9))));
        rgb = lerp(rgb, float3(0.16, 0.18, 0.22), sock * 0.9);
        alpha = max(alpha, sock * 0.85);

        // Seasonal palette driven by signSpan.x:
        // 0 = Winter (glass-gold + ice + ruby + emerald), 1 = Autumn (amber/honey/maple),
        // 2 = Spring (sakura pink/peach/blossom white), 3 = Summer (firefly gold/sky cyan/mint).
        uint ci = uint(abs(idx)) % 7;
        float pal = signSpan.x;
        float3 col = float3(1.00, 0.82, 0.42);
        if (pal > 0.5 && pal < 1.5) {
            // Autumn warm lantern lights
            col = float3(1.00, 0.66, 0.18);
            if (ci == 1 || ci == 4) col = float3(0.95, 0.38, 0.16);
            else if (ci == 2 || ci == 5) col = float3(1.00, 0.84, 0.44);
            else if (ci == 6) col = float3(0.86, 0.24, 0.22);
        } else if (pal >= 1.5 && pal < 2.5) {
            // Spring sakura blossom lights
            col = float3(0.99, 0.72, 0.86);
            if (ci == 1 || ci == 4) col = float3(1.00, 0.92, 0.96);
            else if (ci == 2 || ci == 5) col = float3(1.00, 0.82, 0.72);
            else if (ci == 6) col = float3(0.86, 0.74, 0.98);
        } else if (pal >= 2.5) {
            // Summer glowing lanterns
            col = float3(0.98, 0.94, 0.54);
            if (ci == 1 || ci == 4) col = float3(0.38, 0.84, 0.98);
            else if (ci == 2 || ci == 5) col = float3(0.45, 0.94, 0.72);
        } else {
            // Winter glass-gold classic
            if (ci == 1) col = float3(1.00, 0.64, 0.28);
            else if (ci == 2) col = float3(0.84, 0.94, 1.00);
            else if (ci == 4) col = float3(1.00, 0.36, 0.42);
            else if (ci == 6) col = float3(0.38, 0.88, 0.62);
        }

        // Calm slow breathing shimmer + gentle traveling sparkle wave across the monitor
        float phase = idx * 1.73 + arch * 0.5;
        float breath = 0.76 + 0.24 * sin(time * 1.55 + phase);
        float wave = 0.88 + 0.12 * sin(time * 0.85 - bx * 0.008);
        float bright = breath * wave;

        float2 d = float2(x - bx, (dy - by) * 0.88);
        float r = length(d);

        // Velvety soft radial glow halo (additive premultiplied feel, stays gentle over desktop icons!)
        float halo = exp(-r * r / 62.0) * 0.34 * bright;
        glowSum += col * halo;
        glowAlpha = max(glowAlpha, halo * 0.65);

        // Crisp pear-drop glass bulb + bright white filament core
        float bulb = (1.0 - smoothstep(1.45, 2.65, r));
        float core = (1.0 - smoothstep(0.2, 1.45, length(d + float2(0.3, 0.4))));
        float3 bulbCol = lerp(col * (0.85 + 0.25 * bright), float3(1.0, 0.99, 0.94), core * 0.8);
        rgb = rgb * (1.0 - bulb) + bulbCol * bulb;
        alpha = max(alpha, bulb * 0.96);
    }

    // Premultiplied alpha output
    rgb += glowSum * (1.0 - alpha * 0.6);
    alpha = saturate(alpha + glowAlpha * (1.0 - alpha));
    if (alpha <= 0.004) discard;
    return float4(rgb, alpha);
}

// Ultra-subtle nighttime Northern Lights (Aurora) shimmering gently behind the top garland (22:00..06:00).
// Kept around ~10-12% max opacity with smooth exponential vertical falloff so it feels atmospheric, never distracting.
float4 auroraFragment(SignOut i) : SV_Target {
    // 0 at top screen edge, 1 at bottom of the 150-DIP veil
    float v = saturate(((signAnchor.y + signSize.y) - i.world.y) / max(signSize.y, 1.0));
    float u = i.world.x / max(viewSize.x, 1.0);

    // Summer mode (signSpan.y >= 2.5): gentle glowing evening fireflies drifting across the upper sky!
    if (signSpan.y >= 2.5) {
        float3 sumRgb = float3(0.0, 0.0, 0.0);
        float sumA = 0.0;
        [unroll]
        for (int k = 0; k < 14; k++) {
            float fk = float(k);
            float fx = frac(0.07 + fk * 0.1731 + 0.025 * sin(time * (0.22 + 0.03 * fk) + fk * 2.1));
            float fy = 0.16 + 0.64 * frac(0.21 + fk * 0.3917) + 0.08 * cos(time * (0.45 + 0.05 * fk) + fk * 1.7);
            float2 d = float2((u - fx) * viewSize.x, (v - fy) * signSize.y);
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
        if (a <= 0.003) discard;
        return float4(sumRgb * env * min(1.0, signSpan.x * 4.5), a);
    }

    // Smooth horizontal edge taper + airy vertical curtain falloff
    float envX = smoothstep(0.0, 0.14, u) * (1.0 - smoothstep(0.86, 1.0, u));
    float envY = smoothstep(0.0, 0.14, v) * exp(-v * 2.55);

    // Two slow drifting silk-curtain waves
    float wave1 = sin(u * 9.5 + time * 0.22 + sin(u * 3.8 - time * 0.14) * 1.3);
    float wave2 = sin(u * 15.0 - time * 0.17 + cos(u * 5.2 + time * 0.11) * 1.1);
    float curtain1 = pow(saturate(0.5 + 0.5 * wave1), 2.2);
    float curtain2 = pow(saturate(0.5 + 0.5 * wave2), 2.6);

    // Subtle vertical shimmer streaks inside the curtains
    float streaks = 0.72 + 0.28 * sin(u * 42.0 + wave1 * 2.0 + time * 0.35);
    float intensity = (curtain1 * 0.68 + curtain2 * 0.48) * streaks * envX * envY;

    // Classic delicate winter aurora palette: glacier emerald -> teal -> whisper of soft lavender at upper edge
    float3 emerald = float3(0.24, 0.92, 0.66);
    float3 cyan    = float3(0.30, 0.76, 0.96);
    float3 violet  = float3(0.62, 0.44, 0.92);
    float3 col = lerp(emerald, cyan, saturate(0.5 + 0.5 * sin(u * 6.0 - time * 0.12)));
    col = lerp(col, violet, saturate((1.0 - v) * curtain2 * 0.45));

    // signSpan.x carries subtle master opacity (~0.13 max!)
    float a = saturate(intensity * signSpan.x);
    if (a <= 0.002) discard;
    return float4(col * a, a);
}

// The pumpkin being drawn: the middle of its bottom, its size in points, where its candle burns and what sets its
// flicker apart from the others'.
cbuffer Pumpkin : register(b2) {
    float2 pumpkinAnchor;
    float2 pumpkinSize;
    float2 pumpkinCandle;
    float pumpkinSeed;
};

Texture2D<float4> shell : register(t2);
Texture2D<float4> face : register(t3);
SamplerState bordered : register(s1);

struct PumpkinOut {
    float4 position : SV_Position;
    float2 uv : TEXCOORD0;
    float2 world : TEXCOORD1;
};

// A quad reaching past the pumpkin on every side but the bottom, for its glow.
PumpkinOut pumpkinVertex(uint vid : SV_VertexID) {
    float2 corner = float2(float(vid & 1), float(vid >> 1));
    float2 uv = float2(lerp(-0.6, 1.6, corner.x), lerp(0.0, 1.8, corner.y));
    float2 world = pumpkinAnchor + (uv - float2(0.5, 0.0)) * pumpkinSize;
    PumpkinOut o;
    o.position = float4((world + shake.xy) / viewSize * 2.0 - 1.0, 0.0, 1.0);
    o.uv = float2(uv.x, 1.0 - uv.y);
    o.world = world;
    return o;
}

float4 pumpkinFragment(PumpkinOut i) : SV_Target {
    float flame = flicker(pumpkinSeed + 1.0);
    float4 body = shell.Sample(bordered, i.uv);
    float4 fire = face.Sample(bordered, i.uv);
    body.rgb *= lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.5);
    fire.rgb *= 0.8 + 0.25 * flame;
    float4 color = fire + body * (1.0 - fire.a);
    // At night it glows into the dark around it.
    float2 d = (i.world - pumpkinCandle) / (pumpkinSize.x * 0.45);
    float halo = lantern.w * 0.3 * flame * exp(-dot(d, d));
    return color + float4(candle * halo, halo) * (1.0 - color.a);
}

// Twinkling holiday stars and gentle magic frosted halo rendered behind any mascot during festive actions,
// snowball charge/pop bursts, and occasional cozy ambient sparkles.
// Placement fields: signSpan.x = master intensity (0..1), signSpan.y = style/burst boost (0..1),
// signGround = palette * 100.0 + phase seed (0=Holiday, 1=Frost, 2=Gold, 3=Aurora, 4=Sakura).
float4 santaAuraFragment(SignOut i) : SV_Target {
    if (debugQuads > 0.0 && quadBorder(i.uv)) return float4(1.0, 0.0, 1.0, 1.0);
    float intensity = saturate(signSpan.x);
    if (intensity <= 0.005) discard;
    float burst = saturate(signSpan.y);
    int pal = int(floor(signGround / 100.0 + 0.01));
    float seed = fmod(signGround, 100.0);

    // Quad local coords centered at (0,0) in [-1, 1]
    float2 p = float2((i.uv.x - 0.5) * 2.0, (0.5 - i.uv.y) * 2.0);
    float r2 = dot(p, p);
    // Leave a transparent gutter even when a star drifts across the outer ring.
    if (r2 >= 0.96 * 0.96) discard;
    float edgeFade = 1.0 - smoothstep(0.58, 0.96, sqrt(r2));

    // Soft airy radial halo tinted to the chosen mascot aura style
    float halo = exp(-r2 * (3.1 - burst * 0.9)) * (0.13 + burst * 0.14) * intensity;
    float3 hA = float3(0.49, 0.83, 0.99);
    float3 hB = float3(1.00, 0.88, 0.52);
    if (pal == 1) { hA = float3(0.38, 0.82, 1.00); hB = float3(0.86, 0.96, 1.00); }
    else if (pal == 2) { hA = float3(1.00, 0.78, 0.28); hB = float3(1.00, 0.94, 0.68); }
    else if (pal == 3) { hA = float3(0.24, 0.92, 0.68); hB = float3(0.68, 0.48, 1.00); }
    else if (pal == 4) { hA = float3(0.98, 0.62, 0.82); hB = float3(1.00, 0.88, 0.94); }
    float3 haloCol = lerp(hA, hB, 0.45 + 0.35 * sin(time * 1.4 + seed));
    float4 aura = float4(haloCol, 1.0) * (halo * 0.85);

    // 10 crisp animated 4-point twinkling holiday stars orbiting & floating gently around the mascot
    [unroll]
    for (int k = 0; k < 10; k++) {
        float fk = float(k);
        float baseAng = fk * 0.6283185 + seed * 1.7;
        float speed = 0.42 + 0.09 * fmod(fk, 4.0);
        float ang = baseAng + time * speed * (k % 2 == 0 ? 1.0 : -0.75);
        float rad = lerp(0.32, 0.78, frac(fk * 0.37 + 0.19)) + burst * 0.14 * sin(time * 5.0 + fk);
        float driftY = 0.10 * sin(time * (1.2 + fk * 0.17) + fk * 2.1);
        float2 center = float2(cos(ang) * rad, sin(ang) * rad * 0.82 + 0.08 + driftY);

        float2 d = p - center;
        float rot = (k % 2 == 0) ? (time * 0.6 + fk) : (-time * 0.5 + 0.7854);
        float cr = cos(rot);
        float sr = sin(rot);
        float2 q = float2(d.x * cr - d.y * sr, d.x * sr + d.y * cr);

        float twinkle = pow(saturate(0.35 + 0.65 * sin(time * (3.2 + fk * 0.55) + fk * 4.3 + seed * 3.0)), 2.2);
        float sz = lerp(0.11, 0.20, frac(fk * 0.61 + 0.13)) * (0.72 + 0.45 * twinkle + burst * 0.25);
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

        float3 litStar = lerp(scol, float3(1.0, 1.0, 1.0), core * 0.75);
        aura = over(float4(litStar, 1.0) * (star * 0.95), aura);
    }

    aura *= edgeFade;
    if (aura.a <= 0.004) discard;
    return aura;
}

// Giant packed rolling snowball containing Santa as he rolls across the dock gathering snow,
// complete with spinning Santa hat pom-pom & boots poking out, 3D snow shading, and pre-pop frost cracks!
// Placement fields: signSpan.x = rollAngle (radians), signSpan.y = crack/swell amount (0..1), signGround = growth (0..1).
float4 snowballFragment(SignOut i) : SV_Target {
    if (debugQuads > 0.0 && quadBorder(i.uv)) return float4(0.0, 1.0, 1.0, 1.0);
    float roll = signSpan.x;
    float crack = saturate(signSpan.y);
    float growth = saturate(signGround);

    // Local coordinates in [-1.35, 1.35] so poking hat/boots & bumpy snow silhouette never clip the quad
    float2 p = float2((i.uv.x - 0.5) * 2.70, (0.5 - i.uv.y) * 2.70);
    float ca = cos(roll);
    float sa = sin(roll);
    // q rotates with the rolling snowball; p stays in world orientation for grounded 3D lighting
    float2 q = float2(p.x * ca + p.y * sa, -p.x * sa + p.y * ca);

    // 1. Soft grounding shadow right beneath the rolling ball on the dock
    float2 shD = float2(p.x / 0.86, (p.y + 0.96) / 0.20);
    float sh = exp(-dot(shD, shD) * 2.2) * 0.43;
    float4 snow = float4(0.0, 0.0, 0.0, sh);

    // 2. Cute Santa hat tip + white pom-pom & tiny black boots sticking out of the rolling snowball!
    // Hat cone poking out near q = (0.0, +0.96..1.24)
    float2 hp = q - float2(0.0, 0.92);
    float hatMask = 0.0;
    float3 hatCol = float3(0.84, 0.14, 0.18);
    if (hp.y > -0.10 && hp.y < 0.34) {
        float halfW = lerp(0.22, 0.02, saturate((hp.y + 0.05) / 0.34));
        float dx = abs(hp.x - sin(hp.y * 5.0) * 0.05);
        hatMask = (1.0 - smoothstep(halfW - 0.02, halfW + 0.03, dx))
                * smoothstep(-0.10, 0.0, hp.y) * (1.0 - smoothstep(0.26, 0.34, hp.y));
        hatCol = lerp(float3(0.68, 0.10, 0.14), float3(0.95, 0.22, 0.24), saturate(0.5 - p.x * 0.4 + p.y * 0.4));
    }
    // Fluffy white pom-pom at tip of hat
    float pom = 1.0 - smoothstep(0.075, 0.115, length(q - float2(0.04, 1.18)));
    if (hatMask > 0.01) {
        snow = over(float4(hatCol, 1.0) * hatMask, snow);
    }
    if (pom > 0.01) {
        float3 pomCol = lerp(float3(0.84, 0.90, 0.97), float3(1.0, 1.0, 1.0), saturate(0.6 + p.y * 0.3));
        snow = over(float4(pomCol, 1.0) * pom, snow);
    }

    // Two little black Santa boots with white fur cuffs poking out on the opposite side (q.y ~ -0.96)
    [unroll]
    for (int b = 0; b < 2; b++) {
        float bx = (b == 0) ? -0.17 : 0.17;
        float2 bp = q - float2(bx, -0.98);
        float boot = 1.0 - smoothstep(0.80, 1.05, length(bp / float2(0.11, 0.16)));
        float toe = 1.0 - smoothstep(0.80, 1.05, length((bp - float2(bx * 0.35, -0.09)) / float2(0.12, 0.08)));
        float bMask = max(boot, toe);
        float cuff = 1.0 - smoothstep(0.78, 1.05, length((bp - float2(0.0, 0.09)) / float2(0.125, 0.065)));
        if (bMask > 0.01) {
            float3 bCol = lerp(float3(0.11, 0.12, 0.16), float3(0.26, 0.28, 0.35), saturate(0.5 - p.x * 0.3 + p.y * 0.3));
            snow = over(float4(bCol, 1.0) * bMask, snow);
        }
        if (cuff > 0.01) {
            snow = over(float4(0.95, 0.97, 1.0, 1.0) * cuff, snow);
        }
    }

    // 3. Organic lumpy rolling snow sphere silhouette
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

        // Rotating packed-snow texture swirls & snow ridges
        float swirl = 0.5 + 0.5 * sin(q.x * 6.8 + sin(q.y * 5.2) * 1.15);
        float dents = 0.5 + 0.5 * sin(q.y * 10.5 - cos(q.x * 8.0) * 0.9);
        float tex = (swirl * 0.6 + dents * 0.4) * 0.16;

        float3 hiSnow = float3(0.985, 0.992, 1.00);
        float3 midSnow = float3(0.88, 0.93, 0.985);
        float3 shSnow = lerp(float3(0.58, 0.70, 0.86), shadowTint.rgb, shadowTint.a * 0.5);
        float3 col = lerp(shSnow, midSnow, smoothstep(0.05, 0.58, diff + tex * 0.5));
        col = lerp(col, hiSnow, smoothstep(0.45, 0.96, diff) * 0.85 + rimF * 0.35);

        // Tiny hint of Santa's red coat peeking softly through packed snow swirls
        float coatPeek = smoothstep(0.68, 0.95, sin(q.x * 4.5 + 0.8) * cos(q.y * 4.2 - 0.5)) * (1.0 - growth * 0.65) * 0.20;
        col = lerp(col, float3(0.92, 0.34, 0.38), coatPeek);

        // Sparkling ice crystal glints across the rolling snow surface
        float glintSeed = hash(floor(q * 18.0) + 17.3);
        if (glintSeed > 0.94) {
            float tw = pow(saturate(sin(time * 4.5 + glintSeed * 60.0)), 14.0);
            col = lerp(col, float3(1.0, 1.0, 1.0), tw * 0.75);
        }

        // Pre-pop glowing icy fracture cracks spiderwebbing across the swollen ball right before BOOM!
        if (crack > 0.01) {
            float ray = abs(sin(angQ * 3.0 + sin(dist * 7.0) * 0.45));
            float lineMask = (1.0 - smoothstep(0.015, 0.09 + crack * 0.05, ray))
                           * (1.0 - smoothstep(0.15, 0.95, dist / max(ballR, 0.1)));
            float glowBoost = crack * (0.28 + 0.25 * sin(time * 36.0));
            col = lerp(col, float3(0.68, 0.95, 1.0), lineMask * crack * 0.95);
            col += float3(0.32, 0.62, 0.85) * glowBoost * 0.45;
        }

        // Keep the icy silhouette visible against pale wallpaper, even at peak glow.
        float rim = smoothstep(0.83, 1.0, dist / ballR);
        col = lerp(col, float3(0.38, 0.54, 0.76), rim * 0.72);
        col *= lerp(float3(1.0, 1.0, 1.0), light.rgb, 0.30);
        snow = over(float4(saturate(col), 1.0) * ballA, snow);
    }

    if (snow.a <= 0.004) discard;
    return snow * snowballOpacity;
}
