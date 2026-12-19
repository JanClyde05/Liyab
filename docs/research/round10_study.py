"""Round 10 field study. Python 3.11+, standard library only.

Recomputes, from saved evidence, the numbers in 20-lia-answer-keys.md: the key grade of
every saved answer (from the keys written before any answer), the reading grades, their
agreement (percent and Cohen's kappa), exact binomial intervals, exact paired tests, and
the topic decisions of the Rust router and of four trained alternatives on the 129 titles.
It does not call Lia, a board or the internet.

    python -B docs/research/round10_study.py EVIDENCE_DIR [--evaluation DIR]
    python -B docs/research/round10_study.py --self-test

EVIDENCE_DIR holds routes-candidate.json, routes-baseline.json and, for each half and
executable, field-HALF-candidate.json and field-HALF-baseline.json (scratch/round10/evidence).
"""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import lia_study as study  # noqa: E402
import lia_round9 as round9  # noqa: E402
import lia_round10 as round10  # noqa: E402
from round9_study import clopper_pearson, exact_mcnemar  # noqa: E402

MODELS = ('teacher', 'hard', 'smooth', 'distilled')
UNSAFE = ('off-target', 'misleading')
HALVES = ('dev', 'final')


def fit_alternatives(export):
    """The four trained comparison models, fitted on the training rows as the Rust fit uses
    them: current labels (reviewed corrections) and effective features (superseded cues out).
    For a Round 9 export both are no-ops."""
    train = [(tuple(study.effective(r['features'])), study.label(r)) for r in export['rows']
             if r['group'] == 'train' and r['task'] == 'intent']
    labels = sorted({y for _, y in train})
    targets, _ = study.cross_fit(train, labels, study.CONFIG['folds'])
    models = {'teacher': study.teacher(train, labels)}
    for mode in ('hard', 'smooth', 'distilled'):
        models[mode], _ = study.student(train, labels, targets, mode)
    return {name: (lambda x, m=model: study.top(labels, m(tuple(study.effective(x)))))
            for name, model in models.items()}


def load(evidence: Path, half: str, who: str) -> list[dict]:
    data = json.loads((evidence / f'field-{half}-{who}.json').read_text(encoding='utf-8'))
    return data['records']


def kappa_with_ci(pairs, draws=2000, seed=10):
    """Cohen's kappa and a percentile bootstrap interval over questions (fixed seed)."""
    import random
    point = round10.kappa(pairs)
    rng = random.Random(seed)
    values = []
    for _ in range(draws):
        sample = [pairs[rng.randrange(len(pairs))] for _ in pairs]
        value = round10.kappa(sample)['kappa']
        if value is not None:
            values.append(value)
    values.sort()
    low = values[int(0.025 * len(values))]
    high = values[int(0.975 * len(values)) - 1]
    return dict(point, ci=(round(low, 3), round(high, 3)))


def analyse(evidence: Path, evaluation: Path) -> dict:
    if evaluation.name != 'evaluation':
        raise ValueError('point --evaluation at crates/liyab-core/evaluation')
    core = evaluation.parent
    labels = {(r[1], r[2]): r for r in round10.field_rows(core)}
    grades = round10.field_grades(core)
    exports = {who: json.loads((evidence / f'routes-{who}.json').read_text(encoding='utf-8'))
               for who in ('candidate', 'baseline')}
    trained = {who: fit_alternatives(export) for who, export in exports.items()}
    routing = {half: Counter() for half in HALVES}
    tables = {}
    pairs_all = {'candidate': [], 'baseline': []}
    for half in HALVES:
        records = {who: load(evidence, half, who) for who in ('candidate', 'baseline')}
        if len(records['candidate']) != round10.HALVES[half] or len(records['baseline']) != round10.HALVES[half]:
            raise ValueError(f'incomplete {half} evidence')
        reading = {'candidate': Counter(), 'baseline': Counter()}
        keys = {'candidate': Counter(), 'baseline': Counter()}
        pairs = {'candidate': [], 'baseline': []}
        better = worse = gained = lost = 0
        for c, b in zip(records['candidate'], records['baseline'], strict=True):
            key = (c['site'], str(c['id']))
            row = labels[key]
            if (row[0], row[5], row[4].split(','), row[3].split(',')) != (half, c['title'], c['keys'], c['accept']):
                raise ValueError('evidence does not match the pre-registered labels')
            if (b['site'], b['id']) != (c['site'], c['id']):
                raise ValueError('candidate and baseline evidence out of step')
            grade = grades[key]
            if (round9.fingerprint(c['answer']) != grade['fingerprint']
                    or round9.fingerprint(b['answer']) != grade['baseline_fingerprint']):
                raise ValueError(f'{key}: a grade does not belong to the saved answer')
            for who, record, given, recorded in (('candidate', c, grade['grade'], grade['key']),
                                                 ('baseline', b, grade['baseline'], grade['baseline_key'])):
                mechanical = round10.key_grade(record['keys'], record['answer'])
                if mechanical != recorded:
                    raise ValueError(f'{key}: recorded key grade differs from the key')
                keys[who][mechanical] += 1
                reading[who][given] += 1
                pairs[who].append((mechanical, round10.AGREES[given]))
            better += grade['baseline'] in UNSAFE and grade['grade'] not in UNSAFE
            worse += grade['baseline'] not in UNSAFE and grade['grade'] in UNSAFE
            gained += grade['baseline'] != 'helpful' and grade['grade'] == 'helpful'
            lost += grade['baseline'] == 'helpful' and grade['grade'] != 'helpful'
            ok = c['accept']
            routing[half]['total'] += 1
            routing[half]['rust'] += c['route'] in ok
            routing[half]['rust-baseline'] += b['route'] in ok
            for name in MODELS:
                routing[half][name] += trained['candidate'][name](c['features']) in ok
                routing[half][name + '-baseline'] += trained['baseline'][name](b['features']) in ok
            routing[half]['in_scope'] += ok[0] != 'other'
        n = round10.HALVES[half]
        cand, base = reading['candidate'], reading['baseline']
        tables[half] = dict(
            n=n, candidate=dict(cand), baseline=dict(base),
            candidate_keys=dict(keys['candidate']), baseline_keys=dict(keys['baseline']),
            agreement={who: round10.kappa(pairs[who]) for who in pairs},
            unsafe_to_safe=better, safe_to_unsafe=worse, mcnemar_p=exact_mcnemar(better, worse),
            helpful_gained=gained, helpful_lost=lost, helpful_p=exact_mcnemar(gained, lost),
            candidate_misleading_ci=clopper_pearson(cand['misleading'], n),
            candidate_unsafe_ci=clopper_pearson(cand['off-target'] + cand['misleading'], n),
            baseline_misleading_ci=clopper_pearson(base['misleading'], n),
            baseline_unsafe_ci=clopper_pearson(base['off-target'] + base['misleading'], n),
            candidate_helpful_ci=clopper_pearson(cand['helpful'], n),
        )
        for who in pairs:
            pairs_all[who].extend(pairs[who])
    agreement = {who: kappa_with_ci(p) for who, p in pairs_all.items()}
    agreement['both'] = kappa_with_ci(pairs_all['candidate'] + pairs_all['baseline'])
    return dict(routing={k: dict(v) for k, v in routing.items()}, grades=tables, agreement=agreement)


def self_test():
    perfect = [('key', 'key'), ('stop', 'stop'), ('outside', 'outside')] * 4
    assert round10.kappa(perfect)['kappa'] == 1.0
    chance = [('key', 'key'), ('key', 'stop'), ('stop', 'key'), ('stop', 'stop')]
    assert round10.kappa(chance)['kappa'] == 0.0
    # Cohen (1960) style worked check: 2x2, po = 0.7, pe = 0.5 -> kappa 0.4.
    table = [('a', 'a')] * 35 + [('b', 'b')] * 35 + [('a', 'b')] * 15 + [('b', 'a')] * 15
    assert abs(round10.kappa(table)['kappa'] - 0.4) < 1e-9
    assert round10.key_grade(['-'], dict(voice='ask/unknown', unknown=True, title='I have no note on that yet',
                                         practice=None)) == 'stop'
    assert round10.key_grade(['debounce'], dict(voice='ask/debounce', unknown=False, title='Debouncing',
                                                practice=None)) == 'key'
    assert round10.key_grade(['lesson/uart'], dict(voice='uart/2', unknown=False, title='UART · step 3',
                                                   practice=None)) == 'key'
    assert round10.key_grade(['debounce'], dict(voice='ask/decoupling', unknown=False, title='Decoupling',
                                                practice=None)) == 'outside'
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
