#!/usr/bin/env python3
"""Makes the large pictures of the Microsoft Store page out of Lia's own pixel room.

    cargo build --release -p liyab-mascot --example scene
    python tools/store_art.py [--scene PATH_OF_scene.exe]

It writes three pictures into docs/pictures/store: the upright poster (1440 x 2160) and the square box (2160 x 2160)
with the name of the program on them, and the wide one (1920 x 1080) without any text, as the Store asks. Every pixel of
hers becomes a whole square, so nothing is blurred. Needs Pillow.
"""
import argparse
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
PICTURES = ROOT / "docs" / "pictures" / "store"
FONTS = ROOT / "assets" / "fonts"
NAME = "Liyab IDE"
LINE = "Embedded Rust, made simple"
CREAM = (255, 244, 232)
GLOW = (255, 190, 130)
SHADE = (24, 14, 30)


def drawn(program, place, pose, moment="None", tick=7, kind=""):
    """One picture of her room, or of her alone, with the pixels of her crate."""
    with tempfile.TemporaryDirectory() as folder:
        raw = Path(folder) / "scene.raw"
        words = [str(program), str(raw), place, pose, moment, str(tick)] + ([kind] if kind else [])
        subprocess.run(words, check=True)
        head, _, pixels = raw.read_bytes().partition(b"\n")
    width, height = map(int, head.split())
    return Image.frombytes("RGBA", (width, height), pixels[: width * height * 4])


def enlarged(picture, times):
    return picture.resize((picture.width * times, picture.height * times), Image.NEAREST)


def letters(name, size):
    return ImageFont.truetype(str(FONTS / f"PlusJakartaSans-{name}.ttf"), size)


def shaded(picture, until, strength):
    """Darker toward the top, so that the name reads well on any sky."""
    shade = Image.new("L", (1, picture.height))
    for y in range(picture.height):
        shade.putpixel((0, y), int(strength * max(0.0, 1.0 - y / until)))
    dark = Image.new("RGBA", picture.size, SHADE + (255,))
    dark.putalpha(shade.resize(picture.size))
    picture.alpha_composite(dark)


def with_the_name(picture, top, size):
    """The name and its line, in the middle, from a height on."""
    pen = ImageDraw.Draw(picture)
    middle = picture.width // 2
    large, small = letters("Bold", size), letters("SemiBold", int(size * 0.3))
    under = top + int(size * 1.22)
    for dx, dy in ((0, max(4, size // 28)),):
        pen.text((middle + dx, top + dy), NAME, font=large, fill=SHADE, anchor="ma")
        pen.text((middle + dx, under + dy // 2), LINE, font=small, fill=SHADE, anchor="ma")
    pen.text((middle, top), NAME, font=large, fill=CREAM, anchor="ma")
    pen.text((middle, under), LINE, font=small, fill=GLOW, anchor="ma")


def with_more_ground(sky, rows):
    """The sky of her window with more floor under it, each row a little darker than the one above."""
    picture = Image.new("RGBA", (sky.width, rows))
    picture.paste(sky, (0, 0))
    last = sky.getpixel((0, sky.height - 1))
    for row in range(sky.height, rows):
        share = 1.0 - 0.012 * (row - sky.height + 1)
        color = tuple(int(part * share) for part in last[:3]) + (255,)
        picture.paste(color, (0, row, sky.width, row + 1))
    return picture


def with_her(program, size, place, pose, middle_of_sky, name_top, name_size, times, ground):
    """A sky of hers, cut around a column of it, with her in front of it and the name above her."""
    width, height = size
    rows = -(-height // times)
    sky = enlarged(with_more_ground(drawn(program, place, pose, kind="portrait"), rows), times)
    left = min(max(0, middle_of_sky * times - width // 2), sky.width - width)
    picture = sky.crop((left, 0, left + width, height))
    shaded(picture, height * 0.5, 84)
    her = enlarged(drawn(program, place, pose, kind="alone"), times)
    # She stands in the middle by her body, not by what flies about her.
    body = enlarged(drawn(program, place, "Rest", kind="alone"), times).getbbox()
    feet = (height - ground) // times * times
    half = (body[2] - body[0]) // 2
    shadow = Image.new("RGBA", picture.size, (0, 0, 0, 0))
    pen = ImageDraw.Draw(shadow)
    for row, share in enumerate((0.7, 1.0, 0.7)):
        reach = int(half * share) // times * times
        top = feet - times + row * times
        pen.rectangle((width // 2 - reach, top, width // 2 + reach - 1, top + times - 1), fill=(12, 8, 18, 130))
    picture.alpha_composite(shadow)
    picture.alpha_composite(her, (width // 2 - (body[0] + body[2]) // 2, feet - body[3]))
    with_the_name(picture, name_top, name_size)
    return picture.convert("RGB")


def main():
    asked = argparse.ArgumentParser(description="Makes the large pictures of the Store page.")
    asked.add_argument("--scene", default=str(ROOT / "target" / "release" / "examples" / "scene.exe"))
    asked.add_argument("--place", default="Ember")
    given = asked.parse_args()
    program = Path(given.scene)
    if not program.exists():
        sys.exit(f"{program} is not there. Build it: cargo build --release -p liyab-mascot --example scene")
    PICTURES.mkdir(parents=True, exist_ok=True)

    poster = with_her(program, (1440, 2160), given.place, "Chip", 100, 356, 250, 22, 150)
    poster.save(PICTURES / "poster-1440x2160.png", optimize=True)

    box = with_her(program, (2160, 2160), given.place, "Wave", 88, 330, 320, 22, 150)
    box.save(PICTURES / "box-2160.png", optimize=True)

    room = enlarged(drawn(program, given.place, "Type", tick=6), 14)
    left, top = (room.width - 1920) // 2, room.height - 1080
    wide = room.crop((left, top, left + 1920, top + 1080)).convert("RGB")
    wide.save(PICTURES / "hero-1920x1080.png", optimize=True)

    for name in ("poster-1440x2160.png", "box-2160.png", "hero-1920x1080.png"):
        with Image.open(PICTURES / name) as made:
            print(f"{PICTURES / name}: {made.width} x {made.height}, {(PICTURES / name).stat().st_size // 1024} kB")


if __name__ == "__main__":
    main()
