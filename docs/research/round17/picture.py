"""Draws the picture of study 27, docs/pictures/lia-round17.png. Needs matplotlib.

Left: what she says to the 1,085 questions an assistant wrote from the lesson titles, for every hundred of them:
from Round 13 (by the words alone) and from the committed program (the gate of meaning on). The numbers of
Round 13's helpful answers and of the stops that offer a note that would have helped are estimates from the 60
set-aside answers that were graded (result.json, graded.tsv).
Right: of the answers she gives, how many help, with exact 95% intervals: on public questions (Round 16) and on
these course questions (Round 17), against the owner's gate of nine in ten.

    python picture.py
"""
from __future__ import annotations

import json
from math import comb
from pathlib import Path

import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Patch

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / 'pictures' / 'lia-round17.png'
INK, MUTED, GOOD, BAD, LINE, NEAR, QUIET = '#1f2430', '#6b7280', '#2f9e77', '#d9534f', '#c9ced6', '#a7d8c5', '#e5e7eb'
PUBLIC = (41, 75)   # Round 16: helpful of the answers given to 7,371 sealed public questions


def interval(right: int, total: int) -> tuple[float, float]:
    """Clopper and Pearson's exact 95% interval."""
    def below(p: float, most: int) -> float:
        return sum(comb(total, k) * p ** k * (1 - p) ** (total - k) for k in range(0, most + 1))

    low, high = 0.0, 1.0
    if right > 0:
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (m, b) if 1 - below(m, right - 1) < 0.025 else (a, m)
        low = (a + b) / 2
    if right < total:
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (a, m) if below(m, right) < 0.025 else (m, b)
        high = (a + b) / 2
    return low, high


def main() -> None:
    result = json.loads((HERE / 'result.json').read_text(encoding='utf-8'))
    graded = [line.split('\t') for line in (HERE / 'graded.tsv').read_text(encoding='utf-8').splitlines()
              if line and not line.startswith('#')]
    questions = result['questions']
    hers, helpful = result['committed']['answers'], result['committed']['helpful']
    decoys = [row for row in graded if row[1] == 'r13']
    decoys_right = sum(row[6] == row[7] == 'helpful' for row in decoys)
    notes = [row for row in decoys if row[2] == 'note']
    notes_right = sum(row[6] == row[7] == 'helpful' for row in notes)
    only_old = result['round13']['only_its']
    # Round 13 says what the committed program says (but for one reply) and what it set aside.
    old_right = (helpful - 1) + only_old * decoys_right / len(decoys)
    old_wrong = result['round13']['answers'] - old_right
    one_press = result['notes_set_aside'] * notes_right / len(notes)
    rows = (('Round 13:\nby the words alone', old_right, old_wrong, 0.0, questions - result['round13']['answers']),
            ('As committed:\nthe gate of meaning on', helpful, hers - helpful, one_press, result['stops'] - one_press))

    figure, (left, right) = plt.subplots(1, 2, figsize=(12.8, 4.9), dpi=150, gridspec_kw=dict(width_ratios=(1.25, 1)))
    figure.patch.set_facecolor('white')
    for place, (name, good, bad, near, quiet) in enumerate(rows):
        start = 0.0
        for value, color in ((good, GOOD), (bad, BAD), (near, NEAR), (quiet, QUIET)):
            share = 100 * value / questions
            left.barh(place, share, left=start, color=color, height=0.5)
            if share >= 4:
                left.text(start + share / 2, place, f'{share:.0f}', va='center', ha='center', fontsize=11,
                          color='white' if color in (GOOD, BAD) else INK)
            start += share
    left.set_yticks(range(len(rows)), [row[0] for row in rows], fontsize=11, color=INK)
    left.invert_yaxis()
    left.set_xlim(0, 100)
    left.set_ylim(1.55, -0.95)
    left.set_xlabel('of every hundred questions', color=MUTED, fontsize=10)
    left.set_title(f'What she says to {questions:,} questions from the course', color=INK, fontsize=13, loc='left')
    left.legend(handles=[Patch(color=GOOD, label='an answer that helps'), Patch(color=BAD, label='an answer that does not'),
                         Patch(color=NEAR, label='a stop, the right note first among the buttons'),
                         Patch(color=QUIET, label='a stop')],
                frameon=False, fontsize=9.5, loc='upper center', ncol=2, bbox_to_anchor=(0.5, 1.0))

    points = (('public questions\n(Round 16, 7,371 sealed)', PUBLIC), ('questions from the course\n(Round 17, 1,085)', (helpful, hers)))
    for place, (name, (good, total)) in enumerate(points):
        low, high = interval(good, total)
        share = 100 * good / total
        right.plot([place, place], [100 * low, 100 * high], color=INK, linewidth=2)
        right.plot([place], [share], 'o', color=GOOD if share >= 90 else BAD, markersize=9)
        right.text(place + 0.09, share, f'{good} of {total}\n{share:.1f}%', va='center', color=INK, fontsize=11)
    right.axhline(90, color=GOOD, linewidth=1.4, linestyle='--')
    right.text(-0.45, 91.5, "the owner's gate: nine in ten", color=GOOD, fontsize=10)
    right.set_xticks(range(len(points)), [point[0] for point in points], fontsize=10.5, color=INK)
    right.set_xlim(-0.5, 1.75)
    right.set_ylim(30, 100)
    right.set_ylabel('of the answers she gives, the share that helps (%)', color=MUTED, fontsize=10)
    right.set_title('Of the answers she gives, how many help', color=INK, fontsize=13, loc='left')

    for axis in (left, right):
        for side in ('top', 'right'):
            axis.spines[side].set_visible(False)
        for side in ('left', 'bottom'):
            axis.spines[side].set_color(LINE)
        axis.tick_params(colors=MUTED)
    figure.tight_layout()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    figure.savefig(OUT)
    print(OUT)
    print(dict(round13_helpful=round(old_right), round13_not=round(old_wrong), one_press=round(one_press),
               decoys=len(decoys), decoys_right=decoys_right, notes=len(notes), notes_right=notes_right))


if __name__ == '__main__':
    main()
