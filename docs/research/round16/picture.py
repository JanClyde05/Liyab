"""Draws the picture of study 26, docs/pictures/lia-round16.png. Needs matplotlib, numpy and scipy.

Left: of every 1,000 questions people post, how many get an answer that helps and how many one that does not, from
Round 13 and from Round 16's gate, on the sealed questions (result.json, written from the blind grades).
Right: the model of the study. For a judge of a given AUC (two bell curves of one width), how many answers the
7,371 sealed questions give when the bar is set so that nine answers in ten help; the gate asks for 60.

    python picture.py
"""
from __future__ import annotations

import json
from pathlib import Path

import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
from matplotlib.patches import Patch
import numpy as np
from scipy.optimize import brentq
from scipy.stats import norm

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[1] / 'pictures' / 'lia-round16.png'
INK, MUTED, GOOD, BAD, LINE = '#1f2430', '#6b7280', '#2f9e77', '#d9534f', '#c9ced6'
# Measured on the development half (2,382 questions, 370 notes of the router graded).
GIVES = 370 / 2382
PRIOR = 51 / 370
SEALED = 7371
JUDGES = (('the span reader', 0.62), ('nearness, or the checker', 0.70))


def answers_at_nine_in_ten(auc: float, questions: int = SEALED) -> float:
    """Answers on the sealed questions from a judge of this AUC, at the bar where 90% of them help."""
    width = np.sqrt(2) * norm.ppf(auc)

    def short(bar: float) -> float:
        kept, wrong = norm.cdf(width - bar), norm.cdf(-bar)
        return PRIOR * kept - 9 * (1 - PRIOR) * wrong

    if short(8.0) <= 0:
        return 0.0
    bar = brentq(short, -4.0, 8.0) if short(-4.0) < 0 else -4.0
    kept, wrong = norm.cdf(width - bar), norm.cdf(-bar)
    return questions * GIVES * (PRIOR * kept + (1 - PRIOR) * wrong)


def main() -> None:
    result = json.loads((HERE / 'result.json').read_text(encoding='utf-8'))
    questions = result['questions']
    rows = (('Round 13', result['round13']['helpful'], result['round13']['not_helpful']),
            ('Round 16,\nthe gate on', result['candidate']['helpful'], result['candidate']['not_helpful']))
    figure, (left, right) = plt.subplots(1, 2, figsize=(12.8, 4.9), dpi=150, gridspec_kw=dict(width_ratios=(1, 1.08)))
    figure.patch.set_facecolor('white')

    for place, (name, helpful, wrong) in enumerate(rows):
        good, bad = 1000 * helpful / questions, 1000 * wrong / questions
        left.barh(place, good, color=GOOD, height=0.5)
        left.barh(place, bad, left=good, color=BAD, height=0.5)
        left.text(good + bad + 3, place, f'{good:.0f} help, {bad:.0f} do not', va='center', color=INK, fontsize=11)
    left.set_yticks(range(len(rows)), [row[0] for row in rows], fontsize=11, color=INK)
    left.invert_yaxis()
    left.set_xlim(0, 1000 * (rows[0][1] + rows[0][2]) / questions * 1.55)
    left.set_xlabel('answers in every 1,000 questions people post (the rest are honest stops)', color=MUTED, fontsize=10)
    left.set_title(f'What she says to {questions:,} sealed questions', color=INK, fontsize=13, loc='left')
    left.legend(handles=[Patch(color=GOOD, label='answers that help'), Patch(color=BAD, label='answers that do not')],
                frameon=False, fontsize=10, loc='lower right')

    aucs = np.linspace(0.55, 0.995, 180)
    right.plot(aucs, [answers_at_nine_in_ten(auc) for auc in aucs], color=INK, linewidth=2.2)
    right.axhline(60, color=GOOD, linewidth=1.4, linestyle='--')
    right.text(0.552, 66, 'the gate asks for 60 answers', color=GOOD, fontsize=10)
    needed = brentq(lambda auc: answers_at_nine_in_ten(auc) - 60, 0.6, 0.99)
    right.plot([needed], [60], 'o', color=GOOD)
    right.annotate(f'a judge of AUC {needed:.2f}', (needed, 60), (needed - 0.185, 100), color=INK, fontsize=10,
                   arrowprops=dict(arrowstyle='-', color=LINE))
    for (name, auc), (back, height) in zip(JUDGES, ((0.045, 16), (0.105, 34))):
        count = answers_at_nine_in_ten(auc)
        right.plot([auc], [count], 'o', color=BAD)
        said = 'no answer' if count < 0.5 else f'{count:.0f} answers'
        right.annotate(f'{name}, AUC {auc:.2f}: {said}', (auc, count), (auc - back, height),
                       color=INK, fontsize=10, arrowprops=dict(arrowstyle='-', color=LINE))
    right.set_ylim(0, 160)
    right.set_xlim(0.55, 1.0)
    right.set_xlabel('how well a judge tells a note that answers from one that does not (AUC)', color=MUTED, fontsize=10)
    right.set_ylabel('answers, when nine in ten must help', color=MUTED, fontsize=10)
    right.set_title('What nine in ten asks of a judge', color=INK, fontsize=13, loc='left')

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


if __name__ == '__main__':
    main()
