#!/usr/bin/env python3
"""Generates the MarvEdit icon: a big blocky "E" made of five flat color bands,
with a hard black drop shadow and a thin light outline around the shadow, on a dark grey tile.

Pure Python (no dependencies). Run from the repository root:

    python3 assets/make_icon.py            # default palette
    python3 assets/make_icon.py red        # another palette (see PALETTES)

Outputs assets/icons/hicolor/<N>x<N>/apps/xedit.png and assets/icons/hicolor/scalable/apps/xedit.svg
(the installer renames them after the installed command).
"""
import os
import sys
from math import floor, ceil
import struct
import zlib

GRID = 40  # the icon is designed on a 40x40 grid of flat cells
SIZES = [16, 32, 48, 64, 128, 256, 512]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "icons", "hicolor")

# Five flat bands, top to bottom (top bar, stem, middle bar, stem, bottom bar).
PALETTES = {
    # green at the top, violet at the bottom
    "green-violet": ["#39FF8A", "#1FC96B", "#3FA9B8", "#9B4FE8", "#5A239F"],
    # the original reference: red going darker towards the bottom
    "red": ["#FF0000", "#D70000", "#AF0000", "#870000", "#5F0000"],
}
DEFAULT_PALETTE = "green-violet"

TILE = "#282828"      # tile background
TILE_EDGE = "#4A4A4A"  # 1-cell outline of the tile
SHADOW = "#080808"    # hard drop shadow
SHADOW_EDGE = "#3E3E3E"  # thin outline around the shadow

BAND = 5              # thickness of each band (cells)
STEM = 6              # width of the vertical stem
BAR_FULL, BAR_MID = 19, 16   # width of the top/bottom bars and of the (shorter) middle bar
LETTER_X, LETTER_Y = 9, 4    # top-left corner of the letter on the grid
SHADOW_DX, SHADOW_DY = 3, 4  # drop shadow offset
CORNER = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)]  # cells removed from each tile corner


def hex_rgb(h):
    return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def letter_cells():
    """Returns {(x, y): band_index} for the letter E."""
    widths = [BAR_FULL, STEM, BAR_MID, STEM, BAR_FULL]
    cells = {}
    for band, w in enumerate(widths):
        for dy in range(BAND):
            for dx in range(w):
                cells[(LETTER_X + dx, LETTER_Y + band * BAND + dy)] = band
    return cells


def build_grid(palette):
    colors = PALETTES[palette]
    cut = set()
    for cx, cy in CORNER:
        cut |= {(cx, cy), (GRID - 1 - cx, cy), (cx, GRID - 1 - cy), (GRID - 1 - cx, GRID - 1 - cy)}
    in_tile = lambda x, y: 0 <= x < GRID and 0 <= y < GRID and (x, y) not in cut

    grid = [[None] * GRID for _ in range(GRID)]
    for y in range(GRID):
        for x in range(GRID):
            if in_tile(x, y):
                edge = any(not in_tile(x + dx, y + dy) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                grid[y][x] = TILE_EDGE if edge else TILE

    letter = letter_cells()
    shadow = {(x + SHADOW_DX, y + SHADOW_DY) for (x, y) in letter}  # the shifted copy of the letter
    ring = set()
    for (x, y) in shadow:                      # 1-cell outline around the shadow shape
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                ring.add((x + dx, y + dy))
    for (x, y) in ring - shadow:
        if in_tile(x, y) and grid[y][x] == TILE:
            grid[y][x] = SHADOW_EDGE
    for (x, y) in shadow:
        if in_tile(x, y):
            grid[y][x] = SHADOW
    for (x, y), band in letter.items():        # the letter is drawn last, on top
        grid[y][x] = colors[band]
    return grid


def axis_weights(size):
    """For every target pixel, the (grid cell, overlap weight) pairs along one axis (area averaging)."""
    scale = GRID / size
    table = []
    for i in range(size):
        a, b = i * scale, (i + 1) * scale
        pairs = []
        for c in range(floor(a), min(GRID, ceil(b))):
            w = min(b, c + 1) - max(a, c)
            if w > 1e-9:
                pairs.append((c, w / scale))
        table.append(pairs)
    return table


def rasterize(grid, size):
    """Exact area-averaged RGBA raster of the grid (crisp when size is a multiple of GRID)."""
    rgb = [[hex_rgb(c) if c else None for c in row] for row in grid]
    wt = axis_weights(size)
    out = bytearray()
    for py in range(size):
        out.append(0)  # PNG filter type: none
        for px in range(size):
            r = g = b = a = 0.0
            for cy, wy in wt[py]:
                row = rgb[cy]
                for cx, wx in wt[px]:
                    c = row[cx]
                    if c:
                        w = wx * wy
                        r += c[0] * w
                        g += c[1] * w
                        b += c[2] * w
                        a += w
            if a > 0:
                out += bytes((round(r / a), round(g / a), round(b / a), round(a * 255)))
            else:
                out += b"\x00\x00\x00\x00"
    return bytes(out)


def write_png(path, grid, size):
    raw = rasterize(grid, size)

    def chunk(tag, data):
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


def write_svg(path, grid):
    rects = []
    for y, row in enumerate(grid):  # merge horizontal runs of the same color (fewer seams)
        x = 0
        while x < GRID:
            c = row[x]
            if c is None:
                x += 1
                continue
            end = x
            while end + 1 < GRID and row[end + 1] == c:
                end += 1
            rects.append(f'<rect x="{x}" y="{y}" width="{end - x + 1}" height="1" fill="{c}"/>')
            x = end + 1
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {GRID} {GRID}" width="256" height="256" '
           'shape-rendering="crispEdges">\n  ' + "\n  ".join(rects) + "\n</svg>\n")
    with open(path, "w") as f:
        f.write(svg)


def main():
    palette = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_PALETTE
    if palette not in PALETTES:
        sys.exit(f"Unknown palette '{palette}'. Available: {', '.join(PALETTES)}")
    grid = build_grid(palette)
    for size in SIZES:
        d = os.path.join(OUT, f"{size}x{size}", "apps")
        os.makedirs(d, exist_ok=True)
        write_png(os.path.join(d, "xedit.png"), grid, size)
    d = os.path.join(OUT, "scalable", "apps")
    os.makedirs(d, exist_ok=True)
    write_svg(os.path.join(d, "xedit.svg"), grid)
    print(f"Icons ({palette}) written to", OUT)


if __name__ == "__main__":
    main()
