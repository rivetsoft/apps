#!/usr/bin/env python3
"""Rivet icon checker: rejects a source SVG that is off the grid or breaks the layer rules.

Usage: utilities/lib/check-icons.py [FILE_OR_DIR...]   (default: crates/rivet-look/icons)   (exit 1 on any finding)
Rules (crates/rivet-look/icons/README.md):
  - viewBox 0 0 24 24 (symbolic) or 0 0 48 48 (full color, name ends in -color)
  - kebab-case file name
  - only <svg>, <g>, <path>, <circle>, <rect>; no transform, style, class, opacity, id
  - groups: line  = fill="none" stroke="#000" stroke-width="2"  (required, exactly once)
            tone  = fill="#00f"   solid = fill="#000"
            full color also: paper fill="#fff", shade fill="#f00", mark fill="#0f0"
  - every number a multiple of 0.5; rect x, y, width, height whole numbers; circle r >= 1.5
  - horizontal and vertical edges on whole numbers (crisp at 24, snapped at 16)
  - absolute path commands only (M L H V C Q A Z)
  - everything inside the live area: 2..22 on the 24 grid, 3..45 on the 48 grid
"""
import re, sys, os
import xml.etree.ElementTree as ET

NS = '{http://www.w3.org/2000/svg}'
LAYERS24 = {('none', '#000', '2'): 'line', ('#00f', None, None): 'tone', ('#000', None, None): 'solid'}
LAYERS48 = {**LAYERS24, **{('#fff', None, None): 'paper', ('#f00', None, None): 'shade', ('#0f0', None, None): 'mark'}}
NUM = re.compile(r'-?\d*\.?\d+(?:e-?\d+)?')

def half(v): return abs(v * 2 - round(v * 2)) < 1e-6
def whole(v): return abs(v - round(v)) < 1e-6

def path_points(d, err):
    toks = re.findall(r'[A-Za-z]|-?\d*\.?\d+', d)
    i, cmd, cur, start, pts = 0, None, (0, 0), (0, 0), []
    def nums(n):
        nonlocal i
        vals = [float(t) for t in toks[i:i + n]]
        if len(vals) < n or any(re.match('[A-Za-z]', t) for t in toks[i:i + n]):
            err('bad path data'); raise ValueError
        i += n
        return vals
    while i < len(toks):
        t = toks[i]
        if re.match('[A-Za-z]', t):
            cmd = t; i += 1
            if cmd in 'mlhvcsqtaz': err(f'relative command {cmd}: use absolute')
            if cmd not in 'MLHVCQAZ': err(f'command {cmd} is not allowed'); return pts
            if cmd == 'Z':
                pts.append(('L', cur, start)); cur = start
            continue
        if cmd == 'M':
            x, y = nums(2); cur = start = (x, y); cmd = 'L'; pts.append(('M', None, cur))
        elif cmd == 'L':
            x, y = nums(2); pts.append(('L', cur, (x, y))); cur = (x, y)
        elif cmd == 'H':
            (x,) = nums(1); pts.append(('L', cur, (x, cur[1]))); cur = (x, cur[1])
        elif cmd == 'V':
            (y,) = nums(1); pts.append(('L', cur, (cur[0], y))); cur = (cur[0], y)
        elif cmd == 'C':
            v = nums(6); pts += [('c', None, (v[0], v[1])), ('c', None, (v[2], v[3]))]; pts.append(('C', cur, (v[4], v[5]))); cur = (v[4], v[5])
        elif cmd == 'Q':
            v = nums(4); pts.append(('c', None, (v[0], v[1]))); pts.append(('C', cur, (v[2], v[3]))); cur = (v[2], v[3])
        elif cmd == 'A':
            v = nums(7)
            if not (half(v[0]) and half(v[1])): err('arc radius off the half grid')
            pts.append(('C', cur, (v[5], v[6]))); cur = (v[5], v[6])
        else:
            err('numbers without a command'); break
    return pts

def check(path):
    errs = []
    err = lambda m: errs.append(m)
    name = os.path.splitext(os.path.basename(path))[0]
    if not re.fullmatch(r'[a-z0-9]+(-[a-z0-9]+)*', name): err('name is not kebab-case')
    try:
        root = ET.parse(path).getroot()
    except ET.ParseError as e:
        return [f'not XML: {e}']
    color = name.endswith('-color')
    vb = root.get('viewBox')
    grid = 48 if color else 24
    if vb != f'0 0 {grid} {grid}': err(f'viewBox must be 0 0 {grid} {grid}')
    lo, hi = (3, 45) if color else (2, 22)
    layers = LAYERS48 if color else LAYERS24
    seen = []
    for g in root:
        if g.tag != NS + 'g': err(f'<{g.tag.replace(NS, "")}> at the top: put shapes in a layer group'); continue
        key = (g.get('fill'), g.get('stroke'), g.get('stroke-width'))
        layer = layers.get(key)
        if not layer: err(f'group {key} is not a layer'); continue
        seen.append(layer)
        for a in g.attrib:
            if a not in ('fill', 'stroke', 'stroke-width'): err(f'{layer}: attribute {a} not allowed')
        for el in g:
            tag = el.tag.replace(NS, '')
            for a in el.attrib:
                if a in ('transform', 'style', 'class', 'opacity', 'id', 'fill', 'stroke', 'stroke-width', 'fill-rule'):
                    err(f'{layer} <{tag}>: attribute {a} not allowed (style comes from the layer)')
            coords = []
            if tag == 'path':
                d = el.get('d', '')
                for n in NUM.findall(d):
                    if not half(float(n)): err(f'{layer}: {n} is off the half grid')
                try:
                    points = path_points(d, err)
                except ValueError:
                    points = []
                for kind, a, b in points:
                    coords.append(b)
                    if kind == 'L' and a is not None:
                        if abs(a[0] - b[0]) < 1e-9 and not whole(a[0]): err(f'{layer}: vertical edge at x={a[0]} is not on a whole number')
                        if abs(a[1] - b[1]) < 1e-9 and not whole(a[1]): err(f'{layer}: horizontal edge at y={a[1]} is not on a whole number')
            elif tag == 'rect':
                v = [float(el.get(k, 0)) for k in ('x', 'y', 'width', 'height')]
                if not all(whole(x) for x in v): err(f'{layer}: rect off the whole grid {v}')
                if el.get('rx'): err(f'{layer}: rect rx not allowed (corners come from the renderer)')
                coords += [(v[0], v[1]), (v[0] + v[2], v[1] + v[3])]
            elif tag == 'circle':
                cx, cy, r = (float(el.get(k, 0)) for k in ('cx', 'cy', 'r'))
                if not (half(cx) and half(cy) and half(r)): err(f'{layer}: circle off the half grid')
                if r < 1.5: err(f'{layer}: circle r {r} is under 1.5')
                coords += [(cx - r, cy - r), (cx + r, cy + r)]
            else:
                err(f'<{tag}> not allowed: use path, rect or circle')
            for x, y in coords:
                if not (lo - 1e-9 <= x <= hi + 1e-9 and lo - 1e-9 <= y <= hi + 1e-9):
                    err(f'{layer}: point ({x:g}, {y:g}) is outside the live area {lo}..{hi}'); break
    if seen.count('line') != 1: err('needs exactly one line group')
    if len(set(seen)) != len(seen): err('a layer group appears twice')
    return errs

def main():
    files = []
    args = sys.argv[1:] or [os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', 'crates', 'rivet-look', 'icons')]
    for a in args:
        if os.path.isdir(a):
            for d, _, fs in os.walk(a):
                files += [os.path.join(d, f) for f in fs if f.endswith('.svg') and not f.startswith('template')]
        else:
            files.append(a)
    bad = 0
    for f in sorted(files):
        e = check(f)
        if e:
            bad += 1
            for m in dict.fromkeys(e): print(f'{f}: {m}')
    print(f'{len(files)} icons, {bad} with findings')
    sys.exit(1 if bad else 0)

if __name__ == '__main__':
    main()
