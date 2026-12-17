#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (dark premium UI mock,
reflecting the real page palette/hero). Requires Pillow; not used at runtime."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CFG = {'num': '1011', 'title': 'Ocean Guide', 'subtitle': 'ARA 1011 · decision trail · EN / PT / ES', 'bg': '#06141a', 'panel': '#0c2229', 'accent': '#2dd4bf', 'accent2': '#e7c873', 'hero': 'trail', 'nodes': [['Fishing', 'score 100 · GO'], ['Diving', 'score 84 · GO'], ['Conservation', 'score 100 · GO'], ['Navigation', 'score 100 · GO']], 'verdict': 'GO — conditions within comfortable limits', 'verdict_sub': 'wind 20 km/h · waves 1.0 m · current 0.6 kn · visibility 8 km'}

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def hx(c):
    return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))

def blend(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))

def frame(W, H, phase):
    bg, panel = hx(CFG["bg"]), hx(CFG["panel"])
    acc, acc2, txt, mut = hx(CFG["accent"]), hx(CFG["accent2"]), (232, 238, 245), (148, 163, 184)
    img = Image.new("RGB", (W, H), bg)
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):  # vertical gradient wash
        d.line([(0, y), (W, y)], fill=blend(bg, blend(bg, acc, 0.16), y / H))
    d.ellipse([W*0.62, -H*0.35, W*1.15, H*0.35], fill=acc + (26,))
    d.ellipse([-W*0.18, H*0.62, W*0.30, H*1.25], fill=acc2 + (22,))
    m = int(W * 0.045)
    # header: logo chip + title + language pills
    d.rounded_rectangle([m, m, m+54, m+54], 14, fill=panel, outline=acc, width=2)
    d.text((m+27, m+27), CFG["num"], font=font(17, True), fill=acc, anchor="mm")
    d.text((m+70, m+4), CFG["title"], font=font(30, True), fill=txt)
    d.text((m+70, m+40), CFG["subtitle"], font=font(16), fill=mut)
    px = W - m - 3*62
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = px + i*62
        on = (i == int(phase*3) % 3)
        d.rounded_rectangle([x, m+6, x+52, m+40], 17, fill=acc if on else panel,
                            outline=acc if on else (70, 85, 105), width=1)
        d.text((x+26, m+23), lab, font=font(15, True), fill=(10, 14, 18) if on else mut, anchor="mm")
    top = m + 84
    hero = CFG["hero"]
    if hero == "matrix":
        labels, rows = CFG["rows"], CFG["cells"]
        cw = (W - 2*m - 170) / 4
        for j, lab in enumerate(labels):
            d.text((m+170+cw*j+cw/2, top+12), lab, font=font(15, True), fill=mut, anchor="mm")
        for i, (name, vals) in enumerate(rows):
            y = top + 34 + i*86
            d.text((m, y+34), name, font=font(17, True), fill=txt, anchor="lm")
            for j, v in enumerate(vals):
                x = m + 170 + cw*j
                col = (52, 211, 153) if v < 40 else (251, 191, 36) if v < 70 else (248, 113, 113)
                pulse = 0.75 + 0.25*math.sin(phase*6.28 + i + j)
                d.rounded_rectangle([x+6, y, x+cw-6, y+72], 16, fill=panel, outline=col, width=2)
                d.ellipse([x+20, y+14, x+38, y+32], fill=tuple(round(c*pulse) for c in col))
                d.text((x+cw/2+12, y+36), str(v), font=font(30, True), fill=txt, anchor="mm")
    elif hero == "curve":
        x0, y0, x1, y1 = m, top+10, W-m, H-m-90
        d.rounded_rectangle([x0, y0, x1, y1], 20, fill=panel, outline=(70, 85, 105))
        for g in range(1, 4):
            yy = y0 + (y1-y0)*g/4
            d.line([(x0+24, yy), (x1-24, yy)], fill=(60, 74, 92), width=1)
        for series, col in ((CFG["series1"], acc), (CFG["series2"], acc2)):
            pts = []
            n = len(series)
            reveal = max(2, int(n * min(1.0, phase*1.15)))
            for i, v in enumerate(series[:reveal]):
                pts.append((x0+40+(x1-x0-80)*i/(n-1), y1-30-(y1-y0-70)*v/100))
            d.line(pts, fill=col, width=5, joint="curve")
            for p in pts[::4]:
                d.ellipse([p[0]-6, p[1]-6, p[0]+6, p[1]+6], fill=col)
        d.text((x0+28, y0+16), CFG["series1_label"], font=font(16, True), fill=acc)
        d.text((x0+28, y0+42), CFG["series2_label"], font=font(16, True), fill=acc2)
        for i, (lab, val) in enumerate(CFG["sliders"]):
            x = m + i*(W-2*m)/3
            d.text((x, H-m-72), lab, font=font(15), fill=mut)
            d.rounded_rectangle([x, H-m-44, x+(W-2*m)/3-30, H-m-34], 5, fill=(60, 74, 92))
            t = 0.25 + 0.6*abs(math.sin(phase*3.14 + i*1.1))
            d.ellipse([x+t*((W-2*m)/3-30)-11, H-m-50, x+t*((W-2*m)/3-30)+11, H-m-28], fill=acc)
            d.text((x, H-m-22), val, font=font(16, True), fill=txt)
    elif hero == "buoys":
        cards = CFG["cards"]
        cw = (W - 2*m - 3*18) / 4
        for i, (name, big, unit, status) in enumerate(cards):
            x = m + i*(cw+18); y = top + (26 if i % 2 else 0)
            d.rounded_rectangle([x, y, x+cw, y+210], 20, fill=panel, outline=acc if i == int(phase*4) % 4 else (70, 85, 105), width=2)
            d.ellipse([x+cw/2-26, y+22, x+cw/2+26, y+74], outline=acc2, width=3)
            d.line([(x+cw/2, y+74), (x+cw/2, y+96)], fill=acc2, width=3)
            d.text((x+cw/2, y+48), "~", font=font(30, True), fill=acc, anchor="mm")
            d.text((x+cw/2, y+118), name, font=font(16, True), fill=mut, anchor="mm")
            d.text((x+cw/2, y+152), big, font=font(36, True), fill=txt, anchor="mm")
            d.text((x+cw/2, y+184), unit, font=font(14), fill=mut, anchor="mm")
            col = (52, 211, 153) if status == "ok" else (251, 191, 36) if status == "warn" else (248, 113, 113)
            d.ellipse([x+16, y+16, x+32, y+32], fill=col)
        # wave strip
        pts = [(m + i*8, H-m-70 + 26*math.sin(i/9 + phase*12.56)) for i in range(int((W-2*m)/8))]
        d.line(pts, fill=acc, width=4)
        pts2 = [(x, y+34) for x, y in pts]
        d.line(pts2, fill=acc2, width=3)
    elif hero == "trail":
        nodes = CFG["nodes"]
        y = top + 150
        xs = [m+90 + i*(W-2*m-180)/(len(nodes)-1) for i in range(len(nodes))]
        for i in range(len(xs)-1):
            for t in range(0, 100, 8):
                xx = xs[i] + (xs[i+1]-xs[i])*t/100
                yy = y + 60*math.sin(t/100*3.14) * (1 if i % 2 == 0 else -1)
                d.ellipse([xx-3, yy-3, xx+3, yy+3], fill=acc2)
        active = int(phase*len(nodes)) % len(nodes)
        for i, (lab, sub) in enumerate(nodes):
            yy = y + (0 if i in (0, len(nodes)-1) else 0)
            r = 46 if i == active else 36
            d.ellipse([xs[i]-r, yy-r, xs[i]+r, yy+r], fill=acc if i == active else panel,
                       outline=acc, width=3)
            d.text((xs[i], yy), str(i+1), font=font(26, True),
                   fill=(10, 14, 18) if i == active else acc, anchor="mm")
            d.text((xs[i], yy+r+26), lab, font=font(17, True), fill=txt, anchor="mm")
            d.text((xs[i], yy+r+50), sub, font=font(14), fill=mut, anchor="mm")
        d.rounded_rectangle([m, H-m-110, W-m, H-m], 18, fill=panel, outline=(70, 85, 105))
        d.text((m+26, H-m-82), CFG["verdict"], font=font(24, True), fill=acc)
        d.text((m+26, H-m-44), CFG["verdict_sub"], font=font(16), fill=mut)
    return img

def main():
    out = os.path.join(ROOT, "assets")
    os.makedirs(out, exist_ok=True)
    frame(1200, 750, 0.35).save(os.path.join(out, "print.png"))
    frames = [frame(900, 562, i/14) for i in range(14)]
    frames[0].save(os.path.join(out, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets/print.png + assets/demo.gif")

if __name__ == "__main__":
    main()
