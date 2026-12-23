#!/usr/bin/env python3
"""Regenerates the original artwork (icons, game thumbnails, launcher icon)."""
import pathlib, random, subprocess

root = pathlib.Path(__file__).resolve().parent.parent

def svg(path, body, w=24, h=24):
    path.write_text(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>\n')

icons = {
    "home": '<path d="M3 11 12 3l9 8v10h-6v-6H9v6H3z"/>',
    "discover": '<circle cx="12" cy="12" r="9"/><path d="m16 8-2.5 5.500L8 16l2.500-5.500z"/>',
    "avatar": '<rect x="8" y="3" width="8" height="8" rx="2"/><path d="M4 21v-5a3 3 0 0 1 3-3h10a3 3 0 0 1 3 3v5z"/>',
    "catalog": '<path d="M5 8h14l-1 13H6zM9 10V6a3 3 0 0 1 6 0v4"/>',
    "more": '<path d="M4 6h16M4 12h16M4 18h16"/>',
}
for name, body in icons.items():
    svg(root / f"assets/icons/{name}.svg",
        f'<g fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{body}</g>')

LOGO = ('<rect width="96" height="96" rx="22" fill="#7c5cff"/>'
        '<path d="M48 14 78 31v34L48 82 18 65V31z" fill="#fff"/>'
        '<path d="M48 48 78 31v34L48 82z" fill="#cfc4ff"/>'
        '<path d="M48 48 18 31l30-17 30 17z" fill="#fff"/>'
        '<rect x="28" y="50" width="11" height="11" fill="#7c5cff" transform="skewY(29) translate(0 -18.500)"/>')
svg(root / "assets/logo.svg", LOGO, 96, 96)

# Thumbnails: sky, ground and one motif per experience, 320x200.
def blocks(seed, colors, n, lo, hi):
    r = random.Random(seed)
    return "".join(f'<rect x="{r.randint(0,290)}" y="{r.randint(lo,hi)}" width="{r.randint(26,60)}" height="14" rx="3" fill="{r.choice(colors)}"/>' for _ in range(n))

def poly(points, fill):
    return f'<polygon points="{points}" fill="{fill}"/>'

scenes = [
    ("#4aa8ff", "#bfe3ff", blocks(1, ["#ff6b6b", "#ffd166", "#22c58b", "#7c5cff"], 11, 40, 180)),
    ("#120c2e", "#3b1d6e", poly("110,200 150,80 170,80 210,200", "#22223a") + poly("157,200 159,90 161,90 163,200", "#ffd166")
        + "".join(f'<rect x="{x}" y="{80-h}" width="24" height="{h}" fill="{c}"/>' for x, h, c in [(20,50,"#ff4fd8"),(60,34,"#35e0ff"),(230,60,"#35e0ff"),(272,40,"#ff4fd8")])),
    ("#ffb65c", "#ffe3b0", '<rect y="150" width="320" height="50" fill="#7bbf6a"/><rect x="90" y="80" width="140" height="80" fill="#fff4e0"/>'
        + poly("80,85 160,40 240,85", "#e5484d") + '<rect x="145" y="110" width="30" height="50" fill="#8a5a3b"/><circle cx="160" cy="68" r="12" fill="#ffd166"/>'),
    ("#0d1b2a", "#1b3a5c", "".join(poly(f"{x},200 {x+22},{200-h} {x+44},200", c) for x, h, c in
        [(10,90,"#35e0ff"),(50,130,"#7c5cff"),(130,70,"#22c58b"),(190,150,"#35e0ff"),(250,100,"#b39dff")])),
    ("#8d99ae", "#d9dee7", '<rect x="40" y="90" width="240" height="90" fill="#4a4e69"/><rect x="70" y="40" width="30" height="55" fill="#4a4e69"/><rect x="130" y="55" width="30" height="40" fill="#4a4e69"/>'
        '<rect x="20" y="160" width="280" height="14" rx="7" fill="#22223b"/>' + "".join(f'<rect x="{x}" y="138" width="28" height="22" fill="#f59f00"/>' for x in (60,130,200))),
    ("#56cfe1", "#caf0f8", '<rect y="130" width="320" height="70" fill="#0096c7"/><ellipse cx="160" cy="150" rx="110" ry="28" fill="#f4d58d"/><rect x="152" y="70" width="12" height="80" fill="#8a5a3b"/>'
        + poly("158,72 100,95 135,60", "#2d9a55") + poly("158,72 220,95 185,60", "#2d9a55") + poly("158,75 150,35 185,55", "#38b065")),
    ("#2b0a0a", "#7a1f0f", '<rect y="140" width="320" height="60" fill="#ff5a1f"/><rect y="162" width="320" height="38" fill="#ffb000"/>' + blocks(6, ["#3a3a44", "#55555f"], 7, 50, 140)),
    ("#86e3a0", "#d8f8d0", '<ellipse cx="160" cy="150" rx="140" ry="46" fill="none" stroke="#4a4e57" stroke-width="30"/>'
        '<rect x="130" y="88" width="60" height="24" rx="8" fill="#e5484d"/><circle cx="142" cy="114" r="10" fill="#17171c"/><circle cx="178" cy="114" r="10" fill="#17171c"/>'),
]
for i, (top, bottom, motif) in enumerate(scenes):
    sky = f'<defs><linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/></linearGradient></defs><rect width="320" height="200" fill="url(#s)"/>'
    svg(root / f"assets/games/{i}.svg", sky + motif, 320, 200)

for density, size in {"mdpi": 48, "hdpi": 72, "xhdpi": 96, "xxhdpi": 144, "xxxhdpi": 192}.items():
    out = root / f"res/mipmap-{density}"
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", str(size), "-h", str(size), "-o", str(out / "ic_launcher.png"), str(root / "assets/logo.svg")], check=True)
