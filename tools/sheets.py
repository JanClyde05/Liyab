r"""Puts the pictures of a run of the scripts on sheets of small ones, to be looked at.

    PYTHON tools/sheets.py                 every folder scratch\shots\at-<size>
    PYTHON tools/sheets.py 1280x720        that size only

A run of all the scripts at four sizes saves 336 pictures, too many to open one by one. A
sheet shows 28 of them, each with its name, so that a picture that is empty, broken or of
the wrong moment is seen at a glance. It does not show what a picture says: the ones that
matter are still opened at their full size.

The sheets are written to scratch\shots\sheets. PYTHON is one with Pillow.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
SHOTS = ROOT / 'scratch' / 'shots'
COLUMNS, CELL, EACH = 7, (256, 144), 28


def sheet(pictures):
    rows = (len(pictures) + COLUMNS - 1) // COLUMNS
    page = Image.new('RGB', (COLUMNS * (CELL[0] + 4) + 4, rows * (CELL[1] + 16) + 4), (30, 30, 36))
    pen = ImageDraw.Draw(page)
    for n, picture in enumerate(pictures):
        left = 4 + (n % COLUMNS) * (CELL[0] + 4)
        top = 4 + (n // COLUMNS) * (CELL[1] + 16)
        page.paste(Image.open(picture).convert('RGB').resize(CELL, Image.LANCZOS), (left, top))
        pen.text((left + 2, top + CELL[1]), picture.stem[:40], fill=(200, 200, 200))
    return page


def main(sizes):
    folders = [SHOTS / f'at-{size}' for size in sizes] or sorted(SHOTS.glob('at-*'))
    out = SHOTS / 'sheets'
    out.mkdir(parents=True, exist_ok=True)
    for folder in folders:
        pictures = sorted(folder.glob('*.png'))
        if not pictures:
            print(f'{folder.name}: no pictures')
            continue
        for start in range(0, len(pictures), EACH):
            name = out / f'{folder.name}-{start // EACH + 1}.png'
            sheet(pictures[start:start + EACH]).save(name)
        print(f'{folder.name}: {len(pictures)} pictures on {(len(pictures) + EACH - 1) // EACH} sheets')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
