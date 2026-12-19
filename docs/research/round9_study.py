"""Round 9 field study. Python 3.11+, standard library only.

Recomputes, from saved evidence, the numbers in 19-lia-field-evaluation.md:
topic decisions of the Rust router and of four trained alternatives on the 104 field
titles, the graded answers of the baseline and the frozen candidate, exact binomial
intervals and exact paired tests. It does not call Lia, a board or the internet.

    python -B docs/research/round9_study.py EVIDENCE_DIR [--evaluation DIR]

EVIDENCE_DIR holds routes-candidate.json, routes-baseline.json and field-routes.json.
The field labels and grades are read from crates/liyab-core/evaluation by default.
"""
from __future__ import annotations

import argparse
from collections import Counter
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import lia_study as study  # noqa: E402

MODELS = ('teacher', 'hard', 'smooth', 'distilled')
UNSAFE = ('off-target', 'misleading')


def fit_alternatives(export):
    """The four trained comparison models of lia_study, fitted on training rows only."""
    train = [(tuple(r['features']), r['expected']) for r in export['rows']
             if r['group'] == 'train' and r['task'] == 'intent']
    labels = sorted({y for _, y in train})
    targets, _ = study.cross_fit(train, labels, study.CONFIG['folds'])
    models = {'teacher': study.teacher(train, labels)}
    for mode in ('hard', 'smooth', 'distilled'):
        models[mode], _ = study.student(train, labels, targets, mode)
    return {name: (lambda x, m=model: study.top(labels, m(tuple(x)))) for name, model in models.items()}


def clopper_pearson(k, n, level=0.95):
    """Exact two-sided binomial interval (Clopper and Pearson, 1934)."""
    if n == 0:
        return (0.0, 1.0)
    alpha = 1 - level

    def cdf(x, p):
        return sum(math.comb(n, i) * p ** i * (1 - p) ** (n - i) for i in range(x + 1))

    lower = 0.0 if k == 0 else _root(lambda p: (1 - cdf(k - 1, p)) - alpha / 2)
    upper = 1.0 if k == n else _root(lambda p: cdf(k, p) - alpha / 2)
    return (lower, upper)


def _root(f):
    """f is monotone on (0, 1); find its zero by bisection."""
    lo, hi = 1e-12, 1 - 1e-12
    increasing = f(hi) > f(lo)
    for _ in range(200):
        mid = (lo + hi) / 2
        if (f(mid) > 0) == increasing:
            hi = mid
        else:
            lo = mid
    return (lo + hi) / 2


def exact_mcnemar(better, worse):
    """Two-sided exact sign test on the discordant pairs."""
    n = better + worse
    if n == 0:
        return 1.0
    tail = sum(math.comb(n, i) for i in range(min(better, worse) + 1)) / 2 ** n
    return min(1.0, 2 * tail)


def read_tsv(path):
    return [line.split('\t') for line in path.read_text(encoding='utf-8').splitlines()
            if line and not line.startswith('#')]


def analyse(evidence: Path, evaluation: Path) -> dict:
    candidate = json.loads((evidence / 'routes-candidate.json').read_text(encoding='utf-8'))
    baseline = json.loads((evidence / 'routes-baseline.json').read_text(encoding='utf-8'))
    field = json.loads((evidence / 'field-routes.json').read_text(encoding='utf-8'))
    labels = {(r[1], r[2]): r for r in read_tsv(evaluation / 'round9-field.tsv')}
    grades = {(r[1], r[2]): r for r in read_tsv(evaluation / 'round9-field-grades.tsv')}
    if len(labels) != 104 or len(grades) != 104 or len(field) != 104:
        raise ValueError('incomplete field evidence')
    trained = {'candidate': fit_alternatives(candidate), 'baseline': fit_alternatives(baseline)}
    routing = {half: Counter() for half in ('dev', 'final')}
    for row in field:
        key = (row['site'], str(row['id']))
        half, _, _, accept, title = labels[key][:5]
        if row['half'] != half or row['title'] != title or row['accept'] != accept.split(','):
            raise ValueError('field evidence does not match the sealed labels')
        ok = row['accept']
        routing[half]['total'] += 1
        routing[half]['rust'] += row['candidate']['prediction'] in ok
        routing[half]['rust-baseline'] += row['baseline']['prediction'] in ok
        for name in MODELS:
            routing[half][name] += trained['candidate'][name](row['candidate']['features']) in ok
            routing[half][name + '-baseline'] += trained['baseline'][name](row['baseline']['features']) in ok
        primary_in_scope = ok[0] != 'other'
        routing[half]['in_scope'] += primary_in_scope
        routing[half]['rust_in_scope'] += primary_in_scope and row['candidate']['prediction'] in ok
    tables = {}
    for half in ('dev', 'final'):
        rows = [g for g in grades.values() if g[0] == half]
        base = Counter(g[4] for g in rows)
        cand = Counter(g[5] for g in rows)
        better = sum(g[4] in UNSAFE and g[5] not in UNSAFE for g in rows)
        worse = sum(g[4] not in UNSAFE and g[5] in UNSAFE for g in rows)
        lost_help = sum(g[4] == 'helpful' and g[5] != 'helpful' for g in rows)
        gained_help = sum(g[4] != 'helpful' and g[5] == 'helpful' for g in rows)
        n = len(rows)
        tables[half] = dict(
            n=n, baseline=dict(base), candidate=dict(cand),
            unsafe_to_safe=better, safe_to_unsafe=worse, mcnemar_p=exact_mcnemar(better, worse),
            helpful_gained=gained_help, helpful_lost=lost_help,
            candidate_misleading_ci=clopper_pearson(cand['misleading'], n),
            candidate_unsafe_ci=clopper_pearson(cand['off-target'] + cand['misleading'], n),
            baseline_unsafe_ci=clopper_pearson(base['off-target'] + base['misleading'], n),
        )
    return dict(routing={k: dict(v) for k, v in routing.items()}, grades=tables)


def self_test():
    assert exact_mcnemar(0, 0) == 1.0
    assert abs(exact_mcnemar(8, 0) - 2 / 256) < 1e-12
    low, high = clopper_pearson(0, 65)
    assert low == 0.0 and abs(high - (1 - 0.025 ** (1 / 65))) < 1e-6
    low, high = clopper_pearson(3, 65)
    assert 0.009 < low < 0.011 and 0.12 < high < 0.13, (low, high)
    print('self-test passed')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('evidence', type=Path, nargs='?')
    parser.add_argument('--evaluation', type=Path, default=ROOT / 'crates/liyab-core/evaluation')
    parser.add_argument('--self-test', action='store_true')
    args = parser.parse_args()
    if args.self_test or args.evidence is None:
        self_test()
        return
    print(json.dumps(analyse(args.evidence, args.evaluation), indent=1))


if __name__ == '__main__':
    main()
