"""Round 15 check, before any training: does a teacher question copy a field title the developer has seen?

Every question in teacher/*.json (or the folder named) is compared with the 782 field titles of Rounds 9 to 14 (contamination-input.json
of Round 14): cosine of all-MiniLM-L6-v2 at least 0.85, or most of its words shared. Writes teacher-check.json.
Run with a Python that has onnxruntime, tokenizers and numpy.
"""
from __future__ import annotations

import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
ROUND14 = HERE.parent / 'round14'
sys.path.insert(0, str(ROUND14))
import embedding_experiment as emb  # noqa: E402

SMALL = set("a an the is are was were do does did how what why which when where can could should would will i my me "
            "to of in on for and or with from by it its this that be use using vs".split())


def words(text: str) -> set[str]:
    return {w for w in re.findall(r"[a-z0-9]+", text.lower()) if w not in SMALL}


def main() -> None:
    titles = json.loads((ROUND14 / 'contamination-input.json').read_text(encoding='utf-8'))['titles']
    questions = []
    folder = sys.argv[1] if len(sys.argv) > 1 else 'teacher'
    for path in sorted((HERE / folder).glob('*.json')):
        for note, sides in json.loads(path.read_text(encoding='utf-8')).items():
            for side, items in sides.items():
                questions += [(path.name, note, side, q) for q in items]
    model = ROUND14 / 'models' / 'all-MiniLM-L6-v2'
    title_vectors = emb.embed(model, 'mean', [t for _, t in titles])
    question_vectors = emb.embed(model, 'mean', [q for *_, q in questions])
    sims = question_vectors @ title_vectors.T
    flagged = []
    for i, (file, note, side, question) in enumerate(questions):
        j = int(sims[i].argmax())
        mine = words(question)
        best_overlap, best_title = 0.0, ''
        for _, title in titles:
            other = words(title)
            overlap = len(mine & other) / max(1, len(mine | other))
            if overlap > best_overlap:
                best_overlap, best_title = overlap, title
        if sims[i, j] >= 0.85 or best_overlap >= 0.6:
            flagged.append(dict(file=file, note=note, side=side, question=question, cosine=round(float(sims[i, j]), 3),
                                title=titles[j][1], source=titles[j][0], jaccard=round(best_overlap, 2),
                                jaccard_title=best_title))
    flagged.sort(key=lambda row: -row['cosine'])
    (HERE / f'{folder}-check.json').write_text(json.dumps(flagged, indent=1, ensure_ascii=False), encoding='utf-8')
    print(len(flagged), 'flagged of', len(questions))


if __name__ == '__main__':
    main()
