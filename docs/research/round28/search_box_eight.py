"""What people really type, an eighth time: the first contact with whole questions (Round 28).

The bank has learned from the pool of search_box_seven.py. Neither these beginnings nor these things stood in it, and what is in the bank already
is left out. So this list shows how far the bank carries over.

    python -B search_box_eight.py collect RAW.json
    python -B search_box_eight.py deal RAW.json FOLDER KNOWN.tsv
"""

import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

FRAMES = [
    "when should i {}", "is there a {}", "how can i tell if {}", "what size {}", "will a {}", "where can i find {}", "why do we use {}",
    "what should i do if {}", "how do you {}", "what kind of {}",
]
THINGS = [
    "arduino project", "robot car", "drone motor", "electric current", "voltage", "electronic circuit", "wire", "switch", "battery pack", "sensor",
    "microphone", "circuit board", "embedded system", "rust program", "c code",
]


def beginnings():
    for thing in THINGS:
        for frame in FRAMES:
            yield "whole", thing, frame.format(thing)


def by_hash(question):
    return hashlib.sha256(("liyab round 28 pool eight " + question).encode()).hexdigest()


def deal(raw_file, folder, known_file):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    seen = set()
    with open(known_file, encoding="utf-8") as handle:
        for line in handle:
            fields = line.split("\t")
            if len(fields) > 1 and not line.startswith("#"):
                seen.update(two.bag(two.plain(form)) for form in fields[1].split("|"))
    questions = set()
    for one in found.values():
        for suggestion in one["suggested"]:
            question = two.plain(suggestion)
            if two.fits(question) and len(question.split()) >= 5:
                questions.add(question)
    distinct = []
    known = 0
    for question in sorted(questions, key=by_hash):
        words = two.bag(question)
        if words in seen:
            known += 1
            continue
        seen.add(words)
        distinct.append(question)
    with open(f"{folder}/search-box-twenty.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(distinct[:100]) + "\n")
    with open(f"{folder}/search-box-twenty-one.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(distinct[100:200]) + "\n")
    print(len(distinct), "new questions of", len(questions), "and", known, "were stored already")


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        two.beginnings = beginnings
        two.collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3], sys.argv[4])
