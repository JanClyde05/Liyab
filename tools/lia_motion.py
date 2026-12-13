"""Lia's interaction films: a breathing idle, a glance at the editor, and presenting the code.

Run only when the artwork changes; the IDE needs none of this. Python 3.10+, with NumPy,
SciPy, Pillow and PyAV.

    python tools/lia_motion.py BODY.mp4 GLANCE.mp4 PRESENT.mp4

BODY is the approved full-body take the turn was made from. GLANCE and PRESENT are the two
takes made from the reference frames in docs/Omni: front to editor glance, and glance to
presenting hand. Each is checked by its hash, so a different take is refused.

What it does to the two new takes, and why:

1. The video model kept her proportions to the pixel and softened two details of the face:
   the four-point sparkle in each eye became a round dot, and the cheeks lost their pink.
   Both are put back from the approved take: the sparkle itself is cut from its first frame
   and set on the dot the new take has, and the pink is given the strength it had.
2. Compression noise makes a still pose shimmer when its frames are played. Each pixel is
   averaged with its neighbours in time, but only where the picture stands still there, so
   a moving sleeve leaves no ghost.
3. Every film begins and ends on a frame of another film, exactly: the glance begins on the
   idle, the hand rises from the end of the glance, the breathing loop closes on itself.
   The joins are cross-faded over a few frames in which she does not move.
"""
import hashlib
import importlib.util
import json
import math
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy import ndimage as ndi

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets" / "lia"
PICTURES = ROOT / "docs" / "pictures"
RECORD = ASSETS / "character.json"

SOURCES = {
    "body": "16829299dc79bdc3d766836ba6ceea33129472187e625af478351a39a5dc1cca",
    "glance": "4340c2f18b5a0e4cb9964d5dfd8b4a68cc5a118acc7f669d758b3f09696ba159",
    "present": "20b960c8790f1174e704bbbd3d88737f515462db625d4cb25e5c36ec6226f286",
}
CANVAS = [1280, 720]
FPS = 24
# The same window onto the take as the approved body sheet, at the same scale.
CROP = [400, 0, 880, 720]
TILE = [240, 360]
COLUMNS = 12
BACKDROP = np.array([210.0, 225.0, 233.0], dtype=np.float32)

# Where things are in the full frame of the takes, in pixels.
HEAD_BOX = (520, 40, 760, 250)
FACE_BOX = (540, 95, 745, 215)
STAR_RADIUS = 7

# Frames of the takes that the films are cut from. Counted from nought.
IDLE = (0, 28)
TURN_END = 90
GLANCE_HOLD = 150
BLINK_CLOSED = (157, 158)
RAISE_END = 64
LOOP_END = 123
NOD = (146, 178)


def load_turn_tools():
    spec = importlib.util.spec_from_file_location("lia_turn", ROOT / "tools" / "lia_turn.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def decode(path, expected_hash):
    import av

    if digest(path) != expected_hash:
        raise ValueError(f"{path} is not the take this tool was made for")
    frames = []
    with av.open(str(path)) as movie:
        video = movie.streams.video[0]
        if [video.width, video.height] != CANVAS or video.average_rate != FPS:
            raise ValueError(f"{path}: the size or the rate of the take changed")
        for frame in movie.decode(video):
            frames.append(frame.to_ndarray(format="rgb24"))
    if len(frames) != 240:
        raise ValueError(f"{path}: {len(frames)} frames, not 240")
    return frames


# ----- the face: sparkle and blush -----


def find_eyes(frame):
    """Both irises: centre, area and box in frame coordinates, the left of the picture first."""
    left, top, right, bottom = HEAD_BOX
    view = frame[top:bottom, left:right].astype(np.int16)
    red, green, blue = view.transpose(2, 0, 1)
    iris = (blue > 140) & (blue - red > 55) & (green - red > 10)
    iris = ndi.binary_closing(iris, structure=np.ones((3, 3), dtype=bool))
    labels, count = ndi.label(iris)
    if count == 0:
        return []
    sizes = np.bincount(labels.ravel())
    sizes[0] = 0
    found = []
    for index in np.argsort(sizes)[::-1][:2]:
        if sizes[index] < 25:
            continue
        rows, columns = np.nonzero(labels == index)
        found.append(
            {
                "x": float(columns.mean()) + left,
                "area": int(sizes[index]),
                "box": (
                    int(columns.min()) + left,
                    int(rows.min()) + top,
                    int(columns.max()) + left + 1,
                    int(rows.max()) + top + 1,
                ),
            }
        )
    return sorted(found, key=lambda eye: eye["x"])


def highlight(frame, eye, threshold=168):
    """The bright dot inside one iris, away from the white of the eye. None under a lid."""
    left, top, right, bottom = eye["box"]
    inner = (left + 3, top + 1, right - 3, bottom - 4)
    if inner[2] - inner[0] < 4 or inner[3] - inner[1] < 4:
        return None
    view = frame[inner[1] : inner[3], inner[0] : inner[2]].astype(np.int16)
    labels, count = ndi.label(view.min(axis=2) > threshold)
    centre_x = (inner[2] - inner[0]) / 2.0
    centre_y = (inner[3] - inner[1]) / 2.0
    best = None
    for index in range(1, count + 1):
        rows, columns = np.nonzero(labels == index)
        if len(rows) < 4:
            continue
        distance = abs(columns.mean() - centre_x) + abs(rows.mean() - centre_y)
        if best is None or distance < best[0]:
            best = (distance, rows, columns)
    if best is None:
        return None
    _, rows, columns = best
    return {
        "x": float(columns.mean()) + inner[0],
        "y": float(rows.mean()) + inner[1],
        "area": int(len(rows)),
    }


def cut_stars(approved):
    """The sparkle of each eye, cut from the approved take: its colours and how solid it is."""
    stars = []
    for eye in find_eyes(approved):
        dot = highlight(approved, eye)
        x, y = round(dot["x"]), round(dot["y"])
        window = approved[y - STAR_RADIUS : y + STAR_RADIUS + 1, x - STAR_RADIUS : x + STAR_RADIUS + 1]
        window = window.astype(np.float32)
        alpha = np.clip((window.min(axis=2) - 120.0) / 80.0, 0.0, 1.0)
        labels, _ = ndi.label(alpha > 0.05)
        alpha[labels != labels[STAR_RADIUS, STAR_RADIUS]] = 0.0
        stars.append({"rgb": window, "alpha": alpha})
    if len(stars) != 2:
        raise ValueError("The approved take does not show both eyes in its first frame")
    return stars


def restore_sparkle(frame, stars):
    eyes = find_eyes(frame)
    if len(eyes) != 2:
        return frame
    out = frame.astype(np.float32)
    radius = STAR_RADIUS
    for eye, star in zip(eyes, stars):
        dot = highlight(frame, eye)
        if dot is None or dot["area"] < 8:
            continue
        x, y = round(dot["x"]), round(dot["y"])
        window = out[y - radius : y + radius + 1, x - radius : x + radius + 1]
        source = frame[y - radius : y + radius + 1, x - radius : x + radius + 1].astype(np.int16)
        red, _, blue = source.transpose(2, 0, 1)
        is_iris = (blue > 140) & (blue - red > 55)
        if is_iris.sum() < 30:
            continue
        iris_colour = np.median(source[is_iris], axis=0)
        # The round dot of the video becomes iris again, then the approved star goes on top.
        bright = source.min(axis=2) > 150
        labels, _ = ndi.label(bright)
        label = labels[radius, radius] or int(labels[radius - 1 : radius + 2, radius - 1 : radius + 2].max())
        covered = np.zeros(bright.shape, dtype=bool)
        if label:
            covered = ndi.binary_dilation(labels == label)
            window[covered] = iris_colour
        # Never over a lid, a lash or skin.
        allowed = ndi.binary_dilation(is_iris | covered).astype(np.float32)
        alpha = (star["alpha"] * allowed)[:, :, None]
        window[:] = window * (1.0 - alpha) + star["rgb"] * alpha
    return np.clip(out, 0, 255).astype(np.uint8)


def restore_blush(frame):
    out = frame.astype(np.float32)
    left, top, right, bottom = FACE_BOX
    view = out[top:bottom, left:right]
    red, green, blue = view[:, :, 0], view[:, :, 1], view[:, :, 2]
    skin = (red > 222) & (green > 140) & (green < 238) & (blue > 118) & (blue < 218) & (red - blue > 22)
    if skin.sum() < 200:
        return frame
    pink = (blue - green) - np.median((blue - green)[skin])
    amount = ndi.gaussian_filter(np.clip((pink - 3.0) * 1.35, 0.0, 34.0) * skin, 0.8)
    green -= 0.58 * amount
    blue += 0.42 * amount
    return np.clip(out, 0, 255).astype(np.uint8)


# ----- time: steady where she stands still -----


def cropped(frame):
    left, top, right, bottom = CROP
    return np.ascontiguousarray(frame[top:bottom, left:right])


def steady(crops, reach=3, sigma=1.6, threshold=13.0):
    smooth = [ndi.uniform_filter(crop.astype(np.float32), size=(3, 3, 1)) for crop in crops]
    cleaned = []
    for index, crop in enumerate(crops):
        total = np.zeros(crop.shape, dtype=np.float32)
        weight = np.zeros(crop.shape[:2], dtype=np.float32)
        for offset in range(-reach, reach + 1):
            other = index + offset
            if other < 0 or other >= len(crops):
                continue
            gain = math.exp(-0.5 * (offset / sigma) ** 2)
            if offset == 0:
                still = np.ones(weight.shape, dtype=np.float32)
            else:
                change = np.abs(smooth[other] - smooth[index]).max(axis=2)
                # A moving edge keeps a margin.
                still = ndi.minimum_filter((change < threshold).astype(np.float32), size=5)
            total += crops[other].astype(np.float32) * (gain * still)[:, :, None]
            weight += gain * still
        cleaned.append(total / weight[:, :, None])
    return cleaned


def blend(first, second, amount):
    return first * (1.0 - amount) + second * amount


def soft_box(shape, box, feather):
    height, width = shape
    left, top, right, bottom = box
    ys = np.arange(height, dtype=np.float32)[:, None]
    xs = np.arange(width, dtype=np.float32)[None, :]
    dx = np.maximum(np.maximum(left - xs, xs - right), 0.0)
    dy = np.maximum(np.maximum(top - ys, ys - bottom), 0.0)
    return np.clip(1.0 - np.sqrt(dx * dx + dy * dy) / feather, 0.0, 1.0)


def on_backdrop(turn, crop):
    """A frame of the approved take with its studio floor replaced by the flat backdrop."""
    mask = turn.matte(np.clip(np.rint(crop), 0, 255).astype(np.uint8))
    soft = ndi.gaussian_filter(mask.astype(np.float32), 0.6)[:, :, None]
    return crop * soft + BACKDROP * (1.0 - soft)


# ----- the films -----


def make_films(turn, body, glance, present):
    stars = cut_stars(body[0])
    # The approved take, steady: her breathing at rest.
    rest = steady([cropped(frame) for frame in body[: IDLE[1] + 4]])
    idle = [on_backdrop(turn, rest[index]) for index in range(IDLE[0], IDLE[1] + 1)]

    look = steady([cropped(restore_blush(restore_sparkle(frame, stars))) for frame in glance])
    show = steady([cropped(restore_blush(restore_sparkle(frame, stars))) for frame in present])

    # The glance begins on the first frame of the idle and ends on one steady hold.
    hold = look[GLANCE_HOLD]
    film_glance = []
    for source in range(0, TURN_END + 1):
        frame = look[source]
        if source < 8:
            frame = blend(idle[0], frame, source / 8.0)
        if source >= TURN_END - 11:
            frame = blend(frame, hold, (source - (TURN_END - 12)) / 12.0)
        film_glance.append(frame)
    # Only her eyes move in the blink. Everything else stays the hold, to the pixel.
    eyes = soft_box(hold.shape[:2], (583 - CROP[0], 122, 668 - CROP[0], 168), 5.0)[:, :, None]
    for source in BLINK_CLOSED:
        film_glance.append(blend(hold, look[source], eyes))

    # The hand rises from the hold of the glance, then she breathes in a loop that closes.
    film_present = []
    for source in range(0, RAISE_END + 1):
        frame = show[source]
        if source < 6:
            frame = blend(hold, frame, source / 6.0)
        film_present.append(frame)
    loop_start = show[RAISE_END]
    for source in range(RAISE_END + 1, LOOP_END + 1):
        frame = show[source]
        if source >= LOOP_END - 7:
            frame = blend(frame, loop_start, (source - (LOOP_END - 8)) / 9.0)
        film_present.append(frame)
    # The nod leaves the loop where the raised hand matches its first frame best.
    arm = (slice(200, 440), slice(20, 260))
    first = show[NOD[0]]
    scores = [float(np.abs(show[source][arm] - first[arm]).mean()) for source in range(RAISE_END, LOOP_END + 1)]
    nod_from = RAISE_END + int(np.argmin(scores))
    join = film_present[nod_from]
    sources = list(range(NOD[0], NOD[1] + 1))
    for position, source in enumerate(sources):
        frame = show[source]
        if position < 4:
            frame = blend(join, frame, (position + 1) / 5.0)
        remaining = len(sources) - 1 - position
        if remaining < 6:
            frame = blend(frame, loop_start, (6 - remaining) / 7.0)
        film_present.append(frame)
    return {"idle": idle, "glance": film_glance, "present": film_present}, nod_from


def write_sheet(turn, palette, name, frames):
    tiles = []
    for frame in frames:
        crop = np.ascontiguousarray(np.clip(np.rint(frame), 0, 255).astype(np.uint8))
        tiles.append(turn.sprite(crop, tuple(TILE), palette))
    rows = math.ceil(len(tiles) / COLUMNS)
    sheet = Image.new("P", (COLUMNS * TILE[0], rows * TILE[1]))
    sheet.putpalette(palette.getpalette())
    sheet.info["transparency"] = 0
    for index, tile in enumerate(tiles):
        sheet.paste(tile, (TILE[0] * (index % COLUMNS), TILE[1] * (index // COLUMNS)))
    # A take is not shown as it is: `lia_trace.py` makes the sheets the build packs from it.
    (ASSETS / "source").mkdir(exist_ok=True)
    sheet.save(ASSETS / "source" / f"{name}.png", bits=8, transparency=0, compress_level=7)
    return tiles, hashlib.sha256(sheet.tobytes()).hexdigest()


def preview(palette, tiles, nod_from):
    """A picture of the films' key frames, and a moving picture of them played in order."""
    dark = (24, 25, 32)

    def shown(tile, scale=1):
        canvas = Image.new("RGBA", tile.size, dark + (255,))
        canvas.alpha_composite(tile.convert("RGBA"))
        if scale != 1:
            canvas = canvas.resize((tile.width * scale, tile.height * scale), Image.Resampling.NEAREST)
        return canvas.convert("RGB")

    picks = [
        ("idle", 0), ("idle", 14), ("idle", 28),
        ("glance", 13), ("glance", 22), ("glance", 40), ("glance", 90), ("glance", 91),
        ("present", 14), ("present", 24), ("present", 38), ("present", 64), ("present", 94), ("present", 137),
    ]
    sheet = Image.new("RGB", (7 * TILE[0], 2 * TILE[1]), dark)
    for position, (film, index) in enumerate(picks):
        sheet.paste(shown(tiles[film][index]), (TILE[0] * (position % 7), TILE[1] * (position // 7)))
    sheet.save(PICTURES / "lia-motion.png")

    order = []
    order += [("idle", index) for index in list(range(0, 29, 2)) + list(range(28, -1, -2))]
    order += [("glance", index) for index in range(0, 91, 2)]
    order += [("glance", 90)] * 6 + [("glance", 91), ("glance", 92), ("glance", 90), ("glance", 90)]
    order += [("present", index) for index in range(0, 65, 2)]
    order += [("present", index) for index in range(64, nod_from, 2)]
    order += [("present", index) for index in range(124, 157, 2)]
    order += [("present", index) for index in range(64, 0, -3)]
    order += [("glance", index) for index in range(90, 0, -4)]
    frames = [shown(tiles[film][index]).quantize(colors=96, dither=Image.Dither.NONE) for film, index in order]
    frames[0].save(
        PICTURES / "lia-motion.gif",
        save_all=True,
        append_images=frames[1:],
        duration=84,
        loop=0,
        disposal=1,
        optimize=False,
    )


def main(body_path, glance_path, present_path):
    turn = load_turn_tools()
    record = json.loads(RECORD.read_text(encoding="utf8"))
    motion = record["motion"]
    palette = turn.studio_palette(motion["colors"])
    body = decode(body_path, SOURCES["body"])
    glance = decode(glance_path, SOURCES["glance"])
    present = decode(present_path, SOURCES["present"])
    films, nod_from = make_films(turn, body, glance, present)
    tiles = {}
    for name, frames in films.items():
        tiles[name], pixels = write_sheet(turn, palette, name, frames)
        motion["sheets"][name] = {
            "source": {"idle": "the approved body take", "glance": "docs/Omni shot 01", "present": "docs/Omni shot 02"}[name],
            "sha256_video": SOURCES["body" if name == "idle" else name],
            "canvas": CANVAS,
            "crop": CROP,
            "tile": TILE,
            "frames": len(frames),
            "file": f"{name}.png",
            "sha256_indices": pixels,
        }
        print(f"{name}: {len(frames)} frames")
    motion["interaction"] = {
        "note": "Film frame numbers, counted from nought. Each film begins exactly on the frame named in `joins`.",
        "idle": {"breath": [0, IDLE[1] - IDLE[0]], "play": "forward then backward"},
        "glance": {"turn": [0, TURN_END], "hold": TURN_END, "blink_closed": [TURN_END + 1, TURN_END + 2]},
        "present": {
            "raise": [0, RAISE_END],
            "loop": [RAISE_END, LOOP_END],
            "nod": [LOOP_END + 1, LOOP_END + 1 + NOD[1] - NOD[0]],
            "nod_from": nod_from,
        },
        "joins": {
            "glance 0": "idle 0",
            "present 0": f"glance {TURN_END}",
            f"present {LOOP_END}": f"present {RAISE_END}",
            "present nod end": f"present {RAISE_END}",
        },
    }
    RECORD.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf8")
    preview(palette, tiles, nod_from)
    print("nod leaves the loop at frame", nod_from)


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    main(*sys.argv[1:])
