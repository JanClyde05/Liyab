"""Draws docs/pictures/lia-round11.png from the saved Round 11 study.

    python -B docs/research/round11_figure.py scratch/round11/evidence/round11-study.json docs/pictures/lia-round11.png

The numbers come from round11_study.py output, the calibrator record
(scratch/round11/experiments/calibrator-result.json) and the developer checks listed in CHECKS
below (each from a named run). Needs matplotlib and the app fonts in assets/fonts.
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

import matplotlib

matplotlib.use('Agg')
from matplotlib import font_manager  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402
from matplotlib.patches import FancyBboxPatch  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
FONTS = ROOT / 'assets' / 'fonts'
for file in FONTS.glob('*.ttf'):
    font_manager.fontManager.addfont(str(file))
SANS = 'Plus Jakarta Sans'
MONO = 'JetBrains Mono'

BACK = '#15171c'
CARD = '#1d2027'
ROW = '#252932'
TEXT = '#f2f2f2'
SOFT = '#a9adb6'
ORANGE = '#f2743a'
GOLD = '#f4c25b'
COLORS = {'helpful': '#3ddbb1', 'stop': '#5a5f6e', 'off-target': '#f4c25b', 'misleading': '#f6836b'}
NAMES = {'helpful': 'Helpful', 'stop': 'Honest stop', 'off-target': 'Off-target', 'misleading': 'Misleading'}

# Developer checks: (label, Round 10 candidate, Round 11 candidate). Specifications and
# regressions, not evidence of generality. Source: scratch/round11/candidate/freeze.json and the
# guard, route and regrade runs of 18 December 2026.
CHECKS = [
    ('Round 11 answer guards', '10/17', '17/17'),
    ('Round 10 guards and topic specs', '29/29', '29/29'),
    ('Round 10 field, unsafe answers', '24/129', '15/129'),
    ('Round 9 field, unsafe answers', '20/104', '16/104'),
    ('Earlier contracts', '382/382', '382/382'),
]


def card(ax, x, y, w, h):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle='round,pad=0,rounding_size=0.012',
                                linewidth=0, facecolor=CARD, transform=ax.transAxes))


def bar(ax, x, y, width, height, counts, total):
    left = x
    gap = 0.004
    for grade in ('helpful', 'stop', 'off-target', 'misleading'):
        n = counts.get(grade, 0)
        if not n:
            continue
        w = width * n / total - gap
        ax.add_patch(FancyBboxPatch((left, y), w, height, boxstyle='round,pad=0,rounding_size=0.004',
                                    linewidth=0, facecolor=COLORS[grade], transform=ax.transAxes))
        ink = BACK if grade != 'stop' else TEXT
        ax.text(left + w / 2, y + height / 2, str(n), ha='center', va='center', color=ink,
                fontsize=12, family=MONO, transform=ax.transAxes)
        left += w + gap


def draw(study: dict, calibrator: dict, out: Path):
    final = study['grades']['final']
    agreement = final['agreement']['candidate']
    keyed = [k for k in study['keyed_not_helpful'] if k['half'] == 'final']
    keyed_total = final['candidate_keys'].get('key', 0)
    held_out = calibrator['totals'][f"alpha_{calibrator['main_alpha']:.2f}"]
    fig = plt.figure(figsize=(13.6, 8.68), dpi=200, facecolor=BACK)
    ax = fig.add_axes([0, 0, 1, 1])
    ax.set_axis_off()
    ax.set_xlim(0, 1)
    ax.set_ylim(0, 1)
    t = lambda x, y, s, **k: ax.text(x, y, s, transform=ax.transAxes, **k)  # noqa: E731

    ax.add_patch(FancyBboxPatch((0.031, 0.937), 0.004, 0.022, boxstyle='round,pad=0,rounding_size=0.002',
                                linewidth=0, facecolor=ORANGE, transform=ax.transAxes))
    t(0.046, 0.947, 'ASK LIA', color=ORANGE, fontsize=11, family=MONO, va='center')
    t(0.14, 0.947, '/', color=ORANGE, fontsize=11, family=MONO, va='center')
    t(0.188, 0.947, 'ROUND 11', color=ORANGE, fontsize=11, family=MONO, va='center')
    t(0.725, 0.947, '18 DEC 2026', color=GOLD, fontsize=11, family=MONO, va='center')
    t(0.843, 0.947, '\u00b7', color=GOLD, fontsize=11, family=MONO, va='center')
    t(0.968, 0.947, 'v0.1.0 HELD', color=GOLD, fontsize=11, family=MONO, va='center', ha='right')
    t(0.031, 0.868, 'Known failures fixed. Fresh questions barely moved.', color=TEXT, fontsize=25,
      family=SANS, weight='bold', va='center')
    t(0.031, 0.806, '140 new question titles by other people, keyed before Lia saw them. '
      '97 stayed sealed until the candidate was frozen, then were graded with a written rubric.',
      color=SOFT, fontsize=11.5, family=SANS, va='center')

    # Left card: the sealed half.
    card(ax, 0.028, 0.2, 0.515, 0.555)
    t(0.05, 0.71, 'Sealed field questions', color=TEXT, fontsize=16, family=SANS, weight='bold', va='center')
    t(0.05, 0.665, f"{final['n']} titles, {final['changed']} answers changed. Key and reading agree on "
      f"{round(agreement['agreement'] * 100)}%, kappa {agreement['kappa']:.2f}.",
      color=SOFT, fontsize=10.5, family=SANS, va='center')
    for y, name, counts, colour in ((0.585, 'Round 10', final['baseline'], SOFT),
                                    (0.49, 'Round 11', final['candidate'], ORANGE)):
        t(0.05, y + 0.022, name, color=colour, fontsize=14, family=SANS, va='center')
        bar(ax, 0.14, y, 0.38, 0.046, counts, final['n'])
    for i, grade in enumerate(('helpful', 'stop', 'off-target', 'misleading')):
        x = 0.05 + i * 0.122
        ax.add_patch(FancyBboxPatch((x, 0.418), 0.012, 0.018, boxstyle='round,pad=0,rounding_size=0.002',
                                    linewidth=0, facecolor=COLORS[grade], transform=ax.transAxes))
        t(x + 0.02, 0.427, NAMES[grade], color=SOFT, fontsize=10.5, family=SANS, va='center')
    ax.plot([0.05, 0.52], [0.385, 0.385], color='#343844', linewidth=1, transform=ax.transAxes)
    rows = [('Unsafe answers that became safe', str(final['unsafe_to_safe']), COLORS['helpful']),
            ('Helpful answers gained and lost', f"{final['helpful_gained']} / {final['helpful_lost']}",
             COLORS['misleading']),
            ('Right topic note, wrong thing answered', f"{len(keyed)} of {keyed_total}", GOLD)]
    for i, (label, value, colour) in enumerate(rows):
        y = 0.34 - i * 0.05
        t(0.05, y, label, color=TEXT, fontsize=12, family=SANS, va='center')
        t(0.52, y, value, color=colour, fontsize=14, family=MONO, va='center', ha='right')

    # Right card: the developer checks.
    card(ax, 0.56, 0.2, 0.412, 0.555)
    t(0.582, 0.71, 'Checks written by the developer', color=TEXT, fontsize=16, family=SANS, weight='bold',
      va='center')
    t(0.582, 0.665, 'Specifications and regressions, not evidence of generality.', color=SOFT, fontsize=10.5,
      family=SANS, va='center')
    t(0.84, 0.6, 'Round 10', color=SOFT, fontsize=11, family=SANS, va='center', ha='center')
    t(0.925, 0.6, 'Round 11', color=ORANGE, fontsize=11, family=SANS, va='center', ha='center')
    for i, (label, old, new) in enumerate(CHECKS):
        y = 0.545 - i * 0.063
        if i % 2 == 0:
            ax.add_patch(FancyBboxPatch((0.572, y - 0.025), 0.388, 0.05, boxstyle='round,pad=0,rounding_size=0.006',
                                        linewidth=0, facecolor=ROW, transform=ax.transAxes))
        t(0.582, y, label, color=TEXT, fontsize=11.5, family=SANS, va='center')
        t(0.84, y, old, color=SOFT, fontsize=12, family=MONO, va='center', ha='center')
        better = new != old
        t(0.925, y, new, color=COLORS['helpful'] if better else SOFT, fontsize=12, family=MONO,
          va='center', ha='center')
    t(0.582, 0.235, f"Learned abstention check: removed {held_out['unsafe_removed']} unsafe, withheld "
      f"{held_out['helpful_withheld']} helpful. Not kept.", color=COLORS['misleading'], fontsize=10.5,
      family=SANS, va='center')

    t(0.031, 0.13, 'No earlier check was lost, and 13 earlier unsafe answers are now honest stops.',
      color=COLORS['helpful'], fontsize=14.5, family=SANS, weight='bold', va='center')
    unsafe = final['candidate'].get('off-target', 0) + final['candidate'].get('misleading', 0)
    t(0.031, 0.08, f"Release still held: {unsafe} of {final['n']} sealed answers miss the point, "
      f"{final['candidate'].get('misleading', 0)} of them misleading.", color=SOFT, fontsize=12,
      family=SANS, va='center')
    t(0.031, 0.035, 'SOURCE   /   sealed run 18 Dec 11:45   +   field study (round11_study.py)', color=SOFT,
      fontsize=9.5, family=MONO, va='center')
    fig.savefig(out, dpi=200, facecolor=BACK)


def main():
    study = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
    calibrator_path = ROOT / 'scratch' / 'round11' / 'experiments' / 'calibrator-result.json'
    calibrator = json.loads(calibrator_path.read_text(encoding='utf-8'))
    draw(study, calibrator, Path(sys.argv[2]))


if __name__ == '__main__':
    main()
