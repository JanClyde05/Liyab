"""
What a student wants of the answer before, when nothing is named: more of it, in simpler words, the whole program, its wires.

Of the 18,515 times somebody goes on in an English conversation of OpenAssistant, 9,490 do it in fourteen words or fewer, and
one in nine of those names nothing at all: "can you make it simpler", "give me the full code", "why?". There are some twenty
such wishes. What is trained here is one line for each through the 384 numbers the encoder gives for a question, one more for
"none of these", and a softmax over them: 12 KB, and less than a thousandth of a second.

    python docs/research/round25/goes_on.py CHECKER [--write]

CHECKER is a liyab-check with the encoder in it: `liyab-check numbers` gives the numbers of the phrases in acts.tsv. "None"
learns from 12,000 questions of training/taught.tsv, whose numbers stand in answers/taught.bin, and from all that the first
lines took for a wish by mistake. Without --write nothing is changed. It needs numpy and scipy and takes about four minutes.
The training itself is that of the small judge of Round 24 (docs/research/round24/in_window.py).
"""

import importlib.util
import json
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ANSWERS = HERE.parents[2] / "crates" / "liyab-core" / "answers"

_spec = importlib.util.spec_from_file_location("in_window", HERE.parent / "round24" / "in_window.py")
in_window = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(in_window)
WIDTH = in_window.WIDTH

# What a phrase counts for beside a question that is none, and how many there are of each kind of question.
PHRASE, OTHER, MISTAKEN = 2.0, 0.5, 1.0
SHORT_ONES, LONG_ONES = 7000, 5000
HELD_BACK = (8000, 5000)


def numbers_of(checker, texts):
    with tempfile.TemporaryDirectory() as folder:
        asked, out = Path(folder) / "texts.txt", Path(folder) / "numbers.bin"
        asked.write_text("\n".join(texts) + "\n", encoding="utf-8", newline="\n")
        said = subprocess.run([checker, "numbers", str(asked), str(out)], capture_output=True, text=True, encoding="utf-8", check=True)
        rows = np.frombuffer(out.read_bytes(), dtype=np.float32).reshape(-1, WIDTH)
    assert len(rows) == len(texts), "a line was lost"
    return in_window.long_as_one(rows), said.stdout.split()[-1]


def main():
    checker = sys.argv[1]
    chance = np.random.default_rng(25)
    rows = [line.split("\t") for line in (HERE / "acts.tsv").read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")]
    names = list(dict.fromkeys(act for act, *_ in rows if act != "none"))
    place_of = {name: place for place, name in enumerate(names)}
    none = len(names)
    labels = np.array([place_of.get(act, none) for act, *_ in rows])
    numbers, model = numbers_of(checker, [said for _, said, *_ in rows])
    questions, _, memory, memory_model = in_window.questions_of_the_memory()
    assert model == memory_model, "two encoders"

    ours = {said.lower() for _, said, *_ in rows}
    is_free = np.array([question.lower() not in ours for question in questions])
    is_short = np.array([len(question.split()) <= 9 for question in questions])
    short_ones = chance.permutation(np.where(is_free & is_short)[0])
    long_ones = chance.permutation(np.where(is_free & ~is_short)[0])
    picked = np.concatenate([short_ones[:SHORT_ONES], long_ones[:LONG_ONES]])
    held_back = np.concatenate([short_ones[SHORT_ONES : SHORT_ONES + HELD_BACK[0]], long_ones[LONG_ONES : LONG_ONES + HELD_BACK[1]]])
    searched = np.concatenate([short_ones[SHORT_ONES + HELD_BACK[0] :], long_ones[LONG_ONES + HELD_BACK[1] :]])
    print(f"{len(rows)} phrases for {none} wishes, {len(picked)} questions that are none")

    def trained(places, mistaken):
        counts = np.bincount(labels[places], minlength=none + 1)
        of_the_phrases = np.array([PHRASE * min(1.6, (60.0 / max(counts[label], 1)) ** 0.5) for label in labels[places]])
        return in_window.fitted(
            np.concatenate([memory[picked], memory[mistaken], numbers[places]]),
            np.concatenate([np.full(len(picked), none), np.full(len(mistaken), none), labels[places]]),
            np.concatenate([np.full(len(picked), OTHER), np.full(len(mistaken), MISTAKEN), of_the_phrases]).astype(np.float32),
            none + 1,
        )

    # A question of the memory that names nothing ("make it faster") is a wish, whoever wrote it, and is no mistake.
    plain = set(re.findall(r"[a-z]+", re.search(r'const PLAIN: &str = "(.*?)";', (ANSWERS.parent / "src" / "tutor" / "conversation.rs").read_text(encoding="utf-8"), flags=re.S).group(1)))
    names_a_thing = lambda question: any(word not in plain for word in re.findall(r"[a-z0-9]+", question.lower().replace("'", "")) if len(word) > 1)
    every = np.arange(len(rows))
    lines = trained(every, np.array([], dtype=int))
    taken = searched[in_window.chances_of(lines, memory[searched])[:, :none].max(axis=1) >= 0.3]
    mistaken = np.array([place for place in taken if names_a_thing(questions[place])], dtype=int)
    lines = trained(every, mistaken)
    print(f"{len(taken)} of {len(searched)} other questions were taken for a wish; {len(mistaken)} of them name a thing and are taught as none")

    fold = chance.integers(0, 5, len(rows))
    seen = np.zeros((len(rows), none + 1), dtype=np.float32)
    for one in range(5):
        seen[fold == one] = in_window.chances_of(trained(every[fold != one], mistaken), numbers[fold == one])
    away = in_window.chances_of(lines, memory[held_back])
    is_a_wish = labels != none
    for bar in (0.25, 0.4, 0.55, 0.7):
        said = (seen[:, :none].max(axis=1) >= bar) & (seen.argmax(axis=1) != none)
        right = (seen[:, :none].argmax(axis=1) == labels) & said
        wrong = int(((away[:, :none].max(axis=1) >= bar) & (away.argmax(axis=1) != none)).sum())
        print(f"from {bar:.2f}: {said[is_a_wish].mean():.1%} of the wishes known, {right.sum() / max(said.sum(), 1):.1%} of them right; {wrong} of {len(away)} other questions taken")
    mixed = Counter((names[a] if a < none else "none", names[b] if b < none else "none") for a, b in zip(labels, seen.argmax(axis=1)) if a != b)
    print("mixed up most:", ", ".join(f"{one} for {other} {count}" for (one, other), count in mixed.most_common(8)))

    if "--write" in sys.argv:
        head = json.dumps({"model": model, "names": names, "adds": [float(value) for value in lines[:, WIDTH]]}).encode()
        body = b"".join(in_window.rounded(row[:WIDTH]) for row in lines)
        path = ANSWERS / "goes-on.bin"
        path.write_bytes(b"LSUB0001" + len(head).to_bytes(4, "little") + head + body)
        print(f"{path.name}: {path.stat().st_size} bytes")


if __name__ == "__main__":
    main()
