"""Round 21: how a sealed set of questions is judged, from the frozen program to the result.

Written before the third set was opened, so that nothing about the way of judging can lean on what is in it. The steps:

    rows = open_set(raw_path, known_texts)            # drops doubles and what stands word for word in the bank
    replies[name] = read_replies(paths)               # `liyab-check ask-each FILE`, once for every program
    kinds = kinds_of(replies[name], notes)            # says a note, asks back, a lesson, stops, other
    sheet = hand_sheet(rows, replies["new"], kinds)   # 120 said notes, read by hand first, blind
    wanted = pairs_to_grade(...)                      # what the teacher is asked, twice, note by note
    result = result_of(...)                           # shares with their intervals

The teacher (teacher.py) grades every note that is said, and every row that is offered in a sample. Its mean is put right
with the notes that were read by hand (prediction-powered inference, Angelopoulos et al. 2023).
"""
from __future__ import annotations

from collections import Counter, defaultdict
import json
from pathlib import Path
import re

import numpy as np

SEED = 2200
BY_HAND = 120
SAMPLES = {"new asks back": 300, "new stops": 200, "frozen asks back or stops": 200, "released stops": 200}

LESSON_RULES = """You are grading an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
You get one lesson of the app, step by step as a student hears and reads it, and numbered questions that students typed. The assistant offers this lesson under its reply, and it opens with one press. For every question decide what the lesson does for it.
Grade 2: the lesson teaches the thing that was asked, or its main part, correctly.
Grade 1: the lesson is about the same subject, but the thing asked is not taught in it.
Grade 0: the lesson is about something else.
Be strict about the thing asked: a question that asks why, how to, which one, how many, how to fix, or for a difference needs exactly that.
Reply with one line for each question, in the same order, and nothing else, in this form:
number | first three words of the question | grade | at most eight words on what the lesson gives or lacks
"""


def plain(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", " ", text.lower()).strip()


def open_set(raw_path: Path, known: set[str]) -> tuple[list[dict], int, int]:
    """The questions of a set, each once, without those that stand word for word in what was taught or declared."""
    rows, seen, twice, there = [], set(), 0, 0
    for line in raw_path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        key = plain(row["question"])
        if not key or key in seen:
            twice += 1
            continue
        seen.add(key)
        if key in known:
            there += 1
            continue
        rows.append(row)
    return rows, twice, there


def kind_of(reply: dict, notes: set[str]) -> str:
    """What a program did with a question."""
    voice = reply["voice"] or ""
    name = voice.removeprefix("ask/")
    if voice == "ask/which-one":
        return "asks back"
    if voice in ("ask/unknown", "ask/nothing-near"):
        return "stops"
    if voice in ("ask/in-a-lesson", "ask/the-lessons"):
        return "a lesson speaks"
    if name in notes:
        return "says a note"
    return "other"


def shown_rows(reply: dict, by_title: dict[str, str]) -> tuple[list[str], list[str]]:
    """The notes and the lessons that can be pressed under a reply."""
    notes = [by_title[title] for title, _ in reply["related"] if title in by_title]
    lessons = [row[0] for row in reply.get("lessons", [])]
    return notes, lessons


def lesson_as_seen(lesson: dict) -> str:
    parts = [f"TITLE: {lesson['title']}", f"ABOUT: {lesson.get('about', '')}"]
    for number, step in enumerate(lesson["steps"], 1):
        parts.append(f"STEP {number}: {step['say']}")
    return "\n".join(parts)


def lesson_prompt(lesson: dict, items: list[tuple[int, str]]) -> str:
    parts = [LESSON_RULES, "=== LESSON ===", lesson_as_seen(lesson), "=== QUESTIONS ==="]
    parts.extend(f"{number} | {question}" for number, question in items)
    parts.append("=== NOW THE LINES, ONE FOR EACH NUMBER ===")
    return "\n".join(parts)


def interval(values: np.ndarray, times: int = 4000, seed: int = 1) -> list[float]:
    """The middle 95 in a hundred of the mean, drawn again and again from the same values."""
    rng = np.random.default_rng(seed)
    values = np.asarray(values, dtype=float)
    means = values[rng.integers(0, len(values), (times, len(values)))].mean(axis=1)
    return [round(float(part), 3) for part in np.quantile(means, [0.025, 0.975])]


def put_right(teacher: np.ndarray, hand: dict[int, float], times: int = 4000, seed: int = 2) -> dict:
    """The teacher's mean over all said notes, put right by the difference on those read by hand."""
    rng = np.random.default_rng(seed)
    teacher = np.asarray(teacher, dtype=float)
    places = np.array(sorted(hand))
    gaps = np.array([hand[int(at)] - teacher[int(at)] for at in places])
    estimate = float(teacher.mean() + gaps.mean())
    drawn = []
    for _ in range(times):
        whole = teacher[rng.integers(0, len(teacher), len(teacher))].mean()
        gap = gaps[rng.integers(0, len(gaps), len(gaps))].mean()
        drawn.append(whole + gap)
    low, high = np.quantile(drawn, [0.025, 0.975])
    return {
        "teacher_alone": round(float(teacher.mean()), 4),
        "of_these_help": round(estimate, 4),
        "of_these_help_interval": [round(float(low), 3), round(float(high), 3)],
        "gap": round(float(gaps.mean()), 4),
    }


def rows_that_help(rows: list[int], shown: dict[int, tuple[list[str], list[str]]], notes: dict, lessons: dict) -> dict:
    """Of questions with something to press under the reply: how often one of the rows gives the thing asked."""
    both, one, soft = [], [], []
    both_n, one_n, soft_n = [], [], []
    for row in rows:
        marks = [notes[(row, name)] for name in shown[row][0] if (row, name) in notes]
        marks_l = [lessons[(row, name)] for name in shown[row][1] if (row, name) in lessons]
        for into, given in (((both, one, soft), marks + marks_l), ((both_n, one_n, soft_n), marks)):
            into[0].append(float(any(min(pair) == 2 for pair in given)))
            into[1].append(float(any(max(pair) == 2 for pair in given)))
            into[2].append(max((CALIBRATED[sum(pair)] for pair in given), default=0.0))
    return {
        "rows": len(rows),
        "both passes a 2": round(float(np.mean(both)), 3),
        "one pass a 2": round(float(np.mean(one)), 3),
        "calibrated": round(float(np.mean(soft)), 3),
        "intervals": [interval(both), interval(one), interval(soft)],
        "without the lesson": [round(float(np.mean(part)), 3) for part in (both_n, one_n, soft_n)],
    }


# What a sum of two passes is worth, from 628 pairs graded by hand (study 31, section 3).
CALIBRATED = {0: 0.03, 1: 0.18, 2: 0.47, 3: 0.88, 4: 0.97}


def sample(rows: list[int], count: int, seed: int) -> list[int]:
    if len(rows) <= count:
        return sorted(rows)
    return sorted(int(row) for row in np.random.default_rng(seed).choice(rows, count, replace=False))


def counts(kinds: list[str]) -> dict[str, int]:
    return dict(Counter(kinds).most_common())


def by_note(pairs: list[tuple[int, str]]) -> dict[str, list[int]]:
    wanted = defaultdict(list)
    for row, note in pairs:
        wanted[note].append(row)
    return dict(wanted)
