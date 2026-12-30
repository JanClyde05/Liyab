"""What people really type, a fourth time: for the test of the bank of answers in Round 28.

Nothing of it was fetched before the bank was finished. The beginnings are a subject and one letter of the alphabet, so nobody
chose which parts or which questions come up. What stood in one of the first three pools in other order is left out. The rule for
what is no question for her and the way of asking are those of the second study (round27/search_box_two.py).

    python -B search_box_four.py collect RAW.json
    python -B search_box_four.py deal RAW.json FIRST.json SECOND.json THIRD.json FOLDER
"""

import hashlib
import json
import string
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

SUBJECTS = {
    "arduino": ["arduino", "arduino uno", "arduino how to"],
    "esp32": ["esp32", "esp32 how to", "esp32 c3", "esp32 arduino"],
    "board": ["raspberry pi pico", "stm32", "esp8266", "arduino nano", "microcontroller"],
    "rust": ["rust programming", "embedded rust", "rust lang how to"],
    "electronics": ["resistor", "capacitor", "transistor", "led circuit", "sensor for", "dc motor", "servo motor", "lithium battery", "breadboard", "voltage", "i2c"],
}


def beginnings():
    for kind, subjects in SUBJECTS.items():
        for subject in subjects:
            for letter in string.ascii_lowercase:
                yield kind, subject, f"{subject} {letter}"


def by_hash(question):
    return hashlib.sha256(("liyab round 28 pool four " + question).encode()).hexdigest()


def deal(raw_file, earlier_files, folder):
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
    share = {"arduino": 20, "esp32": 24, "board": 20, "rust": 14, "electronics": 22}
    left = list(distinct)
    for name in ("twelve", "thirteen", "fourteen", "fifteen"):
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
    with open(f"{folder}/search-box-rest-four.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(left) + "\n")
    print("rest", len(left), "of", len(distinct), "new questions;", known, "of", len(questions), "were known or the same")


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        two.beginnings = beginnings
        two.collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3:6], sys.argv[6])
