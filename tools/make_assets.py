#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark blue glass dashboard, trilateration circles
intersecting at the receiver, EN/PT/ES pills, metric cards.
Demo fix: x=120.50 m, y=79.88 m, clock bias=15.10 m, RMS=0.722 m, GDOP=1.02.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#60a5fa"
ACCENT2 = "#38bdf8"
COLORS = [(96, 165, 250), (56, 189, 248), (129, 140, 248), (34, 211, 238), (147, 197, 253)]
# name, x, y, corrected range (pseudorange - solved bias), demo values
SATS = [
    ("SV-01", -400, 300, 565.3),
    ("SV-02", 500, 350, 464.9),
    ("SV-03", 450, -300, 503.7),
    ("SV-04", -350, -280, 591.6),
    ("SV-05", 0, 600, 534.6),
]
RECEIVER = (120.5, 79.9)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = "/usr/share/fonts/truetype/dejavu/" + name
    if os.path.exists(path):
        return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (4, 10, 22))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(4 + int(6 * y / H), 10 + int(14 * y / H), 22 + int(26 * y / H)))
    d.ellipse([-200, -240, 420, 320], fill=hx(ACCENT) + (52,))
    d.ellipse([840, 430, 1380, 920], fill=hx(ACCENT2) + (42,))
    # Top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(147, 197, 253, 70))
    d.text((72, 50), "ARA 1463 · GPS and Navigation Lab", font=font(25, True), fill=(224, 242, 254))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(4, 24, 46) if i == 0 else (191, 219, 254))
    d.text((52, 118), "Trilateration circles", font=font(32, True), fill=(240, 249, 255))
    # Hero panel with intersecting circles. World -> panel mapping.
    panel = (48, 180, 724, 690)
    d.rounded_rectangle(panel, 32, fill=(7, 20, 38, 235), outline=(96, 165, 250, 90), width=2)
    scale = 0.34
    cx, cy = 386, 440  # world (50, 100) m

    def px(x):
        return cx + (x - 50) * scale

    def py(y):
        return cy - (y - 100) * scale

    overlay = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    od = ImageDraw.Draw(overlay)
    for gx in range(-500, 601, 100):
        od.line([(px(gx), panel[1] + 8), (px(gx), panel[3] - 8)], fill=(18, 50, 94, 160))
    for gy in range(-400, 701, 100):
        od.line([(panel[0] + 8, py(gy)), (panel[2] - 8, py(gy))], fill=(18, 50, 94, 160))
    pulse = 1.0 + 0.012 * math.sin(t * math.pi * 2)
    for i, (_name, sx, sy, rng) in enumerate(SATS):
        r = rng * scale * pulse
        od.ellipse([px(sx) - r, py(sy) - r, px(sx) + r, py(sy) + r],
                   outline=COLORS[i] + (215,), width=3)
        od.line([(px(sx), py(sy)), (px(RECEIVER[0]), py(RECEIVER[1]))],
                fill=COLORS[i] + (110,), width=2)
    # Clip overlay to the hero panel.
    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(panel, 32, fill=255)
    img.paste(Image.alpha_composite(img.convert("RGBA"), overlay).convert("RGB"), (0, 0), mask)
    d = ImageDraw.Draw(img, "RGBA")
    for i, (name, sx, sy, _rng) in enumerate(SATS):
        x, y = px(sx), py(sy)
        if panel[0] < x < panel[2] and panel[1] < y < panel[3]:
            d.ellipse([x - 9, y - 9, x + 9, y + 9], fill=COLORS[i], outline=(224, 242, 254), width=2)
            d.text((x + 14, y - 12), name, font=font(18, True), fill=(224, 242, 254))
    rx, ry = px(RECEIVER[0]), py(RECEIVER[1])
    halo = 16 + int(7 * t)
    d.ellipse([rx - halo, ry - halo, rx + halo, ry + halo], outline=(250, 204, 21, 220), width=3)
    d.ellipse([rx - 5, ry - 5, rx + 5, ry + 5], fill=(250, 204, 21))
    d.text((rx + 24, ry + 10), "receiver", font=font(19, True), fill=(254, 240, 138))
    # Side metric cards
    cards = [("RECEIVER X / Y", "120.50 / 79.88 m"), ("CLOCK BIAS", "15.10 m"),
             ("RMS · GDOP", "0.722 m · 1.02")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([756, y, 1152, y + 112], 28, fill=(255, 255, 255, 18),
                            outline=(147, 197, 253, 60))
        d.text((786, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((786, y + 48), val, font=font(34, True), fill=(255, 255, 255))
    d.rounded_rectangle([756, 576, 1152, 690], 28, fill=(96, 165, 250, 40),
                        outline=(96, 165, 250, 120))
    d.text((786, 596), "Pseudorange sliders", font=font(21, True), fill=(224, 242, 254))
    d.line([(786, 648), (1122, 648)], fill=(147, 197, 253, 120), width=6)
    knob = 786 + int(336 * (0.25 + 0.5 * t))
    d.ellipse([knob - 13, 635, knob + 13, 661], fill=hx(ACCENT), outline=(255, 255, 255), width=2)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
