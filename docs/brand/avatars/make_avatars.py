"""Builds Terry avatar variants from docs/brand/trainasaurus-rex.svg.

Run: python3 docs/brand/avatars/make_avatars.py
Each avatar is a square crop of Terry's head and shoulders plus an accessory
layer. The scene props (spoon, books, IV drip, XP text) are removed.
"""
import re
from pathlib import Path

HERE = Path(__file__).resolve().parent
BASE = (HERE.parent / "trainasaurus-rex.svg").read_text()
DROP = ["IV stand", "bag", "drip chamber", "tube to arm", "giant spoon",
        "queued snacks", "XP pops", "ground"]

def strip_props(svg: str) -> str:
    lines = svg.split("\n")
    out, skip = [], False
    for line in lines:
        m = re.search(r"<!-- (.*?) -->", line)
        if m:
            skip = any(m.group(1).startswith(d) for d in DROP)
        if not skip or "</svg>" in line:
            out.append(line)
    s = "\n".join(out)
    return s.replace('<rect x="322" y="254" width="16" height="10" rx="3" fill="#fff" stroke="#c9c9c9" stroke-width="2"/>', "")

def body(svg: str) -> str:
    s = strip_props(svg)
    return s[s.index(">", s.index("<svg")) + 1 : s.rindex("</svg>")]

BG = {"terry": "#e7f6df", "terrydactyl": "#dcefff", "detective": "#efe6d6",
      "scientist": "#e6ecff", "teacher": "#fff1d6"}

ACC = {
"terry": "",
"terrydactyl": '''
  <path d="M292 128 Q318 120 336 128" stroke="#6b4a2b" stroke-width="9" fill="none" stroke-linecap="round"/>
  <path d="M250 124 Q230 112 214 116" stroke="#6b4a2b" stroke-width="7" fill="none" stroke-linecap="round" opacity="0.85"/>
  <circle cx="270" cy="130" r="23" fill="#9fd3f0" fill-opacity="0.45" stroke="#b07a3c" stroke-width="7"/>
  <path d="M258 118 l9 -4" stroke="#fff" stroke-width="3" stroke-linecap="round" opacity="0.85"/>
  <!-- a small cardboard wing on his shoulder, tied on with string -->
  <path d="M330 200 L372 128 L374 168 L396 158 L356 222 Z" fill="#c8a165" stroke="#8a6a3a" stroke-width="3.5" stroke-linejoin="round"/>
  <text x="350" y="196" font-family="system-ui, sans-serif" font-size="8" font-weight="700" fill="#8a6a3a" transform="rotate(118 350 196)">THIS WAY UP</text>
  <rect x="326" y="200" width="22" height="9" rx="2" fill="#e9e4d3" transform="rotate(-25 337 204)"/>
  <path d="M322 214 Q342 232 362 218" stroke="#b33" stroke-width="2.5" fill="none"/>''',
"detective": '''
  <!-- deerstalker: crown, front and back peaks, tied bow on top -->
  <path d="M180 112 Q178 66 250 60 Q322 66 320 112 Z" fill="#9a7650"/>
  <path d="M250 60 L250 112 M214 70 Q222 92 220 112 M286 70 Q278 92 280 112" stroke="#7a5c38" stroke-width="2.5" fill="none"/>
  <path d="M180 112 Q150 114 138 126 Q172 128 200 118 Z" fill="#8a6644"/>
  <path d="M320 112 Q350 112 362 124 Q330 128 300 118 Z" fill="#8a6644"/>
  <path d="M250 62 l-6 -8 l12 0 Z" fill="#7a5c38"/>
  <path d="M232 64 Q250 52 268 64" stroke="#7a5c38" stroke-width="3" fill="none"/>
  <circle cx="300" cy="215" r="24" fill="#cfe9f7" fill-opacity="0.6" stroke="#5a4a3a" stroke-width="7"/>
  <path d="M318 233 L346 262" stroke="#5a4a3a" stroke-width="10" stroke-linecap="round"/>''',
"scientist": '''
  <rect x="246" y="112" width="46" height="34" rx="8" fill="none" stroke="#222" stroke-width="5"/>
  <path d="M246 126 L210 120" stroke="#222" stroke-width="4"/>
''',
"teacher": '''
  <path d="M182 92 L250 66 L318 92 L250 116 Z" fill="#2b2b2b"/>
  <path d="M214 102 L214 118 Q250 132 286 118 L286 102" fill="#3a3a3a"/>
  <path d="M318 92 L320 128" stroke="#e3b341" stroke-width="3"/><circle cx="320" cy="132" r="5" fill="#e3b341"/>
  <path d="M300 250 L380 170" stroke="#8a6a3a" stroke-width="6" stroke-linecap="round"/>
  <circle cx="382" cy="168" r="5" fill="#d33"/>''',
}

# Layers drawn under the head (after the body, spikes and neck),
# so clothing never covers Terry's face.
UNDER = {
"scientist": '''
  <!-- white lab coat over his body, with lapels, a pocket and pens -->
  <path d="M262 230 Q270 196 312 190 L420 186 Q492 200 492 262 L492 330 L262 330 Z" fill="#fbfbfb" stroke="#c9ced6" stroke-width="3"/>
  <path d="M318 190 L346 250 L376 188" fill="#e9ecf1" stroke="#c9ced6" stroke-width="3" stroke-linejoin="round"/>
  <path d="M346 250 L346 330" stroke="#c9ced6" stroke-width="3"/>
  <circle cx="356" cy="272" r="3" fill="#c9ced6"/><circle cx="356" cy="298" r="3" fill="#c9ced6"/>
  <!-- breast pocket with a pocket protector and pens, moved into the frame -->
  <path d="M366 250 L366 238 Q366 234 370 234 L370 222 L373 222 L373 234" fill="none"/>
  <rect x="368" y="226" width="5" height="22" rx="2" fill="#2f5bd3"/>
  <rect x="376" y="222" width="5" height="26" rx="2" fill="#d33"/>
  <rect x="384" y="228" width="5" height="20" rx="2" fill="#222"/>
  <circle cx="370.5" cy="226" r="2.6" fill="#1d3f9a"/><circle cx="378.5" cy="222" r="2.6" fill="#9e1f1f"/>
  <rect x="362" y="246" width="34" height="28" rx="3" fill="#fff" stroke="#c9ced6" stroke-width="3"/>
  <path d="M362 248 L362 262 L396 262 L396 248 Q379 244 362 248 Z" fill="#9fd3f0" fill-opacity="0.9" stroke="#5a9ccc" stroke-width="2"/>''',
}

def avatar(name: str) -> str:
    inner = body(BASE)
    if name in UNDER:
        cut = inner.index("<!-- head (upper)")
        inner = inner[:cut] + UNDER[name] + "\n      " + inner[cut:]
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="140 50 260 260" role="img" '
            f'aria-label="Terry avatar: {name}">\n'
            f'  <rect x="140" y="50" width="260" height="260" rx="40" fill="{BG[name]}"/>\n'
            f'  <clipPath id="c"><rect x="140" y="50" width="260" height="260" rx="40"/></clipPath>\n'
            f'  <g clip-path="url(#c)">{inner}{ACC[name]}\n  </g>\n</svg>\n')

if __name__ == "__main__":
    for n in ACC:
        (HERE / f"terry-{n}.svg").write_text(avatar(n))
        print("wrote", f"terry-{n}.svg")
