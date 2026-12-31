"""What of all that is stored answers a question: how the net of `tutor/known/sentences.rs` was taught (Round 29, second half).

The first net was taught on sentences of a class and on typed questions, and so was the judge network in the end. Then questions about the
window went wrong that she had known for weeks: "how do I make Lia quiet" came to a buzzer. The judge had forgotten them. A short lesson with
7,000 questions of students, mixed with 2,100 of the last one, brought them back, and the middle of the weights before and after it is the judge
that is used. 280 graded questions of students stand among the cases too. Tried and left out, for it changed nothing on held-out questions: to
let this net see what her own net says of a note.

    python -B choose.py signs CORE FOLDER --checker=LIYAB_CHECK   the signs of every candidate, and FOLDER/pairs.json for the judge network
    python -B choose.py teach CORE FOLDER WORDS.npy               writes training/sentences.json, and says how it does on what was held out
    python -B choose.py reference CORE FOLDER WORDS.npy           writes evaluation/sentences-reference.json

FOLDER/cases.json holds the cases: {"part", "text", "numbers": [file, row], "step", "owners": [["entry", 12], ["note", "pwm"], ...], "marks"}. The file
holds what the encoder made of the texts, a row each. `step` is true for whole sentences. A mark says how well a stored answer answers the
text: 1 for "the wanted thing is in it" in both readings of the teacher, 0 for "it is about something else" in both, -1 where nobody said.
`hers` holds what `liyab-check study --itself-left-out --without-the-judge` says of the text: her first six notes, how probable her net finds
each of them, and the seven measurements that `line.py` names.
Between `signs` and `teach` the judge network reads the pairs (`round21/score_judge_gpu.py`), and its word on each goes into WORDS.npy.

No case that the net learns from may have been read by the judge network while that was taught: the judge knows those by heart, and the net would
trust it more than it deserves. On sentences of its own lessons the area of its word was 0.87, on others 0.83.
"""

import json
import math
from pathlib import Path
import sys
import time

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "round28")]
import known_bank
import sentences as tools

BARS = {"said": 0.6, "shown": 0.4, "offered": 0.25}
NEAREST = 6
# What each kind of case counts. The wrapped sentences are made up round a stored question: with full weight the net leans on the words the
# two share, and does worse where somebody writes freely.
WEIGHT = {"class": 2.0, "typed": 2.0, "wrapped": 0.3, "other": 1.0, "daily": 1.0, "liyab": 4.0, "student": 4.0, "liyab-notes": 1.0, "student-notes": 1.0}
# "liyab" are questions of students about the window, "student" all others of theirs. The two with "-notes" were not read by the teacher of this
# round: their notes have the marks that such notes got on the average where it did read them.
FITS, IS_BESIDE = 0.69, 0.11
# As in `decide.rs`: so many of her own notes are read by the judge, and only where her net is neither sure nor has nothing. So many of them are
# candidates here, if anything speaks for them.
READ_TOGETHER, NOT_WORTH_READING, SURE = 4, 0.06, 0.97
HER_FIRST, SPOKEN_FOR = 3, 0.04


def candidates_of(stored, places_of, case, raw, step):
    """The six stored answers that lie nearest, those the case names besides, and the notes that her net puts first."""
    vector = tools.unit((raw @ step.T)[None])[0] if case["step"] else raw
    found = tools.candidates(stored, vector, raw, NEAREST)
    her_first = [("note", one[0]) for one in case.get("hers", [])[:READ_TOGETHER]]
    for owner in [tuple(owner) for owner in case["owners"]] + her_first:
        if owner in found or owner not in places_of:
            continue
        places = places_of[owner]
        near = stored.vectors[places] @ vector
        order = np.argsort(-near)
        first = places[int(order[0])]
        found[owner] = [first, float(near[order[1]]) if len(places) > 1 else None, float(near[order[0]]), float(raw @ stored.vectors[first])]
    return found


def open_tables(core, checker):
    tools.CHECKER = checker
    stored, picker, step = tools.Stored(core), known_bank.Picker(core), tools.step_of(core)
    places_of = {}
    for place, owner in enumerate(stored.owners):
        places_of.setdefault(owner, []).append(place)
    return stored, picker, step, places_of


def signs(core, folder, checker):
    core, folder = Path(core), Path(folder)
    stored, picker, step, places_of = open_tables(core, checker)
    entries = known_bank.read_entries(core / "answers" / "known.tsv")
    notes = json.loads((folder / "notes-as-read.json").read_text(encoding="utf-8"))
    cases = json.loads((folder / "cases.json").read_text(encoding="utf-8"))
    said, place_of_said, asked, rows, arrays = [], {}, [], [], {}
    started = time.time()
    for number, case in enumerate(cases):
        file, at = case["numbers"]
        if file not in arrays:
            arrays[file] = tools.unit(np.load(folder / file).astype(np.float32))
        raw = arrays[file][at]
        found = candidates_of(stored, places_of, case, raw, step)
        mark_of = {tuple(owner): mark for owner, mark in zip(case["owners"], case["marks"])}
        nearest = set(list(found)[:NEAREST])
        for (owner, _), row in zip(found.items(), tools.signs_of(picker, stored, case["text"], raw, found)):
            kind, name = owner
            words = f"{entries[name][0]}. {entries[name][2]}" if kind == "entry" else notes.get(name)
            if words is None:
                continue
            if words not in place_of_said:
                place_of_said[words] = len(said)
                said.append(words)
            asked.append([number, place_of_said[words]])
            rows.append((number, kind, str(name), mark_of.get(owner, -1.0), row, owner in nearest or owner in mark_of))
        if number % 1000 == 0:
            print(number, "of", len(cases), round(time.time() - started), "s", flush=True)
    np.savez_compressed(
        folder / "signs.npz",
        case=np.array([row[0] for row in rows]),
        kind=np.array([row[1] for row in rows]),
        name=np.array([row[2] for row in rows]),
        mark=np.array([row[3] for row in rows], dtype=np.float32),
        signs=np.array([row[4] for row in rows], dtype=np.float32),
        there=np.array([row[5] for row in rows]),
    )
    (folder / "pairs.json").write_text(json.dumps({"questions": [case["text"] for case in cases], "passages": said, "pairs": asked}, ensure_ascii=False), encoding="utf-8")
    print("done", len(rows), round(time.time() - started), "s", flush=True)


class Net:
    """One hidden layer of bent lines, taught with Adam on soft marks."""

    def __init__(self, units=8, seed=3):
        self.units, self.seed = units, seed

    def ready(self, rows):
        return np.clip((rows - self.middle) / self.spread, -6, 6)

    def fit(self, rows, marks, weights, epochs=30, rate=0.003, batch=256, pull=1e-3):
        chooser = np.random.default_rng(self.seed)
        self.middle, self.spread = rows.mean(axis=0), np.maximum(rows.std(axis=0), 1e-3)
        x = self.ready(rows)
        self.parts = [chooser.normal(0, 0.08, (self.units, x.shape[1])), np.zeros(self.units), chooser.normal(0, 0.15, self.units), np.zeros(1)]
        first, second = [np.zeros_like(one) for one in self.parts], [np.zeros_like(one) for one in self.parts]
        steps = 0
        for epoch in range(epochs):
            speed = rate * (0.5 * (1 + math.cos(math.pi * epoch / epochs)) + 0.02)
            order = chooser.permutation(len(x))
            for start in range(0, len(x), batch):
                pick = order[start : start + batch]
                inside = x[pick] @ self.parts[0].T + self.parts[1]
                bent = np.maximum(inside, 0.0)
                chance = 1 / (1 + np.exp(-(bent @ self.parts[2] + self.parts[3][0])))
                wrong = (chance - marks[pick]) * weights[pick] / len(pick)
                back = np.outer(wrong, self.parts[2]) * (inside > 0)
                slopes = [back.T @ x[pick] + pull * self.parts[0], back.sum(axis=0), bent.T @ wrong + pull * self.parts[2], np.array([wrong.sum()])]
                steps += 1
                for at, slope in enumerate(slopes):
                    first[at] = 0.9 * first[at] + 0.1 * slope
                    second[at] = 0.999 * second[at] + 0.001 * slope**2
                    self.parts[at] -= speed * (first[at] / (1 - 0.9**steps)) / (np.sqrt(second[at] / (1 - 0.999**steps)) + 1e-8)
        return self

    def chance(self, rows):
        return 1 / (1 + np.exp(-(np.maximum(self.ready(rows) @ self.parts[0].T + self.parts[1], 0.0) @ self.parts[2] + self.parts[3][0])))


def ahead(words, cases):
    """How far each word is ahead of the best of the others of its case."""
    out = np.zeros(len(words))
    for start, end in runs(cases):
        here = words[start:end]
        if len(here) < 2:
            continue
        best = int(np.argmax(here))
        second = np.max(np.delete(here, best))
        out[start:end] = here - np.where(np.arange(len(here)) == best, second, here[best])
    return out


def runs(cases):
    """Where the rows of each case begin and end."""
    edges = [0, *(np.nonzero(np.diff(cases))[0] + 1), len(cases)]
    return list(zip(edges, edges[1:]))


def area(values, truth):
    """How often a fitting one stands before one that does not fit."""
    order = values.argsort()
    ranks = np.empty(len(values))
    ranks[order] = np.arange(1, len(values) + 1)
    yes = truth.sum()
    return float((ranks[truth].sum() - yes * (yes + 1) / 2) / max(1, yes * (len(values) - yes)))


def odds(chance):
    chance = np.clip(chance, 1e-4, 1 - 1e-4)
    return np.log(chance / (1 - chance))


def her_say(core, cases, data, words):
    """How probable she finds her own first notes, row by row, as `decide::weighed` does. Nothing for the other rows."""
    second = json.loads((Path(core) / "training" / "judge.json").read_text(encoding="utf-8"))
    out = np.zeros(len(words))
    for start, end in runs(data["case"]):
        hers = cases[int(data["case"][start])].get("hers", [])[:READ_TOGETHER]
        place = {data["name"][at]: at for at in range(start, end) if data["kind"][at] == "note"}
        rows = [(place[one[0]], one) for one in hers if one[0] in place]
        if not rows:
            continue
        at = np.array([row[0] for row in rows])
        alone = np.array([one[1] for _, one in rows])
        if len(rows) < len(hers) or not NOT_WORTH_READING <= alone.max() < SURE:
            out[at] = alone
            continue
        group = np.zeros(len(at))
        net = odds(alone)
        out[at] = chance_of_file(second, np.column_stack([net, words[at], ahead(net, group), ahead(words[at], group), np.array([one[2:] for _, one in rows])]))
    return out


def table(core, folder, words):
    """The cases, and of each row that is weighed its signs, the word of the judge, and how far that is ahead. Weighed are the nearest six, what
    the teacher read, and her own first three notes."""
    folder = Path(folder)
    data = dict(np.load(folder / "signs.npz"))
    words = np.load(words)
    cases = json.loads((folder / "cases.json").read_text(encoding="utf-8"))
    hers = her_say(core, cases, data, words)
    keep = data["there"].copy()
    for start, end in runs(data["case"]):
        first = start + np.argsort(-hers[start:end], kind="stable")[:HER_FIRST]
        keep[first[hers[first] >= SPOKEN_FOR]] = True
    data = {name: values[keep] for name, values in data.items()}
    words = words[keep]
    parts = np.array([case["part"] for case in cases])[data["case"]]
    return cases, data, parts, words, np.column_stack([data["signs"], words, ahead(words, data["case"])])


def teach(core, folder, words):
    cases, data, parts, words, rows = table(core, folder, words)
    marks = data["mark"]
    learns = np.array([part.endswith("taught") for part in parts]) & (marks >= 0)
    weights = np.array([WEIGHT[part.split()[0]] for part in parts[learns]])
    net = Net().fit(rows[learns], marks[learns], weights)
    chances = net.chance(rows)
    for part in sorted(set(parts)):
        here = np.nonzero(parts == part)[0]
        clear = here[(marks[here] >= FITS) | ((marks[here] >= 0) & (marks[here] <= IS_BESIDE))]
        line = [f"{part}: area {area(chances[clear], marks[clear] >= FITS):.3f}, of the word alone {area(words[clear], marks[clear] >= FITS):.3f}"] if (marks[clear] >= FITS).any() else [part]
        best = []
        for start, end in runs(data["case"]):
            if parts[start] == part:
                known = [at for at in range(start, end) if marks[at] >= 0]
                if known:
                    at = max(known, key=lambda one: chances[one])
                    best.append((chances[at], marks[at]))
        best = np.array(best)
        for bar in (0.25, 0.4, 0.5, 0.6, 0.7, 0.8):
            shown = best[:, 0] >= bar
            line.append(f"{bar}: {100 * shown.mean():.0f} shown, {100 * np.mean(best[shown, 1] >= FITS) if shown.any() else 0:.0f} fit, {100 * np.mean(best[shown, 1] <= IS_BESIDE) if shown.any() else 0:.0f} beside")
        print(" | ".join(line), flush=True)
    file = dict(
        BARS,
        middle=[round(float(one), 6) for one in net.middle],
        spread=[round(float(one), 6) for one in net.spread],
        units=[[round(float(one), 5) for one in unit] for unit in net.parts[0]],
        unit_bias=[round(float(one), 5) for one in net.parts[1]],
        worth=[round(float(one), 5) for one in net.parts[2]],
        bias=round(float(net.parts[3][0]), 5),
    )
    (Path(core) / "training" / "sentences.json").write_text(json.dumps(file, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
    np.save(Path(folder) / "chances.npy", chances)


def chance_of_file(file, rows):
    x = np.clip((rows - np.array(file["middle"])) / np.array(file["spread"]), -6, 6)
    return 1 / (1 + np.exp(-(np.maximum(x @ np.array(file["units"]).T + np.array(file["unit_bias"]), 0.0) @ np.array(file["worth"]) + file["bias"])))


def reference(core, folder, words, checker, many=8):
    """Some held-out cases with what their signs are made of, for the test of the program."""
    core, folder = Path(core), Path(folder)
    cases, data, parts, words, rows = table(core, folder, words)
    stored, picker, step, places_of = open_tables(core, checker)
    chances = chance_of_file(json.loads((core / "training" / "sentences.json").read_text(encoding="utf-8")), rows)
    out, taken = [], {}
    for start, end in runs(data["case"]):
        case = cases[int(data["case"][start])]
        if not case["part"].endswith("held") or taken.get(case["part"], 0) >= many // 2:
            continue
        taken[case["part"]] = taken.get(case["part"], 0) + 1
        raw = tools.unit(np.load(folder / case["numbers"][0], mmap_mode="r")[case["numbers"][1]][None].astype(np.float32))[0]
        found = candidates_of(stored, places_of, case, raw, step)
        named = {(owner[0], str(owner[1])): (owner, one) for owner, one in found.items()}
        for at in range(start, end):
            owner, (place, second, near, raw_near) = named[data["kind"][at], data["name"][at]]
            others = sorted((one[2] for other, one in found.items() if other != owner), reverse=True)
            out.append({
                "sentence": case["text"], "stored": stored.texts[place], "near": round(near, 6), "others": [round(one, 6) for one in (others + [0.5, 0.5])[:2]],
                "second": round(second if second is not None else near - 0.1, 6), "hers": round(tools.hers_of(picker, raw), 6), "raw": round(raw_near, 6),
                "note": bool(place >= stored.first_note), "word": round(float(words[at]), 5), "ahead": round(float(rows[at][-1]), 5), "chance": round(float(chances[at]), 5),
            })
    path = core / "evaluation" / "sentences-reference.json"
    path.write_text(json.dumps({"forms": stored.first_note, "cases": out}, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(len(out), "cases,", stored.first_note, "forms")


if __name__ == "__main__":
    task, *words = sys.argv[1:]
    checker = words.pop().split("=", 1)[1] if words and words[-1].startswith("--checker=") else None
    if task == "signs":
        signs(*words, checker)
    elif task == "teach":
        teach(*words)
    elif task == "reference":
        reference(*words, checker)
