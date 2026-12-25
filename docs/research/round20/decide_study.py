"""When does Lia answer, when does she ask back, and when does she say that she does not know?

The study of Round 20: every question of students that the teacher graded, every note Lia's own search
brings up for it, 24 measurements of each pair, and one line through them (a logistic model). The vectors
of a sentence model come from files, so that another model can be put in its place.

    desk = load("minilm")            # the vectors minilm-course.npy, minilm-declared-20.npy, minilm-notes-20.npy
    result = study(desk)

Everything is read from scratch/round20/data and scratch/round20/vectors.
"""

import json
from pathlib import Path

import numpy as np
from scipy.optimize import minimize
from scipy.special import expit

HERE = Path(__file__).resolve().parent.parent
DATA = HERE / "data"
VECTORS = HERE / "vectors"
CALIBRATION = {0: 0.02, 1: 0.15, 2: 0.42, 3: 0.84, 4: 0.96}
SINGLE = {0: 0.03, 1: 0.2, 2: 0.88}
HELPS = 0.84
LABEL_FILES = (
    "teacher-labels.jsonl",
    "teacher-labels-2.jsonl",
    "teacher-labels-3.jsonl",
    "teacher-labels-new-1.jsonl",
    "teacher-labels-new-2.jsonl",
)
FEATURES = (
    "declared",
    "declared_margin",
    "declared_top3",
    "note_text",
    "note_text_margin",
    "yes",
    "no",
    "yes_minus_no",
    "evidence",
    "evidence_weight",
    "words_score",
    "covers",
    "words_margin",
    "first_by_words",
    "against_0",
    "against_1",
    "against_2",
    "against_3",
    "against_4",
    "against_5",
    "why_and_recipe",
    "recipe",
    "told_of",
    "word_count",
)


def read_labels(names=LABEL_FILES):
    grades = {}
    for name in names:
        path = DATA / name
        if not path.exists():
            continue
        with open(path, encoding="utf-8") as lines:
            for line in lines:
                row = json.loads(line)
                if row.get("grade") is None:
                    continue
                grades.setdefault((row["row"], row["note"]), []).append(row["grade"])
    return grades


def soft_label(values):
    if len(values) == 1:
        return SINGLE[values[0]]
    pair_sum = values[0] + values[1] if len(values) == 2 else round(2 * sum(values) / len(values))
    return CALIBRATION[int(pair_sum)]


def second_best(matrix):
    order = np.argsort(-matrix, axis=1)[:, :2]
    rows_here = np.arange(matrix.shape[0])
    return order[:, 0], matrix[rows_here, order[:, 0]], matrix[rows_here, order[:, 1]]


def load(model="minilm", declared_name="declared-20", notes_name="notes-20", labels=LABEL_FILES):
    desk = {}
    desk["questions"] = json.loads((DATA / "course-questions.json").read_text(encoding="utf-8"))
    desk["declared"] = json.loads((DATA / "declared-20.json").read_text(encoding="utf-8"))
    desk["notes"] = json.loads((DATA / "note-order-20.json").read_text(encoding="utf-8"))
    desk["index"] = {name: at for at, name in enumerate(desk["notes"])}
    with open(DATA / "study-out.jsonl", encoding="utf-8") as lines:
        desk["study"] = [json.loads(line) for line in lines if line.strip()]
    desk["grades"] = read_labels(labels)
    desk["soft"] = {pair: soft_label(values) for pair, values in desk["grades"].items()}
    question_vectors = np.load(VECTORS / f"{model}-course.npy").astype(np.float32)
    declared_vectors = np.load(VECTORS / f"{model}-{declared_name}.npy").astype(np.float32)
    note_vectors = np.load(VECTORS / f"{model}-{notes_name}.npy").astype(np.float32)
    owner = np.array([desk["index"].get(entry[0], -1) for entry in desk["declared"]])
    count = len(desk["notes"])
    cosines = question_vectors @ declared_vectors.T
    # A declared question that is the question itself says nothing: it was declared because it is in this set.
    exact = {entry[1].strip().lower() for entry in desk["declared"]}
    written = [entry[1].strip().lower() for entry in desk["declared"]]
    place_of = {}
    for at, words in enumerate(written):
        place_of.setdefault(words, []).append(at)
    for row, question in enumerate(desk["questions"]):
        words = question["question"].strip().lower()
        if words in exact:
            cosines[row, place_of[words]] = -1.0
    cosines[cosines > 0.985] = -1.0
    near = np.full((len(question_vectors), count), -1.0, dtype=np.float32)
    top3 = np.zeros((len(question_vectors), count), dtype=np.float32)
    for note_at in range(count):
        columns = np.flatnonzero(owner == note_at)
        if len(columns):
            part = np.sort(cosines[:, columns], axis=1)[:, ::-1]
            near[:, note_at] = part[:, 0]
            top3[:, note_at] = part[:, :3].mean(axis=1)
    desk["near"] = near
    desk["top3"] = top3
    desk["text"] = question_vectors @ note_vectors.T
    taught = question_vectors @ question_vectors.T
    same = np.zeros(taught.shape, dtype=bool)
    rows_of = {}
    for row, question in enumerate(desk["questions"]):
        rows_of.setdefault(question["question"].strip().lower(), []).append(row)
    for rows in rows_of.values():
        for row in rows:
            same[row, rows] = True
    taught[same] = -1.0
    taught[taught > 0.985] = -1.0
    desk["taught"] = taught
    desk["round_of"] = np.array([question["round"] for question in desk["questions"]])
    desk["part_of"] = [(question["round"], question["part"]) for question in desk["questions"]]
    desk["piece_of"] = np.array([question["piece"] for question in desk["questions"]])
    desk["shelf_of"] = np.array([question["shelf"] for question in desk["questions"]])
    desk["held"] = np.array([part in ((19, "pass4"), (19, "pass5")) for part in desk["part_of"]])
    desk["yes_rows"] = {}
    desk["no_rows"] = {}
    for (row, note), value in desk["soft"].items():
        if note not in desk["index"]:
            continue
        shelf = desk["yes_rows"] if value >= HELPS else desk["no_rows"] if value <= 0.2 else None
        if shelf is not None:
            shelf.setdefault(desk["index"][note], []).append(row)
    return desk


def table_of(desk, rows_wanted, taught_rows, kernel=0.06, taught=None):
    """The measurements of every candidate of some questions, and which (question, note) each line is."""
    near, top3, text = desk["near"], desk["top3"], desk["text"]
    cosine_to_taught = desk["taught"] if taught is None else taught
    best_declared, first_declared, next_declared = second_best(near)
    best_text, first_text, next_text = second_best(text)
    mask = np.zeros(cosine_to_taught.shape[1], dtype=bool)
    mask[taught_rows] = True
    yes_lists = {at: np.array([row for row in rows if mask[row]], dtype=int) for at, rows in desk["yes_rows"].items()}
    no_lists = {at: np.array([row for row in rows if mask[row]], dtype=int) for at, rows in desk["no_rows"].items()}
    label_lists = {}
    for (row, note), value in desk["soft"].items():
        if mask[row] and note in desk["index"]:
            label_lists.setdefault(desk["index"][note], []).append((row, value))
    label_arrays = {
        at: (np.array([row for row, _ in pairs]), np.array([value for _, value in pairs]))
        for at, pairs in label_lists.items()
    }
    table = []
    keys = []
    for q in rows_wanted:
        report = desk["study"][q]
        words_scores = [entry[2] for entry in report["notes"]]
        ordered = sorted(words_scores, reverse=True) + [0.0, 0.0]
        for note, place, score, covers, against, put in report["notes"]:
            at = desk["index"][note]
            others_declared = next_declared[q] if best_declared[q] == at else first_declared[q]
            others_text = next_text[q] if best_text[q] == at else first_text[q]
            others_words = ordered[1] if score == ordered[0] else ordered[0]
            yes_here = yes_lists.get(at)
            no_here = no_lists.get(at)
            yes_value = cosine_to_taught[q, yes_here].max() if yes_here is not None and len(yes_here) else 0.2
            no_value = cosine_to_taught[q, no_here].max() if no_here is not None and len(no_here) else 0.2
            yes_value = max(float(yes_value), 0.2)
            no_value = max(float(no_value), 0.2)
            evidence, evidence_weight = 0.0, 0.0
            if at in label_arrays:
                rows_l, values_l = label_arrays[at]
                weights = np.exp((cosine_to_taught[q, rows_l] - 1.0) / kernel)
                total = float(weights.sum())
                evidence = float((weights * (values_l - 0.4)).sum() / (total + 1e-3))
                evidence_weight = float(np.log1p(1000 * total))
            table.append(
                [
                    near[q, at],
                    near[q, at] - others_declared,
                    top3[q, at],
                    text[q, at],
                    text[q, at] - others_text,
                    yes_value,
                    no_value,
                    yes_value - no_value,
                    evidence,
                    evidence_weight,
                    score,
                    covers,
                    score - others_words,
                    float(place == 0),
                    *[float(flag) for flag in against],
                    float(report["why"] and put),
                    float(put),
                    float(report["told_of"] > 0),
                    np.log1p(report["words"]),
                ]
            )
            keys.append((q, note))
    return np.array(table, dtype=np.float32), keys


def fit(table, labels, strength=1.0, weights=None):
    known = np.isfinite(labels)
    x = table[known].astype(np.float64)
    y = labels[known]
    mean, spread = x.mean(0), x.std(0) + 1e-6
    z = (x - mean) / spread
    w = np.ones(len(y)) if weights is None else weights[known]

    def loss(parameters):
        logits = z @ parameters[:-1] + parameters[-1]
        p = expit(logits)
        value = -(w * (y * np.log(p + 1e-12) + (1 - y) * np.log(1 - p + 1e-12))).sum()
        value += 0.5 * strength * (parameters[:-1] ** 2).sum()
        slope = w * (p - y)
        return value, np.append(z.T @ slope + strength * parameters[:-1], slope.sum())

    found = minimize(loss, np.zeros(z.shape[1] + 1), jac=True, method="L-BFGS-B", options={"maxiter": 500})
    return {"mean": mean, "spread": spread, "w": found.x[:-1], "b": found.x[-1]}


def predict(model, table):
    return expit((table - model["mean"]) / model["spread"] @ model["w"] + model["b"])


def labels_for(desk, keys):
    return np.array([desk["soft"].get(key, np.nan) for key in keys], dtype=np.float64)


def auc_of(scores, labels, bar=0.5):
    known = np.isfinite(labels)
    s, y = scores[known], labels[known] >= bar
    order = np.argsort(s)
    ranks = np.empty(len(s))
    ranks[order] = np.arange(1, len(s) + 1)
    positives = y.sum()
    return (ranks[y].sum() - positives * (positives + 1) / 2) / (positives * (len(y) - positives))


def top_of_each(keys, scores):
    best = {}
    for (q, note), score in zip(keys, scores):
        if q not in best or score > best[q][1]:
            best[q] = (note, float(score))
    return best


def curve(desk, keys, scores, total, marks=(0.15, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.6, 0.8, 1.0)):
    """For each answered share: how large a part of the answers helps, and the probability it takes."""
    best = top_of_each(keys, scores)
    ordered = sorted(
        ((score, desk["soft"].get((q, note))) for q, (note, score) in best.items()),
        key=lambda pair: -pair[0],
    )
    found = {}
    helped = 0.0
    counted = 0
    waiting = sorted(marks)
    for place, (score, value) in enumerate(ordered, 1):
        if value is not None:
            helped += value
            counted += 1
        while waiting and place / total >= waiting[0]:
            found[waiting.pop(0)] = (round(helped / max(counted, 1), 4), round(score, 3))
    for mark in waiting:
        found[mark] = (round(helped / max(counted, 1), 4), None)
    return found


def crossed(desk, strength=1.0, kernel=0.06, columns=None, taught=None):
    """Fits on one half of the held-out questions and measures on the other, and the other way round.

    For a sentence model that was trained on the pool this is the honest measure: the pool is not used for
    the fit, only as the taught questions."""
    pool = np.flatnonzero(~desk["held"])
    part4 = np.array([row for row, part in enumerate(desk["part_of"]) if part == (19, "pass4")])
    part5 = np.array([row for row, part in enumerate(desk["part_of"]) if part == (19, "pass5")])
    result = {}
    all_keys, all_scores = [], []
    for name, fit_rows, test_rows in (("4 to 5", part4, part5), ("5 to 4", part5, part4)):
        table_fit, keys_fit = table_of(desk, fit_rows, pool, kernel, taught)
        table_test, keys_test = table_of(desk, test_rows, pool, kernel, taught)
        if columns is not None:
            table_fit = table_fit[:, columns]
            table_test = table_test[:, columns]
        model = fit(table_fit, labels_for(desk, keys_fit), strength)
        scores = predict(model, table_test)
        result[name] = auc_of(scores, labels_for(desk, keys_test))
        all_keys += keys_test
        all_scores += list(scores)
    result["both"] = auc_of(np.array(all_scores), labels_for(desk, all_keys))
    result["curve"] = curve(desk, all_keys, all_scores, len(part4) + len(part5))
    return result


def standard(desk, strength=1.0, kernel=0.06, taught=None):
    """Fits on the pool (each question left out of its own neighbours) and measures on the held-out ones."""
    pool = np.flatnonzero(~desk["held"])
    held = np.flatnonzero(desk["held"])
    table_pool, keys_pool = table_of(desk, pool, pool, kernel, taught)
    table_held, keys_held = table_of(desk, held, pool, kernel, taught)
    model = fit(table_pool, labels_for(desk, keys_pool), strength)
    scores = predict(model, table_held)
    return {
        "model": model,
        "auc": auc_of(scores, labels_for(desk, keys_held)),
        "curve": curve(desk, keys_held, scores, len(held)),
        "keys": keys_held,
        "scores": scores,
        "table": table_held,
        "pool_table": table_pool,
        "pool_keys": keys_pool,
    }
