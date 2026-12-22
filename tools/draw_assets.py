#!/usr/bin/env python3
"""Draws the pictures added by the Rust version, in the style of the original ones.

Usage: python3 -m pip install pillow numpy scipy, then python3 tools/draw_assets.py [name ...]

The recipe, taken from the original sprites: rounded shapes with a thick outline of the same
hue, stone-like speckles, white brush strokes for the light, and a wide soft glow. Buttons are
pink neon signs. Backgrounds are flat silhouettes with a thin broken line of light on the left.
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

IMAGES = Path(__file__).resolve().parent.parent / "images"
SCALE = 4  # shapes are drawn larger, then reduced, to get smooth edges
rng = np.random.default_rng(1)


# --- tools ---------------------------------------------------------------------------------


def color(text):
    return np.array([int(text[i : i + 2], 16) for i in (1, 3, 5)], float)


def curve(points, closed=True, steps=14):
    """A smooth line through the points (Catmull-Rom)."""
    p = np.array(points, float)
    n = len(p)
    out = []
    for i in range(n if closed else n - 1):
        if closed:
            a, b, c, d = (p[(i + k) % n] for k in (-1, 0, 1, 2))
        else:
            a, b, c, d = p[max(i - 1, 0)], p[i], p[i + 1], p[min(i + 2, n - 1)]
        for t in np.linspace(0, 1, steps, endpoint=False):
            out.append(
                0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3)
            )
    if not closed:
        out.append(p[-1])
    return [tuple(q) for q in out]


def ellipse(cx, cy, rx, ry, angle=0.0, steps=48):
    t = np.linspace(0, 2 * np.pi, steps, endpoint=False)
    x, y = rx * np.cos(t), ry * np.sin(t)
    a = np.radians(angle)
    return list(zip(cx + x * np.cos(a) - y * np.sin(a), cy + x * np.sin(a) + y * np.cos(a)))


class Canvas:
    """A transparent picture. Coordinates are in final pixels."""

    def __init__(self, width, height, scale=SCALE):
        self.width, self.height, self.scale = width, height, scale
        self.rgb = np.zeros((height * scale, width * scale, 3))
        self.alpha = np.zeros((height * scale, width * scale))

    def mask(self, points):
        image = Image.new("L", (self.width * self.scale, self.height * self.scale))
        ImageDraw.Draw(image).polygon([(x * self.scale, y * self.scale) for x, y in points], fill=255)
        return np.asarray(image) > 127

    def stroke_mask(self, points, width, taper=False):
        """A line with round ends, thinner towards both ends when tapered."""
        image = Image.new("L", (self.width * self.scale, self.height * self.scale))
        draw = ImageDraw.Draw(image)
        dense = np.array(points, float)
        lengths = np.r_[0, np.cumsum(np.hypot(*np.diff(dense, axis=0).T))]
        for s in np.linspace(0, lengths[-1], max(int(lengths[-1] * 3), 2)):
            x, y = (np.interp(s, lengths, dense[:, k]) * self.scale for k in (0, 1))
            r = width / 2 * self.scale
            if taper:
                r *= max(np.sin(np.pi * min(max(s / lengths[-1], 0.04), 0.96)) ** 0.6, 0.15)
            draw.ellipse((x - r, y - r, x + r, y + r), fill=255)
        return np.asarray(image) > 127

    def paint(self, mask, tint, opacity=1.0):
        """Covers the masked area. The tint is a color, or one color per pixel."""
        cover = np.asarray(mask, float) * opacity
        tint = np.broadcast_to(np.asarray(tint, float), self.rgb.shape)
        total = cover + self.alpha * (1 - cover)
        safe = np.where(total > 0, total, 1)
        self.rgb = (tint * cover[..., None] + self.rgb * (self.alpha * (1 - cover))[..., None]) / safe[..., None]
        self.alpha = total

    def fill(self, mask, light, dark=None):
        """A plain color, or a vertical gradient over the height of the shape."""
        if dark is None:
            self.paint(mask, color(light))
            return
        rows = np.where(mask.any(axis=1))[0]
        t = np.clip((np.arange(mask.shape[0]) - rows[0]) / max(rows[-1] - rows[0], 1), 0, 1)
        self.paint(mask, (color(light) * (1 - t)[:, None] + color(dark) * t[:, None])[:, None, :])

    def body(self, points, light, dark, outline, border=3.0, speckles=0.5):
        """A shape with its outline and its stone-like texture."""
        mask = self.mask(points)
        distance = ndimage.distance_transform_edt(~mask)
        self.paint(distance <= border * self.scale, color(outline))
        self.fill(mask, light, dark)
        self.speckle(mask, outline, speckles)
        return mask

    def speckle(self, mask, dark, amount):
        noise = ndimage.gaussian_filter(rng.normal(size=mask.shape), 0.45 * self.scale)
        noise /= noise.std()
        inner = ndimage.distance_transform_edt(mask) > 1.5 * self.scale
        self.paint(mask & inner & (noise > 1.15), color(dark), 0.55 * amount)
        self.paint(mask & inner & (noise < -1.5), color("#ffffff"), 0.35 * amount)

    def line(self, points, width, tint, opacity=1.0, taper=False):
        self.paint(self.stroke_mask(points, width, taper), color(tint), opacity)

    def pearls(self, points, radius):
        for x, y in points:
            self.paint(self.mask(ellipse(x, y, radius + 1, radius + 1)), color("#5a5f94"))
            self.paint(self.mask(ellipse(x, y, radius, radius)), color("#a9acd0"))
            self.paint(self.mask(ellipse(x - radius * 0.3, y - radius * 0.3, radius * 0.5, radius * 0.5)), color("#ffffff"))

    def glow(self, tint, size, opacity):
        """Light around everything drawn so far, behind it."""
        halo = ndimage.gaussian_filter(self.alpha, size * self.scale)
        edge = np.minimum.reduce(
            [
                np.broadcast_to(np.arange(n).reshape(shape), halo.shape)
                for n, shape in ((halo.shape[1], (1, -1)), (halo.shape[0], (-1, 1)))
            ]
            + [
                np.broadcast_to(np.arange(n)[::-1].reshape(shape), halo.shape)
                for n, shape in ((halo.shape[1], (1, -1)), (halo.shape[0], (-1, 1)))
            ]
        )
        fade = np.clip(edge / (14 * self.scale), 0, 1)  # never cut by the border of the picture
        behind = halo / halo.max() * opacity * fade
        total = self.alpha + behind * (1 - self.alpha)
        safe = np.where(total > 0, total, 1)
        self.rgb = (self.rgb * self.alpha[..., None] + color(tint) * (behind * (1 - self.alpha))[..., None]) / safe[..., None]
        self.alpha = total

    def image(self):
        """The picture at its final size. Colors are averaged by weight, to avoid dark edges."""
        k = self.scale
        shape = (self.height, k, self.width, k)
        alpha = self.alpha.reshape(shape).mean(axis=(1, 3))
        rgb = (self.rgb * self.alpha[..., None]).reshape(shape + (3,)).mean(axis=(1, 3))
        rgb = rgb / np.where(alpha > 0, alpha, 1)[..., None]
        out = np.dstack([rgb, alpha * 255])
        return Image.fromarray(np.clip(out + 0.5, 0, 255).astype("uint8"))


def side_by_side(images):
    sheet = Image.new("RGBA", (sum(i.width for i in images), images[0].height))
    x = 0
    for image in images:
        sheet.paste(image, (x, 0))
        x += image.width
    return sheet


def save(image, name):
    path = IMAGES / f"{name}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path, optimize=True)
    print(f"{path.relative_to(IMAGES.parent)}  {image.width}x{image.height}  {path.stat().st_size // 1024} KB")


# --- obstacles -----------------------------------------------------------------------------


def draw_plant():
    """A flower that bites. Two pictures: mouth open, then nearly closed."""

    def frame(opening, sway):
        c = Canvas(140, 190)
        green, dark, line = "#7fdc9a", "#2f9c86", "#1f6a68"
        hx, hy = 64 + sway, 62

        stem = curve([(76, 176), (84, 150), (72, 124), (82, 100), (hx + 12, hy + 14)], closed=False)
        c.line(stem, 17, line)
        c.line(stem, 11, dark)
        c.line([(x - 2.2, y) for x, y in stem], 3, green, 0.9)
        for x, y, side in ((85, 146, 1), (73, 122, -1), (80, 104, 1)):
            c.body([(x, y - 4), (x + 11 * side, y - 7), (x, y + 4)], "#e9ffd8", "#b6f0a0", line, 1.5, 0)

        for points in (
            [(78, 170), (52, 150), (26, 152), (16, 168), (36, 172), (56, 180)],
            [(78, 172), (98, 146), (122, 144), (130, 160), (112, 168), (94, 180)],
        ):
            c.body(curve(points), green, dark, line, 3)
        c.line(curve([(68, 172), (48, 160), (28, 161)], closed=False), 2, "#d8ffd0", 0.8, taper=True)
        c.line(curve([(86, 172), (104, 156), (120, 154)], closed=False), 2, "#d8ffd0", 0.8, taper=True)

        def turned(points, angle):
            a = np.radians(angle)
            px, py = hx + 22, hy + 4
            return [
                (px + (x - px) * np.cos(a) - (y - py) * np.sin(a), py + (x - px) * np.sin(a) + (y - py) * np.cos(a))
                for x, y in points
            ]

        def jaw(points, inner, teeth, angle):
            c.body(turned(curve(points), angle), "#c98cf5", "#8a4fc0", "#5c2f8c", 3, 0.6)
            mask = c.mask(turned(curve(inner), angle))
            c.fill(mask, "#ff5a9c", "#c81e6e")
            for tooth in teeth:
                c.body(turned(tooth, angle), "#ffffff", "#e4dcf4", "#5c2f8c", 1.0, 0)

        top = [(hx + 24, hy + 6), (hx + 26, hy - 16), (hx + 2, hy - 32), (hx - 26, hy - 24), (hx - 42, hy - 2), (hx - 10, hy + 2)]
        top_in = [(hx + 14, hy + 3), (hx - 6, hy - 7), (hx - 36, hy - 2), (hx - 10, hy + 2)]
        low = [(hx + 24, hy + 2), (hx + 24, hy + 20), (hx + 2, hy + 28), (hx - 22, hy + 22), (hx - 36, hy + 4), (hx - 10, hy + 6)]
        low_in = [(hx + 14, hy + 5), (hx - 6, hy + 13), (hx - 31, hy + 5), (hx - 10, hy + 5)]
        tops = [[(hx + d, hy - 1), (hx + d - 7, hy), (hx + d - 4, hy + 10)] for d in (-6, -17, -28)]
        lows = [[(hx + d, hy + 7), (hx + d - 7, hy + 6), (hx + d - 3, hy - 3)] for d in (-2, -12, -22)]
        jaw(low, low_in, lows, -opening * 0.6)
        jaw(top, top_in, tops, opening)

        spots = turned([(hx + 8, hy - 16), (hx - 8, hy - 21), (hx - 20, hy - 14), (hx + 18, hy - 6)], opening)
        for (x, y), r in zip(spots, (4.5, 3, 2.4, 2.6)):
            c.paint(c.mask(ellipse(x, y, r, r * 0.8)), color("#5c2f8c"), 0.85)
        (ex, ey), = turned([(hx - 2, hy - 13)], opening)
        c.paint(c.mask(ellipse(ex, ey, 4.4, 5.4, 15)), color("#5ff5c8"))
        c.paint(c.mask(ellipse(ex - 0.8, ey + 1.5, 1.8, 2.2)), color("#f4ffe0"))
        c.line(turned(curve([(hx + 14, hy - 21), (hx + 1, hy - 27.5), (hx - 14, hy - 25)], closed=False), opening), 3, "#ffffff", 0.95, taper=True)
        for x, y, r in ((hx - 27, hy + 32, 2.6), (hx - 30, hy + 42, 1.8)):
            c.paint(c.mask(ellipse(x, y, r, r * 1.3)), color("#b4ff8c"), 0.95)
        c.glow("#6ff0a0", 9, 0.62)
        return c.image()

    save(side_by_side([frame(26, 0), frame(9, 3)]), "elements/plant")


def draw_crystal():
    """A cluster of ice, pointed at both ends so that it looks right falling and standing."""
    c = Canvas(120, 130)

    def shard(cx, top, bottom, half, lean, light, dark):
        shoulder, foot = top + (bottom - top) * 0.26, bottom - (bottom - top) * 0.2
        at = lambda x, y: (cx + x + lean * (bottom - y) / (bottom - top), y)
        outline = [at(0, top), at(half, shoulder), at(half * 0.92, foot), at(0, bottom), at(-half * 0.92, foot), at(-half, shoulder)]
        c.body(outline, light, dark, "#3f6fb8", 3, 0.45)
        ridge = half * 0.25
        c.paint(c.mask([at(0, top), at(half, shoulder), at(half * 0.92, foot), at(0, bottom), at(ridge, foot), at(ridge, shoulder)]), color("#3f86d0"), 0.45)
        c.paint(c.mask([at(0, top), at(ridge, shoulder), at(-half, shoulder)]), color("#ffffff"), 0.5)
        c.line([at(-half * 0.55, shoulder + 7), at(-half * 0.5, foot - 12)], 3.2, "#ffffff", 0.95, taper=True)

    shard(35, 56, 112, 11, -9, "#b8f2ff", "#5aa8e4")
    shard(86, 48, 112, 12, 9, "#a8e8ff", "#4f9ade")
    shard(60, 17, 116, 17, 3, "#d4f8ff", "#62b4ee")
    c.line([(66, 60), (71, 68), (67, 76)], 1.6, "#ffffff", 0.7)
    c.paint(c.mask(ellipse(70, 52, 1.8, 1.8)), color("#ffffff"))
    c.glow("#7fd8ff", 10, 0.6)
    save(c.image(), "elements/crystal")


def draw_drone():
    """A cousin of the robot, flying to the left. Two pictures: long flame, then short."""

    def frame(flame):
        c = Canvas(150, 120)
        light, dark, line = "#a59bcb", "#75699f", "#594b8e"
        for x, y, size in ((112, 50, 1.0), (107, 77, 0.8)):
            for width, length, tint in ((15, 26, "#ff6a1c"), (9, 19, "#ffb03c"), (5, 11, "#fff0a0")):
                w, l = width * size, length * size * flame
                c.fill(c.mask(curve([(x, y - w / 2), (x + l * 0.5, y - w / 2.4), (x + l, y), (x + l * 0.5, y + w / 2.4), (x, y + w / 2)])), tint)
        c.body(curve([(100, 42), (114, 41), (117, 50), (113, 59), (100, 58)]), light, dark, line, 3)
        c.body(curve([(96, 70), (108, 69), (111, 77), (107, 84), (94, 84)]), light, dark, line, 3)

        c.line(curve([(80, 34), (86, 22), (95, 17)], closed=False), 3.5, line)
        c.body(curve([(30, 62), (34, 42), (54, 31), (80, 32), (100, 46), (103, 64), (92, 82), (68, 90), (44, 84)]), light, dark, line, 4, 0.9)
        c.line(curve([(72, 33), (80, 52), (79, 72), (70, 89)], closed=False), 3, line)
        c.body(curve([(84, 58), (96, 54), (104, 62), (97, 74), (84, 72)]), "#b8aede", dark, line, 2.5, 0.7)

        c.paint(c.mask(curve([(32, 56), (37, 46), (54, 42), (68, 47), (70, 60), (64, 71), (46, 73), (34, 67)])), color("#08050f"))
        for eye in ([(37, 51), (48, 57), (38, 60)], [(65, 50), (55, 57), (65, 60)]):
            c.paint(c.mask(eye), color("#ff5470"))
        for x in (45, 50, 55):
            c.paint(c.mask([(x - 2, 67), (x + 2, 67), (x, 63)]), color("#ff5470"))

        c.line(curve([(38, 41), (50, 35.5), (64, 35.5)], closed=False), 3, "#ffffff", 0.9, taper=True)
        c.line(curve([(98, 58), (100, 63), (98, 68)], closed=False), 2, "#ffffff", 0.8, taper=True)
        c.pearls([(95, 17), (89, 20.5)], 2.8)
        c.pearls([(75, 80), (66, 83), (57, 83)], 2.4)
        c.glow("#ff86b0", 11, 0.72)
        return c.image()

    save(side_by_side([frame(1.0), frame(0.62)]), "elements/drone")


# --- dino ----------------------------------------------------------------------------------


def draw_dino_jump():
    """Two pictures per skin, rising and falling, made from the four of the run."""
    for name in ("default_dino", "pink_dino", "blue_dino", "arcane_dino"):
        sheet = Image.open(IMAGES / f"elements/dino_skin/{name}.png").convert("RGBA")
        width = sheet.width // 4
        frames = [np.array(sheet.crop((width * i, 0, width * (i + 1), sheet.height))) for i in range(4)]

        # The run lifts the front leg in its second picture and the back leg in its last one.
        leap = frames[3].copy()
        front = 70 + 57
        leap[:, front:] = frames[1][:, front:]
        fall = frames[0]

        poses = []
        for pose, angle in ((leap, 13), (fall, -9)):
            solid = pose.copy()
            solid[..., 3] = np.where(pose[..., 3] >= 250, 255, 0)
            solid[..., :3][solid[..., 3] == 0] = 0
            big = Image.fromarray(solid).resize((width * 3, sheet.height * 3), Image.NEAREST)
            center = (width * 1.5, sheet.height * 1.5)
            turned = big.convert("RGBa").rotate(angle, Image.BICUBIC, center=center).resize((width, sheet.height), Image.BOX)

            # The glow is round: draw it again without the shape of the dino standing in it.
            alpha = frames[2][..., 3].astype(float)
            light = (alpha > 0) & (alpha < 200)
            y, x = np.mgrid[0 : alpha.shape[0], 0 : alpha.shape[1]]
            cy, cx = ndimage.center_of_mass(alpha)
            distance = np.hypot(x - cx, y - cy)
            rings = distance.astype(int)
            profile = np.array([np.median(alpha[light & (rings == r)]) if (light & (rings == r)).sum() > 8 else np.nan for r in range(rings.max() + 1)])
            known = ~np.isnan(profile)
            first = np.argmax(known & (np.arange(len(profile)) > 75))
            r = np.arange(len(profile))
            known &= r >= first
            slope = (profile[first] - profile[first + 25]) / 25
            profile = np.interp(r, r[known], profile[known])
            profile[:first] = np.minimum(profile[first] + slope * (first - r[:first]), 185)
            profile = ndimage.gaussian_filter1d(profile, 3)
            halo = np.zeros_like(pose)
            halo[..., :3] = np.median(frames[2][(alpha > 60) & (alpha < 130)][:, :3], axis=0)
            halo[..., 3] = np.minimum(np.interp(distance, r, profile), np.where(alpha == 0, 0, 255))
            picture = Image.fromarray(halo)
            picture.alpha_composite(turned.convert("RGBA"))
            poses.append(picture)
        save(side_by_side(poses), f"elements/dino_jump/{name}")


# --- neon signs ----------------------------------------------------------------------------

SIGN, SIGN_HOVER = "#ff7ab0", "#ffc5d9"


def neon(size, draw, hover=False, scale=1.0):
    """A symbol in the style of the small buttons."""
    c = Canvas(size, size)
    symbol = draw(c)
    y, x = np.mgrid[0 : size * SCALE, 0 : size * SCALE] / SCALE - size / 2 + 0.5 / SCALE
    distance = np.hypot(x, y) / scale
    c.paint(np.clip((30 - distance) * 9, 0, 172) / 255, color("#fe599e"))
    halo = ndimage.gaussian_filter(symbol.astype(float), 1.5 * SCALE * scale)
    c.paint(np.clip(halo * 1.9, 0, 0.92), color("#ff2c80"))
    c.paint(symbol, color(SIGN_HOVER if hover else SIGN))
    return c.image()


def button(name, draw, size=60, scale=1.0):
    save(side_by_side([neon(size, draw, hover, scale) for hover in (False, True)]), f"button/{name}")


def draw_icons():
    def star(c, cx=30, cy=30, r=12.5):
        points = [
            (cx + np.cos(a) * d, cy + np.sin(a) * d)
            for a, d in zip(np.arange(8) * np.pi / 4 - np.pi / 2, [r, r * 0.34] * 4)
        ]
        return c.mask(points)

    def effects_on(c):
        return star(c, 28, 32) | star(c, 40, 20, 6)

    def effects_off(c):
        slash = [(18, 43), (43, 18)]
        cut = c.stroke_mask(slash, 7)
        return (effects_on(c) & ~cut) | c.stroke_mask(slash, 2.6)

    def lock(c):
        bow = c.stroke_mask(curve([(23.5, 30), (23.5, 22), (30, 16.5), (36.5, 22), (36.5, 30)], closed=False), 3.2)
        case = c.mask([(19, 28), (41, 28), (41, 44), (19, 44)])
        hole = c.mask(ellipse(30, 34.5, 2.6, 2.6)) | c.mask([(29, 35), (31, 35), (31.8, 40), (28.2, 40)])
        return (bow | case) & ~hole

    def jump(c):
        arrow = c.stroke_mask([(36, 62), (60, 38), (84, 62)], 7) | c.stroke_mask([(36, 82), (60, 58), (84, 82)], 7)
        return arrow

    def shoot(c):
        ball = c.mask(ellipse(74, 60, 13, 13)) & ~c.mask(ellipse(77, 57, 6, 6))
        tail = [c.stroke_mask([(x, y), (56, y)], 5) for x, y in ((36, 60), (46, 50), (46, 70))]
        return ball | np.logical_or.reduce(tail)

    button("effects_on", effects_on)
    button("effects_off", effects_off)
    save(neon(60, lock, hover=True), "button/lock")
    button("touch_jump", jump, 120, 2.0)
    button("touch_shoot", shoot, 120, 2.0)


def draw_daily_button():
    """The PLAY button, with other letters in the same lettering."""
    sheet = np.asarray(Image.open(IMAGES / "button/play.png").convert("RGBA")).astype(float)
    width = sheet.shape[1] // 2
    signs = []
    for i, tint in enumerate(("#ffaece", "#ffd6e6")):
        sign = sheet[:, width * i : width * (i + 1)].copy()
        # Erase the letters: fill their place from the pixels around it.
        hole = np.zeros(sign.shape[:2], bool)
        hole[29:55, 43:134] = True
        for _ in range(400):
            blurred = np.dstack([ndimage.uniform_filter(sign[..., k], 5) for k in range(4)])
            sign[hole] = blurred[hole]

        c = Canvas(width, sheet.shape[0])
        top, bottom, w = 33.5, 49.5, 2.9
        strokes = [
            [(48, top), (48, bottom)],  # D, open at the top left like the P
            curve([(52, top), (58, top), (63, 37.5), (63, 45.5), (58, bottom), (48, bottom)], closed=False),
            [(77, top), (70.5, bottom)],  # A
            [(76, top), (82.5, bottom)],
            [(90, top), (90, bottom)],  # I
            [(97, top), (97, bottom)],  # L
            [(97, bottom), (109, bottom)],
            [(114, top), (121, 40.5)],  # Y
            [(128, top), (121, 40.5)],
            [(121, 40.5), (121, bottom)],
        ]
        letters = np.logical_or.reduce([c.stroke_mask(s, w) for s in strokes])
        c.paint(np.clip(ndimage.gaussian_filter(letters.astype(float), 5 * SCALE) * 1.3, 0, 0.5), color("#f04a90"))
        halo = ndimage.gaussian_filter(letters.astype(float), 1.3 * SCALE)
        c.paint(np.clip(halo * 1.8, 0, 0.9), color("#f61c73"))
        c.paint(letters, color(tint))
        base = Image.fromarray(sign.clip(0, 255).astype("uint8"))
        base.alpha_composite(c.image())
        signs.append(base)
    save(side_by_side(signs), "button/daily")


def draw_spark():
    """A soft white dot, colored by the game for sparks, dust and snow."""
    y, x = np.mgrid[0:32, 0:32] - 15.5
    distance = np.hypot(x, y) / 15.5
    alpha = np.clip(1 - distance, 0, 1) ** 1.6 + np.clip(1 - distance * 2.4, 0, 1)
    out = np.full((32, 32, 4), 255.0)
    out[..., 3] = np.clip(alpha, 0, 1) * 255
    save(Image.fromarray(out.astype("uint8")), "elements/spark")


# --- backgrounds of the zones --------------------------------------------------------------


class Skyline:
    """A strip of flat silhouettes that joins with itself, like the city of the first zone."""

    WIDTH, HEIGHT = 1600, 500

    def __init__(self, dark, rim):
        self.dark, self.rim = color(dark), color(rim)
        self.rgb = np.zeros((self.HEIGHT, self.WIDTH, 3))
        self.alpha = np.zeros((self.HEIGHT, self.WIDTH))

    def cover(self, draw):
        """How much of each pixel is covered by what `draw` paints; it wraps around the strip."""
        k = 3
        total = np.zeros((self.HEIGHT, self.WIDTH))
        for shift in (-self.WIDTH, 0, self.WIDTH):
            image = Image.new("L", (self.WIDTH * k, self.HEIGHT * k))
            pen = ImageDraw.Draw(image)
            at = lambda points: [((x + shift) * k, y * k) for x, y in points]
            draw(pen, at, k)
            if image.getbbox():
                total = np.maximum(total, np.asarray(image.resize((self.WIDTH, self.HEIGHT), Image.BOX)) / 255)
        return total

    def polygon(self, points):
        return self.cover(lambda pen, at, k: pen.polygon(at(points), fill=255))

    def path(self, points, width):
        def draw(pen, at, k):
            line = at(points)
            pen.line(line, fill=255, width=max(int(width * k), 1), joint="curve")
            r = width * k / 2
            for x, y in (line[0], line[-1]):
                pen.ellipse((x - r, y - r, x + r, y + r), fill=255)

        return self.cover(draw)

    def paint(self, cover, tint, opacity=1.0):
        cover = cover * opacity
        total = cover + self.alpha * (1 - cover)
        safe = np.where(total > 0, total, 1)
        self.rgb = (np.asarray(tint, float) * cover[..., None] + self.rgb * (self.alpha * (1 - cover))[..., None]) / safe[..., None]
        self.alpha = total

    def solid(self, *covers):
        """Dark shapes, with the light coming from the left."""
        cover = np.maximum.reduce(covers)
        self.paint(cover, self.dark)
        edge = np.clip(cover - np.roll(cover, 2, axis=1), 0, 1)
        broken = ndimage.gaussian_filter(rng.normal(size=cover.shape), (5, 1.2))
        self.paint(edge * (broken > -0.35 * broken.std()), self.rim, 0.9)

    def light(self, cover, tint, size, opacity=0.8):
        """Something shining, with its glow."""
        halo = ndimage.gaussian_filter(cover, size, mode=("nearest", "wrap"))
        self.paint(np.clip(halo / max(halo.max(), 1e-6) * opacity, 0, 1), color(tint))
        self.paint(cover, color(tint) * 0.35 + 255 * 0.65)

    def save(self, name):
        out = np.dstack([self.rgb, self.alpha * 255])
        save(Image.fromarray(np.clip(out + 0.5, 0, 255).astype("uint8")), name)


def box(x, y, w, h):
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


def draw_greenhouse():
    s = Skyline("#14322f", "#c8f07a")
    ground = [(0, 342), (90, 342), (90, 330), (250, 330), (250, 340), (520, 340), (520, 326), (700, 326), (700, 338), (980, 338), (980, 330), (1180, 330), (1180, 344), (1390, 344), (1390, 334), (1600, 334), (1600, 501), (0, 501)]

    def leaf(x, y, length, angle, width=0.2):
        a = np.radians(angle)
        side = np.array([-np.sin(a), np.cos(a)]) * length * width
        along = np.array([np.cos(a), np.sin(a)]) * length
        start = np.array([x, y], float)
        droop = np.array([0, length * 0.18])
        return curve([start, start + along * 0.35 + side, start + along * 0.75 + side * 0.7 + droop * 0.5, start + along + droop, start + along * 0.7 - side * 0.7 + droop * 0.4, start + along * 0.3 - side], steps=8)

    def fern(x, y, size):
        angles = np.linspace(-168, -12, 9)
        return [s.polygon(leaf(x, y, size * (0.75 + 0.25 * np.sin(np.radians(-a))), a, 0.13)) for a in angles]

    def dome(cx, base, r):
        t = np.linspace(np.pi, 2 * np.pi, 41)
        arc = [(cx + r * np.cos(a), base + r * np.sin(a)) for a in t]
        inside = s.polygon(arc)
        s.paint(inside, color("#4fd6a4"), 0.16)
        shine = ndimage.gaussian_filter(inside * (np.mgrid[0:500, 0:1600][0] > base - r * 0.35), 14)
        s.paint(shine * inside, color("#8dffb8"), 0.4)
        plants = fern(cx - r * 0.35, base + 4, r * 0.62) + fern(cx + r * 0.4, base + 4, r * 0.5)
        s.paint(np.maximum.reduce(plants) * inside, color("#1b4d42"))
        ribs = [s.path(arc, 5)]
        for k in (-0.62, -0.22, 0.22, 0.62):
            ribs.append(s.path([(cx + r * k * np.sin(u) * 1.0, base - r * np.sqrt(max(1 - (k * np.sin(u)) ** 2, 0)) * np.cos(u - np.pi / 2) ** 0 * (1 - u / (np.pi / 2))) for u in np.linspace(0, np.pi / 2, 14)], 2.6))
        for h in (0.38, 0.72):
            half = r * np.sqrt(1 - h * h)
            ribs.append(s.path([(cx - half, base - r * h), (cx + half, base - r * h)], 2.6))
        s.solid(*ribs, s.polygon(box(cx - 7, base - r - 12, 14, 14)))

    dome(360, 342, 150)
    dome(820, 340, 104)
    dome(1290, 346, 128)
    s.solid(s.polygon(ground))

    # A water tank, and a chimney like those of the city.
    tank = [s.polygon(box(588, 208, 74, 62)), s.polygon([(582, 208), (625, 178), (668, 208)]), s.path([(598, 268), (590, 330)], 5), s.path([(652, 268), (660, 330)], 5), s.path([(592, 312), (657, 282)], 3)]
    s.solid(*tank)
    s.solid(s.polygon(box(1072, 262, 20, 72)), s.polygon(box(1067, 256, 30, 9)))

    for x, y, size in ((40, 342, 70), (205, 332, 54), (545, 328, 62), (720, 338, 46), (985, 332, 78), (1150, 332, 58), (1460, 336, 84), (1560, 336, 50)):
        s.solid(*fern(x, y, size))

    # A giant flower that is still asleep, and pods that shine.
    stem = curve([(1490, 336), (1478, 270), (1500, 214), (1484, 168)], closed=False)
    s.solid(s.path(stem, 8), s.polygon(curve([(1484, 172), (1456, 150), (1464, 112), (1486, 92), (1508, 114), (1512, 150)])), s.polygon(leaf(1486, 260, 62, -28, 0.22)), s.polygon(leaf(1482, 286, 58, -152, 0.22)))
    pods = [(1484, 128, 5), (205, 318, 4), (222, 306, 3), (985, 300, 4), (1010, 312, 3), (40, 308, 4), (1150, 306, 3.4), (548, 300, 3.4)]
    s.light(np.maximum.reduce([s.polygon(ellipse(x, y, r, r * 1.3)) for x, y, r in pods]), "#9cff6a", 7)

    # Vines hanging from above.
    vines = []
    for x, length in ((110, 120), (150, 74), (470, 96), (690, 150), (742, 84), (1020, 116), (1180, 66), (1392, 138), (1440, 80)):
        line = curve([(x, -8), (x + 6, length * 0.4), (x - 5, length * 0.75), (x + 3, length)], closed=False)
        vines.append(s.path(line, 3))
        for i in range(4, len(line), 6):
            side = 1 if (i // 6) % 2 else -1
            vines.append(s.polygon(leaf(line[i][0], line[i][1], 15, 90 - 58 * side, 0.32)))
    s.solid(*vines)
    s.save("elements/background/greenhouse")


def draw_frozen():
    s = Skyline("#1b2756", "#a6f2ff")
    ground = [(0, 338), (60, 332), (140, 338), (230, 328), (330, 338), (450, 330), (560, 338), (640, 326), (760, 336), (880, 330), (1000, 340), (1120, 330), (1240, 338), (1360, 326), (1480, 338), (1600, 338), (1600, 501), (0, 501)]

    def crystal(x, base, height, half, lean):
        top = (x + lean, base - height)
        shoulder = base - height * 0.76
        shift = lean * 0.76
        shape = [(x - half, base), (x - half + shift, shoulder), top, (x + half + shift, shoulder), (x + half, base)]
        s.solid(s.polygon(shape))
        ridge = half * 0.3
        s.paint(s.polygon([(x + ridge, base), (x + ridge + shift, shoulder), top, (x + half + shift, shoulder), (x + half, base)]), color("#0f1840"), 0.6)
        s.paint(s.path([(x + ridge, base), (x + ridge + shift, shoulder), top], 1.4), color("#7fd0f4"), 0.55)
        s.paint(s.path([(x - half + shift, shoulder), (x + ridge + shift, shoulder), (x + half + shift, shoulder)], 1.2), color("#7fd0f4"), 0.4)

    for x, height, half, lean in ((90, 120, 18, -18), (130, 190, 24, 10), (172, 96, 15, 22), (590, 150, 20, -20), (632, 236, 28, 8), (680, 128, 18, 26), (716, 74, 12, 24), (1040, 88, 14, -14), (1072, 146, 20, 6), (1392, 110, 16, -16), (1430, 206, 26, 6), (1474, 120, 17, 22)):
        crystal(x, 350, height, half, lean)

    def pod(x, base):
        """A glass tube like those of the laboratory, with an egg asleep in it."""
        glass = curve([(x - 34, base - 16), (x - 34, base - 104), (x, base - 138), (x + 34, base - 104), (x + 34, base - 16)], steps=10)
        inside = s.polygon(glass)
        s.paint(inside, color("#6fd8ff"), 0.26)
        s.light(s.polygon(curve([(x, base - 92), (x + 17, base - 58), (x + 12, base - 34), (x, base - 28), (x - 12, base - 34), (x - 17, base - 58)])), "#7fe8ff", 12, 0.75)
        s.paint(s.path([(x - 22, base - 100), (x - 22, base - 44)], 4), color("#ffffff"), 0.5)
        s.solid(s.polygon(box(x - 42, base - 22, 84, 26)), s.polygon(box(x - 30, base - 146, 60, 14)), s.path(curve([(x, base - 142), (x + 14, base - 230), (x - 10, base - 330), (x + 6, -10)], closed=False), 5))

    for x in (300, 392, 860, 1230):
        pod(x, 344)
    s.solid(s.polygon(ground))
    drifts = [s.polygon(curve([(x - w, 352), (x - w * 0.4, 336), (x, 330), (x + w * 0.5, 338), (x + w, 352)], steps=8)) for x, w in ((210, 60), (500, 80), (780, 60), (960, 70), (1310, 64), (1560, 70))]
    s.paint(np.maximum.reduce(drifts), color("#c9f2ff"), 0.5)

    icicles = []
    for x in np.arange(6, 1600, 23):
        length = 16 + 60 * abs(np.sin(x * 0.013) * np.sin(x * 0.0471)) + rng.uniform(0, 16)
        half = 5 + length * 0.07
        icicles.append(s.polygon([(x - half, -2), (x + half, -2), (x + rng.uniform(-2, 2), length)]))
    s.solid(*icicles)
    s.save("elements/background/frozen")


def draw_reactor():
    s = Skyline("#33121f", "#ffb454")

    def tower(x, base, height, half):
        """A cooling tower, narrower in the middle."""
        left = [(x - half, base), (x - half * 0.66, base - height * 0.55), (x - half * 0.74, base - height)]
        right = [(x + half * 0.74, base - height), (x + half * 0.66, base - height * 0.55), (x + half, base)]
        s.solid(s.polygon(curve(left, closed=False) + curve(right, closed=False)))
        rows = [s.path([(x - half * k, base - height * h), (x + half * k, base - height * h)], 2.2) for h, k in ((0.94, 0.72), (0.86, 0.7))]
        s.paint(np.maximum.reduce(rows), color("#ff7a3c"), 0.7)

    tower(190, 344, 196, 78)
    tower(330, 344, 150, 60)
    tower(1240, 344, 214, 84)

    # The reactor: a ring around something that shines.
    cx, cy = 760, 218
    core = s.polygon(ellipse(cx, cy, 44, 44))
    s.light(core, "#ff6a2a", 26, 0.85)
    ring = np.clip(s.polygon(ellipse(cx, cy, 104, 104)) - s.polygon(ellipse(cx, cy, 82, 82)), 0, 1)
    inner = np.clip(s.polygon(ellipse(cx, cy, 62, 62)) - s.polygon(ellipse(cx, cy, 54, 54)), 0, 1)
    spokes = [s.path([(cx + np.cos(a) * 54, cy + np.sin(a) * 54), (cx + np.cos(a) * 92, cy + np.sin(a) * 92)], 9) for a in np.arange(8) * np.pi / 4 + 0.2]
    teeth = [s.path([(cx + np.cos(a) * 98, cy + np.sin(a) * 98), (cx + np.cos(a) * 114, cy + np.sin(a) * 114)], 13) for a in np.arange(12) * np.pi / 6]
    s.solid(ring, inner, *spokes, *teeth, s.polygon([(cx - 60, 344), (cx - 40, 296), (cx + 40, 296), (cx + 60, 344)]))

    blocks = [(0, 340, 120, 10), (410, 292, 74, 60), (484, 312, 60, 40), (556, 262, 40, 90), (930, 300, 90, 50), (1020, 272, 52, 80), (1072, 318, 70, 30), (1370, 282, 64, 70), (1434, 306, 90, 44), (1540, 256, 30, 96)]
    s.solid(*[s.polygon(box(*b)) for b in blocks])
    windows = [(x + dx, y + dy, 7, 10) for x, y, w, h in blocks if h > 60 for dx in range(9, w - 9, 15) for dy in (14, 34) if rng.random() < 0.7]
    s.light(np.maximum.reduce([s.polygon(box(*w)) for w in windows]), "#ff9a3c", 5, 0.7)

    pipes = [
        [(-10, 318), (60, 318), (60, 344)], [(484, 326), (520, 326), (520, 236), (576, 236), (576, 262)], [(864, 300), (900, 300), (900, 324), (940, 324)],
        [(1046, 272), (1046, 226), (1118, 226), (1118, 344)], [(1330, 330), (1372, 330)], [(1524, 326), (1610, 326)], [(1555, 256), (1555, 206), (1610, 206)], [(-10, 206), (40, 206), (40, 318)],
    ]
    s.solid(*[s.path(p, 11) for p in pipes])
    s.solid(*[s.polygon(box(x - 9, y - 4, 18, 8)) for x, y in ((60, 332), (520, 280), (1046, 250), (1118, 290), (1555, 232), (40, 262))])

    ground = [(0, 344), (380, 344), (380, 334), (620, 334), (620, 342), (900, 342), (900, 332), (1160, 332), (1160, 340), (1350, 340), (1350, 336), (1600, 336), (1600, 501), (0, 501)]
    s.solid(s.polygon(ground))
    cracks = [curve([(x, 372), (x + 26, 380), (x + 48, 371), (x + 86, 384), (x + 120, 376)], closed=False) for x in (80, 470, 820, 1180, 1420)]
    s.light(np.maximum.reduce([s.path(c, 2.6) for c in cracks]), "#ff5a1e", 6, 0.75)

    chains = [s.path(curve([(a, -6), ((a + b) / 2, depth), (b, -6)], closed=False), 6) for a, b, depth in ((420, 640, 62), (980, 1330, 84), (1400, 1500, 40))]
    s.solid(*chains, *[s.polygon(box(x - 13, y, 26, 34)) for x, y in ((530, 58), (1155, 80))], *[s.path([(x, y - 60), (x, y)], 3) for x, y in ((530, 60), (1155, 84))])
    s.light(np.maximum.reduce([s.polygon(box(x - 6, y + 9, 12, 16)) for x, y in ((530, 58), (1155, 80))]), "#ffc04a", 9, 0.7)
    s.save("elements/background/reactor")


# --- pictures ------------------------------------------------------------------------------


def dino_picture(sheet, index, count, height):
    """One picture of a sheet of the dino, without its glow."""
    image = Image.open(IMAGES / f"elements/{sheet}.png").convert("RGBA")
    width = image.width // count
    pixels = np.array(image.crop((width * index, 0, width * (index + 1), image.height)))
    pixels[..., 3] = np.where(pixels[..., 3] >= 245, 255, 0)
    solid = Image.fromarray(pixels)
    solid = solid.crop(solid.getbbox())
    return solid.convert("RGBa").resize((round(solid.width * height / solid.height), height), Image.LANCZOS).convert("RGBA")


def draw_ending():
    """The reunion: a lamp in the snow, under the northern lights."""
    c = Canvas(800, 500, 2)
    k = c.scale
    y, x = np.mgrid[0 : 500 * k, 0 : 800 * k] / k

    # The night, with the painted clouds of the city showing through.
    t = np.clip(y / 340, 0, 1)[..., None]
    sky = color("#151038") * (1 - t) + color("#5b3f86") * t
    clouds = Image.open(IMAGES / "elements/background/1.png").convert("L").crop((300, 0, 1100, 500)).resize((800 * k, 500 * k), Image.LANCZOS)
    texture = np.asarray(clouds).astype(float)[..., None] / 255
    sky = sky * (0.62 + 0.62 * texture)
    for base, height, amplitude, tint, strength in ((150, 120, 26, "#3cf0c0", 0.62), (105, 90, 34, "#ff6ac0", 0.34), (190, 100, 18, "#6fd0ff", 0.36)):
        edge = base + amplitude * np.sin(x / 95 + base) + amplitude * 0.5 * np.sin(x / 41 + base * 2)
        up = np.clip((edge - y) / height, 0, 1)
        band = np.where(y < edge, (1 - up) ** 1.6, np.exp(-((y - edge) / 9) ** 2))
        rays = 0.72 + 0.28 * np.sin(x / 5.5 + 3 * np.sin(x / 37)) * np.sin(x / 17 + base)
        glow = (band * rays * strength)[..., None]
        sky = sky * (1 - glow) + color(tint) * glow
    c.paint(np.ones_like(c.alpha), np.clip(sky, 0, 255))
    for _ in range(90):
        sx, sy, r = rng.uniform(0, 800), rng.uniform(0, 210), rng.uniform(0.5, 1.3)
        c.paint(c.mask(ellipse(sx, sy, r, r, steps=10)), color("#ffffff"), rng.uniform(0.3, 0.9))

    def hill(points, top, bottom):
        mask = c.mask(curve(points, closed=False) + [(810, 510), (-10, 510)])
        c.fill(mask, top, bottom)
        return mask

    # Far mountains, then the laboratory left behind.
    c.fill(c.mask([(-10, 300), (60, 236), (110, 268), (180, 206), (250, 270), (330, 226), (420, 284), (500, 240), (600, 288), (690, 222), (760, 262), (810, 236), (810, 420), (-10, 420)]), "#4a3a80", "#6a559c")
    for peak in ([(60, 236), (84, 252), (66, 262), (48, 254), (34, 260)], [(180, 206), (208, 234), (186, 246), (168, 234), (146, 236)], [(690, 222), (716, 238), (698, 254), (680, 244), (660, 247)], [(330, 226), (352, 240), (334, 252), (318, 244), (304, 245)]):
        c.paint(c.mask(peak), color("#cfd8ff"), 0.75)
    for bx, by, w, h in ((18, 262, 30, 80), (50, 280, 44, 60), (96, 246, 14, 90), (112, 288, 40, 50)):
        c.paint(c.mask(box(bx, by, w, h)), color("#241a44"))
        c.line([(bx, by), (bx, by + h)], 1.2, "#d8d27a", 0.7)
    hill([(-10, 330), (140, 312), (300, 338), (470, 322), (640, 306), (810, 322)], "#8f8fd0", "#6b66ae")
    ground = hill([(-10, 372), (170, 356), (360, 366), (560, 350), (810, 366)], "#c9d4fa", "#5a5aa2")

    # The house and its lamp.
    warm = np.exp(-(((x - 640) / 190) ** 2 + ((y - 330) / 120) ** 2))
    c.paint(warm * 0.62, color("#ffc46a"))
    line = "#2c1f4c"
    c.body([(668, 262), (786, 262), (786, 366), (668, 366)], "#57447e", "#3c2e62", line, 3, 0.5)
    c.body([(652, 268), (690, 214), (768, 214), (806, 268)], "#4a3870", "#382a5a", line, 3, 0.5)
    c.body(curve([(648, 270), (690, 210), (768, 208), (812, 270), (780, 258), (740, 262), (700, 256), (672, 264)]), "#ffffff", "#cfdcff", "#8f9ad4", 2, 0)
    c.body([(690, 292), (716, 292), (716, 366), (690, 366)], "#ffd98a", "#ffb04a", line, 3, 0)
    c.body([(738, 288), (768, 288), (768, 318), (738, 318)], "#ffe6a8", "#ffc060", line, 3, 0)
    c.line([(753, 288), (753, 318)], 2.2, line)
    c.line([(738, 303), (768, 303)], 2.2, line)
    c.body([(744, 186), (758, 186), (758, 214), (744, 214)], "#57447e", "#3c2e62", line, 2.5, 0.4)
    for dx, dy, r in ((752, 172, 7), (760, 156, 9), (754, 136, 11)):
        c.paint(c.mask(ellipse(dx, dy, r, r * 0.8)), color("#cfd0f0"), 0.35)
    c.line([(650, 366), (650, 276), (636, 276)], 3.4, line)
    lamp = c.mask([(629, 280), (643, 280), (646, 298), (626, 298)])
    halo = np.exp(-(((x - 636) ** 2 + (y - 290) ** 2) / 30**2))
    c.paint(halo * 0.85, color("#ffd884"))
    c.paint(lamp, color("#fff4c4"))
    c.line([(626, 298), (646, 298)], 2.2, line)
    c.line([(628, 279), (644, 279)], 2.8, line)

    # She kneels in the snow, arms open, in the coat of the laboratory.
    px, py = 548, 384
    at = lambda points: [(px + a, py + b) for a, b in points]
    skin, coat, shade, edge = "#f2c1a8", "#f4f1ff", "#b9b2e0", "#5b4a8c"
    c.paint(c.mask(ellipse(px + 4, py + 2, 56, 7)), color("#4a4690"), 0.45)
    c.line(at(curve([(8, -56), (-14, -52), (-36, -58)], closed=False)), 15, edge)
    c.line(at(curve([(8, -56), (-14, -52), (-34, -58)], closed=False)), 10, shade)
    c.paint(c.mask(at(ellipse(-41, -59, 5.4, 4.6))), color(skin))
    c.body(at(curve([(-6, -72), (14, -76), (28, -58), (36, -26), (54, -2), (20, 2), (-24, 2), (-30, -8), (-14, -28)])), coat, shade, edge, 2.6, 0.25)
    c.body(at(curve([(-28, -12), (-8, -26), (14, -18), (8, 0), (-30, 1)])), "#8a74c4", "#6a559c", edge, 2.4, 0.4)
    c.line(at(curve([(4, -70), (0, -48), (-8, -28)], closed=False)), 2, edge, 0.8)
    c.line(at(curve([(16, -58), (-4, -44), (-34, -42)], closed=False)), 15, edge)
    c.line(at(curve([(16, -58), (-4, -44), (-32, -42)], closed=False)), 10, coat)
    c.paint(c.mask(at(ellipse(-39, -42, 5.4, 4.8))), color(skin))
    c.body(at(curve([(-8, -104), (8, -112), (24, -102), (26, -84), (14, -78), (22, -66), (6, -74)])), "#6a3f7c", "#4a2a60", "#33204c", 2.2, 0.3)
    c.body(at(ellipse(26, -101, 7.5, 7)), "#6a3f7c", "#4a2a60", "#33204c", 2.2, 0.3)
    c.body(at(ellipse(3, -89, 12.5, 13.5)), "#ffd6c0", skin, edge, 2, 0)
    c.paint(c.mask(at(curve([(-9, -98), (2, -107), (18, -100), (17, -84), (12, -94), (2, -98)]))), color("#5b3570"))
    c.line(at(curve([(-6, -89), (-3.5, -91), (-1, -89)], closed=False)), 1.7, "#33204c")
    c.line(at(curve([(-6, -82), (-3, -80), (1, -81.5)], closed=False)), 1.6, "#a8486a")
    c.paint(c.mask(at(ellipse(3, -84, 2.8, 1.8))), color("#ff8fa8"), 0.6)
    c.line(at(curve([(22, -66), (32, -36), (44, -10)], closed=False)), 3, "#ffe2a8", 0.95, taper=True)

    # The shell he came from, and the keys she left on the road.
    c.body(curve([(470, 392), (462, 376), (470, 366), (477, 373), (484, 364), (491, 373), (499, 366), (506, 377), (498, 392)]), "#d8fff4", "#8fdccc", "#3f8f8c", 2.2, 0.6)
    for kx, ky in ((92, 378), (180, 388), (262, 378)):
        c.paint(np.exp(-(((x - kx) ** 2 + (y - ky) ** 2) / 20**2)) * 0.5, color("#ffe27a"))

    # Footprints, sparkling snow, and falling flakes.
    for i in range(9):
        c.paint(c.mask(ellipse(30 + i * 38, 404 - i * 2.2 + (i % 2) * 6, 5.4, 2.6)), color("#4a4a94"), 0.55)
    for _ in range(150):
        fx, fy, r = rng.uniform(0, 800), rng.uniform(0, 500), rng.uniform(0.7, 2.3)
        c.paint(c.mask(ellipse(fx, fy, r, r, steps=10)), color("#ffffff"), rng.uniform(0.35, 0.9))
    # The text goes over the snow.
    c.paint(np.clip((y - 392) / 30, 0, 1) * 0.8, color("#1c1440"))

    picture = c.image()
    key = Image.open(IMAGES / "elements/key.png").convert("RGBA").resize((46, 46), Image.LANCZOS)
    for kx, ky in ((92, 378), (180, 388), (262, 378)):
        picture.alpha_composite(key, (kx - 23, ky - 23))
    dino = dino_picture("dino_jump/default_dino", 0, 2, 92)
    aura = Image.new("RGBA", picture.size)
    light = np.asarray(aura).copy()
    gy, gx = np.mgrid[0:500, 0:800]
    light[..., :3] = color("#c78cff")
    light[..., 3] = 150 * np.exp(-(((gx - 392) ** 2 + (gy - 322) ** 2) / 62**2))
    picture.alpha_composite(Image.fromarray(light))
    picture.alpha_composite(dino, (392 - dino.width // 2, 322 - dino.height // 2))
    save(picture.convert("RGB"), "elements/ending")


def draw_help_frame():
    """The frame and title of the original instructions, without their text and pictures."""
    page = np.array(Image.open(IMAGES / "menu/help/1.png").convert("RGB")).astype(float)
    y, x = np.mgrid[0:500, 0:800]
    away = lambda left, top, right, bottom: np.hypot(np.maximum(np.maximum(left - x, x - right), 0), np.maximum(np.maximum(top - y, y - bottom), 0))
    title = np.clip(1 - away(196, 40, 598, 140) / 24, 0, 1)
    corners = (y < 50) & (x > 600) | (x > 752) & (y < 200) | (x < 48) & (y > 290) | (y > 452) & (x < 200)
    page *= np.maximum(title, corners)[..., None]
    page = page.clip(0, 255).astype("uint8")
    save(Image.fromarray(page), "menu/help/frame")


def draw_cover():
    """The picture and the icons for the pages and packages of the game."""
    packaging = IMAGES.parent / "rust/packaging"
    packaging.mkdir(parents=True, exist_ok=True)
    layer = lambda name: Image.open(IMAGES / f"{name}.png").convert("RGBA")

    cover = Image.new("RGBA", (800, 635))
    for i, shift in enumerate((0, 60, 0, 0, 330, 0, 200, 700, 250), start=1):
        strip = layer(f"elements/background/{i}").crop((shift, 0, shift + 800, 500))
        cover.alpha_composite(strip.resize((800, 635), Image.LANCZOS))
    cover.alpha_composite(layer("elements/background/trans").resize((800, 635)))
    ground = layer("elements/ground").crop((0, 0, 800, 30)).resize((800, 16))
    cover.paste(ground, (0, 560))
    title = np.array(layer("menu/name").crop((330, 20, 800, 240)).resize((752, 352), Image.LANCZOS))
    ty, tx = np.mgrid[0:352, 0:752]
    title[..., 3] = title[..., 3] * np.clip(np.minimum.reduce([tx, 751 - tx, ty + 30, 351 - ty]) / 60, 0, 1)
    cover.alpha_composite(Image.fromarray(title), (24, 8))

    def put(name, count, x, bottom, height):
        sheet = layer(name)
        one = sheet.crop((0, 0, sheet.width // count, sheet.height))
        one = one.resize((round(one.width * height / one.height), height), Image.LANCZOS)
        cover.alpha_composite(one, (x, bottom - height))

    put("elements/dino_jump/default_dino", 2, 60, 640, 400)
    put("elements/key", 1, 330, 440, 110)
    put("elements/robot", 1, 420, 578, 190)
    put("elements/plant", 2, 590, 570, 230)
    cover = cover.convert("RGB").resize((630, 500), Image.LANCZOS)
    cover.save(packaging / "cover.png", optimize=True)

    size = 512
    y, x = np.mgrid[0:size, 0:size]
    t = (y / size)[..., None]
    back = color("#7a3f9c") * (1 - t) + color("#33204c") * t
    light = np.exp(-(((x - 256) ** 2 + (y - 270) ** 2) / 170**2))[..., None]
    back = back * (1 - 0.55 * light) + color("#c78cff") * 0.55 * light
    icon = Image.fromarray(back.astype("uint8")).convert("RGBA")
    dino = dino_picture("dino_skin/default_dino", 0, 4, 420)
    icon.alpha_composite(dino, ((size - dino.width) // 2, 56))
    corners = Image.new("L", (size * 2, size * 2))
    ImageDraw.Draw(corners).rounded_rectangle((16, 16, size * 2 - 17, size * 2 - 17), 210, fill=255)
    icon.putalpha(corners.resize((size, size), Image.LANCZOS))
    icon.save(packaging / "icon.png", optimize=True)
    for side in (16, 32, 64):
        small = icon.convert("RGBa").resize((side, side), Image.LANCZOS).convert("RGBA")
        (packaging / f"icon{side}.rgba").write_bytes(small.tobytes())
    print("rust/packaging: cover.png, icon.png and the window icons")


DRAWINGS = {
    "plant": draw_plant,
    "crystal": draw_crystal,
    "drone": draw_drone,
    "dino_jump": draw_dino_jump,
    "icons": draw_icons,
    "daily": draw_daily_button,
    "spark": draw_spark,
    "greenhouse": draw_greenhouse,
    "frozen": draw_frozen,
    "reactor": draw_reactor,
    "ending": draw_ending,
    "help_frame": draw_help_frame,
    "cover": draw_cover,
}

if __name__ == "__main__":
    for name in sys.argv[1:] or DRAWINGS:
        DRAWINGS[name]()
