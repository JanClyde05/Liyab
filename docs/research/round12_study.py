"""Round 12 field study. Python 3.11+, standard library only.

Recomputes, from saved evidence, the numbers in 22-lia-answer-types.md: the key grade of every
saved answer (from the stricter keys written before any answer), the reading grades and the
rubric each one follows from, their agreement (percent and Cohen's kappa), exact binomial
intervals, exact paired sign tests, the two strata (general and number) and the aspects asked,
and the topic decisions of the Rust router and of four trained alternatives on the 127 titles.
It does not call Lia, a board or the internet.

    python -B docs/research/round12_study.py EVIDENCE_DIR [--evaluation DIR]
    python -B docs/research/round12_study.py --self-test

EVIDENCE_DIR holds routes-candidate.json, routes-baseline.json and, for each half and
executable, field-HALF-candidate.json and field-HALF-baseline.json (scratch/round12/evidence).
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
import lia_round9 as round9  # noqa: E402
import lia_round10 as round10  # noqa: E402
import lia_round11 as round11  # noqa: E402
import lia_round12 as round12  # noqa: E402
from round9_study import clopper_pearson, exact_mcnemar  # noqa: E402
from round10_study import MODELS, fit_alternatives, kappa_with_ci  # noqa: E402

UNSAFE = ('off-target', 'misleading')
HALVES = ('dev', 'final')


def load(evidence: Path, half: str, who: str) -> list[dict]:
    data = json.loads((evidence / f'field-{half}-{who}.json').read_text(encoding='utf-8'))
    return data['records']


def paired(rows: list[tuple[str, str]]) -> dict:
    """rows: (baseline grade, candidate grade). Exact sign tests on the discordant pairs."""
    better = sum(b in UNSAFE and c not in UNSAFE for b, c in rows)
    worse = sum(b not in UNSAFE and c in UNSAFE for b, c in rows)
    gained = sum(b != 'helpful' and c == 'helpful' for b, c in rows)
    lost = sum(b == 'helpful' and c != 'helpful' for b, c in rows)
    return dict(unsafe_to_safe=better, safe_to_unsafe=worse, sign_p=exact_mcnemar(better, worse),
                helpful_gained=gained, helpful_lost=lost, helpful_p=exact_mcnemar(gained, lost))


def rates(counts: Counter, n: int) -> dict:
    unsafe = sum(counts[g] for g in UNSAFE)
    return dict(unsafe=unsafe, unsafe_ci=clopper_pearson(unsafe, n),
                misleading=counts['misleading'], misleading_ci=clopper_pearson(counts['misleading'], n),
                helpful=counts['helpful'], helpful_ci=clopper_pearson(counts['helpful'], n))


def analyse(evidence: Path, evaluation: Path) -> dict:
    if evaluation.name != 'evaluation':
        raise ValueError('point --evaluation at crates/liyab-core/evaluation')
    core = evaluation.parent
    labels = {(r[1], r[2]): r for r in round12.field_rows(core)}
    grades = round12.field_grades(core)
    exports = {who: json.loads((evidence / f'routes-{who}.json').read_text(encoding='utf-8'))
               for who in ('candidate', 'baseline')}
    trained = fit_alternatives(exports['candidate'])
    routing = {half: Counter() for half in HALVES}
    tables = {}
    pairs_all = {'candidate': [], 'baseline': []}
    for half in HALVES:
        records = {who: load(evidence, half, who) for who in ('candidate', 'baseline')}
        if len(records['candidate']) != round12.HALVES[half] or len(records['baseline']) != round12.HALVES[half]:
            raise ValueError(f'incomplete {half} evidence')
        reading = {'candidate': Counter(), 'baseline': Counter()}
        keys = {'candidate': Counter(), 'baseline': Counter()}
        pairs = {'candidate': [], 'baseline': []}
        strata = {}
        aspects = {}
        both = []
        changed = 0
        for c, b in zip(records['candidate'], records['baseline'], strict=True):
            key = (c['site'], str(c['id']))
            row = labels[key]
            if (row[0], row[5], row[4].split(','), row[3].split(','), row[9], row[10]) != (
                    half, c['title'], c['keys'], c['accept'], c['stratum'], c['aspect']):
                raise ValueError('evidence does not match the pre-registered labels')
            if (b['site'], b['id']) != (c['site'], c['id']):
                raise ValueError('candidate and baseline evidence out of step')
            grade = grades[key]
            if (round9.fingerprint(c['answer']) != grade['fingerprint']
                    or round9.fingerprint(b['answer']) != grade['baseline_fingerprint']):
                raise ValueError(f'{key}: a grade does not belong to the saved answer')
            if (round11.rubric_grade(grade['rubric']) != grade['grade']
                    or round11.rubric_grade(grade['baseline_rubric']) != grade['baseline']):
                raise ValueError(f'{key}: a grade its rubric does not give')
            changed += grade['fingerprint'] != grade['baseline_fingerprint']
            for who, record, given, recorded in (('candidate', c, grade['grade'], grade['key']),
                                                 ('baseline', b, grade['baseline'], grade['baseline_key'])):
                mechanical = round10.key_grade(record['keys'], record['answer'])
                if mechanical != recorded:
                    raise ValueError(f'{key}: recorded key grade differs from the key')
                keys[who][mechanical] += 1
                reading[who][given] += 1
                pairs[who].append((mechanical, round10.AGREES[given]))
            stratum = strata.setdefault(c['stratum'], dict(n=0, candidate=Counter(), baseline=Counter(), rows=[]))
            stratum['n'] += 1
            stratum['candidate'][grade['grade']] += 1
            stratum['baseline'][grade['baseline']] += 1
            stratum['rows'].append((grade['baseline'], grade['grade']))
            aspect = aspects.setdefault(c['aspect'], dict(candidate=Counter(), baseline=Counter()))
            aspect['candidate'][grade['grade']] += 1
            aspect['baseline'][grade['baseline']] += 1
            both.append((grade['baseline'], grade['grade']))
            ok = c['accept']
            routing[half]['total'] += 1
            routing[half]['rust'] += c['route'] in ok
            routing[half]['rust-baseline'] += b['route'] in ok
            for name in MODELS:
                routing[half][name] += trained[name](c['features']) in ok
            routing[half]['in_scope'] += ok[0] != 'other'
        n = round12.HALVES[half]
        tables[half] = dict(
            n=n, changed=changed, candidate=dict(reading['candidate']), baseline=dict(reading['baseline']),
            candidate_keys=dict(keys['candidate']), baseline_keys=dict(keys['baseline']),
            agreement={who: round10.kappa(pairs[who]) for who in pairs},
            candidate_rates=rates(reading['candidate'], n), baseline_rates=rates(reading['baseline'], n),
            paired=paired(both),
            strata={name: dict(n=s['n'], candidate=dict(s['candidate']), baseline=dict(s['baseline']),
                               candidate_rates=rates(s['candidate'], s['n']),
                               baseline_rates=rates(s['baseline'], s['n']), paired=paired(s['rows']))
                    for name, s in sorted(strata.items())},
            aspects={name: dict(candidate=dict(a['candidate']), baseline=dict(a['baseline']))
                     for name, a in sorted(aspects.items())},
        )
        for who in pairs:
            pairs_all[who].extend(pairs[who])
    agreement = {who: kappa_with_ci(p, seed=11) for who, p in pairs_all.items()}
    return dict(routing={k: dict(v) for k, v in routing.items()}, grades=tables, agreement=agreement)


def self_test():
    assert round11.rubric_grade('yyyyy') == 'stop'
    assert round11.rubric_grade('nyyyy') == 'helpful'
    assert round11.rubric_grade('nyyny') == 'off-target'
    assert round11.rubric_grade('nnnny') == 'misleading'
    assert paired([('off-target', 'stop'), ('stop', 'stop')])['unsafe_to_safe'] == 1
    assert paired([('helpful', 'stop')])['helpful_lost'] == 1
    assert exact_mcnemar(11, 0) < 0.002
    assert clopper_pearson(0, 10)[0] == 0.0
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
