"""Round 23: how the sealed set of wishes is judged. Written before the set was opened.

A wish is a sentence that wants a thing done: "beep when somebody opens the fridge", "show the temperature on the oled".
The program of Round 22 answers it with a note, or asks back. The program of Round 23 may put a small program together.
Everything that either of them says at once is read, by the AI assistant that develops Liyab (it is no person, see "Who
graded by hand" in the handbook), and it does not see which of the two said it.

    rows, left_out = open_wishes(raw_path, known)      # doubles, wishes that were learned from, and the six that were seen
    kinds = [kind_of(reply, notes) for reply in replies]
    heap = one_heap({"Round 22": ..., "Round 23": ...}, kinds)
    marks[key] = 2 | 1 | 0
    result = result_of(replies, kinds, marks, asked)   # asked: which reply of the collector a wish came from

What the marks mean for a wish, set down before a line of it was read:

    2  The whole wish. A program: read line by line, it does what was wished, at the moment, with the parts, the numbers
       and the pins that were named, on the board that was named, and nothing beside it that would surprise. Or a note, a
       card or a table that says just how that is done, so that nothing has to be found out. A value nobody named may be
       taken for granted when the reply says so.
    1  A part of it. One half of the wish, or the right part with another deed, or a note on the same subject.
    0  Something else. Also a program that cannot work, or that does what nobody asked for.

Doubt goes down: between 2 and 1 it is 1, between 1 and 0 it is 0.

The wishes of one reply of the collector resemble each other, so the intervals are drawn over whole replies, not over single
wishes (a cluster bootstrap). They are wider than those of the sets before, which were drawn over single questions.
"""
from __future__ import annotations

from collections import Counter, defaultdict
import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "round21"))
sys.path.insert(0, str(HERE.parent / "round22"))
from judge_sealed import plain, sample, shown_rows  # noqa: E402,F401
import judge_sealed_4 as before  # noqa: E402

SEED = 2700
ASKED_BACK = 100

# On 27 December, two hours before the program was frozen, a line that was to count the replies of the collector printed how
# six of them begin. The first wish of each of these six is left out, whatever the programs make of it: (about, person).
SEEN = {(0, 0), (0, 1), (1, 0), (1, 2), (2, 0), (3, 0)}

COMPOSED = "puts a program together"
AT_ONCE = (COMPOSED, *before.AT_ONCE)


def open_wishes(raw_path: Path, known: set[str]) -> tuple[list[dict], dict[str, int]]:
    """The wishes of a set, each once, with the reply of the collector it stands in, without those that stand word for word
    in what was learned from or taught, and without the six that were seen."""
    rows, seen, left_out = [], set(), Counter()
    for line in raw_path.read_text(encoding="utf-8").splitlines():
        reply = json.loads(line)
        asked = (reply["about"], reply["person"])
        for at, wish in enumerate(reply["wishes"]):
            key = plain(wish)
            if at == 0 and asked in SEEN:
                left_out["seen before the freeze"] += 1
            elif not key or key in seen:
                left_out["there twice"] += 1
            elif key in known:
                left_out["learned from"] += 1
            else:
                rows.append({"question": wish, "asked": asked})
            seen.add(key)
    return rows, dict(left_out)


def kind_of(reply: dict, notes: set[str]) -> str:
    """What a program did with a wish."""
    if (reply["voice"] or "").startswith("ask/wish-"):
        return COMPOSED
    return before.kind_of(reply, notes)


def one_heap(replies: dict[str, list[dict]], kinds: dict[str, list[str]]) -> dict[tuple[int, str], str]:
    """Every pair of a wish and a reply that any of the programs gave at once, each once, without the program."""
    heap = {}
    for name, given in replies.items():
        for row, reply in enumerate(given):
            if kinds[name][row] in AT_ONCE:
                seen = before.as_seen(reply)
                heap[before.key_of(row, seen)] = seen
    return heap


def order_of(heap: dict[tuple[int, str], str]) -> list[tuple[int, str]]:
    """The order in which the heap is read: drawn from a seed, so that the two replies to a wish do not stand together."""
    keys = sorted(heap)
    np.random.default_rng(SEED).shuffle(keys)
    return [tuple(key) for key in keys]


def interval(values: np.ndarray, groups: list, times: int = 4000, seed: int = 1) -> list[float]:
    """The middle 95 in a hundred of the mean, drawn over whole groups."""
    values = np.asarray(values, dtype=float)
    members = defaultdict(list)
    for at, group in enumerate(groups):
        members[group].append(at)
    sums = np.array([values[at].sum() for at in members.values()])
    sizes = np.array([len(at) for at in members.values()], dtype=float)
    drawn = np.random.default_rng(seed).integers(0, len(sums), (times, len(sums)))
    whole = sizes[drawn].sum(axis=1)
    means = sums[drawn].sum(axis=1)[whole > 0] / whole[whole > 0]
    return [round(float(part), 3) for part in np.quantile(means, [0.025, 0.975])]


def share(values: list[float], groups: list) -> list:
    return [round(float(np.mean(values)), 4), interval(np.array(values), groups)]


def result_of(
    replies: dict[str, list[dict]],
    kinds: dict[str, list[str]],
    marks: dict[tuple[int, str], int],
    asked: list,
) -> dict:
    """For each program: how much is said at once, how much of it is the whole wish, and both together."""
    out = {}
    for name, given in replies.items():
        graded = {
            row: marks[before.key_of(row, before.as_seen(reply))]
            for row, reply in enumerate(given)
            if kinds[name][row] in AT_ONCE
        }
        everyone = range(len(given))
        out[name] = {
            "kinds": dict(Counter(kinds[name]).most_common()),
            "at once": share([float(row in graded) for row in everyone], asked),
            "of these the whole wish": share([float(mark == 2) for mark in graded.values()], [asked[row] for row in graded]),
            "the whole wish at once, of all": share([float(graded.get(row) == 2) for row in everyone], asked),
            "marks": {str(mark): list(graded.values()).count(mark) for mark in (2, 1, 0)},
        }
        for kind in AT_ONCE:
            part = [row for row in graded if kinds[name][row] == kind]
            if part:
                whole = [float(graded[row] == 2) for row in part]
                out[name][f"of these, {kind}"] = [len(part), *share(whole, [asked[row] for row in part])]
    return out


def difference(result_a: list[float], result_b: list[float], asked: list) -> list:
    """How much more often the second program gives the whole wish at once, on the same wishes."""
    return share([after - prior for prior, after in zip(result_a, result_b)], asked)
