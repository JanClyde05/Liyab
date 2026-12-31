"""Round 29: what her net and the judge network are worth together, for her own notes.

Her net knows which graded questions lie beside the one that was asked. The judge reads the question and the note and knows nothing of
other questions. In Round 21 a line weighed the two, the same for every question. It was fitted anew with the judge of Round 29, on
sentences of a class and on typed questions, and then short questions of students went to worse notes: there the net alone tells a note
that fits from one that does not better than the judge (area 0.94 and 0.90), and at the others it is the other way round (0.64 and 0.75,
0.67 and 0.77). What differs is whether graded questions lie near. So now a small net sees that too, and gives each its weight.

    python line.py try FOLDER      how well it does at questions it was not fitted on, beside the lines that were tried
    python line.py write FOLDER OUT JUDGE_SHA256      fits it on all of them and writes training/judge.json

FOLDER holds line-signs.npz: signs (a row for each question and note), target (what the teacher gave, 0 to 1), fits (whether it is what
was asked for), kind (0 a class, 1 typed, 2 students) and group (the question).
"""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import minimize

SIGNS = [
    "net", "judge", "net_ahead", "judge_ahead",
    "nearest_taught", "evidence_weight", "best_evidence", "word_count", "graded_before", "declared", "yes_minus_no",
]
UNITS = 8
PULL = 1e-3
# A question of a student counts for half: there are twice as many of them, and her net was taught on such questions.
WEIGHT_OF_KIND = np.array([1.0, 1.0, 0.5])
KINDS = ["class", "typed", "students"]
# The talk and the window have bars of their own, and they were set with the line of Round 22. On 800 questions of students both were held
# against how often the first note fits. The old odds (their logarithm) are 1.335 times the new ones and 0.634 more, so that is put on top: the
# order of the notes stays, and a number means again what it meant.
SLOPE, SHIFT = 1.335, 0.634
BARS = {"sure": 0.765, "fair": 0.3, "offered": 0.09}


def fit(signs, target, weights, seed=0, units=UNITS):
    """One layer of units that are silent below nothing, by L-BFGS on the cross entropy. The net of `decide::Net`."""
    many, wide = signs.shape
    middle, spread = signs.mean(axis=0), signs.std(axis=0) + 1e-9
    x = np.clip((signs - middle) / spread, -6, 6)
    maker = np.random.RandomState(seed)
    start = np.concatenate([
        maker.normal(0, 0.4, wide * units), np.full(units, 0.3), maker.normal(0, 0.4, units), np.zeros(1),
    ])

    def apart(flat):
        return (
            flat[: wide * units].reshape(wide, units),
            flat[wide * units: wide * units + units],
            flat[wide * units + units: -1],
            flat[-1],
        )

    def loss(flat):
        weight, lift, worth, bias = apart(flat)
        inside = x @ weight + lift
        inner = np.maximum(inside, 0)
        value = inner @ worth + bias
        chance = 1 / (1 + np.exp(-value))
        cost = (weights * (np.logaddexp(0, value) - target * value)).sum() / weights.sum()
        cost += PULL * ((weight ** 2).sum() + (worth ** 2).sum()) / 2
        slope = weights * (chance - target) / weights.sum()
        back = slope[:, None] * worth[None, :] * (inside > 0)
        return cost, np.concatenate([
            (x.T @ back + PULL * weight).ravel(), back.sum(axis=0), inner.T @ slope + PULL * worth, [slope.sum()],
        ])

    weight, lift, worth, bias = apart(minimize(loss, start, jac=True, method="L-BFGS-B", options={"maxiter": 400}).x)
    return {"middle": middle, "spread": spread, "units": weight.T, "unit_bias": lift, "worth": SLOPE * worth, "bias": SLOPE * bias + SHIFT}


def chance_of(net, signs):
    x = np.clip((signs - net["middle"]) / net["spread"], -6, 6)
    inner = np.maximum(x @ np.asarray(net["units"]).T + net["unit_bias"], 0)
    return 1 / (1 + np.exp(-(inner @ net["worth"] + net["bias"])))


def area(value, truth):
    """How often a note that fits stands before one that does not."""
    order = np.argsort(value, kind="stable")
    ranks = np.empty(len(value))
    ranks[order] = np.arange(1, len(value) + 1)
    for same in np.unique(value[order][1:][np.diff(value[order]) == 0]):
        where = value == same
        ranks[where] = ranks[where].mean()
    yes = truth.sum()
    return (ranks[truth].sum() - yes * (yes + 1) / 2) / (yes * (len(value) - yes))


def tell(name, chance, data):
    out = []
    for kind, label in enumerate(KINDS):
        mine = data["kind"] == kind
        value, fits, group = chance[mine], data["fits"][mine] > 0.5, data["group"][mine]
        firsts = []
        for question in np.unique(group):
            rows = np.flatnonzero(group == question)
            best = rows[np.argmax(value[rows])]
            firsts.append((value[best], fits[best]))
        firsts = np.array(firsts)
        said = firsts[:, 0] >= BARS["sure"]
        out.append(f"{label}: area {area(value, fits):.3f}, first fits {100 * firsts[:, 1].mean():.1f}, says {100 * said.mean():.0f} of 100 and {100 * firsts[said, 1].mean():.0f} of those fit")
    print(f"{name}\n    " + "\n    ".join(out))


def try_it(data):
    """Five parts, by question: each is weighed by what was fitted on the other four."""
    parts = np.random.RandomState(3).permutation(int(data["group"].max()) + 1)[data["group"]] % 5
    weights = WEIGHT_OF_KIND[data["kind"]]
    tell("her net alone", 1 / (1 + np.exp(-data["signs"][:, 0])), data)
    tell("the judge alone", 1 / (1 + np.exp(-data["signs"][:, 1])), data)
    for name, columns in (("the two alone, whatever lies near", 4), ("with what tells how much the net can know", len(SIGNS))):
        chance = np.zeros(len(parts))
        for part in range(5):
            learn = parts != part
            net = fit(data["signs"][learn, :columns], data["target"][learn], weights[learn])
            chance[~learn] = chance_of(net, data["signs"][~learn, :columns])
        tell(name, chance, data)


def write(data, path, judge):
    net = fit(data["signs"], data["target"], WEIGHT_OF_KIND[data["kind"]])
    whole = {"judge": judge, "signs": SIGNS}
    whole.update({name: np.round(np.asarray(value, dtype=float), 5).tolist() for name, value in net.items()})
    whole.update(BARS)
    path.write_text(json.dumps(whole) + "\n", encoding="utf-8", newline="\n")
    middle = np.asarray(net["middle"])
    moved = lambda by: chance_of(net, middle[None, :] + by * np.asarray(net["spread"])[None, :] * np.array([1.0] * 4 + [0.0] * 7))[0]
    print("one spread less, the middle, one more of what the two say:", [round(float(moved(by)), 3) for by in (-1, 0, 1)])


if __name__ == "__main__":
    held = np.load(Path(sys.argv[2]) / "line-signs.npz")
    held = {name: held[name] for name in held.files}
    if sys.argv[1] == "try":
        try_it(held)
    else:
        write(held, Path(sys.argv[3]), sys.argv[4])
