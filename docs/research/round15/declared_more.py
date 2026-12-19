"""Round 15, development only: would more declared questions let more questions be recognised?

Round 14 found that a question is recognised safely when it comes very near (0.85 and more) to a question that a
note declares it answers, and that few questions do. The teacher's "yes" questions of Round 15 (teacher/*.json,
teacher2/*.json: questions each note answers, written from the note and checked against the field titles) are
such questions. This asks: with them declared too, how many development questions come near a note, and how many
of those does the note answer? Reported for the questions of Rounds 10 to 13 and for those of Round 14, which
were taken as the sealed ones were.

    venv/Scripts/python.exe declared_more.py
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ROUND14 = HERE.parent / 'round14'
sys.path.insert(0, str(ROUND14))
import embedding_experiment as emb  # noqa: E402

import score_replies  # noqa: E402
import train_checker as tc  # noqa: E402

CHECK = ROOT / 'scratch' / 'verification-target' / 'release' / 'liyab-check.exe'
MODEL = ROUND14 / 'models' / 'all-MiniLM-L6-v2'


def main() -> None:
    known = tc.notes()
    environment = dict(os.environ, LIYAB_HOME=str(ROOT / 'scratch' / 'home'))
    printed = subprocess.run([str(CHECK), 'declared', '--texts'], capture_output=True, check=True, env=environment)
    declared = [(owner, text) for owner, text in json.loads(printed.stdout.decode('utf-8')) if owner in known]
    teacher = []
    for folder in ('teacher', 'teacher2'):
        for path in sorted((HERE / folder).glob('*.json')):
            for note, sides in json.loads(path.read_text(encoding='utf-8')).items():
                teacher += [(note, question) for question in sides['yes']]
    replies = score_replies.replies(known)
    judged = {}
    for row in json.loads((ROUND14 / 'judge-data.json').read_text(encoding='utf-8'))['rows']:
        judged.setdefault(row['question'].strip(), {})[row.get('voice') or ''] = bool(row['helpful'])
    print(f'{len(declared)} declared questions of notes now; {len(teacher)} teacher questions; {len(replies)} development questions',
          flush=True)
    vectors = emb.embed(MODEL, 'mean', [text for _, text in declared] + [text for _, text in teacher]
                        + [reply['question'] for reply in replies])
    of_declared = vectors[:len(declared)]
    of_teacher = vectors[len(declared):len(declared) + len(teacher)]
    of_questions = vectors[len(declared) + len(teacher):]
    np.save(HERE / 'scores' / 'declared-more-questions.npy', of_questions)

    def nearest(owners: list[str], matrix: np.ndarray) -> list[tuple[str, float]]:
        cosines = of_questions @ matrix.T
        found = []
        for row in cosines:
            best = {}
            for owner, value in zip(owners, row):
                if value > best.get(owner, -1.0):
                    best[owner] = float(value)
            note = max(best, key=best.get)
            found.append((note, best[note]))
        return found

    sets = {
        'as declared now': nearest([owner for owner, _ in declared], of_declared),
        'with the teacher questions too': nearest([owner for owner, _ in declared] + [note for note, _ in teacher],
                                                    np.vstack([of_declared, of_teacher])),
    }
    out = {}
    for name, found in sets.items():
        print(f'\n{name}: the nearest note answers the question (by key, or graded helpful before)')
        print('   nearness at least     Rounds 10 to 13 (524)      Round 14, as the sealed were taken (154)')
        table = []
        for bar in (0.95, 0.9, 0.85, 0.8, 0.75, 0.7, 0.65, 0.6):
            cells = []
            for group in (False, True):
                given = right = 0
                for reply, (note, value) in zip(replies, found):
                    if reply['source'].startswith('round14') != group or value < bar:
                        continue
                    given += 1
                    graded = judged.get(reply['raw_question'].strip(), {}).get(f'ask/{note}')
                    right += note in reply['keys'] or bool(graded)
                cells.append((given, right))
            table.append(dict(bar=bar, earlier=cells[0], round14=cells[1]))
            print(f"        {bar:4.2f}              {cells[0][1]:3d} right of {cells[0][0]:3d} "
                  f"({100 * cells[0][1] / max(1, cells[0][0]):3.0f}%)            {cells[1][1]:3d} right of {cells[1][0]:3d} "
                  f"({100 * cells[1][1] / max(1, cells[1][0]):3.0f}%)")
        out[name] = table
    moved = sum(a[0] != b[0] for a, b in zip(*sets.values()))
    nearer = sum(b[1] > a[1] + 1e-6 for a, b in zip(*sets.values()))
    print(f'\nwith the teacher questions the nearest note changes for {moved} questions and {nearer} come nearer to a note')
    (HERE / 'declared-more.json').write_text(json.dumps(out, indent=1), encoding='utf-8')
    rows = [dict(question=reply['question'], source=reply['source'], keys=reply['keys'],
                 now=sets['as declared now'][index], more=sets['with the teacher questions too'][index])
            for index, reply in enumerate(replies)]
    (HERE / 'scores' / 'declared-more.json').write_text(json.dumps(rows, indent=0, ensure_ascii=False), encoding='utf-8')


if __name__ == '__main__':
    main()
