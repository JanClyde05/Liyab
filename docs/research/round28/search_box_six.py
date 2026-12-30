"""What people really type, a sixth time: the test for the bank after the bulk pool went into it (Round 28).

None of these beginnings was used before. What stood in an earlier pool, in any order of its words, is left out.

    python -B search_box_six.py collect RAW.json
    python -B search_box_six.py deal RAW.json FOLDER EARLIER.json ...
"""

import hashlib
import json
import string
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

SUBJECTS = {
    "board": ["esp32 board", "arduino board", "raspberry pi 4", "micro bit", "esp32 pin", "arduino pin"],
    "part": ["temperature sensor", "distance sensor", "lcd 16x2", "led strip", "motor control", "battery charger", "water pump", "wireless module"],
    "project": ["electronics project", "home automation", "line follower robot", "robot arm", "smart home", "weather station", "robotics"],
    "idea": ["digital electronics", "embedded c", "circuit design", "electric current", "pull up resistor", "serial communication"],
    "rust": ["learn rust", "rust code", "rust ownership", "rust function"],
}


def beginnings():
    for kind, subjects in SUBJECTS.items():
        for subject in subjects:
            for letter in string.ascii_lowercase:
                yield kind, subject, f"{subject} {letter}"


def by_hash(question):
    return hashlib.sha256(("liyab round 28 pool six " + question).encode()).hexdigest()


def deal(raw_file, folder, earlier_files):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    seen = set()
    for earlier in earlier_files:
        with open(earlier, encoding="utf-8") as handle:
            for one in json.load(handle).values():
                seen.update(two.bag(two.plain(suggestion)) for suggestion in one["suggested"])
    questions = {}
    for one in found.values():
        for suggestion in one["suggested"]:
            question = two.plain(suggestion)
            if two.fits(question):
                questions.setdefault(question, (one["kind"], one["thing"]))
    distinct = []
    known = 0
    for question in sorted(questions, key=by_hash):
        words = two.bag(question)
        if words in seen:
            known += 1
            continue
        seen.add(words)
        distinct.append(question)
    share = {"board": 24, "part": 24, "project": 18, "idea": 18, "rust": 16}
    left = list(distinct)
    for name in ("sixteen", "seventeen"):
        taken = []
        of_kind = dict.fromkeys(share, 0)
        for question in left:
            kind, _ = questions[question]
            if of_kind[kind] < share[kind]:
                taken.append(question)
                of_kind[kind] += 1
        gone = set(taken)
        left = [question for question in left if question not in gone]
        with open(f"{folder}/search-box-{name}.txt", "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(taken) + "\n")
        print(name, len(taken), of_kind)
    print("left", len(left), "of", len(distinct), "new questions;", known, "of", len(questions), "were known or the same")


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        two.beginnings = beginnings
        two.collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3], sys.argv[4:])
