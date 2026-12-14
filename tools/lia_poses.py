r"""Puts every pose of Lia on one sheet, each with its name, as her crate draws them.

    cargo run --release -p liyab-mascot --example poses -- scratch\poses.bin
    PYTHON tools/lia_poses.py scratch\poses.bin

It writes docs\pictures\lia-poses.png. Nothing of her is drawn here: the pixels are the
ones the example of her crate wrote out, each shown as four by four. PYTHON is one with
Pillow.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
FONT = ROOT / 'assets' / 'fonts' / 'PlusJakartaSans-Medium.ttf'
PAGE, CELL, NAME = (19, 20, 27), (33, 30, 51), (232, 232, 238)
COLUMNS, GROWN = 8, 4


def main(arguments):
    if not arguments:
        print(__doc__)
        return 2
    data = Path(arguments[0]).read_bytes()
    head, _, rest = data.partition(b'\n')
    count, width, height, beat = (int(word) for word in head.split())
    wide, high = width * GROWN, height * GROWN
    rows = (count + COLUMNS - 1) // COLUMNS
    sheet = Image.new('RGB', (12 + COLUMNS * (wide + 12), 38 + rows * (high + 30) + 4), PAGE)
    pen = ImageDraw.Draw(sheet)
    pen.text((12, 8), f'Every pose on beat {beat}', font=ImageFont.truetype(str(FONT), 18), fill=NAME)
    small = ImageFont.truetype(str(FONT), 14)
    for index in range(count):
        name, _, rest = rest.partition(b'\n')
        pixels, rest = rest[:width * height * 4], rest[width * height * 4:]
        picture = Image.frombytes('RGBA', (width, height), pixels).resize((wide, high), Image.NEAREST)
        left = 12 + (index % COLUMNS) * (wide + 12)
        top = 38 + (index // COLUMNS) * (high + 30)
        pen.rectangle((left, top, left + wide - 1, top + high - 1), fill=CELL)
        sheet.paste(picture, (left, top), picture)
        pen.text((left + 2, top + high + 5), name.decode('ascii'), font=small, fill=NAME)
    out = ROOT / 'docs' / 'pictures' / 'lia-poses.png'
    sheet.save(out)
    print(f'{count} poses on beat {beat}, in {out}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
