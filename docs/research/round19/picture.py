"""Draws the picture of study 29, docs/pictures/lia-round19.png. Needs matplotlib.

Of the answers she gives, the share that helps, with exact 95% intervals: on public questions (Round 16), on the
course questions of Rounds 17 and 18, and on the 2,528 new course questions of Round 19 for Round 18's program
and for the one with the mended notes. Against the owner's gate of nine in ten. The numbers of Round 19 are read
from result.json.

    python picture.py
"""
from __future__ import annotations

import json
from math import comb
from pathlib import Path

import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / 'pictures' / 'lia-round19.png'
INK, MUTED, GOOD, BAD, LINE = '#1f2430', '#6b7280', '#2f9e77', '#d9534f', '#c9ced6'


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
    points = (
        ('public questions\nRound 16, 7,371', (41, 75), "Round 16's program"),
        ('from the course\nRound 17, 1,085', (95, 106), "Round 16's program"),
        ('from the course\nRound 18, 533', (56, 64), "Round 18's program"),
        ('from the course, new\nRound 19, 2,528', (result['round18']['helpful'], result['round18']['graded']), "Round 18's program"),
        ('from the course, new\nRound 19, 2,528', (result['frozen']['helpful'], result['frozen']['graded']), 'with the notes mended'),
    )
    figure, axis = plt.subplots(figsize=(12.2, 4.9), dpi=150)
    figure.patch.set_facecolor('white')
    for place, (name, (good, total), who) in enumerate(points):
        low, high = interval(good, total)
        share = 100 * good / total
        axis.plot([place, place], [100 * low, 100 * high], color=INK, linewidth=2)
        axis.plot([place], [share], 'o', color=GOOD if share >= 90 else BAD, markersize=9)
        # A label just above the gate is lifted clear of its line.
        height = share + 1.8 if 90 <= share < 94 else share
        axis.text(place + 0.08, height, f'{good} of {total}\n{share:.1f}%', va='center', color=INK, fontsize=10.5)
        axis.text(place, 33, who, ha='center', color=MUTED, fontsize=9.5)
    axis.axhline(90, color=GOOD, linewidth=1.4, linestyle='--')
    axis.text(-0.45, 91.5, "the owner's gate: nine in ten", color=GOOD, fontsize=10)
    axis.set_xticks(range(len(points)), [point[0] for point in points], fontsize=10, color=INK)
    axis.set_xlim(-0.5, len(points) - 0.35)
    axis.set_ylim(30, 100)
    axis.set_ylabel('of the answers she gives, the share that helps (%)', color=MUTED, fontsize=10)
    axis.set_title('Of the answers she gives, how many help: four sets of questions', color=INK, fontsize=13, loc='left')
    for side in ('top', 'right'):
        axis.spines[side].set_visible(False)
    for side in ('left', 'bottom'):
        axis.spines[side].set_color(LINE)
    axis.tick_params(colors=MUTED)
    figure.tight_layout()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    figure.savefig(OUT)
    print(OUT)


if __name__ == '__main__':
    main()
