"""How a comparison by a large language model becomes the chance that a note helps with a question (study 33, section 4).

A grade of the model alone agrees with the hand too seldom to learn from (AUC 0.66). So it is one sign among eight, beside
what the pupil's own two networks say, and a logistic line weighs them. The line was fitted on 663 questions with four
notes each, 2,652 pairs that were read by hand (by an AI assistant that is not the teacher, see the handbook), and agrees
with the hand at 0.92 to 0.93 on notes it had never seen.

For another project: read some two thousand pairs of what your own pupil picks, fit the line on them with `fit`, and look
at `area` on pairs that were kept out. Nothing here knows about notes: a pair can be a question and an answer, a picture
and a label, a sound and a word.

    python label_line.py        works out one example with the line of Round 22
"""
from __future__ import annotations

import numpy as np

SIGNS = (
    "net: the chance by the first network, as log odds",
    "judge: the word of the second network, which reads question and note together",
    "judge behind: how far that is behind the best note of the question",
    "helps: the large model gave this note its best grade (1 or 0)",
    "nothing: the large model gave this note its lowest grade (1 or 0)",
    "best: the large model named this note as the best of the four (1 or 0)",
    "others: how many of the other three got the best grade, at most 2",
    "not compared: this note was not among the four (1 or 0)",
)
# The line of Round 22, 26 December 2026.
MIDDLE = [0.121795, -1.50795, -1.58198, 0.37642, 0.387784, 0.203125, 1.00331, 0.0402462]
SPREAD = [1.02522, 1.60305, 1.54785, 0.484487, 0.487245, 0.402325, 0.856398, 0.196536]
WORTH = [0.651701, 0.845207, 0.571342, 0.1772, -0.26165, 0.413162, -0.0431943, 0.069482]
BIAS = -1.75666


def signs(net_chance: float, judge: float, best_judge: float, grade: int, is_best: bool, others_with_a_2: int) -> list[float]:
    chance = min(max(net_chance, 1e-4), 1 - 1e-4)
    return [
        float(np.log(chance / (1 - chance))),
        judge,
        judge - best_judge,
        float(grade == 2),
        float(grade == 0),
        float(is_best),
        float(min(others_with_a_2, 2)),
        0.0,
    ]


def chance(table, middle=MIDDLE, spread=SPREAD, worth=WORTH, bias=BIAS) -> np.ndarray:
    table = np.atleast_2d(np.asarray(table, dtype=float))
    return 1 / (1 + np.exp(-(((table - np.array(middle)) / np.array(spread)) @ np.array(worth) + bias)))


def fit(table, helped, strength: float = 2.0, steps: int = 60):
    """A logistic line by Newton's way, with a small pull of every weight toward nothing."""
    table, helped = np.asarray(table, dtype=float), np.asarray(helped, dtype=float)
    middle, spread = table.mean(axis=0), table.std(axis=0) + 1e-9
    x = np.column_stack([(table - middle) / spread, np.ones(len(table))])
    weights = np.zeros(x.shape[1])
    pull = np.eye(x.shape[1]) * strength
    pull[-1, -1] = 0
    for _ in range(steps):
        p = 1 / (1 + np.exp(-x @ weights))
        move = np.linalg.solve((x * (p * (1 - p))[:, None]).T @ x + pull, x.T @ (p - helped) + pull @ weights)
        weights -= move
        if np.abs(move).max() < 1e-8:
            break
    return middle, spread, weights[:-1], float(weights[-1])


def area(says, helped) -> float:
    """The chance that a pair that helped gets a higher number than one that did not."""
    says, helped = np.asarray(says, dtype=float), np.asarray(helped, dtype=bool)
    order = np.argsort(says, kind="stable")
    places = np.empty(len(says))
    places[order] = np.arange(1, len(says) + 1)
    for value in np.unique(says):
        same = says == value
        places[same] = places[same].mean()
    good = int(helped.sum())
    return float((places[helped].sum() - good * (good + 1) / 2) / (good * (len(says) - good)))


if __name__ == "__main__":
    # "why does it say panic": the note on panics, that on the serial monitor, and that on watchdogs.
    four = [
        signs(0.82, 2.1, 2.1, 2, True, 0),
        signs(0.35, -1.0, 2.1, 1, False, 1),
        signs(0.12, -3.2, 2.1, 0, False, 1),
    ]
    for name, value in zip(("panic", "serial monitor", "watchdog"), chance(four)):
        print(f"{name}: {value:.2f}")
