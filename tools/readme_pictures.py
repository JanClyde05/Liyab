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
import shutil
import sys
import wave
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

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
# When each sound of the opening begins, for the picture of what is heard.
HEARD = [
    (0.15, 'she waves'), (0.5, 'the editor opens'), (0.62, 'her keys'), (1.22, 'the idea'),
    (1.5, 'her keys'), (2.02, 'Verify'), (2.3, 'it builds'), (2.42, 'the bolt'),
    (2.85, 'the editor closes'), (3.3, 'the mark is whole'), (3.66, 'the name'),
    (4.45, 'her nod'), (5.0, 'the mark flies'),
]


def same(first, second):
    """Whether two picture files show the same thing.

    Two pictures of the same moment are never the same pixel for pixel: Lia breathes, a caret
    blinks, a spark has moved on. So both are made small, and they count as the same when
    their pixels differ by less than a quarter of a step of brightness on average. A word
    that changed, or a list with one more row, is well above that.
    """
    if not first.exists() or not second.exists():
        return False
    with Image.open(first) as one, Image.open(second) as other:
        if one.size != other.size:
            return False
        small_one = one.convert('RGB').resize((192, 108), Image.BILINEAR).tobytes()
        small_other = other.convert('RGB').resize((192, 108), Image.BILINEAR).tobytes()
    apart = sum(abs(a - b) for a, b in zip(small_one, small_other)) / len(small_one)
    return apart < 0.25


def keep(picture, name, changed):
    """Saves a picture that was put together here, and notes whether it is a new one."""
    path = PICTURES / name
    fresh = PICTURES / (name + '.new.png')
    picture.save(fresh)
    if same(fresh, path):
        # The one that is there shows the same: it stays.
        fresh.unlink()
    else:
        changed.append(name)
        fresh.replace(path)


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
    for at, what in HEARD:
        pitch.axvline(at, color='white', linewidth=0.5, alpha=0.55)
        pitch.text(at + 0.025, 10500, what, rotation=90, color='white', fontsize=7, va='top')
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
    for name, source in list(PLAN.items()) + [(SMALL[0], None)]:
        taken = small if source is None else run / source
        if not same(taken, PICTURES / name):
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
    for name, source in REAL.items():
        taken = SHOTS / source
        if taken.exists():
            if not same(taken, PICTURES / name):
                changed.append(name)
                shutil.copyfile(taken, PICTURES / name)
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
    if changed:
        verb = 'is' if len(changed) == 1 else 'are'
        print(f'{len(changed)} {verb} not what they were, and were taken anew. Look at each:')
        for name in changed:
            print(f'   docs\\pictures\\{name}')
    else:
        print('None of them changed, and none was written.')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
