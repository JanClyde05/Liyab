"""Round 22: how the fourth sealed set is judged. Written before the set was opened.

What was learned from the third set (study 32, section 7) is built in: the large model that taught Lia grades nothing here.
Everything that is said at once is read, by the AI assistant that develops Liyab (it is no person, see "Who graded by hand"
in the handbook), and it does not see which program said it.

    rows, twice, there = open_set(raw_path, known)     # of round21/judge_sealed.py: doubles out, and what the bank holds
    kinds = [kind_of(reply, notes) for reply in replies]
    heap = one_heap({"new": ..., "26 December": ...})  # every (question, reply) once, whoever said it
    groups = groups_of(heap)                           # by reply, in an order that a seed gives
    marks[key] = 2 | 1 | 0                             # gives the thing asked | same subject | something else
    result = result_of(replies, kinds, marks)
"""
from __future__ import annotations

from collections import Counter, defaultdict
import hashlib
from pathlib import Path
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round21"))
from judge_sealed import interval, open_set, sample, shown_rows  # noqa: E402,F401

SEED = 2600
ASKED_BACK = 200

ASKS_BACK = {"ask/which-one"}
STOPS = {"ask/unknown", "ask/nothing-near"}
LESSONS = {"ask/in-a-lesson", "ask/the-lessons"}
WANTS_A_BUILD = {"ask/verify-first"}


def kind_of(reply: dict, notes: set[str]) -> str:
    """What a program did with a question. "says a note" and "answers by a table or a rule" are what is said at once."""
    voice = reply["voice"] or ""
    if voice in ASKS_BACK:
        return "asks back"
    if voice in STOPS or reply.get("unknown"):
        return "stops"
    if voice in LESSONS:
        return "a lesson speaks"
    if voice in WANTS_A_BUILD:
        return "asks for Verify first"
    if voice.startswith("ask/talk-"):
        return "small talk"
    if voice.removeprefix("ask/") in notes:
        return "says a note"
    return "answers by a table or a rule"


AT_ONCE = ("says a note", "answers by a table or a rule")


def as_seen(reply: dict) -> str:
    """The reply as a student sees it, without who gave it."""
    parts = [reply["title"], reply["text"], reply.get("also") or ""]
    parts.extend(f"{row[0]}: {row[1]}" if isinstance(row, (list, tuple)) else f"{row.get('name')}: {row.get('value')}" for row in reply.get("rows") or [])
    wires = reply.get("wires") or []
    if wires:
        parts.append("WIRES " + ", ".join(f"{w[0]}>{w[1]}" if isinstance(w, (list, tuple)) else f"{w.get('leg')}>{w.get('to')}" for w in wires))
    if reply.get("code"):
        parts.append("CODE " + reply["code"])
    if reply.get("change"):
        parts.append(f"CHANGE {reply['change']}")
    return "\n".join(part for part in parts if part)


def key_of(row: int, seen: str) -> tuple[int, str]:
    return row, hashlib.sha256(seen.encode()).hexdigest()[:12]


def one_heap(replies: dict[str, list[dict]], kinds: dict[str, list[str]]) -> dict[tuple[int, str], str]:
    """Every pair of a question and a reply that any of the programs gave at once, each once, without the program."""
    heap = {}
    for name, given in replies.items():
        for row, reply in enumerate(given):
            if kinds[name][row] in AT_ONCE:
                seen = as_seen(reply)
                heap[key_of(row, seen)] = seen
    return heap


def groups_of(heap: dict[tuple[int, str], str]) -> list[tuple[str, list[int]]]:
    """The heap by reply, so that a note is read once and its questions under it, in an order that a seed gives."""
    groups = defaultdict(list)
    for (row, _), seen in heap.items():
        groups[seen].append(row)
    order = list(groups)
    np.random.default_rng(SEED).shuffle(order)
    return [(seen, sorted(groups[seen])) for seen in order]


def result_of(replies: dict[str, list[dict]], kinds: dict[str, list[str]], marks: dict[tuple[int, str], int]) -> dict:
    """For each program: how much is said at once, how much of it gives the thing asked, and both together."""
    out = {}
    for name, given in replies.items():
        whole = len(given)
        said = [row for row in range(whole) if kinds[name][row] in AT_ONCE]
        graded = [marks[key_of(row, as_seen(given[row]))] for row in said]
        helps = np.array([float(mark == 2) for mark in graded])
        right_of_all = np.zeros(whole)
        right_of_all[said] = helps
        at_once = np.zeros(whole)
        at_once[said] = 1.0
        out[name] = {
            "kinds": dict(Counter(kinds[name]).most_common()),
            "at once": [round(float(at_once.mean()), 4), interval(at_once)],
            "of these give the thing": [round(float(helps.mean()), 4), interval(helps)],
            "right at once, of all": [round(float(right_of_all.mean()), 4), interval(right_of_all)],
            "marks": {str(mark): graded.count(mark) for mark in (2, 1, 0)},
        }
        for kind in AT_ONCE:
            part = [marks[key_of(row, as_seen(given[row]))] == 2 for row in said if kinds[name][row] == kind]
            if part:
                out[name][f"of these, {kind}"] = [len(part), round(float(np.mean(part)), 4)]
    return out
