"""Draws the two character sets as SVG files the app can move.

    python tools/draw_sets.py

Every drawing is 240 x 260. The floor is at y = 250. Groups with a class are the
moving parts (see `motion` in app/src/puppet.rs) and turn about their data-pivot.
All characters are our own.
"""
import math
from pathlib import Path

ART = Path(__file__).resolve().parent.parent / "art"
K = "#241c26"
STROKE = 'fill="none" stroke-linecap="round" stroke-linejoin="round"'


# ---------- shapes ----------
def L(p, c, w, x=""): return f'<polyline points="{p}" stroke="{c}" stroke-width="{w}" {STROKE} {x}/>'
def D(d, c, w, x=""): return f'<path d="{d}" stroke="{c}" stroke-width="{w}" {STROKE} {x}/>'
def P(d, f, x=""): return f'<path d="{d}" fill="{f}" {x}/>'
def C(x, y, r, f, e=""): return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{f}" {e}/>'
def E(x, y, a, b, f, e=""): return f'<ellipse cx="{x}" cy="{y}" rx="{a}" ry="{b}" fill="{f}" {e}/>'
def R(x, y, w, h, r, f, e=""): return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{f}" {e}/>'
def G(t, s): return f'<g transform="{t}">{s}</g>'
def part(name, x, y, s): return f'<g class="{name}" data-pivot="{x} {y}">{s}</g>'
def soft(o): return f'opacity="{o}"'
def points(p): return [tuple(map(float, q.split(","))) for q in p.split()]


def eye(x, y, dot):
    return part("eye", x, y, part("pupil", x, y, dot))


def arm(side, p, c, hand, w=19, behind="", front="", cuff=None):
    """Shoulder, elbow, hand. The lower arm bends at the elbow."""
    a, b, h = p.split()
    (bx, by), (hx, hy) = points(b)[0], points(h)[0]
    n = math.hypot(hx - bx, hy - by)
    ux, uy = (hx - bx) / n, (hy - by) / n
    tip = f"{hx + ux * 8:.1f},{hy + uy * 8:.1f}"
    band = L(f"{hx - uy * w * .36:.1f},{hy + ux * w * .36:.1f} {hx + uy * w * .36:.1f},{hy - ux * w * .36:.1f}", cuff, 5) if cuff else ""
    shade = L(f"{b} {h}", "#000", w * .34, 'opacity=".10" transform="translate(0 %.1f)"' % (w * .28))
    lower = behind + L(f"{h} {tip}", hand, w - 3) + L(f"{b} {h}", c, w) + shade + band + front
    sx, sy = points(a)[0]
    return part("arm" + side, sx, sy, L(f"{a} {b}", c, w) + part("fore" + side, bx, by, lower))


def leg(side, p, c, shoe, w=23):
    """Hip, knee, foot. The shin bends at the knee."""
    a, b, h = p.split()
    (ax, ay), (bx, by), (x, y) = points(p)
    shin = L(f"{b} {h}", c, w) + L(f"{(bx + x) / 2:.0f},{(by + y) / 2:.0f} {h}", shoe, w + 1.5) + L(f"{x - 2},{y + 6} {x + 10},{y + 6}", shoe, 11)
    return part("leg" + side, ax, ay, L(f"{a} {b}", c, w) + part("shin" + side, bx, by, shin))


def figure(body):
    return E(120, 250, 66, 6, "#000", soft(.22)) + part("puppet", 120, 250, body)


# ---------- people ----------
def skull(sk, x=120, y=54):
    return (R(x - 8, y + 18, 16, 24, 6, sk) + P(f"M{x-8} {y+27} q8 7 16 -1 v6 q-8 6 -16 1z", "#000", soft(.14))
            + E(x - 22, y + 3, 4, 6, sk) + E(x + 22, y + 3, 4, 6, sk)
            + P(f"M{x-22} {y-6} q0 -22 22 -22 q22 0 22 22 v8 q-1 24 -22 29 q-21 -5 -22 -29z", sk)
            + P(f"M{x+6} {y+31} q15 -8 16 -29 v-8 q0 -10 -4 -15 q4 40 -12 52z", "#000", soft(.07)))


def eyes(x, y, look=0):
    dot = lambda ex: E(ex, y, 2.9, 3.6, K) + C(ex + .9, y - 1.3, .9, "#fff")
    return eye(x - 8 + look, y, dot(x - 8 + look)) + eye(x + 8 + look, y, dot(x + 8 + look))


def brows(x, y, look=0, brow=0, c=K):
    return D(f"M{x-13+look} {y-9.5} l9 {.6+1.3*brow} M{x+4+look} {y-8.9+1.3*brow} l9 {-.6-1.3*brow}", c, 2.6)


def nose(x, y, look=0): return D(f"M{x+look} {y+2} q3 5 -1 6", "#000", 2, soft(.22))


def mouth(x, y, m=2, lip="#7a3b34"):
    """Two mouths: one is shown while the character speaks."""
    return (part("shut", x, y, D(f"M{x-5} {y} q5 {3*m} 10 0", lip, 2.4))
            + part("open", x, y, P(f"M{x-6} {y-1} q6 2.500 12 0 q0 9 -6 9 q-6 0 -6 -9z", "#5a1f24") + P(f"M{x-3} {y+5.500} q3 -2.500 6 0 q-1 2.500 -3 2.500 q-2 0 -3 -2.500z", "#e07a72")))


def chest(c, d, l=72, r=168):
    return (P(f"M{l} 108 q4 -17 30 -19 l10 -3 q8 5 16 0 l10 3 q26 2 30 19 l-14 40 -2 22 h-64 l-2 -22z", c)
            + P(f"M120 90 q34 -2 {r-120} 18 l-14 40 -2 22 h-32z", d, soft(.28)))


def short(c, x=120): return P(f"M{x-23} 52 q-5 -30 23 -31 q30 -1 24 31 q-3 -12 -9 -15 q-16 4 -29 -1 q-7 5 -9 16z", c)


def glass(x, y, s=1):
    return G(f"translate({x} {y}) scale({s})", P("M-11 -16 h22 l-3 32 h-16z", "#eef8fa", soft(.95)) + P("M-10 -5 h20 l-2 20 h-16z", "#5fb0cb") + P("M-10 -5 h20 l-.3 3 h-19.500z", "#8fd0e2") + L("-6,-11 -4,10", "#fff", 2, soft(.7)))


# ---------- The Unbreakables ----------
def longview():
    s, t, gold, dark = "#8a5a3c", "#6d4a86", "#f2c14e", "#2f1e3f"
    cape = part("cape", 120, 94, P("M84 94 q-66 50 -76 126 q50 18 84 -6 l56 0 q36 22 84 2 q-14 -80 -76 -122z", "#fff6df")
                + P("M84 94 q-40 60 -44 128 q30 4 52 -8 l10 -110z", "#e8d9b4") + P("M160 98 q36 52 34 124 q-22 0 -46 -8 l-6 -106z", "#e8d9b4", soft(.6)))
    goggles = part("goggles", 120, 36, R(94, 29, 52, 14, 7, dark) + "".join(
        C(x, 36, 10, "#d8f0f4", f'stroke="{gold}" stroke-width="3.5"') + D(f"M{x-5} 34 q2 -4 6 -4", "#fff", 2.4) for x in (108, 132)))
    head = part("head", 120, 84, skull(s) + eyes(120, 57, 1) + brows(120, 57, 1, 1) + nose(120, 57, 1) + mouth(121, 71, 1) + short("#1d1720") + goggles)
    return figure(cape + leg("L", "106,164 92,204 84,234", "#4a315f", dark) + leg("R", "134,164 146,204 156,234", "#4a315f", dark)
                  + chest(t, dark) + R(86, 156, 68, 10, 3, gold) + R(113, 154, 14, 14, 4, "#fff6df")
                  + D("M100 118 q20 -20 40 0 q-20 20 -40 0z", gold, 4) + C(120, 118, 5, gold)
                  + arm("L", "80,108 60,138 84,158", t, dark, cuff=gold) + head + arm("R", "160,108 188,82 160,54", t, dark, cuff=gold))


def porter():
    s, t, d, gold = "#e3b48f", "#7d2740", "#54182a", "#e9b949"
    keys = part("keys", 76, 168, C(76, 172, 8, "none", f'stroke="{gold}" stroke-width="3"') + L("72,180 68,196", gold, 3) + L("77,181 78,199", gold, 3) + L("82,179 88,193", gold, 3)
                + L("68,196 72,198", gold, 3) + L("78,199 82,199", gold, 3))
    lamp = (part("fx", 188, 100, P("M194 92 L258 50 V158 L194 110z", "url(#beam)") + C(188, 100, 34, "#ffe9a8", soft(.30)))
            + C(188, 100, 20, "#ffe9a8", soft(.22)) + R(178, 86, 20, 28, 4, "#2b2f3f") + R(181, 90, 14, 20, 2, "#ffe9a8") + R(186, 90, 3, 20, 0, "#2b2f3f", soft(.5)) + D("M180 86 q8 -14 16 0", "#2b2f3f", 3))
    head = part("head", 120, 84, skull(s) + eyes(120, 58, 3) + brows(120, 58, 3, 0, "#8d857d") + nose(120, 58, 3)
                + P("M96 64 q4 24 24 25 q20 -1 24 -25 q-4 5 -9 5 q-6 -4 -15 -1 q-9 -3 -15 1 q-5 0 -9 -5z", "#d9d4cc") + D("M104 78 q3 6 8 8 M136 78 q-3 6 -8 8", "#b9b2a8", 2) + mouth(122, 74, 1)
                + R(94, 24, 52, 20, 5, t) + P("M126 24 h15 q5 0 5 5 v10 q0 5 -5 5 h-9 q2 -10 -6 -20z", d, soft(.7)) + P("M90 44 q30 -9 62 0 l6 6 q-34 -8 -70 0z", d) + R(94, 38, 52, 5, 0, gold))
    coat = P("M78 104 q-14 70 -22 122 q28 10 56 4 l8 -66 8 66 q28 6 56 -4 q-8 -52 -22 -122z", t) + P("M150 160 q18 34 22 68 l12 -2 q-8 -52 -22 -122z", d, soft(.5)) + D("M59 222 q26 8 51 4 M181 222 q-26 8 -51 4", gold, 2.5)
    return figure(leg("L", "108,166 104,204 102,234", "#2b2f3f", "#14161f") + leg("R", "132,166 136,204 138,234", "#2b2f3f", "#14161f") + coat + chest(t, d)
                  + P("M120 88 l-16 8 10 34 6 -10 6 10 10 -34z", "#f3ead8") + P("M116 96 h8 l3 5 -7 5 -7 -5z", K)
                  + "".join(C(x, y, 3.6, gold) for x in (106, 134) for y in (136, 152, 168)) + "".join(R(x, 97, 28, 8, 4, gold) for x in (66, 146))
                  + arm("L", "80,108 62,138 74,164", t, "#f3ead8", behind="", front=keys, cuff=gold) + head
                  + arm("R", "160,108 184,128 186,116", t, "#f3ead8", front=lamp + R(180, 112, 15, 9, 4.5, "#f3ead8"), cuff=None))


def commuter():
    s, t, gold, cream = "#f0c8a4", "#1f7d78", "#f2c14e", "#fff6df"
    lines = part("fx", 60, 170, "".join(L(f"{x},{y} {x+w},{y}", "#fff", 4, soft(.8)) for x, y, w in ((-12, 148, 40), (2, 166, 26), (-14, 206, 44), (8, 222, 30))))
    scarf = part("cape", 96, 96, P("M96 92 q-54 6 -92 -14 q14 30 -8 52 q56 24 106 -6z", cream) + P("M96 104 q-50 12 -90 0 q0 16 -10 26 q56 24 106 -6z", "#e8d9b4", soft(.7)))
    bag = part("bag", 154, 142, L("134,140 134,144", "#5b3a24", 6) + R(134, 140, 46, 34, 6, "#8f5a33") + R(134, 140, 46, 15, 6, "#6b4327") + C(157, 156, 3.5, gold) + D("M140 168 h34", "#6b4327", 1.6))
    head = part("head", 124, 84, G("translate(6 0)", skull(s) + brows(120, 56, 3, 1) + nose(120, 58, 4)
                + P("M94 50 q26 -9 52 0 l8 -6 -4 14 q-10 10 -20 3 q-10 -5 -20 0 q-10 6 -16 -11z", "#155c58")
                + "".join(part("eye", x, 55, E(x, 55, 5.2, 4.300, "#fff") + part("pupil", x, 55, C(x + 1.5, 55.3, 2.5, K))) for x in (112, 133)) + mouth(123, 70, 2)
                + P("M96 48 q-8 -28 20 -30 q34 -4 30 28 q-8 -10 -20 -10 q-18 0 -30 12z", "#a4502f") + D("M106 34 q8 -9 20 -8 M112 40 q8 -6 18 -5", "#c26a45", 2.4)))
    body = G("rotate(6 120 130)", chest(t, "#0c3f3d") + R(86, 154, 68, 10, 3, gold)) + D("M104 116 l8 -10 8 10 M104 128 l8 -10 8 10", gold, 4) + L("90,94 152,146", "#5b3a24", 7)
    return figure(lines + scarf + arm("R", "160,108 186,122 208,96", t, cream, cuff=gold) + leg("L", "112,162 78,186 34,182", "#155c58", cream) + leg("R", "130,162 164,190 176,232", "#155c58", cream)
                  + body + bag + arm("L", "80,108 54,122 62,150", t, cream, cuff=gold) + head)


def tomorrow():
    s, t, g = "#c79068", "#dfe6ea", "#14532f"
    ring = part("fx ring", 120, 120, C(120, 120, 104, "none", 'stroke="#fff" stroke-width="5" opacity=".55"')
                + "".join(L(" ".join(f"{120+r*math.cos(i*math.pi/6):.0f},{120+r*math.sin(i*math.pi/6):.0f}" for r in (94, 106)), "#fff", 5, soft(.85)) for i in range(12)))
    dial = C(120, 122, 19, "#fff", f'stroke="{g}" stroke-width="5"') + "".join(C(120 + 13 * math.cos(i * math.pi / 2), 122 + 13 * math.sin(i * math.pi / 2), 1.3, K) for i in range(4)) + part("hand", 120, 122, L("120,122 120,111", K, 3)) + part("hour", 120, 122, L("120,122 127,126", K, 3)) + C(120, 122, 2.4, g)
    cup = part("cup", 38, 74, G("translate(38 74) rotate(24)", P("M-9 -10 h18 l-3 22 h-12z", "#fff") + P("M2 -10 h7 l-3 22 h-5z", "#c9d3d8", soft(.7)) + P("M-8 -3 h16 l-1.200 8 h-13.600z", "#8f5a33") + R(-10, -14, 20, 5, 2, "#6b4327")) + C(58, 58, 3, "#8f5a33") + C(66, 66, 2.2, "#8f5a33") + C(62, 48, 1.8, "#8f5a33"))
    head = part("head", 120, 84, skull(s) + eyes(120, 57, 2) + brows(120, 57, 2) + nose(120, 57, 2) + mouth(122, 71, 2)
                + P("M95 52 q-4 -34 30 -33 q28 2 20 30 q-6 -12 -16 -12 l6 -8 q-26 0 -40 23z", "#3a2a26") + P("M95 48 q0 -14 8 -20 l3 14z", "#fff"))
    finger = C(209, 76, 9, g) + L("209,72 209,57", g, 6)
    return figure(ring + cup + leg("L", "110,164 90,198 82,234", t, g) + leg("R", "130,164 152,196 160,232", t, g) + chest(t, "#8fa3ad") + R(86, 156, 68, 10, 3, g)
                  + P("M72 108 q6 -16 30 -19 l-12 34z M168 108 q-6 -16 -30 -19 l12 34z", g) + dial + arm("L", "80,108 58,136 68,164", t, g, cuff=g) + head
                  + arm("R", "160,108 190,112 204,86", t, g, front=finger, cuff=g))


def refill():
    s, t, cream = "#5d3a29", "#2f5f9e", "#f7f2e8"
    tank = (R(66, 78, 108, 88, 22, "#e8f6f9", 'stroke="#7fb3c4" stroke-width="4"') + part("slosh", 120, 140, P("M69 116 q25 -10 51 0 t51 0 v28 q0 20 -20 20 h-62 q-20 0 -20 -20z", "#3f97bd") + D("M71 116 q25 -10 49 0 t49 0", "#8fd0e2", 3))
            + C(80, 134, 3, "#8fd0e2") + C(162, 128, 2.5, "#8fd0e2") + C(86, 148, 2, "#8fd0e2"))
    head = part("head", 120, 84, P("M88 70 q-8 -54 32 -54 q40 0 32 54 q-2 24 -32 28 q-30 -4 -32 -28z", t) + P("M130 17 q30 6 22 53 q-2 24 -32 28 q26 -20 24 -48 q0 -20 -14 -33z", "#173558", soft(.45))
                + E(120, 56, 23, 27, s) + eyes(120, 56) + brows(120, 56) + nose(120, 56) + mouth(120, 70, 3, "#c0605a"))
    wave = part("fx wave", 120, 252, P("M4 250 q8 -26 42 -26 q36 18 70 0 q36 -22 68 0 q42 0 52 26 q-12 10 -116 10 q-104 0 -116 -10z", "#5fb0cb", soft(.78)) + D("M16 236 q10 -12 30 -12 q36 18 70 0 q36 -22 68 0 q28 0 40 12", "#eef8fa", 4) + D("M60 244 q14 6 28 0 M140 242 q14 6 28 0", "#d2eef2", 3))
    return figure(tank + leg("L", "108,164 98,204 90,234", "#1d3f6b", cream) + leg("R", "132,164 142,204 150,234", "#1d3f6b", cream) + chest(t, "#173558") + R(86, 156, 68, 10, 3, cream)
                  + P("M120 102 q19 24 0 35 q-19 -11 0 -35z", cream) + D("M80 96 q-4 30 4 60 M160 96 q4 30 -4 60", "#7fb3c4", 5) + arm("L", "80,108 58,136 84,158", t, cream, cuff=cream) + head
                  + arm("R", "160,108 188,130 188,108", t, cream, front=part("prop", 188, 100, glass(190, 88, 1.35)) + L("182,103 197,103", cream, 7)) + wave)


def voltage():
    s, t, o, dk = "#d9a37c", "#3a3f4c", "#ff8a2a", "#e06a10"
    bolt = lambda x, y, k: part("bolt", x, y, P(f"M{x} {y} l{14*k} {-26*k} l{-2*k} {17*k} l{12*k} 0 l{-18*k} {30*k} l{4*k} {-20*k}z", "#fff3b0"))
    plug = lambda x, y: R(x - 5, y - 4, 10, 9, 2, "#cfd6db") + L(f"{x-2},{y-4} {x-2},{y-8}", "#cfd6db", 1.8) + L(f"{x+2},{y-4} {x+2},{y-8}", "#cfd6db", 1.8)
    lock = lambda name, d, c, x, y: part(name, 120, 34, D(d, c, 8) + plug(x, y))
    hair = lock("hairA", "M110 28 q-14 -26 -36 -18", dk, 74, 10) + lock("hairB", "M136 32 q26 -16 44 2 q8 8 18 4", dk, 200, 38) + lock("hairA", "M104 34 q-26 -20 -46 -4 q-10 10 -18 6", o, 40, 36) + lock("hairB", "M128 26 q6 -26 32 -16", o, 162, 10)
    head = part("head", 120, 84, hair + skull(s) + eyes(120, 57) + brows(120, 57, 0, 1) + nose(120, 57) + mouth(120, 71, 2, "#a8322d") + P("M97 52 q-4 -32 24 -32 q28 0 23 32 q-8 -14 -24 -15 q-15 1 -23 15z", o) + D("M106 34 q6 -8 14 -8 M126 27 q8 2 10 9", "#ffb06a", 2.4))
    phone = G("translate(38 66) rotate(-12)", R(-10, -17, 20, 32, 4, "#14161f") + R(-7, -13, 14, 23, 2, "#7fe0a4") + P("M1 -10 l-5 9 h4 l-1 7 5 -9 h-4z", "#14161f")) + L("30,82 48,79", o, 7)
    return figure(part("fx", 120, 130, bolt(14, 170, 1.3) + bolt(204, 100, 1.1) + bolt(196, 210, .9)) + leg("L", "108,164 90,200 78,234", t, o) + leg("R", "132,164 148,200 162,234", t, o) + chest(t, "#1c1f28")
                  + D("M120 94 v18 h-13 l10 13 v14 M120 112 h13 l-7 14", o, 4) + R(86, 156, 68, 10, 3, o) + arm("R", "160,108 184,136 158,158", t, o, cuff=o) + head
                  + arm("L", "80,108 50,118 42,90", t, o, front=phone))


def reach():
    s, t, dark, hair = "#c88f63", "#d9694c", "#2c3844", "#3a2a26"
    bulb = part("prop", 120, 6, part("fx", 120, 6, C(120, 6, 30, "#fff3b0", soft(.45)) + "".join(L(" ".join(f"{120+r*math.cos(a):.0f},{6+r*math.sin(a):.0f}" for r in (24, 34)), "#fff3b0", 4) for a in [i * math.pi / 4 for i in range(8)]))
                + C(120, 6, 13, "#fff3b0") + D("M116 8 l2 -5 2 4 2 -4 2 5", "#d9a93a", 1.6) + R(113, 16, 14, 7, 2, "#a9b2b8") + L("114,20 126,20", "#7d878e", 1.5))
    head = part("head", 120, 90, G("translate(0 6)", skull(s) + eyes(120, 57) + brows(120, 57) + nose(120, 57) + P("M98 60 q1 26 22 28 q21 -2 22 -28 q-4 8 -8 9 q-14 -5 -28 0 q-4 -1 -8 -9z", hair) + mouth(120, 74, 2, "#e0a08a") + short(hair)))
    return figure(leg("L", "106,164 100,204 96,234", "#8f3d2a", dark, 25) + leg("R", "134,164 140,204 144,234", "#8f3d2a", dark, 25) + chest(t, "#7d2f1e", 68, 172) + R(84, 156, 72, 10, 3, dark) + R(112, 154, 16, 14, 4, "#f3ead8")
                  + D("M120 138 v-30 M108 119 l12 -12 12 12", "#fff", 6) + bulb + arm("L", "80,106 56,66 88,32", t, dark, 21, cuff="#f3ead8") + arm("R", "160,106 184,66 152,32", t, dark, 21, cuff="#f3ead8") + head)


def paperweight():
    g, d = "#8fd0c4", "#4f9f95"
    flower = lambda name, x, y, r, c, stem: part(name, *stem[1], D(stem[0], "#2f7a4f", 4) + "".join(C(round(x + r * math.cos(i * 1.2566), 1), round(y + r * math.sin(i * 1.2566), 1), r * .72, c) for i in range(5)) + C(x, y, r * .6, "#ffe08a"))
    lid = lambda x: part("eye", x, 112, C(x, 112, 10, "#fff") + part("pupil", x, 112, C(x, 113.5, 5.2, K) + C(x + 1.8, 111.500, 1.6, "#fff")) + P(f"M{x-10.6} 112 a10.600 10.600 0 0 1 21.200 0 q-10.600 -4.500 -21.200 0z", d))
    head = part("head", 120, 130, lid(100) + lid(140) + part("shut", 120, 136, D("M108 136 q12 6 24 0", K, 3.5)) + part("open", 120, 136, P("M108 134 q12 4 24 0 q0 14 -12 14 q-12 0 -12 -14z", K) + E(120, 144, 6, 3, "#e07a72")))
    coffee = part("fx coffee", 20, 232, G("translate(16 226)", P("M-14 -12 h28 l-4 28 h-20z", "#fff") + P("M-13 -5 h26 l-1.500 10 h-23z", "#8f5a33") + R(-16, -16, 32, 6, 3, "#6b4327")) + D("M10 200 q-6 -7 0 -14 q6 -7 0 -14 M24 200 q-6 -7 0 -14 q6 -7 0 -14", "#fff", 3.5, soft(.8)))
    papers = P("M22 240 h76 l-6 12 h-76z", "#fff") + P("M26 234 h72 l-5 9 h-72z", "#f3eef2") + L("34,238 78,238", "#c9c3cc", 2) + L("30,247 66,247", "#c9c3cc", 2)
    body = P("M34 170 q0 -116 86 -120 q86 4 86 120 q0 52 -34 60 h-104 q-34 -8 -34 -60z", g) + P("M150 58 q56 22 56 112 q0 52 -34 60 h-30 q44 -20 40 -82 q-2 -56 -32 -90z", d, soft(.35)) + P("M50 178 q4 40 30 44 h80 q26 -4 30 -44 q-70 26 -140 0z", d, soft(.7))
    flowers = flower("bloom", 82, 184, 6.5, "#6d4a86", ("M92 212 q-10 -14 -10 -26", (92, 212))) + flower("bloom", 161, 182, 7, "#f2c14e", ("M150 212 q8 -14 10 -26", (150, 212))) + flower("bloom", 120, 172, 9, "#e8674a", ("M120 214 q-4 -20 0 -36", (120, 214)))
    shine = D("M58 134 q8 -54 46 -66", "#fff", 9, soft(.75)) + C(56, 154, 5, "#fff", soft(.75)) + D("M188 196 q-4 14 -16 20", "#fff", 5, soft(.45))
    return figure(part("legL", 92, 226, L("92,222 88,240", d, 26)) + part("legR", 148, 226, L("148,222 152,240", d, 26)) + part("armL", 58, 150, L("58,150 34,186", d, 24) + C(33, 192, 15, d)) + part("armR", 182, 150, L("182,150 206,186", d, 24) + C(207, 192, 15, d))
                  + body + flowers + shine + head + papers + coffee)


# ---------- the animals ----------
def calm_eye(x, y, r, lid, iris=None, look=0):
    """White, pupil and a half-closed lid."""
    e = r + .6
    inner = (C(x + look, y + r * .1, r * .74, iris) if iris else "") + C(x + look, y + r * .12, r * .52, K) + C(x + look + r * .18, y - r * .1, r * .17, "#fff")
    return part("eye", x, y, C(x, y, r, "#fff") + part("pupil", x, y, inner) + P(f"M{x-e} {y} a{e} {e} 0 0 1 {2*e} 0 q{-e} {-r*.45} {-2*e} 0z", lid))


def eagle():
    b, d, w, y = "#6b4a35", "#523626", "#f7f2e8", "#efb02e"
    feathers = lambda s: P(f"M0 0 q{s*30} -52 {s*84} -58 q-2 14 {s*-8} 20 q{s*8} 2 {s*10} 8 q{s*-6} 12 {s*-18} 14 q{s*8} 4 {s*8} 10 q{s*-10} 10 {s*-22} 9 q{s*4} 5 {s*2} 10 q{s*-28} 14 {s*-56} 12z", b) + D(f"M{s*14} -12 q{s*22} -22 {s*48} -26 M{s*16} 0 q{s*20} -12 {s*42} -13", d, 3)
    wing = lambda s, x: part("wing" + ("L" if s < 0 else "R"), x, 112, G(f"translate({x} 112)", feathers(s)))
    screen = (R(58, 176, 124, 62, 7, "#2c3844") + R(64, 182, 112, 50, 3, "#8fb7c4") + P("M150 182 h23 q3 0 3 3 v44 q0 3 -3 3 h-48z", "#fff", soft(.12)) + R(108, 238, 24, 8, 2, "#1f2932") + R(88, 244, 64, 6, 3, "#2c3844")
              + L("78,196 130,196", "#fff", 4, soft(.7)) + L("78,208 150,208", "#fff", 4, soft(.5)) + L("78,220 112,220", "#fff", 4, soft(.5)))
    body = (P("M84 160 q-18 26 -10 44 l14 -10 8 12 12 -34z", d) + P("M82 96 q-14 40 6 74 q20 14 48 2 q30 -24 18 -76z", b) + "".join(D(f"M{x} {q} q5 5 10 0", d, 2.4, soft(.7)) for x, q in ((116, 132), (130, 128), (122, 144), (136, 142), (116, 156), (130, 156)))
            + P("M80 100 q-20 36 -4 80 q22 -6 34 -30 q10 -24 2 -48z", d) + D("M78 128 q12 4 24 -4 M76 146 q12 4 24 -6 M78 162 q9 2 16 -4", b, 3)
            + L("112,172 112,178", y, 7) + L("134,170 134,178", y, 7) + L("104,178 120,178", y, 5) + L("126,178 142,178", y, 5))
    beak = "M136 56 q30 -4 38 20 q0 14 -8 18 q-2 -10 -12 -11 q-12 1 -20 -2z"
    head = part("head", 112, 104, P("M78 104 l8 10 8 -6 8 12 10 -8 10 12 9 -10 10 8 6 -12 9 2 q4 -40 -14 -58 q-24 -20 -46 -2 q-20 18 -18 52z", w) + D("M88 92 l5 7 M100 98 l4 7 M114 98 l4 7 M92 74 l4 6", "#ddd4c2", 2.6)
                + part("shut", 138, 72, P(beak, y) + D("M138 72 q14 4 30 2", "#b97c14", 2.5)) + part("open", 138, 72, P("M138 76 q14 6 22 18 q-14 4 -24 -8z", "#c98a1c") + P("M136 56 q30 -4 38 20 q0 12 -6 18 q-2 -14 -14 -17 q-10 -2 -20 0z", y))
                + D("M150 62 h5", "#b97c14", 2.4) + part("eye", 124, 64, C(124, 64, 7, "#f4c64f") + part("pupil", 124, 64, C(125, 64, 3.8, K) + C(126.300, 62.600, 1.2, "#fff"))) + P("M106 53 q14 -3 28 8 l-2 4 q-12 -9 -26 -7z", d))
    return figure(part("fx", 118, 112, wing(-1, 96) + wing(1, 140)) + screen + body + head)


def dog():
    c, d, l, red = "#c98a52", "#8f5a33", "#f3dfc4", "#d9694c"
    head = part("head", 122, 120, P("M80 76 q-4 -44 42 -44 q46 0 42 44 q2 50 -42 52 q-44 -2 -42 -52z", c) + P("M112 34 q10 -4 20 0 l4 40 q-14 -8 -28 0z", l)
                + part("earL", 88, 44, P("M88 40 q-32 -6 -34 34 q0 26 16 28 q14 -8 20 -40z", d) + D("M66 62 q-3 14 2 28", "#734525", 2.6)) + part("earR", 156, 44, P("M156 40 q32 -6 34 34 q0 26 -16 28 q-14 -8 -20 -40z", d) + D("M178 62 q3 14 -2 28", "#734525", 2.6))
                + E(122, 97, 24, 19, l) + calm_eye(104, 72, 8, d) + calm_eye(140, 72, 8, d) + D("M96 58 q8 -5 15 0 M133 58 q8 -5 15 0", d, 3)
                + part("open", 122, 110, P("M108 104 q14 8 28 0 q0 20 -14 20 q-14 0 -14 -20z", "#4a1f22") + P("M115 114 q7 -4 14 0 q0 12 -7 12 q-7 0 -7 -12z", "#e58a80"))
                + P("M112 86 q10 -6 20 0 q-2 10 -10 11 q-8 -1 -10 -11z", K) + C(118, 87.500, 1.6, "#fff", soft(.8)) + part("shut", 122, 104, L("122,97 122,103", K, 2.4))
                + "".join(C(x, q, 1.1, d) for x, q in ((106, 96), (110, 101), (138, 96), (134, 101))) + D("M88 104 q34 14 68 0", red, 7) + part("lead", 156, 104, D("M156 104 q30 10 22 52 q-6 22 -26 14 q-10 -12 6 -22", red, 5)) + D("M88 104 q-8 4 -8 14", red, 5))
    return figure(part("tail", 70, 226, D("M70 228 q-38 -8 -32 -46", c, 13) + D("M38 186 v-4", l, 11)) + P("M78 130 q-26 46 -18 112 h84 q14 -60 0 -112z", c) + P("M104 136 q-8 50 4 104 h28 q10 -52 0 -104z", l) + P("M132 132 q14 50 4 110 h8 q14 -60 0 -112z", d, soft(.3))
                  + E(82, 222, 24, 24, c) + D("M62 218 q4 -18 22 -18", d, 3) + E(76, 246, 18, 7, l)
                  + part("legL", 106, 176, R(98, 170, 17, 74, 8, c) + E(108, 246, 14, 7, l) + D("M104 246 v4 M111 246 v4", d, 1.8)) + part("legR", 138, 176, R(130, 170, 17, 74, 8, c) + E(142, 246, 14, 7, l) + D("M138 246 v4 M145 246 v4", d, 1.8))
                  + P("M82 122 q38 22 78 0 l2 14 q-42 20 -82 0z", "#2f7f79") + C(122, 146, 7, "#efb02e") + C(122, 146, 3, "#c98a1c") + head)


def elephant():
    c, d, p, lt, ivory = "#93a1ad", "#74828f", "#d9b3ad", "#a3b0bc", "#f7f2e8"
    ears = (part("earL", 80, 76, P("M82 50 q-66 -28 -70 30 q0 54 46 60 q26 -8 34 -40z", d) + P("M78 62 q-44 -16 -50 22 q2 36 32 42 q18 -8 24 -30z", p) + D("M46 76 q6 14 20 18 M42 94 q8 10 20 12", "#c39a94", 2.4))
            + part("earR", 160, 76, P("M158 50 q66 -28 70 30 q0 54 -46 60 q-26 -8 -34 -40z", d) + P("M162 62 q44 -16 50 22 q-2 36 -32 42 q-18 -8 -24 -30z", p) + D("M194 76 q-6 14 -20 18 M198 94 q-8 10 -20 12", "#c39a94", 2.4)))
    trunk = part("trunk", 120, 104, D("M120 104 q0 54 14 72 q16 16 32 2", d, 30) + D("M120 98 q0 60 14 78 q16 16 32 2", lt, 25) + D("M110 116 q9 4 19 0 M111 132 q9 4 20 0 M114 148 q10 3 20 -2 M121 164 q9 1 16 -7 M136 178 q6 -3 8 -10", d, 2.6)
                 + part("prop", 174, 166, glass(174, 160, 1.25)) + D("M160 178 q10 4 18 -4", lt, 13)
                 + part("fx", 174, 130, "".join(P(f"M{x} {y} q{r} {r*1.5} 0 {r*2.1} q{-r} {-r*.6} 0 {-r*2.1}z", "#5fb0cb") for x, y, r in ((160, 118, 8), (176, 102, 10), (192, 120, 8)))))
    head = part("head", 120, 110, ears + P("M72 84 q-2 -54 48 -54 q50 0 48 54 q-2 44 -48 48 q-46 -4 -48 -48z", c) + P("M140 36 q28 10 28 48 q-2 44 -48 48 q34 -20 34 -52 q0 -26 -14 -44z", d, soft(.28))
                + D("M112 34 q2 -8 -2 -12 M120 33 v-13 M128 34 q-2 -8 2 -12", d, 2.6) + calm_eye(98, 80, 7.5, d) + calm_eye(142, 80, 7.5, d) + D("M86 66 q10 -6 20 0 M134 66 q10 -6 20 0", d, 3.5)
                + part("shut", 98, 112, D("M90 106 q5 9 16 8", d, 3.2)) + part("open", 98, 112, P("M88 104 q6 7 20 6 q0 16 -10 15 q-10 -2 -10 -21z", "#5a2a30") + P("M94 118 q6 -5 11 0 q-2 6 -6 6 q-4 -1 -5 -6z", "#d98a83"))
                + P("M96 116 q-8 18 -4 28 q10 -4 14 -22z", ivory) + P("M144 116 q8 18 4 28 q-10 -4 -14 -22z", ivory) + trunk)
    body = (part("tail", 178, 160, D("M176 156 q20 18 14 44", d, 5) + P("M184 196 q8 6 6 18 q-8 -2 -10 -14z", K)) + P("M68 128 q-16 60 -8 118 h34 l4 -34 h44 l4 34 h34 q8 -58 -8 -118z", c) + P("M150 128 h22 q16 60 8 118 h-18 q4 -70 -12 -118z", d, soft(.3)) + P("M98 212 q22 -10 44 0 l1 6 h-46z", d, soft(.5))
            + "".join(E(x, 243, 5, 4, "#f1ece4") for x in (68, 78, 88, 154, 164, 174)))
    return figure(body + head)


def cat():
    c, d, l = "#e39a4e", "#bf7430", "#fbeedd"
    tail = part("tail", 184, 124, D("M184 122 q28 -16 16 -54 q-6 -16 -18 -10", c, 13) + "".join(L(q, d, 6) for q in ("196,104 207,108", "197,86 208,86", "192,68 201,62")))
    body = (P("M62 192 q24 -4 42 -30 q28 -58 74 -62 q30 2 28 44 q-2 26 -10 44 l-34 4 q-20 -4 -36 10 q-30 28 -66 18 q-14 -10 2 -28z", c) + P("M108 200 q22 -10 40 -8 q-16 6 -32 20 q-26 18 -66 12 q34 -4 58 -24z", l, soft(.8))
            + "".join(D(q, d, 5) for q in ("M140 112 q6 12 2 24", "M158 104 q6 14 2 28", "M176 102 q6 14 2 26", "M122 132 q6 10 3 20")))
    back = L("164,172 158,208 162,240", d, 19) + E(156, 245, 15, 7, l) + L("184,170 188,206 184,240", c, 21) + E(178, 245, 16, 7, l) + D("M172 245 v4 M180 245 v4 M151 245 v4 M158 245 v4", d, 1.8)
    front = part("reach", 100, 212, L("104,222 74,240 46,244", d, 17) + E(42, 246, 12, 7, l) + L("96,212 54,232 24,240", c, 18) + E(20, 242, 13, 8, l) + D("M14 242 v4 M21 243 v4 M38 246 v4 M44 246 v4", d, 1.8))
    ears = P("M42 154 l-2 -30 24 16z", c) + P("M106 154 l4 -30 -24 16z", c) + P("M47 146 l-1 -13 11 8z", "#d98a83") + P("M101 146 l3 -13 -12 8z", "#d98a83")
    head = part("head", 90, 196, G("translate(0 -4)", ears + P("M36 170 q2 -36 38 -36 q36 0 38 36 q0 32 -38 34 q-38 -2 -38 -34z", c) + D("M74 136 v12 M62 138 l3 10 M86 138 l-3 10 M40 176 l8 1 M108 176 l-8 1", d, 4.5)
                + calm_eye(58, 168, 8, d, "#9cbf5a") + calm_eye(90, 168, 8, d, "#9cbf5a") + E(74, 186, 18, 13, l)
                + part("open", 74, 188, P("M66 188 q8 4 16 0 q0 13 -8 13 q-8 0 -8 -13z", "#5a2a30") + P("M70 196 q4 -3 8 0 q-1 4 -4 4 q-3 0 -4 -4z", "#e58a80")) + P("M69 179 h10 l-5 6z", "#c2605a") + part("shut", 74, 186, D("M74 185 q-2 6 -8 5 M74 185 q2 6 8 5", K, 2.2))
                + D("M52 184 l-22 -4 M52 190 l-20 4 M96 184 l22 -4 M96 190 l20 4", "#fff", 1.8)))
    return figure(tail + back + body + front + head)


DEFS = '<defs><linearGradient id="beam"><stop offset="0" stop-color="#ffe9a8" stop-opacity=".6"/><stop offset="1" stop-color="#ffe9a8" stop-opacity="0"/></linearGradient></defs>'

SETS = {
    "unbreakables": dict(longview=longview, porter=porter, commuter=commuter, tomorrow=tomorrow, refill=refill, voltage=voltage, reach=reach, paperweight=paperweight),
    "animals": dict(eagle=eagle, dog=dog, elephant=elephant, cat=cat),
}

if __name__ == "__main__":
    for name, cast in SETS.items():
        (ART / name).mkdir(parents=True, exist_ok=True)
        for who, draw in cast.items():
            (ART / name / f"{who}.svg").write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 260">{DEFS if who == "porter" else ""}{draw()}</svg>\n', encoding="utf-8")
            print(f"art/{name}/{who}.svg")
