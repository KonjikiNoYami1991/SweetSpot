#!/usr/bin/env python3
"""Draws the pictures of the guides (docs/img/*.svg), in English and Italian. Screenshots are not made here."""
import math, pathlib
OUT = pathlib.Path(__file__).resolve().parent.parent / "docs" / "img"
BG, ROOM, LINE, INK, DIM = "#17191c", "#212529", "#454b52", "#f4f2ed", "#b3b8bd"
SPOT, FRONT, REAR, TOP, LOW = "#ff8a3d", "#f4f2ed", "#5cc68b", "#74b9ff", "#f2c14e"
FONT = "font-family=\"system-ui,-apple-system,'Segoe UI',Roboto,'Noto Sans',Helvetica,Arial,sans-serif\""
# Degrees from the front and distance from the listener, as the virtual room has them.
PLACE = {"FL": (-30, 1), "FR": (30, 1), "C": (0, 1), "LFE": (14, .68), "SL": (-100, 1), "SR": (100, 1), "BL": (-145, 1), "BR": (145, 1),
         "TFL": (-42, .5), "TFR": (42, .5), "TBL": (-138, .5), "TBR": (138, .5)}
SETS = [("2.0", "FL FR"), ("2.1", "FL FR LFE"), ("3.1", "FL C FR LFE"), ("4.0", "FL FR BL BR"), ("5.1", "FL C FR LFE SL SR"),
        ("7.1", "FL C FR LFE SL SR BL BR"), ("5.1.4", "FL C FR LFE SL SR TFL TFR TBL TBR"), ("7.1.4", "FL C FR LFE SL SR BL BR TFL TFR TBL TBR")]

def text(x, y, s, size=16, fill=INK, weight=400, anchor="start"):
    return f'<text x="{x:g}" y="{y:g}" font-size="{size}" fill="{fill}" font-weight="{weight}" text-anchor="{anchor}">{s}</text>'
def circle(x, y, r, fill, more=""): return f'<circle cx="{x:g}" cy="{y:g}" r="{r:g}" fill="{fill}" {more}/>'
def box(x, y, w, h, fill=ROOM, r=12, more=""): return f'<rect x="{x:g}" y="{y:g}" width="{w:g}" height="{h:g}" rx="{r}" fill="{fill}" {more}/>'
def line(d, c=LINE, w=2, more=""): return f'<path d="{d}" fill="none" stroke="{c}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round" {more}/>'
def polar(cx, cy, r, deg): a = math.radians(deg); return cx + r * math.sin(a), cy - r * math.cos(a)
def arc(cx, cy, r, a, b, c, w=2, more=""):
    (x0, y0), (x1, y1) = polar(cx, cy, r, a), polar(cx, cy, r, b)
    return line(f"M{x0:.1f} {y0:.1f}A{r:g} {r:g} 0 {int(b - a > 180)} 1 {x1:.1f} {y1:.1f}", c, w, more)
def arrow(x0, y0, x1, y1, c=SPOT, both=False, w=3):
    a = math.atan2(y1 - y0, x1 - x0); s = line(f"M{x0:g} {y0:g}L{x1:g} {y1:g}", c, w)
    for x, y, t in [(x1, y1, a)] + ([(x0, y0, a + math.pi)] if both else []):
        p = [(x - 10 * math.cos(t + k), y - 10 * math.sin(t + k)) for k in (.5, -.5)]
        s += line(f"M{p[0][0]:.1f} {p[0][1]:.1f}L{x:g} {y:g}L{p[1][0]:.1f} {p[1][1]:.1f}", c, w)
    return s
def speaker(name, x, y, k=1.0):
    """Shape as well as colour tells the kinds apart."""
    if name == "LFE": return box(x - 7 * k, y - 7 * k, 14 * k, 14 * k, LOW, 2)
    if name[0] == "T": return f'<path d="M{x:.1f} {y - 9 * k:.1f}l{9 * k:.1f} {9 * k:.1f}l{-9 * k:.1f} {9 * k:.1f}l{-9 * k:.1f} {-9 * k:.1f}z" fill="{TOP}"/>'
    if name[0] in "SB": return circle(x, y, 7.5 * k, "none", f'stroke="{REAR}" stroke-width="{4 * k:g}"')
    return circle(x, y, 9 * k, FRONT)
def listener(x, y, r=8): return circle(x, y, r, SPOT) + circle(x, y, r + 7, "none", f'stroke="{SPOT}" stroke-opacity=".4" stroke-width="2"')
def save(name, w, h, title, body):
    OUT.mkdir(exist_ok=True)
    (OUT / name).write_text(f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" {FONT}><title>{title}</title>{box(0, 0, w, h, BG, 20)}{body}</svg>\n', encoding="utf-8")

def hero(lang, lines, chips):
    cx, cy, s = 1010, 200, ""
    for r in (60, 105, 150): s += circle(cx, cy, r, "none", f'stroke="{LINE}" stroke-width="1.5" stroke-dasharray="2 7"')
    for n, (deg, d) in PLACE.items():
        x, y = polar(cx, cy, 150 * d, deg); s += speaker(n, x, y, 1.35)
        if d == 1:
            for i, o in ((26, .8), (38, .4)): s += arc(*polar(cx, cy, 150, deg), i, deg + 155, deg + 205, INK, 3, f'stroke-opacity="{o}"')
    s += listener(cx, cy, 20)
    s += text(70, 150, "Sweet Spot", 84, INK, 800)
    for i, t in enumerate(lines): s += text(74, 206 + 38 * i, t, 27, DIM)
    x = 74
    for t in chips:
        w = 11.2 * len(t) + 34
        s += box(x, 290, w, 44, ROOM, 22, f'stroke="{LINE}"') + text(x + w / 2, 319, t, 19, SPOT, 600, "middle"); x += w + 12
    save(f"hero.{lang}.svg", 1280, 400, "Sweet Spot", s)

def layouts(lang, title, legend):
    s, W, H = "", 230, 246
    for i, (name, chans) in enumerate(SETS):
        x, y = 24 + (i % 4) * (W + 14), 24 + (i // 4) * (H + 14); cx, cy = x + W / 2, y + 140
        s += box(x, y, W, H) + text(x + 16, y + 32, name, 21, INK, 700) + circle(cx, cy, 72, "none", f'stroke="{LINE}" stroke-width="1.5" stroke-dasharray="2 6"') + listener(cx, cy)
        for n in chans.split():
            deg, d = PLACE[n]; px, py = polar(cx, cy, 72 * d, deg); s += speaker(n, px, py)
            if d == 1: lx, ly = polar(cx, cy, 94, deg); s += text(lx, ly + 4, n, 12, DIM, 600, "middle")
    x, y = 32, 24 + 2 * (H + 14) + 20
    for n, t in zip(("FL", "SL", "TFL", "LFE"), legend): s += speaker(n, x + 8, y, .9) + text(x + 26, y + 5, t, 15, DIM); x += 52 + 8.3 * len(t)
    s += listener(x + 8, y, 6) + text(x + 28, y + 5, legend[4], 15, DIM)
    save(f"layouts.{lang}.svg", 1010, 594, title, s)

def field(lang, title, names, notes):
    s, W, H = "", 300, 300
    for i, (name, note) in enumerate(zip(names, notes)):
        x, y = 24 + (i % 3) * (W + 14), 24 + (i // 3) * (H + 14); cx, cy = x + W / 2, y + 157
        s += box(x, y, W, H) + text(x + 18, y + 32, name, 18, INK, 700) + text(x + 18, y + H - 16, note, 14, DIM)
        s += box(cx - 80, cy - 105, 160, 205, "none", 6, f'stroke="{LINE}" stroke-width="2"') + listener(cx, cy, 7)
        if i == 0:
            for dx in (-58, 58): s += circle(cx + dx, cy - 82, 8, INK, 'fill-opacity=".45"') + arrow(cx + dx * .75, cy - 82, cx + dx * .36, cy - 82)
            s += circle(cx, cy - 82, 12, SPOT)
        elif i == 1: s += arc(cx, cy, 62, -50, 50, INK, 7) + arrow(cx + 62, cy - 52, cx + 62, cy + 62, both=True) + arc(cx, cy + 92, 62, -50, 50, INK, 4, 'stroke-opacity=".35" stroke-dasharray="3 9"')
        elif i == 2:
            for k, o in ((0, .5), (1, .28), (2, .13)): s += box(cx - 56, cy - 92 + 62 * k, 112, 56, SPOT, 10, f'fill-opacity="{o}"')
            s += arrow(cx + 68, cy - 88, cx + 68, cy + 84) + listener(cx, cy, 7)
        elif i == 3: s += arc(cx, cy, 64, -45, 45, INK, 7) + arc(cx, cy, 64, -105, -52, SPOT, 5, 'stroke-dasharray="2 10"') + arc(cx, cy, 64, 52, 105, SPOT, 5, 'stroke-dasharray="2 10"') + arrow(*polar(cx, cy, 64, -100), cx - 62, cy + 24) + arrow(*polar(cx, cy, 64, 100), cx + 62, cy + 24)
        elif i == 4:
            for dx, r in ((-40, 7), (40, 34)): s += circle(cx + dx, cy - 58, r, SPOT, f'fill-opacity="{1 if r < 10 else .3}"')
            s += arrow(cx - 26, cy - 58, cx, cy - 58, INK, True, 2) + text(cx - 40, cy - 82, "+", 20, INK, 700, "middle") + text(cx + 40, cy - 51, "−", 22, INK, 700, "middle")
        else:
            for dy, c in ((-78, INK), (72, REAR)): s += circle(cx - 62, cy + dy, 8, c) + circle(cx + 62, cy + dy, 8, c) + arrow(cx - 42, cy + dy, cx + 42, cy + dy, SPOT, True)
    save(f"sound-field.{lang}.svg", 976, 662, title, s)

def chain(lang, title, steps, meter, skip):
    s, W, H = "", 184, 92
    for i, (a, b) in enumerate(steps):
        x, y = 24 + (i % 5) * (W + 30), 54 + (i // 5) * (H + 86)
        hot = i == 1
        s += box(x, y, W, H, ROOM, 12, f'stroke="{SPOT if hot else LINE}" stroke-width="{2.5 if hot else 1.5}"') + text(x + 14, y + 26, str(i + 1), 14, SPOT, 700) + text(x + 14, y + 52, a, 17, INK, 700) + text(x + 14, y + 74, b, 13, DIM)
        if i % 5 < 4: s += arrow(x + W + 5, y + H / 2, x + W + 24, y + H / 2, DIM, w=2.5)
    a, b, y = 24 + 2 * (W + 30), 24 + 4 * (W + 30) + W, 40
    s += line(f"M{a} {y + 6}V{y}H{b}V{y + 6}", LINE, 1.5) + text((a + b) / 2, y - 10, skip, 13, DIM, 400, "middle")
    mid, top = b - W / 2, 54 + H
    s += line(f"M{mid} {top + 6}V{top + 42}H{24 + W / 2}", DIM, 2.5) + arrow(24 + W / 2, top + 42, 24 + W / 2, top + 80, DIM, w=2.5)
    mx, my = 24 + 1 * (W + 30) + W + 15, 54 + H + 86 + H
    s += line(f"M{mx} {my - H / 2 + 12}V{my + 14}", REAR, 2, 'stroke-dasharray="2 6"') + text(mx, my + 32, meter, 14, REAR, 600, "middle")
    save(f"chain.{lang}.svg", 1088, 376, title, s)

if __name__ == "__main__":
    hero("en", ["Any source, on any speakers or headphones.", "Upmix, downmix and virtual surround."], ["2.0 → 5.1", "5.1 → 7.1.4", "7.1 → 2.0"])
    hero("it", ["Ogni sorgente, su ogni cassa o cuffia.", "Upmix, downmix e surround virtuale."], ["2.0 → 5.1", "5.1 → 7.1.4", "7.1 → 2.0"])
    layouts("en", "Where the speakers of each layout stand", ["Front", "Surround", "Height", "Subwoofer", "You"])
    layouts("it", "Dove stanno le casse di ogni disposizione", ["Anteriori", "Surround", "Altezza", "Subwoofer", "Tu"])
    field("en", "What each sound field control moves", ["Centre image", "Front / back shift", "Depth", "Circular wrap", "Focus", "Separation"],
          ["The middle moves to the centre speaker", "The whole scene moves", "The sound stretches to the back", "The front bends around you", "Sharp points or a soft cloud", "Left and right, front and rear apart"])
    field("it", "Cosa sposta ogni comando del campo sonoro", ["Immagine centrale", "Spostamento avanti / indietro", "Profondità", "Avvolgimento circolare", "Focalizzazione", "Separazione"],
          ["Il centro va alla cassa centrale", "Si sposta tutta la scena", "Il suono si allunga verso il retro", "Il fronte si piega attorno a te", "Punti netti o una nuvola morbida", "Sinistra e destra, davanti e dietro"])
    chain("en", "The path of the sound, in ten steps", [("Source", "which channels play"), ("Mix", "Upmix, Downmix, Matrix"), ("Stereo width", "Main tab"), ("Subwoofer", "Subwoofer tab"), ("Rear delay", "Upmix tab"),
          ("Constant volume", "Main tab"), ("Volume", "Main tab"), ("Virtual room", "headphones only"), ("Calibration", "each real speaker"), ("Limiter", "Main tab")], "Output meters", "Skipped by Matrix Mixer")
    chain("it", "Il percorso del suono, in dieci passi", [("Sorgente", "quali canali suonano"), ("Mix", "Upmix, Downmix, Matrix"), ("Ampiezza stereo", "scheda Principale"), ("Subwoofer", "scheda Subwoofer"), ("Ritardo posteriori", "scheda Upmix"),
          ("Volume costante", "scheda Principale"), ("Volume", "scheda Principale"), ("Stanza virtuale", "solo in cuffia"), ("Calibrazione", "ogni cassa reale"), ("Limiter", "scheda Principale")], "VU meter di uscita", "Saltati da Matrix Mixer")
