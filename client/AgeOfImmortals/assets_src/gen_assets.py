#!/usr/bin/env python3
"""Sinh sprite 2D isometric phong cách tu tiên cho Age of Immortals.

Chạy:  python gen_assets.py
Kết quả:
  assets_src/svg/*.svg   (nguồn vector, sửa được bằng Inkscape/Figma)
  assets/world/*.png     (Bevy đọc file này)

Quy ước chung:
  - Sprite công trình/cây: viewBox 256x256, tâm đáy (ô nền) nằm ở (128, 200).
    PNG xuất gấp đôi (512x512) để nét luôn sắc khi zoom.
  - Ô nền: viewBox 128x64 (hình thoi 2:1), PNG 256x128.
"""
import math
import os
import random

import cairosvg

ROOT = os.path.dirname(os.path.abspath(__file__))
SVG_DIR = os.path.join(ROOT, "assets_src", "svg")
PNG_DIR = os.path.join(ROOT, "assets", "world")
os.makedirs(SVG_DIR, exist_ok=True)
os.makedirs(PNG_DIR, exist_ok=True)

BASE = (128, 200)  # tâm đáy công trình trong viewBox 256x256

# ---------- Bảng màu ----------
STONE = ("#f7f2e6", "#d8cfbb", "#bdb29a")
WOOD = ("#c08a55", "#8c5c32", "#6c4526")
RED = ("#ea5b4c", "#c2403a", "#9b2e2c")
JADE = ("#66dcba", "#33b094", "#218a78")
DARK = ("#6b6f86", "#4d5068", "#3a3c52")
ROOF_RED = ("#f27562", "#d4453b", "#9b2b2a")
ROOF_TEAL = ("#58d6c8", "#2b9f9c", "#1c6d72")
ROOF_PURPLE = ("#b49cff", "#7d5cd8", "#51379f")
ROOF_ORANGE = ("#ffb35c", "#e0802d", "#a85518")
GOLD = "#f4c551"
GOLD_D = "#c88a1f"

COMMON_DEFS = """
<filter id="blur2" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="3"/></filter>
<filter id="blur6" x="-80%" y="-80%" width="260%" height="260%"><feGaussianBlur stdDeviation="7"/></filter>
<radialGradient id="glowJade"><stop offset="0" stop-color="#7dffd8" stop-opacity=".9"/><stop offset="1" stop-color="#7dffd8" stop-opacity="0"/></radialGradient>
<radialGradient id="glowBlue"><stop offset="0" stop-color="#7fc8ff" stop-opacity=".95"/><stop offset="1" stop-color="#7fc8ff" stop-opacity="0"/></radialGradient>
<radialGradient id="glowPink"><stop offset="0" stop-color="#ff9be6" stop-opacity=".95"/><stop offset="1" stop-color="#ff9be6" stop-opacity="0"/></radialGradient>
<radialGradient id="glowGold"><stop offset="0" stop-color="#ffe28a" stop-opacity=".95"/><stop offset="1" stop-color="#ffe28a" stop-opacity="0"/></radialGradient>
<linearGradient id="gGrass" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8fd87a"/><stop offset="1" stop-color="#5bb55a"/></linearGradient>
<linearGradient id="gPath" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#efe6d0"/><stop offset="1" stop-color="#cdbf9f"/></linearGradient>
<linearGradient id="gSoil" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8d6a4a"/><stop offset="1" stop-color="#6a4a33"/></linearGradient>
<linearGradient id="gPine" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#52c79b"/><stop offset="1" stop-color="#2a8a73"/></linearGradient>
"""


# ---------- Hàm hỗ trợ ----------
def svg(w, h, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" '
        f'width="{w}" height="{h}"><defs>{COMMON_DEFS}</defs>{body}</svg>'
    )


def pts(points):
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in points)


def poly(points, fill, stroke="none", sw=1, op=1.0):
    return f'<polygon points="{pts(points)}" fill="{fill}" stroke="{stroke}" stroke-width="{sw}" opacity="{op}" stroke-linejoin="round"/>'


def lerp(a, b, t):
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def on_face(quad, u0, u1, v0, v1):
    """Hình chữ nhật con nằm trên mặt phẳng (quad = A,B,C,D theo chiều kim đồng hồ từ góc trên trái)."""
    a, b, c, d = quad

    def p(u, v):
        return lerp(lerp(a, b, u), lerp(d, c, u), v)

    return [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)]


def shadow(rx, ry=None, cy=None):
    ry = ry or rx * 0.5
    cy = cy if cy is not None else BASE[1]
    return f'<ellipse cx="{BASE[0]}" cy="{cy}" rx="{rx}" ry="{ry}" fill="#10243a" opacity=".32" filter="url(#blur2)"/>'


def box(cx, cy, hw, h, mat):
    hh = hw / 2
    T, R, B, L = (cx, cy - hh - h), (cx + hw, cy - h), (cx, cy + hh - h), (cx - hw, cy - h)
    Lb, Bb, Rb = (cx - hw, cy), (cx, cy + hh), (cx + hw, cy)
    s = poly([L, B, Bb, Lb], mat[1]) + poly([B, R, Rb, Bb], mat[2]) + poly([T, R, B, L], mat[0])
    s += f'<polyline points="{pts([L, B, R])}" fill="none" stroke="#ffffff" stroke-opacity=".45" stroke-width="1.2"/>'
    s += f'<line x1="{B[0]}" y1="{B[1]}" x2="{Bb[0]}" y2="{Bb[1]}" stroke="#00000022" stroke-width="1"/>'
    faces = {"left": [L, B, Bb, Lb], "right": [B, R, Rb, Bb], "top": [T, R, B, L]}
    return s, faces


def door(face_right):
    outer = on_face(face_right, 0.36, 0.64, 0.30, 1.0)
    inner = on_face(face_right, 0.40, 0.60, 0.38, 1.0)
    return poly(outer, GOLD, GOLD_D, 1) + poly(inner, "#7a1f22")


def window(face_left, u0=0.3, u1=0.7, v0=0.3, v1=0.65):
    return poly(on_face(face_left, u0, u1, v0, v1), "#9cffe1", "#1f8a77", 1.2)


def roof(cx, cy, hw, rh, col, over=1.22, tip=GOLD):
    """Mái ngói cong kiểu phương Đông, đặt trên đỉnh tường (tâm hình thoi ở (cx, cy))."""
    w = hw * over
    hh = w / 2
    apex = (cx, cy - rh)
    T, R, B, L = (cx, cy - hh), (cx + w, cy), (cx, cy + hh), (cx - w, cy)

    def c(a, b, drop=0.22):
        m = lerp(a, b, 0.5)
        return (m[0], m[1] + rh * drop)

    s = poly([apex, L, T], col[2]) + poly([apex, T, R], col[2], op=0.95)
    left = (
        f'<path d="M{apex[0]},{apex[1]} Q{c(apex, L)[0]:.1f},{c(apex, L)[1]:.1f} {L[0]},{L[1]} '
        f'Q{lerp(L, B, .5)[0]:.1f},{lerp(L, B, .5)[1] + 5:.1f} {B[0]},{B[1]} '
        f'Q{c(apex, B)[0]:.1f},{c(apex, B)[1]:.1f} {apex[0]},{apex[1]}Z" fill="{col[1]}"/>'
    )
    right = (
        f'<path d="M{apex[0]},{apex[1]} Q{c(apex, B)[0]:.1f},{c(apex, B)[1]:.1f} {B[0]},{B[1]} '
        f'Q{lerp(B, R, .5)[0]:.1f},{lerp(B, R, .5)[1] + 5:.1f} {R[0]},{R[1]} '
        f'Q{c(apex, R)[0]:.1f},{c(apex, R)[1]:.1f} {apex[0]},{apex[1]}Z" fill="{col[0]}"/>'
    )
    s += left + right
    for i in range(1, 6):  # đường ngói
        t = i / 6
        a, b = lerp(L, B, t), lerp(B, R, t)
        s += f'<line x1="{apex[0]}" y1="{apex[1]}" x2="{a[0]:.1f}" y2="{a[1] + 2:.1f}" stroke="#00000024" stroke-width="1"/>'
        s += f'<line x1="{apex[0]}" y1="{apex[1]}" x2="{b[0]:.1f}" y2="{b[1] + 2:.1f}" stroke="#ffffff30" stroke-width="1"/>'
    s += f'<polyline points="{pts([L, B, R])}" fill="none" stroke="{tip}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>'
    for p in (L, R):  # góc mái cong vút
        s += f'<path d="M{p[0]},{p[1]} q{6 if p is R else -6},-9 {10 if p is R else -10},-8" stroke="{tip}" stroke-width="2.4" fill="none" stroke-linecap="round"/>'
        s += f'<circle cx="{p[0] + (10 if p is R else -10)}" cy="{p[1] - 8}" r="2.4" fill="{tip}"/>'
    s += f'<circle cx="{B[0]}" cy="{B[1] + 3}" r="2.6" fill="{tip}"/>'
    return s


def finial(x, y, h=26):
    return (
        f'<circle cx="{x}" cy="{y - h}" r="16" fill="url(#glowGold)"/>'
        f'<rect x="{x - 1.6}" y="{y - h}" width="3.2" height="{h}" fill="{GOLD_D}"/>'
        f'<circle cx="{x}" cy="{y - h - 4}" r="5" fill="{GOLD}" stroke="{GOLD_D}" stroke-width="1.2"/>'
    )


def lantern(x, y, s=1.0):
    return (
        f'<circle cx="{x}" cy="{y}" r="{9 * s}" fill="url(#glowGold)"/>'
        f'<rect x="{x - 3 * s}" y="{y - 4 * s}" width="{6 * s}" height="{8 * s}" rx="{2 * s}" fill="#e8483a" stroke="{GOLD}" stroke-width="1"/>'
    )


def pine(x, y, s=1.0, col=("#52c79b", "#2a8a73")):
    out = f'<rect x="{x - 3 * s}" y="{y - 14 * s}" width="{6 * s}" height="{14 * s}" fill="#7a4e2c"/>'
    for i, (w, h, dy) in enumerate([(26, 26, 0), (21, 24, 15), (15, 22, 29)]):
        base_y = y - 10 * s - dy * s
        out += poly(
            [(x - w * s, base_y), (x + w * s, base_y), (x, base_y - h * s)],
            col[0] if i % 2 == 0 else col[1],
            "#1c6a5a",
            0.8,
        )
        out += poly([(x - w * s * 0.1, base_y - h * s * 0.9), (x + w * s * 0.35, base_y - h * s * 0.25), (x, base_y - h * s * 0.3)], "#ffffff", op=0.18)
    return out


def peach(x, y, s=1.0):
    out = f'<path d="M{x},{y} q-2,-18 -9,-34 M{x},{y} q2,-20 9,-36" stroke="#6b4423" stroke-width="{5 * s}" fill="none" stroke-linecap="round"/>'
    rnd = random.Random(7)
    for _ in range(14):
        dx, dy, r = rnd.uniform(-26, 26) * s, rnd.uniform(-68, -30) * s, rnd.uniform(9, 15) * s
        out += f'<circle cx="{x + dx:.1f}" cy="{y + dy:.1f}" r="{r:.1f}" fill="#ffb7d5" opacity=".95"/>'
        out += f'<circle cx="{x + dx - 2:.1f}" cy="{y + dy - 3:.1f}" r="{r * .45:.1f}" fill="#ffe3f0" opacity=".8"/>'
    return out


def crystal(x, y, h, glow="glowBlue", fill=("#9fe0ff", "#4aa8ff", "#2b6fd6")):
    w = h * 0.34
    top = (x, y - h)
    L, R = (x - w, y - h * 0.62), (x + w, y - h * 0.62)
    bl, br = (x - w * 0.8, y), (x + w * 0.8, y)
    mid = (x, y + h * 0.08)
    s = f'<circle cx="{x}" cy="{y - h * .5}" r="{h * .9}" fill="url(#{glow})"/>'
    s += poly([top, L, bl, mid], fill[1], "#ffffff", 0.8) + poly([top, R, br, mid], fill[2], "#ffffff", 0.8)
    s += poly([top, L, (x, y - h * .5)], fill[0], op=0.9) + poly([top, R, (x, y - h * .5)], fill[0], op=0.45)
    return s


def fix_alpha(text):
    """cairosvg/nhiều trình đọc SVG không hiểu màu #RRGGBBAA, đổi sang màu + *-opacity."""
    import re

    def repl(m):
        attr, rgb, aa = m.group(1), m.group(2), m.group(3)
        return f'{attr}="#{rgb}" {attr}-opacity="{int(aa, 16) / 255:.2f}"'

    return re.sub(r'(stroke|fill)="#([0-9a-fA-F]{6})([0-9a-fA-F]{2})"', repl, text)


def save(name, w, h, body, scale=2):
    text = fix_alpha(svg(w, h, body))
    with open(os.path.join(SVG_DIR, f"{name}.svg"), "w", encoding="utf-8") as f:
        f.write(text)
    cairosvg.svg2png(
        bytestring=text.encode("utf-8"),
        write_to=os.path.join(PNG_DIR, f"{name}.png"),
        output_width=w * scale,
        output_height=h * scale,
    )


# ---------- Ô nền ----------
def tile(name, fill, seed, tufts=True):
    rnd = random.Random(seed)
    d = [(64, 1), (127, 32), (64, 63), (1, 32)]
    s = poly(d, fill, "#4a9a52" if "Grass" in fill else "#b8a888", 1)
    s += poly([(64, 6), (118, 32), (64, 58), (10, 32)], "#ffffff", op=0.07)
    if tufts:
        for _ in range(7):
            x, y = rnd.uniform(30, 98), rnd.uniform(18, 46)
            s += f'<path d="M{x:.1f},{y:.1f} l-2,-6 M{x:.1f},{y:.1f} l1,-7 M{x:.1f},{y:.1f} l3,-5" stroke="#3f9a52" stroke-width="1.2" stroke-linecap="round" opacity=".7"/>'
    else:  # đá lát đường
        for (a, b, c, e) in [(40, 24, 64, 36), (64, 30, 90, 42), (52, 36, 76, 48), (66, 18, 88, 30)]:
            s += f'<rect x="{a}" y="{b}" width="{c - a}" height="{e - b - 8}" rx="3" fill="#ffffff" opacity=".22" transform="skewX(-0)"/>'
    save(name, 128, 64, s)


# ---------- Công trình ----------
def sprite_pagoda(tiers=3, roof_col=ROOF_RED, wall_mat=RED, glow_top=True):
    """Bảo tháp nhiều tầng: Tông Môn Đại Điện (3 tầng), Tòa Chiêu Mộ, Tàng Kinh Các (2 tầng)."""
    cx, cy = BASE
    sizes = {3: [(60, 38), (46, 32), (32, 28)], 2: [(52, 36), (38, 30)]}[tiers]
    b = shadow(86 if tiers == 3 else 74, 44 if tiers == 3 else 38)
    base, _ = box(cx, cy, sizes[0][0] + 22, 10, STONE)
    b += base
    y = cy - 10
    for i, (hw, h) in enumerate(sizes):
        wall, faces = box(cx, y, hw, h, wall_mat)
        b += wall
        if i == 0:
            b += door(faces["right"]) + window(faces["left"], 0.25, 0.55, 0.3, 0.7)
        else:
            b += window(faces["left"], 0.3, 0.7, 0.3, 0.7)
            b += poly(on_face(faces["right"], 0.3, 0.7, 0.3, 0.7), "#9cffe1", "#1f8a77", 1.2)
        roof_y = y - h
        rh = hw * 0.62
        b += roof(cx, roof_y, hw, rh, roof_col)
        y = roof_y - rh * 0.42
    if glow_top:
        b += finial(cx, y - 8, 28)
    b += lantern(cx - sizes[0][0] - 14, cy - 8, 1.2) + lantern(cx + sizes[0][0] + 14, cy - 8, 1.2)
    return b


def sprite_town_hall():
    return sprite_pagoda(3, ROOF_RED, RED)


def sprite_hospital():
    """Bệnh Viện: sảnh trắng mái ngọc, dấu thập xanh phát sáng."""
    cx, cy = BASE
    b = shadow(70, 36)
    wall, faces = box(cx, cy, 56, 36, STONE)
    b += wall + door(faces["right"])
    b += poly(on_face(faces["left"], 0.40, 0.58, 0.40, 0.95), "#2fd6a4", "#1b8f76", 1)
    b += poly(on_face(faces["left"], 0.24, 0.74, 0.58, 0.76), "#2fd6a4", "#1b8f76", 1)
    b += roof(cx, cy - 36, 56, 38, ROOF_TEAL, tip="#9cffe1")
    b += f'<circle cx="{cx}" cy="{cy - 86}" r="20" fill="url(#glowJade)"/><circle cx="{cx}" cy="{cy - 86}" r="6" fill="#d8fff0"/>'
    return b


def sprite_pond():
    d = [(64, 1), (127, 32), (64, 63), (1, 32)]
    b = poly(d, "#3fb8c9", "#e8dcc0", 2.5)
    b += poly([(64, 8), (112, 32), (64, 56), (16, 32)], "#7fe3e6", op=0.55)
    for rx, ry, op in [(26, 12, .55), (16, 8, .4)]:
        b += f'<ellipse cx="64" cy="32" rx="{rx}" ry="{ry}" fill="none" stroke="#ffffff" stroke-width="1.2" opacity="{op}"/>'
    for x, y in [(46, 34), (80, 26)]:  # lá sen + hoa sen
        b += f'<ellipse cx="{x}" cy="{y}" rx="9" ry="4.5" fill="#3fae6a"/><circle cx="{x}" cy="{y - 3}" r="3" fill="#ffb7d5"/>'
    save("pond", 128, 64, b)



def sprite_field():
    """Linh Điền: ruộng lúa linh phát sáng ngọc."""
    cx, cy = BASE
    b = shadow(76, 38)
    b += poly([(cx, cy - 36), (cx + 76, cy), (cx, cy + 36), (cx - 76, cy)], "url(#gSoil)", "#4a321f", 1.5)
    b += poly([(cx, cy - 30), (cx + 64, cy), (cx, cy + 30), (cx - 64, cy)], "#ffffff", op=0.05)
    rnd = random.Random(3)
    for r in range(-9, 10):  # luống lúa chạy theo trục x iso
        for k in range(-12, 13):
            gx, gy = k * 9 + r * 0, r * 6.2
            px = cx + (k * 6.4) - (gy * 1.0)
            py = cy + (k * 3.2) + (gy * 0.5) - 6
            if abs(px - cx) / 68 + abs(py - (cy - 6)) / 32 > 1.0:
                continue
            h = rnd.uniform(11, 16)
            b += f'<path d="M{px:.1f},{py:.1f} q-3,-{h * .6:.1f} -2,-{h:.1f} M{px:.1f},{py:.1f} q3,-{h * .6:.1f} 3,-{h * .95:.1f}" stroke="#5fe0b2" stroke-width="2.2" fill="none" stroke-linecap="round"/>'
            b += f'<circle cx="{px:.1f}" cy="{py - h:.1f}" r="2.1" fill="#d8fff0"/>'
    b += f'<ellipse cx="{cx}" cy="{cy - 6}" rx="58" ry="26" fill="url(#glowJade)" opacity=".35"/>'
    return b


def sprite_lumber():
    """Linh Mộc Viên: chòi gỗ + chồng gỗ + tùng."""
    cx, cy = BASE
    b = shadow(78, 40)
    b += pine(cx - 62, cy - 4, 1.05) + pine(cx - 44, cy - 20, 0.8)
    wall, faces = box(cx + 6, cy - 6, 40, 30, WOOD)
    b += wall + door(faces["right"]) + roof(cx + 6, cy - 36, 40, 34, ROOF_ORANGE, tip="#ffd27a")
    for i in range(4):  # chồng gỗ tròn
        for j in range(4 - i):
            x, y = cx + 52 + j * 11 + i * 5.5, cy + 12 - i * 9
            b += f'<ellipse cx="{x}" cy="{y}" rx="5.4" ry="5.4" fill="#b9814f" stroke="#6c4526" stroke-width="1"/><circle cx="{x}" cy="{y}" r="2.4" fill="#e3b883"/>'
    return b


def sprite_ore_mine():
    """Thiết Quặng Trường: núi quặng + xe goòng."""
    cx, cy = BASE
    b = shadow(78, 40)
    rocks = [
        ([(-60, 0), (-40, -36), (-12, -52), (18, -40), (48, -14), (62, 0), (0, 22)], DARK),
        ([(-20, 6), (6, -22), (30, -30), (54, -8), (50, 10), (14, 22)], ("#7b7f99", "#5b5e78", "#44465e")),
    ]
    for pts_, mat in rocks:
        P = [(cx + x, cy + y) for x, y in pts_]
        b += poly(P, mat[1], "#2c2e42", 1.4)
        b += poly([P[1], P[2], P[3], (cx + 6, cy - 14)], mat[0], op=0.9)
    rnd = random.Random(11)
    for _ in range(9):  # mạch quặng thiết ánh cam
        x, y = cx + rnd.uniform(-40, 46), cy + rnd.uniform(-38, 8)
        b += poly([(x, y - 5), (x + 5, y), (x, y + 4), (x - 4, y)], "#ffb067", "#a85518", 0.8)
    b += f'<rect x="{cx - 74}" y="{cy - 4}" width="26" height="12" rx="2" fill="#8c5c32" stroke="#4d3018" stroke-width="1.2"/>'
    b += f'<circle cx="{cx - 68}" cy="{cy + 10}" r="4" fill="#33354a"/><circle cx="{cx - 54}" cy="{cy + 10}" r="4" fill="#33354a"/>'
    return b


def sprite_spirit_mine():
    """Mỏ Linh Thạch: đá tối với tinh thể xanh phát sáng."""
    cx, cy = BASE
    b = shadow(76, 38)
    base = [(cx - 64, cy + 2), (cx - 34, cy - 20), (cx + 20, cy - 26), (cx + 62, cy - 4), (cx + 30, cy + 20), (cx - 20, cy + 22)]
    b += poly(base, "#4a4f73", "#2c2e42", 1.4)
    b += poly([base[1], base[2], (cx + 6, cy - 6), (cx - 24, cy - 4)], "#6a709a", op=0.9)
    b += crystal(cx - 4, cy - 2, 74) + crystal(cx - 34, cy + 8, 44) + crystal(cx + 32, cy + 6, 52)
    b += crystal(cx + 54, cy + 6, 28) + crystal(cx - 56, cy + 10, 26)
    return b


def sprite_hall(roof_col, emblem):
    """Kiếm Các / Pháp Các / Thể Tu Đường: sảnh luyện, khác màu mái và biểu tượng."""
    cx, cy = BASE
    b = shadow(80, 42)
    base, _ = box(cx, cy, 76, 8, STONE)
    b += base
    wall, faces = box(cx, cy - 8, 62, 40, RED if roof_col is ROOF_RED else (JADE if roof_col is ROOF_TEAL else STONE))
    b += wall + door(faces["right"])
    b += roof(cx, cy - 48, 62, 44, roof_col)
    b += emblem(cx - 31, cy - 10)  # biểu tượng trên mặt tường trái, dưới mái
    b += lantern(cx + 68, cy - 14) + lantern(cx - 68, cy - 14)
    return b


def emblem_sword(x, y):
    return (
        f'<g transform="translate({x},{y}) rotate(-8)">'
        f'<line x1="-10" y1="10" x2="10" y2="-12" stroke="#fff6d2" stroke-width="3" stroke-linecap="round"/>'
        f'<line x1="10" y1="10" x2="-10" y2="-12" stroke="#fff6d2" stroke-width="3" stroke-linecap="round"/>'
        f'<circle r="3" fill="{GOLD}"/></g>'
    )


def emblem_orb(x, y):
    return f'<circle cx="{x}" cy="{y}" r="12" fill="url(#glowPink)"/><circle cx="{x}" cy="{y}" r="6" fill="#ffd7f4" stroke="#b66ad8" stroke-width="1.5"/>'


def emblem_fist(x, y):
    return f'<circle cx="{x}" cy="{y}" r="9" fill="{GOLD}" stroke="{GOLD_D}" stroke-width="1.5"/><circle cx="{x}" cy="{y}" r="3.6" fill="{GOLD_D}"/>'


def sprite_market():
    """Chợ Linh Thú: sạp mái sọc ngọc + lồng linh thú phát sáng."""
    cx, cy = BASE
    b = shadow(84, 44)
    base, _ = box(cx, cy, 78, 6, STONE)
    b += base
    for dx in (-52, 0, 52):  # ba sạp
        px = cx + dx
        wall, faces = box(px, cy - 6 - (6 if dx else 0), 24, 18, WOOD)
        b += wall
        top = cy - 6 - (6 if dx else 0) - 18
        stripes = ["#46d1c0", "#ffffff"]
        aw = 34
        for i in range(6):
            x0 = px - aw + i * (aw * 2 / 6)
            x1 = x0 + aw * 2 / 6
            b += poly([(x0, top - 14 + i * 0.0), (x1, top - 14), (x1 + 2, top + 4), (x0 - 2, top + 4)], stripes[i % 2], "#2a9d9a", 0.6)
        b += f'<polyline points="{pts([(px - aw - 2, top + 4), (px + aw + 2, top + 4)])}" stroke="{GOLD}" stroke-width="2.2"/>'
        orb_col = ["glowPink", "glowBlue", "glowJade"][(dx // 52) + 1]
        b += f'<circle cx="{px}" cy="{top + 14}" r="13" fill="url(#{orb_col})"/><circle cx="{px}" cy="{top + 14}" r="5.2" fill="#ffffff" opacity=".9"/>'
    b += lantern(cx - 78, cy - 22) + lantern(cx + 78, cy - 22)
    return b


def sprite_warehouse():
    cx, cy = BASE
    b = shadow(66, 34)
    wall, faces = box(cx, cy, 52, 30, STONE)
    b += wall + door(faces["right"]) + roof(cx, cy - 30, 52, 36, ROOF_TEAL, tip="#9cffe1")
    return b


def sprite_formation():
    """Pháp trận hộ thành: vòng sáng elip dưới chân thành."""
    W, H = 640, 320
    cx, cy = W / 2, H / 2
    b = f'<ellipse cx="{cx}" cy="{cy}" rx="300" ry="150" fill="url(#glowJade)" opacity=".18"/>'
    for rx, ry, sw, op in [(300, 150, 5, 0.9), (276, 138, 2, 0.6), (236, 118, 2, 0.35)]:
        b += f'<ellipse cx="{cx}" cy="{cy}" rx="{rx}" ry="{ry}" fill="none" stroke="#8cffe0" stroke-width="{sw}" opacity="{op}"/>'
    for i in range(48):  # nhãn ký tự quanh vòng
        a = i / 48 * math.tau
        x1, y1 = cx + 276 * math.cos(a), cy + 138 * math.sin(a)
        x2, y2 = cx + 300 * math.cos(a), cy + 150 * math.sin(a)
        b += f'<line x1="{x1:.1f}" y1="{y1:.1f}" x2="{x2:.1f}" y2="{y2:.1f}" stroke="#d6fff4" stroke-width="{3 if i % 4 == 0 else 1.5}" opacity=".8"/>'
    b += f'<ellipse cx="{cx}" cy="{cy}" rx="300" ry="150" fill="none" stroke="{GOLD}" stroke-width="1.5" stroke-dasharray="3 9" opacity=".8"/>'
    save("formation", W, H, b, scale=1)


# ---------- Cảnh quan ----------
def sprite_cloud():
    b = ""
    for x, y, r in [(70, 78, 34), (110, 62, 44), (160, 70, 40), (196, 84, 30), (130, 90, 38)]:
        b += f'<circle cx="{x}" cy="{y}" r="{r}" fill="#ffffff" opacity=".92"/>'
    b += '<rect x="40" y="86" width="190" height="30" rx="15" fill="#ffffff" opacity=".92"/>'
    b += '<rect x="40" y="104" width="190" height="14" rx="7" fill="#dfe8ff" opacity=".7"/>'
    save("cloud", 256, 128, b)


def sprite_tree_pine():
    save("tree_pine", 128, 128, pine(64, 112, 1.5), scale=2)


def sprite_tree_peach():
    save("tree_peach", 128, 128, peach(64, 112, 1.3), scale=2)


def sprite_floating_crystal():
    save("crystal_float", 96, 128, crystal(48, 96, 70, "glowPink", ("#ffd1f3", "#e07be0", "#9b4fc4")), scale=2)


def sprite_lantern_post():
    b = f'<rect x="30" y="40" width="4" height="64" fill="#6b4423"/>' + lantern(32, 36, 1.6)
    save("lantern_post", 64, 112, b, scale=2)


# ---------- Bong bóng thu hoạch ----------
def bubble(name, icon):
    w, h = 72, 84
    b = (
        '<path d="M36,80 L28,64 H44Z" fill="#ffffff" opacity=".96"/>'
        f'<rect x="6" y="4" width="60" height="62" rx="16" fill="#ffffff" opacity=".96" stroke="#c9d6e8" stroke-width="2"/>'
        f'<rect x="6" y="4" width="60" height="30" rx="16" fill="#ffffff" opacity=".6"/>'
        f"{icon}"
    )
    save(f"bubble_{name}", w, h, b, scale=2)


def icon_rice():
    s = ""
    for dx, rot in [(-8, -14), (0, 0), (8, 14)]:
        s += f'<g transform="translate({36 + dx},58) rotate({rot})"><line x1="0" y1="0" x2="0" y2="-34" stroke="#c88a1f" stroke-width="2.4"/>'
        for k in range(6):
            s += f'<ellipse cx="{(-3.4 if k % 2 else 3.4)}" cy="{-12 - k * 5}" rx="2.6" ry="4.4" fill="#f4c551" stroke="#c88a1f" stroke-width=".8" transform="rotate({(-22 if k % 2 else 22)} {(-3.4 if k % 2 else 3.4)} {-12 - k * 5})"/>'
        s += "</g>"
    return s + '<path d="M26,56 Q36,62 46,56" stroke="#e8483a" stroke-width="3" fill="none" stroke-linecap="round"/>'


def icon_log():
    return (
        '<rect x="14" y="26" width="40" height="22" rx="3" fill="#b9814f" stroke="#6c4526" stroke-width="1.6"/>'
        '<ellipse cx="14" cy="37" rx="9" ry="11" fill="#d8a56f" stroke="#6c4526" stroke-width="1.6"/>'
        '<ellipse cx="14" cy="37" rx="5" ry="6.4" fill="none" stroke="#8c5c32" stroke-width="1.4"/>'
        '<ellipse cx="14" cy="37" rx="1.6" ry="2" fill="#8c5c32"/>'
        '<line x1="26" y1="30" x2="48" y2="30" stroke="#8c5c32" stroke-width="1.2" opacity=".6"/>'
        '<line x1="26" y1="40" x2="50" y2="40" stroke="#8c5c32" stroke-width="1.2" opacity=".6"/>'
    )


def icon_ore():
    return (
        poly([(14, 50), (18, 30), (30, 18), (46, 22), (56, 38), (52, 52)], "#7b7f99", "#33354a", 1.8)
        + poly([(18, 30), (30, 18), (46, 22), (34, 34)], "#b4b8d4", op=0.9)
        + poly([(30, 36), (36, 32), (40, 38), (34, 42)], "#ffb067", "#a85518", 1)
    )


def icon_spirit_stone():
    return (
        poly([(36, 12), (54, 28), (46, 52), (26, 52), (18, 28)], "#58b4ff", "#1f5fc0", 1.8)
        + poly([(36, 12), (54, 28), (36, 34)], "#d6f0ff", op=0.9)
        + poly([(36, 12), (18, 28), (36, 34)], "#9fd8ff", op=0.9)
        + poly([(36, 34), (46, 52), (26, 52)], "#2f7fe0", op=0.8)
    )


def icon_essence():
    s = poly([(36, 8), (50, 30), (36, 56), (22, 30)], "#e07be0", "#7a2f9a", 1.8)
    s += poly([(36, 8), (50, 30), (36, 30)], "#ffd1f3", op=0.9) + poly([(36, 8), (22, 30), (36, 30)], "#f3a3ec", op=0.9)
    s += '<path d="M54,14 l2,5 5,2 -5,2 -2,5 -2,-5 -5,-2 5,-2Z" fill="#ff8fe6" opacity=".95"/>'
    s += '<path d="M14,40 l1.4,3.4 3.4,1.4 -3.4,1.4 -1.4,3.4 -1.4,-3.4 -3.4,-1.4 3.4,-1.4Z" fill="#c05bd8" opacity=".9"/>'
    return s


def sprite_sky():
    rnd = random.Random(5)
    b = '<defs><linearGradient id="sky" x1="0" y1="0" x2="0" y2="1">'
    b += '<stop offset="0" stop-color="#1d2252"/><stop offset=".45" stop-color="#4b3f86"/>'
    b += '<stop offset=".75" stop-color="#c77aa0"/><stop offset="1" stop-color="#f6b383"/></linearGradient></defs>'
    b += '<rect width="256" height="512" fill="url(#sky)"/>'
    for _ in range(46):
        x, y, r = rnd.uniform(0, 256), rnd.uniform(0, 230), rnd.uniform(.5, 1.5)
        b += f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{r:.1f}" fill="#ffffff" opacity="{rnd.uniform(.35, .9):.2f}"/>'
    save("sky", 256, 512, b, scale=2)


def sprite_island_under():
    """Đáy đá của đảo nổi (hệ toạ độ: sx = x + 600, sy = -y - 280)."""
    W, H = 1200, 1100
    rock = "M40,40 L600,320 L1160,40 L1150,160 Q1060,420 820,640 Q700,780 600,860 Q500,780 380,640 Q140,420 50,160 Z"
    b = '<defs><linearGradient id="rk" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a7a66"/><stop offset=".5" stop-color="#5a5468"/><stop offset="1" stop-color="#2f3050"/></linearGradient>'
    b += '<clipPath id="cp"><path d="%s"/></clipPath></defs>' % rock
    b += f'<path d="{rock}" fill="url(#rk)" stroke="#2a2a44" stroke-width="3"/><g clip-path="url(#cp)">'
    rnd = random.Random(9)
    for i in range(9):  # vân đá
        y = 120 + i * 80
        b += f'<path d="M0,{y} Q300,{y + 60} 600,{y + 20} T1200,{y + 50}" stroke="#00000018" stroke-width="2" fill="none"/>'
        b += f'<path d="M0,{y + 8} Q300,{y + 68} 600,{y + 28} T1200,{y + 58}" stroke="#ffffff0c" stroke-width="1.5" fill="none"/>'
    b += '<path d="M40,40 L600,320 L1160,40 L1150,70 L600,350 L50,70Z" fill="#6bc267"/>'  # viền cỏ
    b += '</g>'
    for x, y, h in [(330, 560, 90), (470, 700, 110), (730, 690, 100), (860, 540, 80), (600, 790, 70)]:
        b += crystal(x, y, h, "glowJade", ("#bffff0", "#3fd2ad", "#1f8f78"))
    save("island_under", W, H, b, scale=1)


def main():
    tile("tile_grass_a", "url(#gGrass)", 1)
    tile("tile_grass_b", "url(#gGrass)", 2)
    tile("tile_path", "url(#gPath)", 3, tufts=False)

    save("town_hall", 256, 256, sprite_town_hall())
    save("field_linh_coc", 256, 256, sprite_field())
    save("lumber_linh_moc", 256, 256, sprite_lumber())
    save("ore_mine", 256, 256, sprite_ore_mine())
    save("spirit_mine", 256, 256, sprite_spirit_mine())
    save("hall_sword", 256, 256, sprite_hall(ROOF_RED, emblem_sword))
    save("hall_mage", 256, 256, sprite_hall(ROOF_PURPLE, emblem_orb))
    save("hall_body", 256, 256, sprite_hall(ROOF_ORANGE, emblem_fist))
    save("market_beast", 256, 256, sprite_market())
    save("warehouse", 256, 256, sprite_warehouse())
    save("tower_recruit", 256, 256, sprite_pagoda(2, ROOF_ORANGE, RED))
    save("hall_research", 256, 256, sprite_pagoda(2, ROOF_PURPLE, JADE))
    save("hospital", 256, 256, sprite_hospital())
    sprite_pond()

    sprite_formation()
    sprite_cloud()
    sprite_tree_pine()
    sprite_tree_peach()
    sprite_floating_crystal()
    sprite_lantern_post()
    sprite_sky()
    sprite_island_under()

    bubble("linh_coc", icon_rice())
    bubble("linh_moc", icon_log())
    bubble("quang_thiet", icon_ore())
    bubble("linh_thach", icon_spirit_stone())
    bubble("tinh_the", icon_essence())

    print("Xong:", len(os.listdir(PNG_DIR)), "file PNG trong", PNG_DIR)


if __name__ == "__main__":
    main()
