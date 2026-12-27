"""Round 24: how the second sealed set of wishes is judged. Written before the set was opened.

Two hundred and eighty-eight wishes for a board and a hundred and forty-four for a small program, in the voice of twelve people who are
others than those of Round 23 (`wishes_24.py`). They were collected on the afternoon of 27 December and read by nobody. Nothing of
them was printed but how many lines a reply has.

The marks are those of Round 23 (`round23/judge_sealed_wishes.py`): 2 the whole wish, 1 a part of it, 0 something else, and doubt goes
down. For a small program they mean:

    2  The lines do what was asked, with the numbers that were named, and compile as they stand. Sample numbers in the place of
       numbers that nobody named are what a helper has to take, and the reply says so. A note counts as well, when what was asked can be
       copied from it.
    1  The right subject, and something is still to be found out: another number, another direction, half of the task.
    0  Something else, or lines that do not do it.

Both programs are on one heap, that of Round 23 (`78f`) and that of Round 24, and which one said a thing is not shown. The two parts
are told apart in the result: what Round 23 could do for a board is a fair comparison, and small programs it never learned to write.

Everything is read by the AI assistant that develops Liyab. That is no person, and a person should read a part of it again.
"""
from __future__ import annotations

from collections import Counter
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "round23"))
from judge_sealed_wishes import AT_ONCE, COMPOSED, kind_of, one_heap, result_of, share, difference, plain  # noqa: E402,F401
import judge_sealed_4 as before  # noqa: E402,F401
import numpy as np

SEED = 2424
ASKED_BACK = 80
PIECES = 3


def lines_of(reply: str) -> list[str]:
    """The lines of one reply of the writer, without what stands behind them."""
    lines = []
    for line in reply.split("\nSources:")[0].splitlines():
        line = " ".join(line.strip().strip("-*\u2022").split())
        line = re.sub(r"^\d+[.)]\s*", "", line)
        if 6 <= len(line) <= 160 and not line.lower().startswith(("sources", "http", "here are", "sure")):
            lines.append(line)
    return lines


def open_wishes(raw_path: Path, known: set[str]) -> tuple[list[dict], dict[str, int]]:
    """Each wish once, with the reply it stands in and whether it wants a small program, without those that were learned from."""
    rows, seen, left_out = [], set(), Counter()
    for asked, reply in json.loads(raw_path.read_text(encoding="utf-8")).items():
        person, about = (int(part) for part in asked.split("-"))
        for wish in lines_of(reply):
            key = plain(wish)
            if not key or key in seen:
                left_out["there twice"] += 1
            elif key in known:
                left_out["learned from"] += 1
            else:
                rows.append({"question": wish, "asked": (person, about), "is_a_piece": about == PIECES})
            seen.add(key)
    return rows, dict(left_out)


def order_of(heap: dict[tuple[int, str], str]) -> list[tuple[int, str]]:
    """The order in which the heap is read: drawn from a seed, so that the two replies to a wish do not stand together."""
    keys = sorted(heap)
    np.random.default_rng(SEED).shuffle(keys)
    return [tuple(key) for key in keys]
