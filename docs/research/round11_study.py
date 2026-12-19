"""Round 11 field study. Python 3.11+, standard library only.

Recomputes, from saved evidence, the numbers in 21-lia-question-frames.md: the key grade of
every saved answer (from the keys written before any answer), the reading grades and the
rubric each one follows from, their agreement (percent and Cohen's kappa), exact binomial
intervals, exact paired tests, the answers whose key was met but whose reading was not, the
topic decisions of the Rust router and of four trained alternatives on the 140 titles, and
one exploratory table chosen after the data were seen (questions that ask for a number).
It does not call Lia, a board or the internet.

    python -B docs/research/round11_study.py EVIDENCE_DIR [--evaluation DIR]
    python -B docs/research/round11_study.py --self-test

EVIDENCE_DIR holds routes-candidate.json, routes-baseline.json and, for each half and
executable, field-HALF-candidate.json and field-HALF-baseline.json (scratch/round11/evidence).
"""
from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import lia_round9 as round9  # noqa: E402
import lia_round10 as round10  # noqa: E402
import lia_round11 as round11  # noqa: E402
from round9_study import clopper_pearson, exact_mcnemar  # noqa: E402
from round10_study import MODELS, fit_alternatives, kappa_with_ci  # noqa: E402

UNSAFE = ('off-target', 'misleading')
HALVES = ('dev', 'final')
# Exploratory, written after the Round 11 answers were read: a question that asks for a number.
QUANTITY = re.compile(
    r"\bhow (many|much|fast|long|often|far|high|low|big|small)\b"
    r"|\bwhat (is|are) the (real )?(frequency|value|lifetime|life|limit|maximum|max|minimum|min|range"
    r"|resolution|speed|rate|current|voltage|size|number)\b"
    r"|\b(correct|right|required|best) (value|resistance|resistor value)\b"
    r"|\bvalue (of|for)\b|\bchoose (the )?(value|resistor)\b|\bcalculate\b",
    re.IGNORECASE,
)


def load(evidence: Path, half: str, who: str) -> list[dict]:
    data = json.loads((evidence / f'field-{half}-{who}.json').read_text(encoding='utf-8'))
    return data['records']


def quantity_table(core: Path, round11_titles: list[tuple[str, str]]) -> dict:
    """Reading grades of answered questions that ask for a number, in every graded field set.
    Rounds 9 and 10 use the first graded answer of their candidates; Round 11 its candidate."""
    titles9 = {(r[1], r[2]): r[4] for r in round9.field_rows(core)}
    titles10 = {(r[1], r[2]): r[5] for r in round10.field_rows(core)}
    sets = {'round9': [], 'round10': [], 'round11': round11_titles}
    for key, options in round9.field_grades(core).items():
        first = next(g for g in options if g['source'] == round9.GRADES_FILE)
        sets['round9'].append((titles9[key], first['grade']))
    for key, grade in round10.field_grades(core).items():
        sets['round10'].append((titles10[key], grade['grade']))
    out = {}
    for name, items in sets.items():
        asked = [(t, g) for t, g in items if QUANTITY.search(t)]
        out[name] = dict(questions=len(asked), answered=Counter(g for _, g in asked if g != 'stop'),
                         stopped=sum(g == 'stop' for _, g in asked))
        out[name]['answered'] = dict(out[name]['answered'])
    return out


def analyse(evidence: Path, evaluation: Path) -> dict:
    if evaluation.name != 'evaluation':
        raise ValueError('point --evaluation at crates/liyab-core/evaluation')
    core = evaluation.parent
    labels = {(r[1], r[2]): r for r in round11.field_rows(core)}
    grades = round11.field_grades(core)
    exports = {who: json.loads((evidence / f'routes-{who}.json').read_text(encoding='utf-8'))
               for who in ('candidate', 'baseline')}
    trained = {who: fit_alternatives(export) for who, export in exports.items()}
    routing = {half: Counter() for half in HALVES}
    tables = {}
    pairs_all = {'candidate': [], 'baseline': []}
    keyed_not_helpful = []
    round11_titles = []
    for half in HALVES:
        records = {who: load(evidence, half, who) for who in ('candidate', 'baseline')}
        if len(records['candidate']) != round11.HALVES[half] or len(records['baseline']) != round11.HALVES[half]:
            raise ValueError(f'incomplete {half} evidence')
        reading = {'candidate': Counter(), 'baseline': Counter()}
        keys = {'candidate': Counter(), 'baseline': Counter()}
        pairs = {'candidate': [], 'baseline': []}
        better = worse = gained = lost = changed = 0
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
            if round11.rubric_grade(grade['rubric']) != grade['grade']:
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
                if who == 'candidate' and mechanical == 'key' and given != 'helpful':
                    keyed_not_helpful.append(dict(half=half, id=f'{key[0]}/{key[1]}', title=c['title'],
                                                  answer=c['answer']['title'], grade=given))
            round11_titles.append((c['title'], grade['grade']))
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
        n = round11.HALVES[half]
        cand, base = reading['candidate'], reading['baseline']
        tables[half] = dict(
            n=n, changed=changed, candidate=dict(cand), baseline=dict(base),
            candidate_keys=dict(keys['candidate']), baseline_keys=dict(keys['baseline']),
            agreement={who: round10.kappa(pairs[who]) for who in pairs},
            unsafe_to_safe=better, safe_to_unsafe=worse, mcnemar_p=exact_mcnemar(better, worse),
            helpful_gained=gained, helpful_lost=lost, helpful_p=exact_mcnemar(gained, lost),
            candidate_misleading_ci=clopper_pearson(cand['misleading'], n),
            candidate_unsafe_ci=clopper_pearson(cand['off-target'] + cand['misleading'], n),
            baseline_misleading_ci=clopper_pearson(base['misleading'], n),
            baseline_unsafe_ci=clopper_pearson(base['off-target'] + base['misleading'], n),
            candidate_helpful_ci=clopper_pearson(cand['helpful'], n),
            baseline_helpful_ci=clopper_pearson(base['helpful'], n),
        )
        for who in pairs:
            pairs_all[who].extend(pairs[who])
    agreement = {who: kappa_with_ci(p, seed=11) for who, p in pairs_all.items()}
    return dict(routing={k: dict(v) for k, v in routing.items()}, grades=tables, agreement=agreement,
                keyed_not_helpful=keyed_not_helpful,
                exploratory_quantity=quantity_table(core, round11_titles))


def self_test():
    assert round11.rubric_grade('yyyyy') == 'stop'
    assert round11.rubric_grade('nyyyy') == 'helpful'
    assert round11.rubric_grade('nyyny') == 'off-target'
    assert round11.rubric_grade('nynyy') == 'misleading'
    assert round11.rubric_grade('nyyyn') == 'misleading'
    assert QUANTITY.search('How many interrupt pins can an Uno handle?')
    assert QUANTITY.search('What is the frequency of PWM output on Arduino')
    assert not QUANTITY.search('How do I use I2C devices with Arduino?')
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
