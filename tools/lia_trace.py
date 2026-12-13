#!/usr/bin/env python3
"""Lia, made again frame by frame over her reference takes.

The sheets in `assets/lia/source` were cut out of generated video. Shown as they
are, a third of her pixels change from one frame to the next while she stands
still, white from her collar, her cuffs and the video's backdrop shows as specks
on her outline, and the takes filmed later are not quite the colours of the first.

This traces every frame and makes it again, so that the IDE never shows a frame
of video:

1. Small holes that the cut-out left in her are filled.
2. No pale pixel is left on her outline: the outline closes over it, and a pale
   speck that is only a few pixels goes altogether. Stray pixels beside her go.
3. The later takes are brought to the colours of the approved one.
4. A pixel that stands alone among near shades takes the shade around it.
5. A pixel keeps its colour from one frame to the next unless what is under it
   has really changed, as in an animation that was drawn: what does not move is
   still, to the pixel.

Every sheet keeps the one palette of the approved take, and the frames where one
film is cut to the next stay the same picture.

    python tools/lia_trace.py            reads assets/lia/source, writes assets/lia
    python tools/lia_trace.py --proof    also writes docs/pictures/lia-trace.png
"""
from __future__ import annotations

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "assets" / "lia" / "source"
TRACED = ROOT / "assets" / "lia"
PICTURES = ROOT / "docs" / "pictures"

#: Twelve tiles a row, as the build expects.
COLUMNS = 12
#: The films in the order they are traced, with the size of a tile.
FILMS = [
    ("body", 240, 360),
    ("close", 272, 240),
    ("idle", 240, 360),
    ("glance", 240, 360),
    ("present", 240, 360),
]
#: The take whose colours are hers, and the frame of it that the later takes start from.
APPROVED = ("body", 28)
#: The later takes, which start from the same pose as that frame.
LATER = ("idle", "glance", "present")
#: A film that goes on from a frame of another: (film, the other, its frame).
GOES_ON = {"present": ("glance", 90)}

#: A hole this small, walled in by her, is a fault of the cut-out.
HOLE = 12
#: Pixels beside her that are joined to nothing, up to this many, are strays.
STRAY = 10
#: A pale group on her outline no bigger than this is a speck and goes whole.
SPECK = 4
#: How far a colour may drift under a pixel before the pixel is drawn again (OKLab):
#: where she is still, and where something near the pixel has moved.
HOLD_STILL = 0.10
HOLD_MOVING = 0.02
#: A pixel whose colour went this far has moved, and so has a place where more than
#: this share of the pixels around it did.
MOVED = 0.12
BUSY = 0.04
#: Shades nearer than this are one material: a lone pixel may take its neighbours' (OKLab).
NEAR = 0.075

AROUND = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
BLOCK = np.ones((3, 3), dtype=bool)


def oklab(rgb: np.ndarray) -> np.ndarray:
    """sRGB, nought to 255, as OKLab: equal distances there look about equally different."""
    c = rgb / 255.0
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    l = 0.4122214708 * lin[..., 0] + 0.5363325363 * lin[..., 1] + 0.0514459929 * lin[..., 2]
    m = 0.2119034982 * lin[..., 0] + 0.6806995451 * lin[..., 1] + 0.1073969566 * lin[..., 2]
    s = 0.0883024619 * lin[..., 0] + 0.2817188376 * lin[..., 1] + 0.6299787005 * lin[..., 2]
    l, m, s = np.cbrt(l), np.cbrt(m), np.cbrt(s)
    return np.stack(
        [
            0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
            1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
            0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
        ],
        axis=-1,
    )


class Palette:
    """The one palette of every sheet. Entry nought is clear."""

    def __init__(self, sheet: Image.Image):
        flat = sheet.getpalette()[:768]
        flat += [0] * (768 - len(flat))
        self.flat = flat
        self.rgb = np.array(flat, dtype=np.float64).reshape(256, 3)
        self.lab = oklab(self.rgb)
        self.luma = self.rgb @ np.array([0.299, 0.587, 0.114])
        spread = self.rgb.max(axis=1) - self.rgb.min(axis=1)
        warm = self.rgb[:, 0] - self.rgb[:, 2]
        # White, and the bluish whites of the backdrop. Her lightest skin is warm and is not pale.
        self.pale = (self.luma > 185) & (spread < 50) & (warm < 22)
        self.pale[0] = False
        self.used = np.zeros(256, dtype=bool)

    def nearest(self, lab: np.ndarray) -> np.ndarray:
        """The used entry nearest each colour."""
        entries = np.nonzero(self.used)[0]
        apart = np.linalg.norm(lab[:, None, :] - self.lab[entries][None, :, :], axis=-1)
        return entries[apart.argmin(axis=1)]


def read(name: str, width: int, height: int) -> tuple[np.ndarray, Image.Image, int]:
    """The frames of a sheet, the sheet, and how many rows of tiles it has."""
    sheet = Image.open(SOURCE / f"{name}.png")
    assert sheet.mode == "P", f"{name}: the sheet is not indexed"
    indices = np.array(sheet)
    rows = indices.shape[0] // height
    tiles = indices.reshape(rows, height, COLUMNS, width).transpose(0, 2, 1, 3)
    tiles = tiles.reshape(rows * COLUMNS, height, width)
    count = len(tiles)
    while count and not tiles[count - 1].any():
        count -= 1
    return tiles[:count].copy(), sheet, rows


def shifted(picture: np.ndarray, dy: int, dx: int, fill=0) -> np.ndarray:
    """The picture moved, so that each place holds what was at (y + dy, x + dx)."""
    out = np.full_like(picture, fill)
    h, w = picture.shape[:2]
    ys = slice(max(0, -dy), min(h, h - dy))
    xs = slice(max(0, -dx), min(w, w - dx))
    yd = slice(max(0, dy), min(h, h + dy))
    xd = slice(max(0, dx), min(w, w + dx))
    out[ys, xs] = picture[yd, xd]
    return out


def neighbours(frame: np.ndarray) -> np.ndarray:
    """The eight pixels around each pixel, as eight pictures."""
    return np.stack([shifted(frame, dy, dx) for dy, dx in AROUND])


def clean(frame: np.ndarray, palette: Palette) -> np.ndarray:
    """The cut-out put right: holes filled, strays gone, nothing pale on the outline."""
    frame = frame.copy()
    # Holes: clear places walled in by her, and small.
    clear = frame == 0
    groups, count = ndimage.label(clear)
    if count > 1:
        edge = np.unique(np.concatenate([groups[0], groups[-1], groups[:, 0], groups[:, -1]]))
        sizes = ndimage.sum(clear, groups, np.arange(1, count + 1))
        for label in np.nonzero(sizes <= HOLE)[0] + 1:
            if label in edge:
                continue
            hole = groups == label
            rim = ndimage.binary_dilation(hole, structure=BLOCK) & ~hole & ~clear
            around = frame[rim]
            if not len(around):
                continue
            # A highlight of her eye was cut out with the backdrop: it is white again.
            if palette.pale[around].mean() >= 0.25:
                fill = around[palette.pale[around]]
            else:
                fill = around
            frame[hole] = np.bincount(fill, minlength=256).argmax()
    # Strays: small groups of pixels that are joined to nothing.
    solid = frame > 0
    groups, count = ndimage.label(solid, structure=BLOCK)
    if count > 1:
        sizes = ndimage.sum(solid, groups, np.arange(1, count + 1))
        stray = np.zeros(count + 1, dtype=bool)
        stray[1:] = sizes <= STRAY
        frame[stray[groups]] = 0
    # Pale on the outline. A speck goes whole; of anything longer, a stripe of her
    # collar or a cuff, only the pixel on the outline is closed over.
    for _ in range(2):
        solid = frame > 0
        outline = solid & ndimage.binary_dilation(~solid, structure=BLOCK)
        pale = solid & palette.pale[frame]
        groups, count = ndimage.label(pale, structure=BLOCK)
        if not count:
            break
        labels = np.arange(1, count + 1)
        sizes = ndimage.sum(pale, groups, labels)
        on_outline = ndimage.maximum(outline, groups, labels) > 0
        speck = np.zeros(count + 1, dtype=bool)
        speck[1:] = (sizes <= SPECK) & on_outline
        over = (pale & outline) | speck[groups]
        if not over.any():
            break
        # Each takes the darkest colour beside it that is not pale: the outline goes on.
        beside = neighbours(frame)
        dark = np.where((beside > 0) & ~palette.pale[beside], palette.luma[beside], np.inf)
        choice = dark.argmin(axis=0)
        found = np.isfinite(dark.min(axis=0))
        new = np.take_along_axis(beside, choice[None], axis=0)[0]
        frame[over & found] = new[over & found]
        frame[over & ~found] = 0
    return frame


def settle(frame: np.ndarray, palette: Palette) -> np.ndarray:
    """A pixel alone, or with one like it, among near shades takes the shade around it."""
    beside = neighbours(frame)
    same = (beside == frame[None]).sum(axis=0)
    lone = (frame > 0) & (same <= 1)
    ys, xs = np.nonzero(lone)
    if not len(ys):
        return frame
    around = beside[:, ys, xs].T
    counts = (around[:, :, None] == around[:, None, :]).sum(axis=-1)
    counts[around == 0] = 0
    best = counts.argmax(axis=1)
    most = around[np.arange(len(ys)), best]
    many = counts[np.arange(len(ys)), best] >= 5
    near = np.linalg.norm(palette.lab[most] - palette.lab[frame[ys, xs]], axis=-1) < NEAR
    take = many & near & (most > 0)
    out = frame.copy()
    out[ys[take], xs[take]] = most[take]
    return out


class Hold:
    """What was last drawn at each pixel, and the colour that was under it then."""

    def __init__(self, shape):
        self.drawn = np.zeros(shape, dtype=np.uint8)
        self.under = np.zeros(shape + (3,), dtype=np.float64)
        self.started = False

    def copy(self) -> "Hold":
        other = Hold(self.drawn.shape)
        other.drawn = self.drawn.copy()
        other.under = self.under.copy()
        other.started = self.started
        return other

    def draw(self, seen: np.ndarray, wanted: np.ndarray, palette: Palette) -> np.ndarray:
        """`seen` is the cleaned frame of the take, `wanted` what it would be drawn as."""
        colour = palette.lab[seen]
        if self.started:
            # The video never draws a shade twice alike. Where nothing has moved the
            # pixel is held through that; where something has, the place is drawn again.
            drift = np.linalg.norm(colour - self.under, axis=-1)
            both = (seen > 0) & (self.drawn > 0)
            moved = (drift > MOVED) | ((seen > 0) != (self.drawn > 0))
            busy = ndimage.uniform_filter(moved.astype(np.float32), size=9) > BUSY
            keep = both & (drift < np.where(busy, HOLD_MOVING, HOLD_STILL))
        else:
            keep = np.zeros(seen.shape, dtype=bool)
        self.drawn = np.where(keep, self.drawn, wanted).astype(np.uint8)
        self.under = np.where(keep[..., None], self.under, colour)
        self.started = True
        return self.drawn.copy()


def recolour(palette: Palette, of: np.ndarray, to: np.ndarray) -> np.ndarray | None:
    """A table that brings the colours of a later take to those of the approved one.

    `of` is the later take's first frame and `to` the approved frame of the same pose.
    Nothing is returned when they already agree.
    """
    mine = palette.lab[of[of > 0]]
    hers = palette.lab[to[to > 0]]
    shift = hers.mean(axis=0) - mine.mean(axis=0)
    scale = hers.std(axis=0) / mine.std(axis=0)
    print(f"  later takes against the approved one: shift {np.round(shift, 4)}, scale {np.round(scale, 3)}")
    if np.abs(shift).max() < 0.004 and np.abs(scale - 1.0).max() < 0.03:
        return None
    moved = (palette.lab - mine.mean(axis=0)) * scale + hers.mean(axis=0)
    table = palette.nearest(moved)
    table[0] = 0
    # White stays white, and what is not used stays itself.
    table[palette.pale] = np.nonzero(palette.pale)[0]
    table[~palette.used] = np.nonzero(~palette.used)[0]
    return table


def trace() -> tuple[dict, dict, Palette, dict]:
    """Every film read and made again: the takes, the traced films, the palette, the rows of each sheet."""
    takes, sheets, rows = {}, {}, {}
    for name, width, height in FILMS:
        takes[name], sheets[name], rows[name] = read(name, width, height)
    palette = Palette(sheets[APPROVED[0]])
    for name in takes:
        other = Palette(sheets[name])
        assert other.flat == palette.flat, f"{name}: not the palette of the approved take"
        palette.used[np.unique(takes[name])] = True
    palette.used[0] = False

    table = recolour(palette, takes[LATER[0]][0], takes[APPROVED[0]][APPROVED[1]])
    traced, states = {}, {}
    for name, width, height in FILMS:
        frames = takes[name]
        if name in GOES_ON:
            other, at = GOES_ON[name]
            hold = states[(other, at)].copy()
        else:
            hold = Hold(frames[0].shape)
        out = np.zeros_like(frames)
        for index, frame in enumerate(frames):
            seen = clean(frame, palette)
            if table is not None and name in LATER:
                seen = table[seen].astype(np.uint8)
            out[index] = hold.draw(seen, settle(seen, palette), palette)
            if any(key == (name, index) for key in GOES_ON.values()):
                states[(name, index)] = hold.copy()
        traced[name] = out
        print(f"  {name}: {len(frames)} frames")
    return takes, traced, palette, rows


def write(name: str, frames: np.ndarray, palette: Palette, rows: int) -> None:
    count, height, width = frames.shape
    tiles = np.zeros((rows * COLUMNS, height, width), dtype=np.uint8)
    tiles[:count] = frames
    sheet = tiles.reshape(rows, COLUMNS, height, width).transpose(0, 2, 1, 3)
    sheet = sheet.reshape(rows * height, COLUMNS * width)
    picture = Image.fromarray(sheet, "P")
    picture.putpalette(palette.flat)
    picture.info["transparency"] = 0
    picture.save(TRACED / f"{name}.png", bits=8, transparency=0, compress_level=7)


def changing(frames: np.ndarray, first: int, last: int) -> float:
    """How many pixels change from one frame to the next, on average."""
    return float(np.mean([(frames[t] != frames[t - 1]).sum() for t in range(first + 1, last + 1)]))


def pale_on_outline(frames: np.ndarray, palette: Palette) -> float:
    total = 0
    for frame in frames:
        solid = frame > 0
        outline = solid & ndimage.binary_dilation(~solid, structure=BLOCK)
        total += int((outline & palette.pale[frame]).sum())
    return total / len(frames)


def report(takes: dict, traced: dict, palette: Palette) -> None:
    stills = {"body": (0, 33), "close": (200, 239), "idle": (0, 28), "glance": (60, 90), "present": (64, 123)}
    print("  pixels that change from a frame to the next while she is still, and pale pixels on her outline:")
    for name, (first, last) in stills.items():
        print(
            f"    {name:8s} changing {changing(takes[name], first, last):7.0f} -> {changing(traced[name], first, last):6.0f}"
            f"    pale on the outline {pale_on_outline(takes[name], palette):5.1f} -> {pale_on_outline(traced[name], palette):3.1f}"
        )
    assert np.array_equal(traced["idle"][0], traced["glance"][0]), "the breath and the glance no longer start alike"
    assert np.array_equal(traced["glance"][90], traced["present"][0]), "the hold and the present no longer meet"


def proof(takes: dict, traced: dict, palette: Palette) -> None:
    """Before and after, enlarged without smoothing, on the dark of the window."""
    shown = [("body", 28, (40, 10, 200, 190)), ("idle", 0, (40, 10, 200, 190)), ("present", 64, (20, 10, 180, 190))]
    scale = 3
    dark = (11, 12, 16)
    tiles = []
    for name, index, box in shown:
        for frames in (takes, traced):
            frame = frames[name][index]
            colour = palette.rgb[frame].astype(np.uint8)
            colour[frame == 0] = dark
            part = Image.fromarray(colour).crop(box)
            tiles.append(part.resize((part.width * scale, part.height * scale), Image.NEAREST))
    width, height = tiles[0].size
    sheet = Image.new("RGB", (len(tiles) * width + (len(tiles) - 1) * 6, height + 22), dark)
    pen = ImageDraw.Draw(sheet)
    for place, tile in enumerate(tiles):
        name, index, _ = shown[place // 2]
        x = place * (width + 6)
        sheet.paste(tile, (x, 22))
        pen.text((x + 6, 5), f"{name} {index}, {'the take' if place % 2 == 0 else 'traced'}", fill=(200, 200, 210))
    PICTURES.mkdir(parents=True, exist_ok=True)
    sheet.save(PICTURES / "lia-trace.png")


def main(arguments: list[str]) -> int:
    print("Tracing Lia over her takes:")
    takes, traced, palette, rows = trace()
    report(takes, traced, palette)
    for name, _, _ in FILMS:
        write(name, traced[name], palette, rows[name])
    if "--proof" in arguments:
        proof(takes, traced, palette)
    print("  written to", TRACED)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
