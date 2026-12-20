#!/usr/bin/env python3
"""Generates crisp 40x44 x 8-frame RGBA pixel-art atlases for DriftDock's seasonal mascots:
- apps/fx/src/fox_atlas.bin  (Autumn Ginger Fox)
- apps/fx/src/cat_atlas.bin  (Spring Sakura Cat)
- apps/fx/src/frog_atlas.bin (Summer Umbrella Frog)
"""
from pathlib import Path
import math

W, H, FRAMES = 40, 44, 8
OUT_DIR = Path(__file__).resolve().parent.parent / "apps" / "fx" / "src"


class Canvas:
    def __init__(self, w=W, h=H):
        self.w = w
        self.h = h
        self.px = bytearray(w * h * 4)

    def put(self, x, y, col):
        xi, yi = int(round(x)), int(round(y))
        if 0 <= xi < self.w and 0 <= yi < self.h and col[3] > 0:
            i = (yi * self.w + xi) * 4
            a = col[3] / 255.0
            if a >= 0.99 or self.px[i + 3] == 0:
                self.px[i:i + 4] = bytes(col)
            else:
                ia = 1.0 - a
                for c in range(3):
                    self.px[i + c] = min(255, int(col[c] * a + self.px[i + c] * ia))
                self.px[i + 3] = min(255, int(col[3] + self.px[i + 3] * ia))

    def ellipse(self, cx, cy, rx, ry, col):
        for y in range(max(0, int(cy - ry - 1)), min(self.h, int(cy + ry + 2))):
            for x in range(max(0, int(cx - rx - 1)), min(self.w, int(cx + rx + 2))):
                dx = (x - cx) / max(rx, 0.1)
                dy = (y - cy) / max(ry, 0.1)
                if dx * dx + dy * dy <= 1.0:
                    self.put(x, y, col)

    def rect(self, x0, y0, x1, y1, col):
        for y in range(max(0, int(y0)), min(self.h, int(y1) + 1)):
            for x in range(max(0, int(x0)), min(self.w, int(x1) + 1)):
                self.put(x, y, col)

    def tri(self, p0, p1, p2, col):
        min_x = max(0, int(min(p0[0], p1[0], p2[0])))
        max_x = min(self.w - 1, int(max(p0[0], p1[0], p2[0])))
        min_y = max(0, int(min(p0[1], p1[1], p2[1])))
        max_y = min(self.h - 1, int(max(p0[1], p1[1], p2[1])))

        def sign(ax, ay, bx, by, cx, cy):
            return (ax - cx) * (by - cy) - (bx - cx) * (ay - cy)

        for y in range(min_y, max_y + 1):
            for x in range(min_x, max_x + 1):
                d1 = sign(x, y, p0[0], p0[1], p1[0], p1[1])
                d2 = sign(x, y, p1[0], p1[1], p2[0], p2[1])
                d3 = sign(x, y, p2[0], p2[1], p0[0], p0[1])
                has_neg = (d1 < 0) or (d2 < 0) or (d3 < 0)
                has_pos = (d1 > 0) or (d2 > 0) or (d3 > 0)
                if not (has_neg and has_pos):
                    self.put(x, y, col)

    def heart(self, cx, cy, col=(255, 105, 145, 255)):
        pts = [
            (-2, -1), (-1, -2), (1, -2), (2, -1),
            (-2, 0), (-1, -1), (0, -1), (1, -1), (2, 0),
            (-1, 0), (0, 0), (1, 0),
            (-1, 1), (0, 1), (1, 1),
            (0, 2),
        ]
        for dx, dy in pts:
            self.put(cx + dx, cy + dy, col)

    def sparkle(self, cx, cy, col=(255, 232, 110, 255)):
        for dx, dy in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1), (-2, 0), (2, 0), (0, -2), (0, 2)]:
            self.put(cx + dx, cy + dy, col)

    def outline(self, col=(26, 22, 30, 235)):
        orig = bytes(self.px)
        for y in range(self.h):
            for x in range(self.w):
                if orig[(y * self.w + x) * 4 + 3] > 0:
                    continue
                touch = False
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < self.w and 0 <= ny < self.h and orig[(ny * self.w + nx) * 4 + 3] > 180:
                        touch = True
                        break
                if touch:
                    self.put(x, y, col)


def draw_fox_frame(f: int) -> Canvas:
    c = Canvas()
    bob = [0, -1, 0, -1, -4, -3, 0, -2][f]
    leg = [(-2, 2), (0, 0), (2, -2), (0, 0), (-3, 3), (-2, 2), (0, 0), (-2, 2)][f]
    tail_dy = [0, -1, 1, -1, -2, -1, 1, -2][f]

    fur = (236, 112, 36, 255)
    fur_hi = (252, 152, 58, 255)
    fur_sh = (188, 76, 20, 255)
    cream = (255, 243, 220, 255)
    dark = (58, 34, 24, 255)
    nose = (34, 22, 20, 255)
    white = (255, 255, 255, 255)

    # Soft ground shadow
    if f not in (4, 5):
        c.ellipse(20, 41, 10, 2.2, (16, 12, 20, 95))

    # Big fluffy tail (left side, fox faces right)
    c.ellipse(10, 31 + bob + tail_dy, 6.2, 4.4, fur)
    c.ellipse(9, 29 + bob + tail_dy, 4.4, 2.5, fur_hi)
    c.ellipse(6, 30 + bob + tail_dy, 3.0, 2.8, cream)

    # Legs (4 cute paws)
    y_foot = 39 + bob
    c.rect(14 + leg[0], y_foot - 5, 16 + leg[0], y_foot, dark)
    c.rect(18 + leg[1], y_foot - 5, 20 + leg[1], y_foot, fur_sh)
    c.rect(22 + leg[0], y_foot - 5, 24 + leg[0], y_foot, dark)
    c.rect(25 + leg[1], y_foot - 5, 27 + leg[1], y_foot, dark)

    # Body
    c.ellipse(20, 32 + bob, 7.6, 5.4, fur)
    c.ellipse(20, 30 + bob, 5.6, 3.2, fur_hi)
    c.ellipse(24, 33 + bob, 3.8, 3.6, cream)  # fluffy chest

    # Head
    hx, hy = 25, 22 + bob
    # Pointy fox ears
    c.tri((hx - 6, hy - 3), (hx - 4, hy - 12), (hx, hy - 5), fur)
    c.tri((hx - 5, hy - 6), (hx - 4, hy - 12), (hx - 2, hy - 7), dark)
    c.tri((hx + 1, hy - 5), (hx + 5, hy - 12), (hx + 7, hy - 3), fur)
    c.tri((hx + 3, hy - 7), (hx + 5, hy - 12), (hx + 6, hy - 6), dark)
    c.ellipse(hx, hy, 7.8, 6.6, fur)
    c.ellipse(hx - 1, hy - 2, 5.4, 3.6, fur_hi)
    # Cream cheeks & snout
    c.ellipse(hx + 2, hy + 2.5, 6.4, 3.6, cream)
    c.ellipse(hx + 7.5, hy + 1.5, 2.6, 2.0, cream)
    c.ellipse(hx + 9.2, hy + 0.8, 1.4, 1.2, nose)

    # Eyes
    if f == 6:  # happy petted ^ ^
        for ex in (hx - 1, hx + 4):
            c.put(ex - 1, hy, dark)
            c.put(ex, hy - 1, dark)
            c.put(ex + 1, hy, dark)
        c.heart(hx, hy - 12)
    else:
        for ex in (hx - 1, hx + 4):
            c.rect(ex, hy - 2, ex + 1, hy, dark)
            c.put(ex, hy - 2, white)
    if f == 7:
        c.sparkle(hx + 8, hy - 11)
        c.sparkle(hx - 10, hy - 8, (255, 168, 52, 255))

    c.outline((34, 20, 14, 235))
    return c


def draw_cat_frame(f: int) -> Canvas:
    c = Canvas()
    bob = [0, -1, 0, -1, -4, -3, 0, -2][f]
    leg = [(-2, 2), (0, 0), (2, -2), (0, 0), (-2, 2), (-1, 1), (0, 0), (-2, 2)][f]
    tail_wave = [0, -2, 0, 2, -2, -1, 1, -2][f]

    coat = (248, 250, 254, 255)
    coat_sh = (212, 222, 238, 255)
    pink = (249, 168, 212, 255)
    pink_hi = (253, 205, 230, 255)
    eye = (36, 152, 235, 255)
    dark = (34, 38, 54, 255)
    white = (255, 255, 255, 255)

    if f not in (4, 5):
        c.ellipse(20, 41, 9.5, 2.2, (20, 16, 28, 85))

    # Curled upright sakura-cat tail
    c.ellipse(10, 28 + bob + tail_wave * 0.5, 2.4, 6.2, coat)
    c.ellipse(8.5, 23 + bob + tail_wave * 0.5, 3.0, 2.4, coat)

    # Paws
    y_foot = 39 + bob
    c.rect(14 + leg[0], y_foot - 5, 16 + leg[0], y_foot, coat_sh)
    c.rect(18 + leg[1], y_foot - 5, 20 + leg[1], y_foot, coat)
    c.rect(22 + leg[0], y_foot - 5, 24 + leg[0], y_foot, coat)
    c.rect(25 + leg[1], y_foot - 5, 27 + leg[1], y_foot, coat_sh)
    # Little pink toe beans on jump/dance
    if f in (4, 5, 7):
        c.put(26 + leg[1], y_foot - 1, pink)

    # Plump cozy cat body
    c.ellipse(20, 32 + bob, 7.4, 5.6, coat)
    c.ellipse(19, 34 + bob, 6.4, 2.8, coat_sh)
    # Pink ribbon collar
    c.rect(17, 27 + bob, 26, 28 + bob, pink)
    c.put(22, 29 + bob, (255, 224, 110, 255))  # tiny gold bell

    # Round fluffy head
    hx, hy = 23, 21 + bob
    # Cat ears
    c.tri((hx - 7, hy - 2), (hx - 6, hy - 11), (hx - 1, hy - 5), coat)
    c.tri((hx - 6, hy - 4), (hx - 5.5, hy - 9), (hx - 2.5, hy - 5.5), pink)
    c.tri((hx + 1, hy - 5), (hx + 6, hy - 11), (hx + 7, hy - 2), coat)
    c.tri((hx + 2.5, hy - 5.5), (hx + 5.5, hy - 9), (hx + 6, hy - 4), pink)
    c.ellipse(hx, hy, 8.2, 6.8, coat)
    c.ellipse(hx, hy + 3.2, 6.8, 2.5, coat_sh)

    # Tiny sakura flower tucked by left ear!
    fx, fy = hx - 6, hy - 5
    for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
        c.put(fx + dx, fy + dy, pink_hi)
    c.put(fx, fy, (255, 218, 95, 255))

    # Blush cheeks & nose
    c.ellipse(hx - 4.5, hy + 1.5, 1.5, 0.9, pink)
    c.ellipse(hx + 5.5, hy + 1.5, 1.5, 0.9, pink)
    c.put(hx + 1, hy + 1, (244, 114, 162, 255))

    # Eyes
    if f == 6:
        for ex in (hx - 2, hx + 4):
            c.put(ex - 1, hy, dark)
            c.put(ex, hy - 1, dark)
            c.put(ex + 1, hy, dark)
        c.heart(hx, hy - 12)
    else:
        for ex in (hx - 2, hx + 3):
            c.rect(ex, hy - 2, ex + 1, hy, eye)
            c.put(ex + 1, hy, dark)
            c.put(ex, hy - 2, white)
    if f == 7:
        c.sparkle(hx + 10, hy - 9, pink_hi)
        c.sparkle(hx - 10, hy - 10, (255, 232, 130, 255))

    c.outline((46, 44, 62, 225))
    return c


def draw_frog_frame(f: int) -> Canvas:
    c = Canvas()
    bob = [0, -2, -1, 0, -5, -4, 0, -2][f]
    leg = [(-2, 2), (-1, 1), (2, -2), (0, 0), (-3, 3), (-2, 2), (0, 0), (-2, 2)][f]

    green = (52, 206, 128, 255)
    green_hi = (104, 234, 158, 255)
    green_sh = (22, 148, 88, 255)
    belly = (214, 252, 226, 255)
    blush = (253, 154, 174, 255)
    dark = (22, 34, 28, 255)
    white = (255, 255, 255, 255)
    umb_a = (56, 189, 248, 255)
    umb_b = (240, 249, 255, 255)
    handle = (245, 190, 72, 255)

    if f not in (4, 5):
        c.ellipse(20, 41, 9.5, 2.2, (16, 24, 20, 90))

    # Striped summer umbrella held cleanly above the frog!
    ux, uy = 20, 12 + bob
    # Stick
    c.rect(ux + 4, uy + 2, ux + 5, 31 + bob, handle)
    # Canopy (semi-ellipse with alternating sky-blue and white panels)
    for y in range(max(1, uy - 9), uy + 2):
        for x in range(max(2, ux - 13), min(W - 2, ux + 14)):
            dx = (x - ux) / 13.0
            dy = (y - (uy + 1)) / 9.5
            if dy <= 0.05 and dx * dx + dy * dy <= 1.0:
                stripe = int((x - (ux - 13)) / 4.5) % 2 == 0
                c.put(x, y, umb_a if stripe else umb_b)
    c.put(ux, uy - 9, handle)

    # Frog feet
    y_foot = 39 + bob
    c.ellipse(15 + leg[0], y_foot, 3.2, 1.5, green_sh)
    c.ellipse(25 + leg[1], y_foot, 3.2, 1.5, green_sh)

    # Round cheerful frog body
    c.ellipse(20, 32 + bob, 8.2, 6.2, green)
    c.ellipse(20, 30 + bob, 6.2, 3.6, green_hi)
    c.ellipse(20, 34 + bob, 5.2, 3.6, belly)

    # Raised frog arms (holding umbrella handle on right)
    c.ellipse(12, 31 + bob + (leg[0] // 2), 2.2, 1.8, green)
    c.ellipse(26, 30 + bob, 2.4, 1.8, green)

    # Big cute perched frog eyes on top of head
    ey = 24 + bob
    c.ellipse(16, ey, 3.2, 3.2, green)
    c.ellipse(24, ey, 3.2, 3.2, green)
    c.ellipse(16, ey, 2.2, 2.2, white)
    c.ellipse(24, ey, 2.2, 2.2, white)
    if f == 6:
        for ex in (16, 24):
            c.put(ex - 1, ey, dark)
            c.put(ex, ey - 1, dark)
            c.put(ex + 1, ey, dark)
        c.heart(20, 16 + bob)
    else:
        c.rect(16, ey - 1, 17, ey, dark)
        c.rect(24, ey - 1, 25, ey, dark)
        c.put(16, ey - 1, white)
        c.put(24, ey - 1, white)

    # Blush + wide cute smile
    c.ellipse(14.5, 29 + bob, 1.6, 1.0, blush)
    c.ellipse(25.5, 29 + bob, 1.6, 1.0, blush)
    for sx in range(18, 23):
        c.put(sx, 29 + bob + (1 if sx in (19, 20, 21) else 0), dark)

    if f == 7:
        c.sparkle(7, 18 + bob, (255, 235, 110, 255))
        c.sparkle(33, 18 + bob, (125, 211, 252, 255))

    c.outline((22, 42, 30, 230))
    return c


def pack_atlas(draw_fn) -> bytes:
    atlas = bytearray(W * FRAMES * H * 4)
    for f in range(FRAMES):
        frame = draw_fn(f)
        for y in range(H):
            src_off = y * W * 4
            dst_off = (y * (W * FRAMES) + f * W) * 4
            atlas[dst_off:dst_off + W * 4] = frame.px[src_off:src_off + W * 4]
    return bytes(atlas)


def main():
    for name, fn in [
        ("fox_atlas.bin", draw_fox_frame),
        ("cat_atlas.bin", draw_cat_frame),
        ("frog_atlas.bin", draw_frog_frame),
    ]:
        data = pack_atlas(fn)
        assert len(data) == W * FRAMES * H * 4
        out = OUT_DIR / name
        out.write_bytes(data)
        print(f"Wrote {out} ({len(data):,} bytes)")


if __name__ == "__main__":
    main()
