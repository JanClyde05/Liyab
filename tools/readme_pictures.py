r"""Takes the pictures of the documents again from the last run of the scripts.

    PYTHON tools/readme_pictures.py                    the pictures of the window
    PYTHON tools/readme_pictures.py --sound FOLDER     also the opening as pitch over time,
                                                       from the files `liyab --sounds FOLDER` wrote

A picture in a document is a claim about the program, and goes stale like one: on 14 December
2026 five pictures of the README were still of the build before, and looking at them again
found three faults no test had found. Run this after `tools\run-all.ps1` has worked the
window at its four sizes, and then look at what it wrote. It says which pictures show
something other than they did.

It reads scratch\shots and writes docs\pictures: only the pictures that show something other
than before, so that a picture that was looked at stays the one that was looked at. It starts
nothing and opens no port.
PYTHON is one with Pillow, and for --sound also numpy and matplotlib.
"""
import os
import shutil
import sys
import wave
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
SHOTS = ROOT / 'scratch' / 'shots'
PICTURES = ROOT / 'docs' / 'pictures'

# The picture of a document, and the picture of the run at 1280 by 720 it is taken from.
PLAN = {
    'window.png': '01-start.png',
    'lesson.png': '02-lesson-lit-lines.png',
    'built.png': '05-built.png',
    'error-explained.png': '07-error-explained.png',
    'ask.png': '08-ask.png',
    'libraries.png': '08-shelf.png',
    'closing.png': '11-closing-1.4.png',
    'zoom.png': '11-zoom-200.png',
    'board-pin-map.png': '12-board-c3.png',
    'board-planned.png': '14-board-uno-planned.png',
    'lia-close-view.png': '14-close-view.png',
    'rust-cannot.png': '16-board-pic-cannot.png',
    'lesson-light.png': '16-light-on-verify.png',
    'your-turn.png': '16-simulator-your-turn.png',
    'debug.png': '16-simulator-the-facts-of-a-moment.png',
    'lesson-on-ask.png': '16-a-lesson-on-the-ask-tab.png',
    'ask-library.png': '16-ask-about-a-part.png',
    'libraries-liyab.png': '16-the-words-of-a-library.png',
    'serial-plot.png': '17-serial-plot.png',
    'tools.png': '19-tools-esp32.png',
    'board-rp2040-zero.png': 'b8-01-board-rp2040-zero.png',
    'kit.png': 'b8-02-examples-rp2040-zero.png',
    'board-bluepill-built.png': 'b8-05-bluepill-built.png',
    'libraries-in-use.png': 'l9-04-servo-built.png',
    'opening-she-sends-it.png': '09-intro-2.6.png',
    'lesson-on-the-chip.png': '17-three-rows-by-their-addresses.png',
    'lesson-another-chip.png': '17-the-same-lesson-for-another-chip.png',
    'ask-the-shelf.png': '17-ask-knows-the-shelf.png',
    'ask-answer.png': '18-borrowing.png',
    'ask-no-note.png': '18-no-note.png',
    'lesson-marked.png': '21-lesson-number-after.png',
    'peek.png': '19-peek-toggle.png',
    'peek-told.png': '19-told-of-a-word.png',
    'peek-menu.png': '19-menu-of-a-word.png',
    'step-over.png': '19-over.png',
    'typed-lines.png': '21-library-typed-lines.png',
    'placeholders.png': '20-placeholders-in-the-sketch.png',
    'file-menu.png': '22-file-menu.png',
    'menu-tools.png': '23-menu-tools-board.png',
    'right-button.png': '23-right-button-in-debug-mode.png',
    'find-replace.png': '24-replace.png',
    'new-sketch.png': '25-a-new-sketch-is-the-frame.png',
    'save-your-changes.png': '25-save-your-changes.png',
    'words-offered.png': '26-words-after-a-dot.png',
    'did-you-mean.png': '26-the-card-proposes-the-word.png',
    'ask-lines.png': '27-the-lines-in-the-sketch.png',
    'debug-stop.png': '28-play-stopped-at-the-mark.png',
}
# The window on real boards. These are taken by the scripts of tools\hardware, which need the
# boards plugged in, so they are of the last time that was done and not of the last run.
REAL = {
    'real-zero-uploaded.png': 'hw-zero-2-uploaded.png',
    'real-zero-monitor.png': 'hw-zero-3-listening-again.png',
    'real-c3-uploaded.png': 'hw-c3-2-uploaded.png',
    'real-c3-monitor.png': 'hw-c3-3-listening-again.png',
    'real-wrong-board.png': 'hw-wrong-board.png',
    'real-wrong-chip.png': 'hw-wrong-chip.png',
    'real-port-held.png': 'hw-port-held-zero.png',
    'real-zero-listens.png': 'hw-zero-listens.png',
    'real-placeholder.png': 'hw-placeholder-not-sent.png',
}
# The smallest window, from the run at that size.
SMALL = ('small-window.png', '960x540', '01-start.png')
# Six moments of the opening on one sheet, and four of them with what the camera does.
MOMENTS = ['0.95', '1.3', '2.6', '3.36', '3.97', '4.57']
CAMERA = [
    ('0.35', 'close on Lia'),
    ('1.75', 'in on the code'),
    ('3.36', 'in on the mark'),
    ('4.57', 'back, and still'),
]
# Lia at work, three times: her panel cut out of three pictures of the run.
LIA = ['10-watches-typing.png', '10-built.png', '12-trophy.png']
LIA_PANEL = (962, 60, 1280, 420)
# When each sound of the opening begins, on the opening's own count. It is played slower
# than it is counted, and the picture of what is heard puts each at the second it is played.
HEARD = [
    (0.15, 'she waves'), (0.5, 'the editor opens'), (0.62, 'her keys'), (1.22, 'the idea'),
    (1.5, 'her keys'), (2.02, 'Verify'), (2.3, 'it builds'), (2.42, 'the bolt'),
    (2.85, 'the editor closes'), (3.3, 'the mark is whole'), (3.66, 'the name'),
    (4.45, 'her nod'), (5.0, 'the mark flies'),
]


# The parts of the window in which nothing breathes or blinks: the bar at the top, the rail
# and the list at the left, the bar at the bottom. Each as shares of the width and the height.
STILL = [(0.0, 0.0, 1.0, 0.065), (0.0, 0.065, 0.27, 0.83), (0.0, 0.966, 1.0, 1.0)]
# A still part is held in pieces of this many pixels, about three letters of the list.
PIECE = (48, 24)


def apart(one, other, size):
    """How far two pictures are apart: the mean difference of their pixels, made small first."""
    small_one = one.resize(size, Image.BILINEAR).tobytes()
    small_other = other.resize(size, Image.BILINEAR).tobytes()
    return sum(abs(a - b) for a, b in zip(small_one, small_other)) / len(small_one)


def differs_in_a_piece(one, other):
    """Whether two pictures of a still part of the window differ anywhere in them.

    The part is cut into pieces of 48 by 24 pixels, about three letters each, and it
    differs when the pixels of any one piece are more than two steps of brightness apart on
    average. One figure that changed is four to eight steps in its piece.
    """
    difference = ImageChops.difference(one, other).convert('L')
    pieces = (max(1, -(-difference.width // PIECE[0])), max(1, -(-difference.height // PIECE[1])))
    return difference.resize(pieces, Image.BOX).getextrema()[1] > 2


def same(first, second, window=True):
    """Whether two picture files show the same thing.

    Two pictures of the same moment are never the same pixel for pixel: Lia breathes, a caret
    blinks, a spark has moved on. So both are made small, and they count as the same when
    their pixels differ by less than a quarter of a step of brightness on average.

    That alone is too coarse for a picture of the window. On 14 December 2026 the first
    picture of the README showed a port that Liyab no longer chooses, and a list of lessons
    that was five lessons short, and by that measure it was "the same": one word in the bar
    at the top is a twentieth of a step. So the parts of the window where nothing moves were
    held on their own, a quarter of their size, with a mean over each part. That evening it
    was too coarse again: the list said "0 / 158" in the picture and "0 / 161" in the run,
    and two figures in a list of a quarter of a million pixels are far below any mean worth
    having. And the figures stood at the right edge of the list, which is wider than the
    part that was held: the part ended four pixels into them, and in the smallest window
    before them. So the list is held to its whole width at every size now, with the
    numbers of the lines beside it, and a still part piece by piece, each about three
    letters large: one piece that differs is enough (`differs_in_a_piece`). A picture in
    which a lesson's
    light stands in one of those parts is taken anew at every run, because the light moves.
    With `window=False` only the whole is compared: for a sheet put together from several
    pictures.
    """
    if not first.exists() or not second.exists():
        return False
    with Image.open(first) as one, Image.open(second) as other:
        if one.size != other.size:
            return False
        one = one.convert('RGB')
        other = other.convert('RGB')
        if apart(one, other, (192, 108)) >= 0.25:
            return False
        if window:
            width, height = one.size
            for left, top, right, bottom in STILL:
                box = (int(left * width), int(top * height), int(right * width), int(bottom * height))
                if differs_in_a_piece(one.crop(box), other.crop(box)):
                    return False
    return True


def keep(picture, name, changed, window=False):
    """Saves a picture that was put together here, and notes whether it is a new one."""
    path = PICTURES / name
    fresh = PICTURES / (name + '.new.png')
    picture.save(fresh)
    if same(fresh, path, window=window):
        # The one that is there shows the same: it stays.
        fresh.unlink()
    else:
        changed.append(name)
        fresh.replace(path)


# The pictures that show the Tools list, which says where the tools of this PC were found:
# in the folder of whoever uses the PC, which carries that person's name.
SHOWS_A_FOLDER = ['tools.png']
# The text of a list at the left: Plus Jakarta Sans at 11.5 points.
LIST_FONT = (ROOT / 'assets' / 'fonts' / 'PlusJakartaSans-Regular.ttf', 11.5)
# Where the list at the left stands in a picture of 1280 by 720, and where in it a path
# begins after the words "Found at" or "Found in".
LIST_BOX = (70, 90, 297, 700)
PATH_BEGINS = (120, 175)


def ink_columns(grey, box, ground, margin=28):
    """The columns of a box in which something is drawn that is not the ground."""
    left, top, right, bottom = box
    return [x for x in range(left, right) if max(grey.crop((x, top, x + 1, bottom)).tobytes()) > ground + margin]


def without_the_folder_of_the_owner(picture):
    """A picture of the Tools list with the folder of the PC's owner painted over, and
    how many lines were painted.

    The Tools list says where each tool was found, and on most computers that is inside
    the folder of the person who uses it, which carries their name: C:\\Users\\NAME. The
    pictures of the documents are of the owner's PC. From 13 to 15 December 2026 the
    picture of the Tools list showed that folder, in three lines, and nobody had seen it:
    the texts of the documents are searched for it, and a picture is no text.

    So the beginning of that folder, up to the name, is drawn here in the typeface of the
    list and looked for in the picture. Where it stands, the rest of the line is painted
    over with "(not shown here)", and so is the rest of the name where it goes on in the
    line below. The name itself is in no file of this tool: it is taken from the computer
    the tool runs on. The program shows the folder: it is the student's own PC.
    """
    home = os.environ.get('USERPROFILE', '')
    if '\\' not in home:
        return picture.convert('RGB'), 0
    head, name = home.rsplit('\\', 1)
    font = ImageFont.truetype(str(LIST_FONT[0]), LIST_FONT[1])
    left, top, right, bottom = font.getbbox(head + '\\')
    label = Image.new('L', (right - left + 2, bottom - top + 2), 0)
    ImageDraw.Draw(label).text((1 - left, 1 - top), head + '\\', font=font, fill=255)
    wanted = list(label.tobytes())
    picture = picture.convert('RGB')
    grey = picture.convert('L')
    places = []
    for y in range(LIST_BOX[1], LIST_BOX[3] - label.height):
        for x in range(PATH_BEGINS[0], PATH_BEGINS[1]):
            score = alike(grey.crop((x, y, x + label.width, y + label.height)).tobytes(), wanted)
            if score > 0.6:
                near = [n for n, (_, px, py) in enumerate(places) if abs(px - x) < 6 and abs(py - y) < 6]
                if not near:
                    places.append((score, x, y))
                elif score > places[near[0]][0]:
                    places[near[0]] = (score, x, y)
    pen = ImageDraw.Draw(picture)
    for _, x, y in places:
        band = (y - 3, y + label.height + 2)
        ground = picture.getpixel((LIST_BOX[2] - 2, y + label.height // 2))
        level = sum(ground) // 3
        # How much of the name stands on this line: up to where its letters end.
        columns = ink_columns(grey, (x, band[0], LIST_BOX[2], band[1]), level)
        room = (max(columns) if columns else x) - (x + label.width) + 2
        here = next((count for count in range(len(name), -1, -1) if font.getlength(name[:count]) <= room + 3), 0)
        rest = name[here:].lstrip()
        pen.rectangle((x - 1, band[0], LIST_BOX[2], band[1]), fill=ground)
        pen.text((x + 3, y + 1 - top), '(not shown here)', font=font, fill=(171, 175, 190))
        if not rest:
            continue
        # The line under it begins with the rest of the name.
        for row in range(band[1] + 1, band[1] + 14):
            if max(grey.crop((LIST_BOX[0], row, LIST_BOX[2], row + 1)).tobytes()) > level + 28:
                columns = ink_columns(grey, (LIST_BOX[0] + 30, row - 2, LIST_BOX[2], row + label.height + 2), level, margin=10)
                if columns:
                    start = min(columns)
                    pen.rectangle((start - 3, row - 4, start + int(font.getlength(rest)) - 3, row + label.height + 3), fill=ground)
                break
    return picture, len(places)


# What the tool that uploads to an ESP32 writes before the own number of the board.
NUMBER_LABEL = 'MAC address:'
# The text of the Output tab: JetBrains Mono at 11.5 points, a point to a pixel in a run.
OUTPUT_FONT = (ROOT / 'assets' / 'fonts' / 'JetBrainsMono-Regular.ttf', 11.5)


def alike(one, other):
    """How alike two rows of grey values are, from -1 to 1."""
    mean_one = sum(one) / len(one)
    mean_other = sum(other) / len(other)
    top = sum((a - mean_one) * (b - mean_other) for a, b in zip(one, other))
    spread = (sum((a - mean_one) ** 2 for a in one) * sum((b - mean_other) ** 2 for b in other)) ** 0.5
    return top / spread if spread else 0.0


def without_the_number_of_the_board(picture):
    """A picture of the window with the own number of a board painted over, and whether
    anything was painted.

    After an upload to an ESP32 the Output tab shows what the tool wrote, and one line of
    it is the own number of the board, its MAC address. The pictures of the documents are
    of the owner's own board, and that number is his. So the line is found by its label,
    drawn here in the typeface of the Output tab and held against the picture, and what
    follows the label is painted over with the words "(not shown here)". It is the one
    place where a picture of these pages is not as the program drew it. The program
    itself shows the number: it is the student's own board on the student's own screen.
    """
    font = ImageFont.truetype(str(OUTPUT_FONT[0]), OUTPUT_FONT[1])
    left, top, right, bottom = font.getbbox(NUMBER_LABEL)
    label = Image.new('L', (right - left + 2, bottom - top + 2), 0)
    ImageDraw.Draw(label).text((1 - left, 1 - top), NUMBER_LABEL, font=font, fill=255)
    wanted = list(label.tobytes())
    picture = picture.convert('RGB')
    grey = picture.convert('L')
    width, height = grey.size
    # The lines of the Output tab begin a little right of the list at the left.
    first = int(width * 0.243) - 4
    best, place = 0.0, None
    for x in range(first, first + 9):
        column = grey.crop((x, 0, x + label.width, height)).tobytes()
        for y in range(height // 3, height - label.height):
            start = y * label.width
            score = alike(column[start:start + len(wanted)], wanted)
            if score > best:
                best, place = score, (x, y)
    if best < 0.55:
        return picture, False
    x, y = place
    ground = picture.getpixel((x - 6, y + label.height // 2))
    pen = ImageDraw.Draw(picture)
    pen.rectangle((x + label.width + 1, y - 2, x + label.width + 300, y + label.height + 2), fill=ground)
    pen.text((x + label.width + 50, y + 1 - top), '(not shown here)', font=font, fill=(130, 132, 148))
    return picture, True


def moments_sheet(run):
    """Six moments of the opening, three to a row."""
    cell, gap = (640, 360), 8
    sheet = Image.new('RGB', (3 * cell[0] + 4 * gap, 2 * cell[1] + 3 * gap), (16, 17, 24))
    for n, moment in enumerate(MOMENTS):
        picture = Image.open(run / f'09-intro-{moment}.png').convert('RGB').resize(cell, Image.LANCZOS)
        sheet.paste(picture, (gap + (n % 3) * (cell[0] + gap), gap + (n // 3) * (cell[1] + gap)))
    return sheet


def camera_sheet(run):
    """Four moments of the opening, each with what the camera is doing then."""
    cell, gap, label = (640, 360), 12, 28
    font = ImageFont.truetype(str(ROOT / 'assets' / 'fonts' / 'JetBrainsMono-Regular.ttf'), 15)
    sheet = Image.new('RGB', (2 * cell[0] + gap, 2 * (cell[1] + label)), (13, 13, 17))
    pen = ImageDraw.Draw(sheet)
    for n, (moment, what) in enumerate(CAMERA):
        left = (n % 2) * (cell[0] + gap)
        top = (n // 2) * (cell[1] + label)
        picture = Image.open(run / f'09-intro-{moment}.png').convert('RGB').resize(cell, Image.LANCZOS)
        sheet.paste(picture, (left, top))
        pen.text((left + 8, top + cell[1] + 5), f'{moment} s: {what}', font=font, fill=(233, 201, 160))
    return sheet


def lia_sheet(run):
    """Lia watching the typing, glad of a build, and holding a trophy, side by side."""
    gap = 8
    panels = [Image.open(run / name).convert('RGB').crop(LIA_PANEL) for name in LIA]
    sheet = Image.new(
        'RGB',
        (sum(panel.width for panel in panels) + gap * (len(panels) + 1), panels[0].height + 2 * gap),
        (16, 17, 24),
    )
    left = gap
    for panel in panels:
        sheet.paste(panel, (left, gap))
        left += panel.width + gap
    return sheet


def sound_picture(folder):
    """The opening as it is heard: its level, and its pitch over time."""
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    import numpy as np

    with wave.open(str(Path(folder) / 'the-opening.wav'), 'rb') as file:
        rate = file.getframerate()
        heard = np.frombuffer(file.readframes(file.getnframes()), dtype=np.int16).astype(np.float32) / 32767.0
    figure, (level, pitch) = plt.subplots(2, 1, figsize=(13, 6.6), sharex=True, gridspec_kw={'height_ratios': [1, 2.6]})
    level.plot(np.arange(len(heard)) / rate, heard, color='#E8590C', linewidth=0.5)
    level.set_ylim(-1, 1)
    level.set_ylabel('level')
    level.set_title('The opening of Liyab as it is heard, made by liyab --sounds (no ear has judged it)')
    # The smallest of numbers is added so that silence is very quiet and not nothing at all.
    pitch.specgram(heard + 1e-7, NFFT=2048, Fs=rate, noverlap=1792, cmap='magma', vmin=-110, vmax=-30)
    pitch.set_yscale('log')
    pitch.set_ylim(50, 12000)
    pitch.set_ylabel('pitch, Hz')
    pitch.set_xlabel('seconds since the opening began')
    # liyab --sounds writes the clock beside the sound: a moment of the opening's own count
    # and the second it is played at.
    rows = (Path(folder) / 'the-opening-clock.txt').read_text(encoding='utf-8').splitlines()[1:]
    moments = [float(row.split()[0]) for row in rows]
    seconds = [float(row.split()[1]) for row in rows]
    for moment, what in HEARD:
        at = float(np.interp(moment, moments, seconds))
        pitch.axvline(at, color='white', linewidth=0.5, alpha=0.55)
        pitch.text(at + 0.04, 10500, what, rotation=90, color='white', fontsize=7, va='top')
    figure.tight_layout()
    path = PICTURES / 'opening-sound.png'
    figure.savefig(path, dpi=100)
    plt.close(figure)
    return path


def main(arguments):
    run = SHOTS / 'at-1280x720'
    if not run.is_dir():
        print(f'{run} is not there. Work the window first: tools\\run-all.ps1 with its four sizes.')
        return 1
    missing = [source for source in list(PLAN.values()) + LIA if not (run / source).exists()]
    missing += [f'09-intro-{moment}.png' for moment in MOMENTS + [m for m, _ in CAMERA] if not (run / f'09-intro-{moment}.png').exists()]
    small = SHOTS / f'at-{SMALL[1]}' / SMALL[2]
    if not small.exists():
        missing.append(str(small))
    if missing:
        print('The run did not leave these pictures: ' + ', '.join(sorted(set(missing))))
        return 1

    # A picture that shows the same as the one that is there is left as it is: two pictures
    # of one moment are never the same letter for letter, and thirty new files at every run
    # would fill the repository with pictures nobody can tell apart.
    changed = []
    folders = []
    for name, source in list(PLAN.items()) + [(SMALL[0], None)]:
        taken = small if source is None else run / source
        if name in SHOWS_A_FOLDER:
            # The picture is painted first and then held against the one that is there,
            # which is painted too.
            with Image.open(taken) as picture:
                shown, lines = without_the_folder_of_the_owner(picture)
            # Since the thirteenth build the list says "your user folder" where that
            # folder begins, and the picture shows nobody's name. Should a picture show
            # the folder all the same, it is painted over as before, and said to be.
            if lines:
                folders.append(name)
            keep(shown, name, changed, window=True)
        elif not same(taken, PICTURES / name):
            changed.append(name)
            shutil.copyfile(taken, PICTURES / name)
    keep(moments_sheet(run), 'intro.png', changed)
    keep(camera_sheet(run), 'opening-camera.png', changed)
    keep(lia_sheet(run), 'lia.png', changed)
    # The lock on a port is tried on a real port by a script of its own, when a board is there.
    lock = SHOTS / 'lock-the-port-is-locked.png'
    if lock.exists() and not same(lock, PICTURES / 'port-lock.png'):
        changed.append('port-lock.png')
        shutil.copyfile(lock, PICTURES / 'port-lock.png')
    # And so is the window on real boards, by the scripts of tools\hardware.
    real = 0
    hidden = []
    for name, source in REAL.items():
        taken = SHOTS / source
        if taken.exists():
            with Image.open(taken) as picture:
                shown, painted = without_the_number_of_the_board(picture)
            if painted:
                # A picture that was painted is always written: what is painted is small,
                # and the measure of "the same" would let the number stand.
                hidden.append(name)
                shown.save(PICTURES / name)
            else:
                keep(shown, name, changed, window=True)
            real += 1
    if '--sound' in arguments:
        folder = arguments[arguments.index('--sound') + 1]
        sound_picture(folder)
        changed.append('opening-sound.png (drawn again)')

    # The ones of the plan, the small window, and the three sheets put together here.
    total = len(PLAN) + 1 + 3 + lock.exists()
    print(f'{total} pictures of the run in {run} were held against the ones in the documents.')
    if real:
        print(f'{real} pictures of the window on real boards, from {SHOTS}, as well.')
    for name in hidden:
        print(f'The own number of the board is painted over in docs\\pictures\\{name}.')
    for name in folders:
        print(f'The folder of the owner of this PC is painted over in docs\\pictures\\{name}.')
    if changed:
        if len(changed) == 1:
            print('1 is not what it was, and was taken anew. Look at it:')
        else:
            print(f'{len(changed)} are not what they were, and were taken anew. Look at each:')
        for name in changed:
            print(f'   docs\\pictures\\{name}')
    else:
        print('None of them changed, and none was written.')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
