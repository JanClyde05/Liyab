"""Round 15: how well do the checker's scores tell a note that answers from one that does not?

Reads scores/<name>.json files (each pair: question, note, label, router, source, score) and reports, for each:
the AUC over all candidate pairs and over the router's own notes, and the rules
  router:  the router's note answers when its score is at least the bar;
  best:    the best-scoring candidate answers when its score is at least the bar;
with how many of the 678 development questions get an answer, and how many of those answers help (by key or
earlier grade), overall and on the new Round 14 questions.

    python evaluate.py zero fold0+fold1+fold2+fold3+fold4
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

import numpy as np

HERE = Path(__file__).resolve().parent


def auc(scores, labels) -> float:
    scores = np.asarray(scores, dtype=float)
    labels = np.asarray(labels, dtype=bool)
    pos, neg = scores[labels], scores[~labels]
    if len(pos) == 0 or len(neg) == 0:
        return float('nan')
    order = np.argsort(np.concatenate([pos, neg]), kind='mergesort')
    ranks = np.empty(len(order))
    ranks[order] = np.arange(1, len(order) + 1)
    return float((ranks[:len(pos)].sum() - len(pos) * (len(pos) + 1) / 2) / (len(pos) * len(neg)))


def load(name: str) -> list[dict]:
    rows = []
    for part in name.split('+'):
        rows += json.loads((HERE / 'scores' / f'{part}.json').read_text(encoding='utf-8'))
    return rows


def report(name: str) -> dict:
    rows = load(name)
    by_question = {}
    for row in rows:
        by_question.setdefault(row['question'], []).append(row)
    result = dict(name=name, pairs=len(rows), questions=len(by_question),
                  auc_all=auc([r['score'] for r in rows], [r['label'] for r in rows]),
                  auc_router=auc([r['score'] for r in rows if r['router']], [r['label'] for r in rows if r['router']]))
    scores = np.array([r['score'] for r in rows])
    bars = sorted(set(np.quantile(scores, np.linspace(0.5, 0.995, 40)).round(3)))
    table = []
    for bar in bars:
        line = dict(bar=float(bar))
        for rule in ('router', 'best'):
            for scope in ('all', 'round14'):
                answered = helped = 0
                for question, pairs in by_question.items():
                    if scope == 'round14' and not pairs[0]['source'].startswith('round14'):
                        continue
                    pool = [p for p in pairs if p['router']] if rule == 'router' else pairs
                    if not pool:
                        continue
                    top = max(pool, key=lambda p: p['score'])
                    if top['score'] >= bar:
                        answered += 1
                        helped += top['label'] == 1
                line[f'{rule}-{scope}'] = (answered, helped)
        table.append(line)
    result['table'] = table
    return result


def main() -> None:
    reports = [report(name) for name in sys.argv[1:]]
    for result in reports:
        print(f"{result['name']}: {result['pairs']} pairs on {result['questions']} questions; "
              f"AUC all {result['auc_all']:.3f}, router's notes {result['auc_router']:.3f}")
        print('   bar     router all     router r14    best all       best r14')
        for line in result['table'][::3]:
            cells = []
            for key in ('router-all', 'router-round14', 'best-all', 'best-round14'):
                answered, helped = line[key]
                share = f'{100 * helped / answered:.0f}%' if answered else '-'
                cells.append(f'{helped:3d}/{answered:<3d} {share:>4s}')
            print(f"  {line['bar']:7.3f}  " + '   '.join(cells))
    (HERE / 'evaluation.json').write_text(json.dumps(reports, indent=1), encoding='utf-8')


if __name__ == '__main__':
    main()
