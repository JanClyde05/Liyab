"""One study over every question that was graded in Round 20, with the notes as they are now.

decide_study.py knows the 4,146 course questions and the 466 notes of the morning of 24 December. This one
takes all three sets (course 4,146, public 2,382, gathered 10,500), the 510 notes, and the vectors of any
sentence encoder, and works out the same 24 measurements the app works out (`tutor/decide.rs`).

    whole = load()                               # questions, labels, which of them were kept out
    write_study_input(whole, "whole", parts=3)   # for `liyab-check study`
    add_study(whole, [...])                      # what the words say, and how each question is read
    add_vectors(whole, "taught3")                # vectors/taught3-{course,public,gathered,declared,notes}-w.npy
    table, keys = table_of(whole, rows, taught_rows, kernel)

A row is a number through all three sets, in that order. Everything lies in scratch/round20/data and
scratch/round20/vectors.
"""

import json
from pathlib import Path

import numpy as np

import decide_study
from decide_study import FEATURES, HELPS, auc_of, fit, predict, soft_label  # noqa: F401

HERE = Path(__file__).resolve().parent.parent
DATA = HERE / "data"
VECTORS = HERE / "vectors"
DOES_NOT = 0.2
FAR = 0.2
BY_WORDS = 12
BY_MEANING = 8
COURSE_LABELS = (*decide_study.LABEL_FILES, "teacher-labels-course-often.jsonl", "teacher-labels-course-often-2.jsonl")
PUBLIC_LABELS = (
    "teacher-labels-public-1.jsonl",
    "teacher-labels-public-2.jsonl",
    "teacher-labels-public-often.jsonl",
    "teacher-labels-public-often-2.jsonl",
)
GATHERED_LABELS = (
    "teacher-labels-gathered-1.jsonl",
    "teacher-labels-gathered-often.jsonl",
    "teacher-labels-gathered-often-2.jsonl",
)


def read_json(name):
    return json.loads((DATA / name).read_text(encoding="utf-8"))


def read_grades(name):
    path = DATA / name
    if not path.exists():
        return
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            row = json.loads(line)
            if row.get("grade") is not None:
                yield int(row["row"]), row["note"], int(row["grade"])


def load():
    """The questions of all sets with their grades. `extra` files hold rows through all three sets."""
    course = read_json("course-questions.json")
    public = json.loads((HERE.parent / "round16" / "dev-questions.json").read_text(encoding="utf-8")) \
        if (HERE.parent / "round16" / "dev-questions.json").exists() else read_json("public-dev.json")
    first = read_json("round20-questions.json")
    order = np.random.default_rng(5).permutation(len(first))
    first = [first[int(at)] for at in order]
    second = read_json("round20-questions-2.json")
    questions = []
    for entry in course:
        questions.append({"set": "course", "question": entry["question"], "part": (entry["round"], entry["part"]), "group": f"c{entry['round']}-{entry['part']}-{entry['piece']}"})
    for at, entry in enumerate(public):
        questions.append({"set": "public", "question": entry["question"], "part": entry.get("site"), "group": f"p{at}"})
    for at, entry in enumerate(first):
        questions.append({"set": "gathered", "question": entry["question"], "part": (1, entry.get("from"), entry.get("student")), "group": f"g1-{entry.get('from')}-{entry.get('group')}-{entry.get('note')}"})
    for at, entry in enumerate(second):
        questions.append({"set": "gathered", "question": entry["question"], "part": (2, entry.get("from"), entry.get("student")), "group": f"g2-{entry.get('from')}-{entry.get('group')}-{entry.get('note')}"})
    third = read_json("round20-questions-3.json")
    for at, entry in enumerate(third):
        questions.append({"set": "gathered", "question": entry["question"], "part": (3, entry.get("from"), entry.get("student")), "group": f"g3-{entry.get('from')}-{entry.get('group')}-{entry.get('note')}", "note": entry.get("note"), "meant": entry.get("meant")})
    # The set that was sealed until 24 December, 21:00: other people and another prompt.
    fourth = read_json("round20-questions-4.json")
    for at, entry in enumerate(fourth):
        questions.append({"set": "opened", "question": entry["question"], "part": (4, entry.get("from"), entry.get("student")), "group": f"g4-{entry.get('group')}"})
    # The second sealed set, open since 25 December, 05:50, and the questions of forty kinds of people.
    fifth = read_json("round20-questions-5.json")
    for at, entry in enumerate(fifth):
        questions.append({"set": "opened2", "question": entry["question"], "part": (5, entry.get("from"), entry.get("student")), "group": f"g5-{entry.get('group')}"})
    sixth = read_json("round20-questions-6.json")
    for at, entry in enumerate(sixth):
        questions.append({"set": "people", "question": entry["question"], "part": (6, entry.get("from"), entry.get("student")), "group": f"g6-{entry.get('group')}"})
    # Forty-eight more people in thirty other situations (people_23.py).
    seventh = read_json("round20-questions-7.json")
    for at, entry in enumerate(seventh):
        questions.append({"set": "people2", "question": entry["question"], "part": (7, entry.get("from"), entry.get("student")), "group": f"g7-{entry.get('group')}"})
    # Two hundred people in a hundred and eighty situations (people_24.py).
    eighth = read_json("round20-questions-8.json")
    for at, entry in enumerate(eighth):
        questions.append({"set": "people3", "question": entry["question"], "part": (8, entry.get("from"), entry.get("student")), "group": f"g8-{entry.get('group')}"})
    # Questions that have lost their way: nothing the app can help with (astray_25.py).
    ninth = read_json("round20-questions-9.json") if (DATA / "round20-questions-9.json").exists() else []
    for at, entry in enumerate(ninth):
        questions.append({"set": "astray", "question": entry["question"], "part": (9, entry.get("from"), entry.get("student")), "group": f"g9-{entry.get('group')}", "kept_out": entry.get("kept_out", False)})
    starts = {"course": 0, "public": len(course), "gathered": len(course) + len(public)}
    starts["gathered2"] = starts["gathered"] + len(first)
    starts["gathered3"] = starts["gathered2"] + len(second)
    starts["opened"] = starts["gathered3"] + len(third)
    starts["opened2"] = starts["opened"] + len(fourth)
    starts["people"] = starts["opened2"] + len(fifth)
    starts["people2"] = starts["people"] + len(sixth)
    starts["people3"] = starts["people2"] + len(seventh)
    starts["astray"] = starts["people3"] + len(eighth)
    grades = {}

    def add(names, start):
        for name in names:
            for row, note, grade in read_grades(name):
                grades.setdefault((start + row, note), []).append(grade)

    add(COURSE_LABELS, starts["course"])
    add(PUBLIC_LABELS, starts["public"])
    add(GATHERED_LABELS, starts["gathered"])
    add(("teacher-labels-gathered-2.jsonl",), starts["gathered2"])
    add(("teacher-labels-gathered-3.jsonl",), starts["gathered3"])
    add(("sealed-teacher-a.jsonl", "sealed-teacher-b.jsonl"), starts["opened"])
    add(("teacher-s21-a.jsonl", "teacher-s21-b.jsonl", "teacher-s21-more-a.jsonl", "teacher-s21-more-b.jsonl"), starts["opened2"])
    add(("teacher-p22-a.jsonl", "teacher-p22-b.jsonl"), starts["people"])
    add(("teacher-labels-whole-1.jsonl", "teacher-labels-whole-2.jsonl", "teacher-labels-whole-3.jsonl", "teacher-labels-whole-4.jsonl", "teacher-labels-whole-5.jsonl", "teacher-labels-whole-6.jsonl", "teacher-labels-whole-6b.jsonl", "teacher-labels-whole-7.jsonl", "teacher-labels-whole-7b.jsonl", "teacher-labels-whole-8.jsonl", "teacher-labels-whole-8b.jsonl", "teacher-labels-whole-9.jsonl", "teacher-labels-whole-9b.jsonl", "teacher-labels-whole-10.jsonl", "teacher-labels-whole-10b.jsonl", "teacher-labels-whole-11.jsonl", "teacher-labels-whole-11b.jsonl", "teacher-labels-whole-12.jsonl"), 0)
    # What the teacher gave for a word alone ("store my mangoes in this crate": the note on crates), put right by hand.
    for row, note, grade in read_grades("hand-astray.jsonl"):
        grades[(row, note)] = [grade, grade]
    held = np.zeros(len(questions), dtype=bool)
    for row, entry in enumerate(questions[: len(course)]):
        held[row] = entry["part"] in ((19, "pass4"), (19, "pass5"))
    keep = np.random.default_rng(24)
    kept_first = keep.permutation(len(first))[:600]
    kept_public = keep.permutation(len(public))[:476]
    held[starts["gathered"] + kept_first] = True
    held[starts["public"] + kept_public] = True
    whole = {
        "questions": questions,
        "starts": starts,
        "grades": grades,
        "soft": {pair: soft_label(values) for pair, values in grades.items()},
        "held": held,
        "set_of": np.array([entry["set"] for entry in questions]),
        "study": {},
        "read_as": [entry["question"] for entry in questions],
    }
    return whole


def refresh_labels(whole):
    """Reads the grades again, after the teacher has given more."""
    anew = load()
    whole["grades"], whole["soft"] = anew["grades"], anew["soft"]


def graded_notes(whole):
    of_row = {}
    for row, note in whole["soft"]:
        of_row.setdefault(row, []).append(note)
    return of_row


def write_study_input(whole, name, parts=3, candidates=None, rows=None):
    """One file a part for `liyab-check study`: a question and the notes whose words are wanted."""
    of_row = candidates if candidates is not None else {}
    rows = list(range(len(whole["questions"]))) if rows is None else list(rows)
    for part in range(parts):
        mine = rows[part::parts]
        with open(DATA / f"study-in-{name}-{part}.jsonl", "w", encoding="utf-8", newline="\n") as out:
            for row in mine:
                out.write(json.dumps({"question": whole["questions"][row]["question"], "notes": of_row.get(row, []), "row": row}, ensure_ascii=False) + "\n")
        (DATA / f"study-rows-{name}-{part}.json").write_text(json.dumps(mine), encoding="utf-8")


def add_study(whole, name, parts=3):
    """What the app made of each question: how it is read, and what its words say of the notes."""
    count = 0
    for part in range(parts):
        rows = json.loads((DATA / f"study-rows-{name}-{part}.json").read_text(encoding="utf-8"))
        with open(DATA / f"study-out-{name}-{part}.jsonl", encoding="utf-8") as lines:
            for row, line in zip(rows, lines, strict=True):
                report = json.loads(line)
                report.pop("chosen", None)
                before = whole["study"].get(row)
                if before is not None:
                    there = {entry[0] for entry in report["notes"]}
                    report["notes"] = report["notes"] + [entry for entry in before["notes"] if entry[0] not in there]
                whole["study"][row] = report
                whole["read_as"][row] = report["read_as"]
                count += 1
    return count


def add_vectors(whole, model, declared="declared-w.json", notes="note-order-w.json", bank=None):
    """The nearness of every question to what the notes declare and say. `bank` names the vectors of the notes, where
    they are not those of the morning."""
    bank = bank or model
    whole["declared"] = read_json(declared)
    whole["notes"] = read_json(notes)
    whole["index"] = {name: at for at, name in enumerate(whole["notes"])}
    parts = [np.load(VECTORS / f"{model}-{name}-w.npy").astype(np.float32) for name in ("course", "public", "gathered", "third", "opened", "opened2", "people", "people2")]
    whole["vectors"] = np.vstack(parts)
    assert len(whole["vectors"]) == len(whole["questions"])
    declared_vectors = np.load(VECTORS / f"{bank}-declared-w.npy").astype(np.float32)
    note_vectors = np.load(VECTORS / f"{bank}-notes-w.npy").astype(np.float32)
    owner = np.array([whole["index"].get(entry[0], -1) for entry in whole["declared"]])
    count = len(whole["notes"])
    near = np.full((len(whole["vectors"]), count), -1.0, dtype=np.float32)
    top3 = np.zeros((len(whole["vectors"]), count), dtype=np.float32)
    columns_of = [np.flatnonzero(owner == at) for at in range(count)]
    for start in range(0, len(whole["vectors"]), 2048):
        block = whole["vectors"][start:start + 2048] @ declared_vectors.T
        # A declared question that is the question itself: the app answers it by itself.
        block[block > 0.985] = -1.0
        for at, columns in enumerate(columns_of):
            if len(columns):
                part = np.sort(block[:, columns], axis=1)[:, ::-1]
                near[start:start + 2048, at] = part[:, 0]
                top3[start:start + 2048, at] = part[:, :3].mean(axis=1)
    whole["near"], whole["top3"] = near, top3
    whole["text"] = whole["vectors"] @ note_vectors.T


def two_largest(matrix):
    order = np.argsort(-matrix, axis=1)[:, :2]
    rows = np.arange(len(matrix))
    return order[:, 0], matrix[rows, order[:, 0]], matrix[rows, order[:, 1]]


def by_meaning(whole, rows, most=BY_MEANING):
    """The notes the app takes up because of what the question means."""
    found = {}
    for row in rows:
        names = []
        for matrix in (whole["near"], whole["text"]):
            for at in np.argsort(-matrix[row], kind="stable")[:most]:
                name = whole["notes"][int(at)]
                if name not in names:
                    names.append(name)
        found[int(row)] = names
    return found


def table_of(whole, rows, taught_rows, kernel=0.04, only_as_the_app=True):
    """The 24 measurements of every candidate of some questions. Needs add_study and add_vectors."""
    near, top3, says = whole["near"], whole["top3"], whole["text"]
    best_declared, first_declared, next_declared = two_largest(near)
    best_text, first_text, next_text = two_largest(says)
    taught_rows = np.asarray(sorted(int(row) for row in taught_rows))
    taught_vectors = whole["vectors"][taught_rows]
    texts = [entry["question"].strip().lower() for entry in whole["questions"]]
    place = {int(row): at for at, row in enumerate(taught_rows)}
    labels = {}
    for (row, note), value in whole["soft"].items():
        if row in place and note in whole["index"]:
            labels.setdefault(whole["index"][note], []).append((place[row], value))
    arrays = {at: (np.array([p for p, _ in pairs]), np.array([v for _, v in pairs])) for at, pairs in labels.items()}
    places_of_text = {}
    for at, row in enumerate(taught_rows):
        places_of_text.setdefault(texts[int(row)], []).append(at)
    meaning = by_meaning(whole, rows)
    table, keys = [], []
    for row in rows:
        row = int(row)
        report = whole["study"][row]
        cosine = taught_vectors @ whole["vectors"][row]
        cosine[cosine > 0.985] = -1.0
        for at in places_of_text.get(texts[row], []):
            cosine[at] = -1.0
        entries = report["notes"]
        if only_as_the_app:
            wanted = set(meaning[row]) | {entry[0] for entry in entries if 0 <= entry[1] < BY_WORDS}
            entries = [entry for entry in entries if entry[0] in wanted]
        ordered = sorted((entry[2] for entry in entries), reverse=True) + [0.0, 0.0]
        for note, words_place, score, covers, against, put in entries:
            at = whole["index"].get(note)
            if at is None:
                continue
            other_declared = next_declared[row] if best_declared[row] == at else first_declared[row]
            other_text = next_text[row] if best_text[row] == at else first_text[row]
            other_words = ordered[1] if score == ordered[0] else ordered[0]
            yes, no, evidence, weight = FAR, FAR, 0.0, 0.0
            if at in arrays:
                where, values = arrays[at]
                nearness = cosine[where]
                helps, does_not = values >= HELPS, values <= DOES_NOT
                if helps.any():
                    yes = max(yes, float(nearness[helps].max()))
                if does_not.any():
                    no = max(no, float(nearness[does_not].max()))
                weights = np.exp((nearness - 1.0) / kernel)
                total = float(weights.sum())
                evidence = float((weights * (values - 0.4)).sum() / (total + 1e-3))
                weight = float(np.log1p(1000 * total))
            table.append([
                near[row, at], near[row, at] - other_declared, top3[row, at],
                says[row, at], says[row, at] - other_text,
                yes, no, yes - no, evidence, weight,
                score, covers, score - other_words, float(words_place == 0),
                *[float(flag) for flag in against],
                float(report["why"] and put), float(put), float(report["told_of"] > 0),
                np.log1p(report["words"]),
            ])
            keys.append((row, note))
    return np.array(table, dtype=np.float32), keys


def labels_for(whole, keys):
    return np.array([whole["soft"].get(key, np.nan) for key in keys], dtype=np.float64)


def lists_of(keys, scores):
    lists = {}
    for (row, note), score in zip(keys, scores):
        lists.setdefault(row, []).append((float(score), note))
    return {row: sorted(entries, reverse=True) for row, entries in lists.items()}


def three_ways(whole, lists, rows, sure, fair, offered=0.35, most=3):
    """What the three replies come to on some questions."""
    soft = whole["soft"]
    said, asked, stopped, unknown = [], [], [], 0
    for row in rows:
        entries = lists.get(int(row), [])[:most]
        known = [soft.get((int(row), note)) for score, note in entries if score >= offered]
        known = [value for value in known if value is not None]
        if entries and entries[0][0] >= sure:
            value = soft.get((int(row), entries[0][1]))
            unknown += value is None
            if value is not None:
                said.append(value)
        elif entries and entries[0][0] >= fair:
            asked.append(max(known) if known else 0.0)
        else:
            stopped.append(max(known) if known else 0.0)
    total = len(rows)
    return {
        "said": round((len(said) + unknown) / total, 3),
        "of these help": round(float(np.mean(said)), 3) if said else None,
        "asked back": round(len(asked) / total, 3),
        "with one that helps": round(float(np.mean(np.array(asked) >= 0.8)), 3) if asked else None,
        "stopped": round(len(stopped) / total, 3),
        "ungraded": unknown,
    }


def folds_of(whole, rows, count=5, seed=1):
    """Questions of one page together, so that no neighbour of a test question is in its fit."""
    names = sorted({whole["questions"][int(row)]["group"] for row in rows})
    order = np.random.default_rng(seed).permutation(len(names))
    fold = {names[int(at)]: place % count for place, at in enumerate(order)}
    return np.array([fold[whole["questions"][int(row)]["group"]] for row in rows])


def crossed(whole, table, keys, weights_of_set, strength=1.0, count=5, seed=1, columns=None):
    """The probability of each pair from a line that was fitted without its question."""
    x = table if columns is None else table[:, columns]
    y = labels_for(whole, keys)
    rows = np.array([row for row, _ in keys])
    fold = folds_of(whole, rows, count, seed)
    weight = np.array([weights_of_set[whole["set_of"][row]] for row in rows])
    out = np.zeros(len(keys))
    for at in range(count):
        model = fit(x[fold != at], y[fold != at], strength, weight[fold != at])
        out[fold == at] = predict(model, x[fold == at])
    return out


MORE = (
    "yes_margin", "evidence_margin", "evidence_narrow", "evidence_wide", "helped_near", "not_helped_near",
    "nearest_taught", "best_evidence_here", "place_by_evidence", "place_by_declared", "place_by_text",
)


def table_of_more(whole, rows, taught_rows, kernel=0.04, only_as_the_app=True, only=None):
    """The 24 measurements and eleven more, for a net that can use them. `only` keeps some pairs of the rows."""
    near, top3, says = whole["near"], whole["top3"], whole["text"]
    best_declared, first_declared, next_declared = two_largest(near)
    best_text, first_text, next_text = two_largest(says)
    taught_rows = np.asarray(sorted(int(row) for row in taught_rows))
    taught_vectors = whole["vectors"][taught_rows]
    texts = [entry["question"].strip().lower() for entry in whole["questions"]]
    place = {int(row): at for at, row in enumerate(taught_rows)}
    labels = {}
    for (row, note), value in whole["soft"].items():
        if row in place and note in whole["index"]:
            labels.setdefault(whole["index"][note], []).append((place[row], value))
    arrays = {at: (np.array([p for p, _ in pairs]), np.array([v for _, v in pairs])) for at, pairs in labels.items()}
    places_of_text = {}
    for at, row in enumerate(taught_rows):
        places_of_text.setdefault(texts[int(row)], []).append(at)
    meaning = by_meaning(whole, rows)
    table, keys = [], []
    for row in rows:
        row = int(row)
        report = whole["study"][row]
        cosine = taught_vectors @ whole["vectors"][row]
        cosine[cosine > 0.985] = -1.0
        for at in places_of_text.get(texts[row], []):
            cosine[at] = -1.0
        nearest = float(cosine.max())
        wanted = set(meaning[row]) | {entry[0] for entry in report["notes"] if 0 <= entry[1] < BY_WORDS}
        entries = [entry for entry in report["notes"] if entry[0] in whole["index"] and (entry[0] in wanted or not only_as_the_app)]
        ordered = sorted((entry[2] for entry in entries if entry[0] in wanted), reverse=True) + [0.0, 0.0]
        lines = []
        for note, words_place, score, covers, against, put in entries:
            at = whole["index"][note]
            other_declared = next_declared[row] if best_declared[row] == at else first_declared[row]
            other_text = next_text[row] if best_text[row] == at else first_text[row]
            other_words = ordered[1] if score == ordered[0] else ordered[0]
            yes, no, evidence, weight, narrow, wide, helped, not_helped = FAR, FAR, 0.0, 0.0, 0.0, 0.0, 0, 0
            if at in arrays:
                where, values = arrays[at]
                nearness = cosine[where]
                helps, does_not = values >= HELPS, values <= DOES_NOT
                if helps.any():
                    yes = max(yes, float(nearness[helps].max()))
                    helped = int((nearness[helps] > 0.6).sum())
                if does_not.any():
                    no = max(no, float(nearness[does_not].max()))
                    not_helped = int((nearness[does_not] > 0.6).sum())

                def spread(width):
                    weights = np.exp((nearness - 1.0) / width)
                    total = float(weights.sum())
                    return float((weights * (values - 0.4)).sum() / (total + 1e-3)), total

                evidence, total = spread(kernel)
                narrow, _ = spread(kernel / 2)
                wide, _ = spread(kernel * 2.5)
                weight = float(np.log1p(1000 * total))
            lines.append((note, note in wanted, [
                near[row, at], near[row, at] - other_declared, top3[row, at],
                says[row, at], says[row, at] - other_text,
                yes, no, yes - no, evidence, weight,
                score, covers, score - other_words, float(words_place == 0),
                *[float(flag) for flag in against],
                float(report["why"] and put), float(put), float(report["told_of"] > 0),
                np.log1p(report["words"]),
                0.0, 0.0, narrow, wide, np.log1p(helped), np.log1p(not_helped), nearest, 0.0, 0.0, 0.0, 0.0,
            ]))
        # What is ahead of what, among the notes the app would weigh.
        for column, into in ((5, 24), (8, 25)):
            values = np.array([line[column] for _, is_there, line in lines if is_there])
            if len(values) == 0:
                continue
            best = float(values.max())
            second = float(np.sort(values)[-2]) if len(values) > 1 else best
            for _, _, line in lines:
                line[into] = line[column] - (second if line[column] >= best else best)
                if column == 8:
                    line[31] = best
        for column, into in ((8, 32), (0, 33), (3, 34)):
            values = np.array([line[column] for _, is_there, line in lines if is_there])
            for _, _, line in lines:
                line[into] = float(np.log1p((values > line[column] + 1e-9).sum()))
        for note, _, line in lines:
            if only is None or (row, note) in only:
                table.append(line)
                keys.append((row, note))
    return np.array(table, dtype=np.float32), keys
