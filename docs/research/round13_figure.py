"""Draws docs/pictures/lia-round13.png from the saved Round 13 study.

    python -B docs/research/round13_figure.py scratch/round13/evidence/study.json docs/pictures/lia-round13.png

The numbers come from round13_study.py output and the developer checks listed in CHECKS below
(each from a named run). Needs matplotlib and the app fonts in assets/fonts.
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

# Developer checks: (label, Round 12 candidate, Round 13 candidate). Specifications and
# regressions, not evidence of generality. Source: the guard runs and the regrades of 18 December
# 2026 (scratch/round13/design.md, sections 10 to 12).
CHECKS = [
    ('Round 13 answer guards', '9/20', '20/20'),
    ('Round 12 field, unsafe answers', '27/127', '18/127'),
    ('Round 11 field, unsafe answers', '29/140', '21/140'),
    ('Round 10 field, unsafe answers', '15/129', '13/129'),
    ('Round 9 field, unsafe answers', '14/104', '10/104'),
]


def card(ax, x, y, w, h):
    ax.add_patch(FancyBboxPatch((x, y), w, h, boxstyle='round,pad=0,rounding_size=0.012',
                                linewidth=0, facecolor=CARD, transform=ax.transAxes))


def bar(ax, x, y, width, height, counts, total):
    """One bar per answer set. A count of one still gets room for its number: segments narrower
    than MIN are widened to it and the others share what is left in proportion."""
    grades = [g for g in ('helpful', 'stop', 'off-target', 'misleading') if counts.get(g, 0)]
    gap = 0.004
    minimum = 0.018
    usable = width - gap * len(grades)
    raw = {g: usable * counts[g] / total for g in grades}
    small = [g for g in grades if raw[g] < minimum]
    rest = usable - minimum * len(small)
    large_total = sum(counts[g] for g in grades if g not in small)
    widths = {g: minimum if g in small else rest * counts[g] / large_total for g in grades}
    left = x
    for grade in grades:
        w = widths[grade]
        ax.add_patch(FancyBboxPatch((left, y), w, height, boxstyle='round,pad=0,rounding_size=0.004',
                                    linewidth=0, facecolor=COLORS[grade], transform=ax.transAxes))
        ink = BACK if grade != 'stop' else TEXT
        ax.text(left + w / 2, y + height / 2, str(counts[grade]), ha='center', va='center', color=ink,
                fontsize=11, family=MONO, transform=ax.transAxes)
        left += w + gap


def draw(study: dict, out: Path):
    final = study['grades']['final']
    repeat = final['strata']['repeat']
    new = final['strata']['new']
    agreement = study['agreement']['candidate']
    paired = final['paired']
    risk_new = final['candidate_rates']
    risk_old = final['baseline_rates']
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
    t(0.188, 0.947, 'ROUND 13', color=ORANGE, fontsize=11, family=MONO, va='center')
    t(0.725, 0.947, '18 DEC 2026', color=GOLD, fontsize=11, family=MONO, va='center')
    t(0.843, 0.947, '\u00b7', color=GOLD, fontsize=11, family=MONO, va='center')
    t(0.968, 0.947, 'v0.1.0 HELD', color=GOLD, fontsize=11, family=MONO, va='center', ha='right')
    t(0.031, 0.868, 'She answers only about what you named.', color=TEXT, fontsize=25,
      family=SANS, weight='bold', va='center')
    t(0.031, 0.806, f"{final['n']} sealed question titles by other people, unread until the candidate was frozen, "
      'then keyed, run once and graded blind with the rubric.',
      color=SOFT, fontsize=11.5, family=SANS, va='center')

    card(ax, 0.028, 0.19, 0.515, 0.565)
    t(0.05, 0.71, 'Sealed field questions', color=TEXT, fontsize=16, family=SANS, weight='bold', va='center')
    t(0.05, 0.665, f"{final['n']} titles ({repeat['n']} like Round 12's, {new['n']} on new parts), "
      f"{final['changed']} answers changed. Key and reading agree: kappa {agreement['kappa']:.2f}.",
      color=SOFT, fontsize=10.5, family=SANS, va='center')
    rows = ((0.598, f"All {final['n']}", 'Round 12', final['baseline'], SOFT, final['n']),
            (0.554, '', 'Round 13', final['candidate'], ORANGE, final['n']),
            (0.49, 'New parts', 'Round 12', new['baseline'], SOFT, new['n']),
            (0.446, '', 'Round 13', new['candidate'], ORANGE, new['n']))
    for y, group, name, counts, colour, total in rows:
        if group:
            t(0.05, y + 0.019, group, color=TEXT, fontsize=11, family=SANS, va='center')
        t(0.135, y + 0.019, name, color=colour, fontsize=11, family=SANS, va='center')
        bar(ax, 0.215, y, 0.305, 0.036, counts, total)
    for i, grade in enumerate(('helpful', 'stop', 'off-target', 'misleading')):
        x = 0.05 + i * 0.122
        ax.add_patch(FancyBboxPatch((x, 0.39), 0.012, 0.018, boxstyle='round,pad=0,rounding_size=0.002',
                                    linewidth=0, facecolor=COLORS[grade], transform=ax.transAxes))
        t(x + 0.02, 0.399, NAMES[grade], color=SOFT, fontsize=10.5, family=SANS, va='center')
    ax.plot([0.05, 0.52], [0.365, 0.365], color='#343844', linewidth=1, transform=ax.transAxes)
    facts = [('Unsafe answers that became safe, and back', f"{paired['unsafe_to_safe']} / {paired['safe_to_unsafe']}",
              COLORS['helpful']),
             ('Exact sign test', f"p = {paired['sign_p']:.3f}", GOLD),
             ('Wrong among the answers she gives', f"{risk_old['selective_risk']:.2f} \u2192 {risk_new['selective_risk']:.2f}",
              COLORS['misleading']),
             ('Helpful answers gained and lost', f"{paired['helpful_gained']} / {paired['helpful_lost']}", GOLD)]
    for i, (label, value, colour) in enumerate(facts):
        y = 0.33 - i * 0.036
        t(0.05, y, label, color=TEXT, fontsize=11.5, family=SANS, va='center')
        t(0.52, y, value, color=colour, fontsize=13, family=MONO, va='center', ha='right')

    card(ax, 0.56, 0.19, 0.412, 0.565)
    t(0.582, 0.71, 'Checks written by the developer', color=TEXT, fontsize=16, family=SANS, weight='bold',
      va='center')
    t(0.582, 0.665, 'Specifications and regressions, not evidence of generality.', color=SOFT, fontsize=10.5,
      family=SANS, va='center')
    t(0.84, 0.6, 'Round 12', color=SOFT, fontsize=11, family=SANS, va='center', ha='center')
    t(0.925, 0.6, 'Round 13', color=ORANGE, fontsize=11, family=SANS, va='center', ha='center')
    for i, (label, old, new_value) in enumerate(CHECKS):
        y = 0.545 - i * 0.063
        if i % 2 == 0:
            ax.add_patch(FancyBboxPatch((0.572, y - 0.025), 0.388, 0.05, boxstyle='round,pad=0,rounding_size=0.006',
                                        linewidth=0, facecolor=ROW, transform=ax.transAxes))
        t(0.582, y, label, color=TEXT, fontsize=11.5, family=SANS, va='center')
        t(0.84, y, old, color=SOFT, fontsize=12, family=MONO, va='center', ha='center')
        better = new_value != old
        t(0.925, y, new_value, color=COLORS['helpful'] if better else SOFT, fontsize=12, family=MONO,
          va='center', ha='center')
    t(0.582, 0.232, 'Eight new notes, each with its sources; none reached a sealed question.',
      color=GOLD, fontsize=10.5, family=SANS, va='center')

    t(0.031, 0.13, f"Fewer misleading answers on fresh questions: {final['baseline'].get('misleading', 0)} became "
      f"{final['candidate'].get('misleading', 0)}, and none went the other way.",
      color=COLORS['helpful'], fontsize=14.5, family=SANS, weight='bold', va='center')
    unsafe = final['candidate'].get('off-target', 0) + final['candidate'].get('misleading', 0)
    answered = risk_new['answered']
    t(0.031, 0.08, f"Not more helpful, and still held: {unsafe} of her {answered} answers to sealed questions "
      'miss the point.', color=SOFT, fontsize=12, family=SANS, va='center')
    t(0.031, 0.035, 'SOURCE   /   sealed run 18 Dec 19:57   +   field study (round13_study.py)', color=SOFT,
      fontsize=9.5, family=MONO, va='center')
    fig.savefig(out, dpi=200, facecolor=BACK)


def main():
    study = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
    draw(study, Path(sys.argv[2]))


if __name__ == '__main__':
    main()
