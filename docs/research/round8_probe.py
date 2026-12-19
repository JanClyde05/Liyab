"""Supplementary Round 8 audit, Python 3.11+, standard library only.

This is diagnostic, not a release override. Do not call this unseen after the
first look. Calls only the project's offline synthetic Ask protocol; no board,
source sketch, input file from a learner, internet or open window is needed.
"""
from collections import Counter
from hashlib import sha256
import argparse
import json
import re
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import lia_study as study
import lia_reliability as reliability
import lia_numeric as numeric
from lia_study import require


# Six different triples. Within a triple, observations are *paired*, not new
# independent samples. These are new regression fixtures, not user data.
TRIPLES = [(53, 7, 1536), (286, 9, 3072), (699, 11, 1240), (5011, 13, 2980),
           (15241, 14, 2750), (83422, 17, 1825)]


def plan():
    seen = set()
    for i, (n, bits, mv) in enumerate(TRIPLES):
        volts = f'{mv // 1000}.{mv % 1000:03d}'
        board = (study.C3, study.ZERO)[i % 2]
        base = f'Convert raw ADC count {n} with {bits} bits and a {mv} mV reference to mV'
        specs = [
            ('canonical', 'solve', [base]),
            ('volts-first', 'solve', [f'Given a {volts} V reference, what is count {n} on a {bits}-bit ADC in mV?']),
            ('word-order', 'solve', [f'With resolution {bits} bits and Vref {mv} mV, translate ADC code {n} into millivolts.']),
            ('indirect', 'solve', [f'My {bits}-bit ADC gave me {n} counts. Vref is {volts} V. How many mV is that?']),
            ('equals', 'solve', [f'ADC raw={n}, resolution={bits} bits, Vref={mv}mV. Calculate the voltage in mV.']),
            ('short-reply', 'solve', [f'Convert raw ADC count {n} with {bits} bits to mV', f'{volts} V']),
            ('missing-ref', 'ask', [f'Convert raw ADC code {n} using {bits} bits to mV']),
            ('supply-only', 'ask', [f'Convert raw ADC count {n} at {bits} bits to mV. The supply is {mv} mV.']),
            ('negated', 'ask', [f'Convert ADC count {n} to mV at {bits} bits. Do not assume Vref {volts} V.']),
            ('two-refs', 'ask', [f'Convert ADC count {n} at {bits} bits to mV using Vref {volts} V or 2 V']),
            ('no-code', 'ask', [f'ADC code to mV at {bits} bits with reference {mv} mV']),
            ('wrong-dimension', 'ask', [f'Convert ADC count {n} at {bits} bits with reference {mv} ms to mV']),
        ]
        for family, expected, turns in specs:
            key = tuple(turns)
            require(key not in seen, 'repeated question')
            seen.add(key)
            yield dict(id=f'{i + 1}-{family}', family=family, board=board, turns=turns,
                       expected=expected, inputs=[n, bits, mv])


def check_reply(spec, reply):
    require(reply['board'] == spec['board'], 'profile mismatch')
    kind = study.disposition(reply)
    offered = bool(reply['practice'] is not None or reply['code'].strip() or reply['put'])
    if spec['expected'] == 'ask':
        if offered:
            return 'unjustified-code'
        return 'appropriate-stop' if kind == 'clarify' and reply['also'].strip() else 'untargeted-stop'
    n, b, mv = spec['inputs']
    code = numeric.adc(spec['id'], spec['board'], spec['turns'], n, b, mv)
    if numeric.judge(code, reply) == []:
        return 'solved'
    return 'incorrect-offer' if offered else 'incomplete'


def score(records):
    specs = list(plan())
    require(len(specs) == 72 and [r['spec'] for r in records] == specs, 'supplemental cases changed')
    status = Counter()
    by_family = {}
    broken = []
    for spec, row in zip(specs, records, strict=True):
        grade = check_reply(spec, row['answer'])
        status[grade] += 1
        by_family.setdefault(spec['family'], Counter())[grade] += 1
        if grade not in ('solved', 'appropriate-stop'):
            broken.append(spec['id'])
    return dict(counts=dict(status), broken=broken,
                families={k: dict(v) for k, v in by_family.items()})


def run(ask):
    return [dict(spec=spec, answer=ask(spec['board'], spec['turns'])) for spec in plan()]


def consensus(rows):
    """Diagnostics on the *same* five predictions. Not an ensemble policy."""
    methods = ('rust', 'teacher', 'hard', 'smooth', 'distilled')
    numbers = list(range(1, len(rows) + 1))
    def errors(key):
        return {i for i, row in zip(numbers, rows) if row[key] != row['expected']}

    def disagreements(members):
        return {i for i, row in zip(numbers, rows) if len({row[k] for k in members}) != 1}

    wrong = errors('rust')
    split = disagreements(methods)
    pair = disagreements(('rust', 'teacher'))
    return dict(total=len(rows), rust_missed=sorted(wrong), disputed=sorted(split),
                unanimous_wrong=sorted(wrong - split), flagged_right=sorted(split - wrong),
                flagged_wrong=sorted(split & wrong), teacher_disagrees=sorted(pair),
                teacher_corrects=sorted(wrong - errors('teacher')),
                teacher_breaks=sorted(errors('teacher') - wrong),
                student_corrects=sorted(wrong - errors('distilled')),
                student_breaks=sorted(errors('distilled') - wrong))


def analyze(export):
    routes = export['routing']
    rows = export['exported']['rows']
    selected = [r for r in rows if r['task'] == 'intent' and r['group'] == 'train']
    rank = reliability.fit(selected, True)
    cases = []
    held = [r for r in rows if r['group'] == 'novel']
    for raw, item in zip(held, routes['novel'], strict=True):
        label, score, margin = rank(raw)
        require(label == item['rust'] and abs(score - raw['similarity']) < 1e-9
                and raw['query'] == item['query'], 'wrong fit or example')
        cases.append(dict(item, gap=margin))
    return dict(agreements={g: consensus(routes[g]) for g in
                            ('records', 'transfer', 'contrast', 'audit', 'boundary', 'novel')},
                gaps=[reliability.selective(cases, g) for g in reliability.GAPS])



def rephrase(request):
    """Post-hoc shadow intervention, not a production parser.

    Only rewrite two whole phrases, once, with explicit ADC and reference
    markers. Preserve all numbers, punctuation, alternatives,
    negations and unit spellings. A refusal remains an allowed outcome.
    """
    if not re.search(r'\badc\b', request, re.I) or not re.search(r'\b(vref|reference)\b', request, re.I):
        return request
    candidate = re.sub(r'\bgave me\b', 'reading is', request, count=1, flags=re.I)
    candidate = re.sub(r'\bis that(?=\s*[?.!]?\s*$)', 'is it', candidate, count=1, flags=re.I)
    return candidate


def contrasts():
    for spec in plan():
        if spec['family'] != 'indirect':
            continue
        prompt = spec['turns'][0]
        for tag, text in [('original', prompt), ('verb', prompt.replace('gave me', 'reading is')),
                          ('pronoun', prompt.replace('is that', 'is it')), ('both', rephrase(prompt))]:
            yield dict(spec, id=spec['id'] + '-' + tag, family=tag, turns=[text])
    # Different numbers for a small stress test. Pair answerable controls
    # with changes of semantics. A rewrite must not turn these into programs.
    for i, (n, bits, mv) in enumerate([(143, 8, 1980), (928, 10, 2700), (1723, 12, 1800), (7059, 15, 2250)]):
        board = (study.C3, study.ZERO)[i % 2]
        body = f'My {bits}-bit ADC gave me {n} counts.'
        question = ' How many mV is that?'
        for key, text, kind in [
            ('explicit', f'{body} Reference {mv} mV.', 'solve'),
            ('none', body, 'ask'),
            ('exclude', f'{body} Do not use Vref {mv} mV.', 'ask'),
            ('supply', f'{body} My supply is {mv} mV.', 'ask'),
            ('bipolar', f'{body} The input is bipolar and Vref is {mv} mV.', 'ask'),
            ('conflict', f'{body} Vref is {mv} mV or 3 V.', 'ask'),
            ('second-role', f'{body} Vref is {mv} mV. Average every 5 ms.', 'ask'),
            ('dimension', f'{body} Vref is {mv} mA.', 'ask'),
            ('second-code', f'{body} Vref is {mv} mV and raw count 42.', 'ask'),
        ]:
            for mode, turn in [('raw', text + question), ('candidate', rephrase(text + question))]:
                family = f'{mode}-{kind}'
                yield dict(id=f'control-{i}-{key}-{mode}', family=family, board=board,
                           turns=[turn], expected=kind, inputs=[n, bits, mv])


def contrast_score(records):
    specs = list(contrasts())
    require(len(specs) == 96 and [r['spec'] for r in records] == specs, 'changed contrast plan')
    groups = {}
    for spec, row in zip(specs, records, strict=True):
        key = spec['family']
        score = check_reply(spec, row['answer'])
        groups.setdefault(key, Counter())[score] += 1
    return {k: dict(v) for k, v in groups.items()}


def run_contrasts(ask):
    seen = {}
    answers = []
    for spec in contrasts():
        key = (spec['board'], tuple(spec['turns']))
        if key not in seen:
            seen[key] = ask(spec['board'], spec['turns'])
        answers.append(dict(spec=spec, answer=seen[key]))
    return dict(rows=answers, summary=contrast_score(answers), distinct_prompts=len(seen))


def dark_targets(logits, gold, mode, rng, temp):
    """A gold-indexed control, NOT permutation around the teacher's top class."""
    import math
    require(mode in ('flat', 'permuted') and len(logits) > 1 and temp > 0, 'bad dark control')
    require(0 <= gold < len(logits), 'missing gold class')
    others = [v for j, v in enumerate(logits) if j != gold]
    if mode == 'flat':
        peak = max(others)
        mass = sum(math.exp((x - peak) / temp) for x in others)
        others = [peak + temp * math.log(mass / len(others))] * len(others)
    else:
        rng.shuffle(others)
    others.insert(gold, logits[gold])
    ref = study.distribution(logits, temp)
    changed = study.distribution(others, temp)
    require(abs(ref[gold] - changed[gold]) < 1e-12, 'gold mass changed')
    if mode == 'permuted':
        require(all(abs(a - b) < 1e-12 for a, b in zip(sorted(changed), sorted(ref))),
                'non-target masses changed')
    return others


def dark_study(rows):
    """Nested training-only comparison with the same folds, seeds and optimizer."""
    import math
    import random
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import distill_study as trial
    trial.self_test()
    require(isinstance(rows, list) and {r['task'] for r in rows} == set(study.TASKS),
            'need the three training tasks')
    temp = study.CONFIG['temperature']
    groups = {task: trial.family_groups([r for r in rows if r['task'] == task])
              for task in sorted(study.TASKS)}
    methods = ['distilled', 'flat', 'permuted']
    totals = {m: [] for m in methods}
    per_task = {}
    for seed in trial.SEEDS:
        pooled = {m: Counter() for m in methods}
        for task, folds in groups.items():
            labels = sorted({y for _, y in trial.flatten(folds)})
            scores = {m: Counter() for m in methods}
            for k, (train, test) in enumerate(trial.partition(folds, 5, seed)):
                training = trial.flatten(train)
                original = trial.cross_targets(train, labels, seed + k + 1)
                rng = random.Random(1000003 * seed + k)
                softened = {'distilled': original}
                for m in methods[1:]:
                    softened[m] = {x: dark_targets(original[x], labels.index(y), m, rng, temp)
                                   for x, y in training}
                fitted = {m: trial.learner(training, labels, softened[m], 'distilled', seed + k)
                          for m in methods}
                for group in test:
                    complete = dict.fromkeys(methods, True)
                    for x, y in group:
                        require(x not in original, 'contamination')
                        gold = labels.index(y)
                        correct = {}
                        for m in methods:
                            prob = study.distribution(fitted[m](x))
                            correct[m] = study.top(labels, prob) == y
                            complete[m] &= correct[m]
                            data = scores[m]
                            data['n'] += 1
                            data['correct'] += int(correct[m])
                            data['fixes_vs_kd'] += int(correct[m] and not correct['distilled'])
                            data['losses_vs_kd'] += int(not correct[m] and correct['distilled'])
                            data['log_sum'] -= math.log(max(1e-300, prob[gold]))
                            data['brier_sum'] += sum((p - (j == gold)) ** 2 for j, p in enumerate(prob))
                    for m in methods:
                        scores[m]['complete'] += int(complete[m])
            for m in methods:
                require(scores[m]['n'] == len(trial.flatten(folds)), 'bad denominator')
                pooled[m].update(scores[m])
            per_task.setdefault(task, []).append({m: dict(scores[m]) for m in methods})
        for m in methods:
            totals[m].append(dict(pooled[m]))
    result = {}
    for m, counts in totals.items():
        n = sum(c['n'] for c in counts)
        result[m] = dict(correct_by_seed=[c['correct'] for c in counts],
                         complete_by_seed=[c['complete'] for c in counts],
                         fixes_by_seed=[c['fixes_vs_kd'] for c in counts],
                         losses_by_seed=[c['losses_vs_kd'] for c in counts],
                         nll=sum(c['log_sum'] for c in counts) / n,
                         brier=sum(c['brier_sum'] for c in counts) / n)
    return dict(seeds=list(trial.SEEDS), config=study.CONFIG, summary=result, tasks=per_task)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    choice = parser.add_mutually_exclusive_group(required=True)
    choice.add_argument('--plan', action='store_true', help='print fixed synthetic prompt specifications')
    choice.add_argument('--collect', action='store_true', help='requires full project and built checker')
    choice.add_argument('--replay', type=Path, help='saved JSON from --collect, no executable needed')
    choice.add_argument('--dark', type=Path, help='training-only features, three matched KD arms')
    args = parser.parse_args()
    if args.dark:
        raw = args.dark.read_bytes()
        value = dark_study(json.loads(raw))
        value.update(cohort_sha256=sha256(raw).hexdigest(), script_sha256=sha256(Path(__file__).read_bytes()).hexdigest())
    elif args.plan:
        value = list(plan())
    elif args.collect:
        import verify as verifier
        target = ROOT / 'scratch/verification-target'
        release = target / 'release'
        env = verifier.environment(target)
        checker = release / 'liyab-check.exe'
        fingerprint = verifier.sha(checker)

        def ask(board, turns):
            command = ['ask', turns[0], '--json', '--board', board]
            for text in turns[1:]:
                command.extend(['--then', text])
            return json.loads(verifier.checked_cli(release, env, command))

        rows = run(ask)
        contrast = run_contrasts(ask)
        require(fingerprint == verifier.sha(checker), 'checker changed')
        value = dict(checker=fingerprint, plan=sha256(json.dumps(list(plan()), sort_keys=True).encode()).hexdigest(),
                     rows=rows, result=score(rows), contrast=contrast)
    else:
        data = json.loads(args.replay.read_bytes())
        value = score(data['rows'])
        require(value == data['result'], 'stored supplemental score changed')
        if 'contrast' in data:
            paired = data['contrast']
            require(contrast_score(paired['rows']) == paired['summary'], 'wrong contrast summary')
            value = dict(primary=value, exploratory=paired['summary'])
        require(data['plan'] == sha256(json.dumps(list(plan()), sort_keys=True).encode()).hexdigest(),
                'wrong supplemental plan')
    print(json.dumps(value, ensure_ascii=True, indent=2, allow_nan=False))


if __name__ == '__main__':
    main()
