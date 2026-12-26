"""Rounds 6 and 7: offline transfer, selective decisions and two-turn contract checks.

Class predictions, complete programs and useful stops are different outcomes.
Score gaps are diagnostics, NOT probabilities, permission to edit or a release rule.
Nothing in this module accesses a user document, device or service.
"""
from collections import Counter, defaultdict
import hashlib
import math

import lia_study as study
from lia_study import require


# Normalized line endings. The prefix, not a moving selection of rows, forms the
# immutable round 5 control. No learned coefficients or user questions on disk.
PREFIX = {
    'intent': (11792, 'c47e24ffc8da660fc5317d0563ede6eb613f0d393a0593a803b0ef7f518ad4e0'),
    'timing': (2586, '1d6d182a7da6b00a747ef34333b4d90c0192fe1dacdd10450c514e846269808f'),
    'revision': (4613, 'cb22ba2bd32a8a2047f64005b815cae39c70dbd99691128679311593c0325911'),
}
# Round 6 replay strips the later @7 and @8 features, including at inference.
# Row hashes use normalized line endings like the first control.
ROUND6_PREFIX = {
    'intent': (14979, '7b5382884efcfd331a85a8545329f86cc8d20abd9f0eb2b1141654070721bd09'),
    'timing': (3741, '508b928333201d856bc2620f4ac6bf1bba81a611ffe98b020917b5b27fa8cbe4'),
    'revision': (6840, '2e3d933f850b864639de53e98fb0f2fd99ab9f8dde63e5baa687026eddc2f07d'),
}
# First, one-shot, post-freeze misses. This is not a release exception.
AUDIT_FIRST = {31}
GAPS = (0.0, 0.05, 0.10, 0.20)
PRIOR_FAILURES = [1, 3, 17, 19, 26, 38, 44, 45, 55, 81, 83, 88]
# From first exposure. A new failure must stop engineering too, even if another
# probe improves. The strict release check never exempts a known failure.
FIRST_FAILURES = {17, 19, 45, 73, 83}


def fixed_training(core, rows, task, *, round6=False):
    name, count, _ = study.TASKS[task]
    path = core / 'training' / (name + '.tsv')
    if round6:
        count = study.ROUND6_FLOORS[task]
    length, pin = (ROUND6_PREFIX if round6 else PREFIX)[task]
    prefix = path.read_text(encoding='utf-8').encode()[:length]
    require(hashlib.sha256(prefix).hexdigest() == pin, 'historical training prefix changed')
    old = [r for r in rows if r['task'] == task and r['group'] == 'train'][:count]
    require([r['expected'] + '\t' + r['query'] for r in old] ==
            [s for s in prefix.decode().splitlines() if s and not s.startswith('#')],
            'old training rows changed')
    # A historical training set keeps its original labels (round 10 corrections excluded).
    return [{k: v for k, v in r.items() if k != 'corrected'} for r in old]


def lexical(row):
    return tuple(w for w in row['features'] if not w.startswith('@'))


def fit(train, cues):
    """Independent centroid calculation. The runner-up is not exposed to Ask."""
    def terms(r):
        return study.effective(r['features']) if cues else lexical(r)

    df = Counter()
    counts = defaultdict(Counter)
    for row in train:
        require(row['group'] == 'train', 'a probe entered training')
        df.update(terms(row))
        counts[study.label(row)].update(terms(row))
    require(len(counts) >= 2, 'not enough classes')
    weights = {w: 1.0 + math.log(len(train) / n) for w, n in df.items()}
    centers = {label: study.unit({w: group[w] * weights[w] for w in sorted(group)})
               for label, group in counts.items()}

    def rank(row):
        vector = {w: weights[w] for w in terms(row) if w in weights}
        norm = math.sqrt(sum(v * v for v in vector.values())) or 1.0
        scores = {key: sum(center.get(w, 0.0) * value for w, value in vector.items()) / norm
                  for key, center in centers.items()}
        first, second = sorted(scores, key=lambda k: (-scores[k], k))[:2]
        best = scores[first]
        return first if best else 'other', best, best - scores[second]
    return rank


def selective(records, gap):
    require(records and math.isfinite(gap) and 0 <= gap <= 1, 'invalid gap experiment')
    require(all(0 <= row['gap'] <= 1.00000001 for row in records), 'invalid margin')
    kept = [r for r in records if r['gap'] >= gap]
    wrong = sum(r['rust'] != r['expected'] for r in kept)
    return dict(min_gap=gap, selected=len(kept), total=len(records), wrong=wrong,
                coverage=round(len(kept) / len(records), 6),
                risk=round(wrong / len(kept), 6) if kept else None)


def zero_error_plan(target, delta=0.05, comparisons=1):
    """Planning only. Fixed independent accepted trials with zero failures.

    Simultaneous one-sided bounds via the union bound. A separate stream of
    representative trials is required. Never feed curated test totals here.
    """
    require(type(comparisons) is int and comparisons > 0 and 0 < delta < 1 and 0 < target < 1,
            'invalid risk plan')
    log_tail = math.log(delta) - math.log(comparisons)
    count = math.ceil(log_tail / math.log1p(-target))
    return dict(target=target, family_error=delta, comparisons=comparisons, accepted_per_test=count,
                upper_if_zero=-math.expm1(log_tail / count))


def old_features(row):
    old = dict(row, features=[term for term in row['features'] if not term.startswith(('@7:', '@8:', '@9:', '@10:'))])
    old.pop('corrected', None)  # A historical fit uses the original labels.
    return old


def round6_training(core, rows, task):
    old = fixed_training(core, rows, task, round6=True)
    return [old_features(r) for r in old]


def paired_correct(rows, method):
    require(len(rows) == study.CONTRAST_TOTAL, 'missing side of a contrast')
    return sum(a[method] == a['expected'] and b[method] == b['expected']
               for a, b in zip(rows[::2], rows[1::2], strict=True))


def round7(core, payload, report):
    """Compare the same 126 questions with both fits. Count every lost match."""
    rows = study.checked_rows(core, payload)
    controls = {}
    for task in study.TASKS:
        train = [r for r in rows if r['task'] == task and r['group'] == 'train']
        prior = round6_training(core, rows, task)
        controls[task] = (fit(prior, True), fit([old_features(r) for r in train], True),
                          fit(train[:len(prior)], True), fit(train, True))
    outputs = {}
    for group in ['contrast', 'audit']:
        cases = [r for r in rows if r['group'] == group]
        items = []
        for row, result in zip(cases, report[group], strict=True):
            require(all(row[k] == result[k] for k in ('task', 'expected', 'group', 'query'))
                    and not result['overlaps_train'], 'invalid or contaminated review case')
            previous, extended, cues, full = controls[row['task']]
            old = old_features(row)
            label, similarity, gap = full(row)
            require(label == row['prediction'] == result['rust']
                    and abs(similarity - row['similarity']) < 1e-9
                    and result['cosine'] == round(similarity, 6), 'incorrect round 7 evidence')
            items.append(dict(result, gap=gap, prior=previous(old)[0],
                              new_examples=extended(old)[0], added_cues=cues(row)[0]))
        methods = ['prior', 'new_examples', 'added_cues', *study.MODELS]
        count = {m: sum(r[m] == r['expected'] for r in items) for m in methods}
        old_errors = {n for n, r in enumerate(items, 1) if r['prior'] != r['expected']}
        errors = {n for n, r in enumerate(items, 1) if r['rust'] != r['expected']}
        expected_errors = {2, 5, 11, 24} if group == 'contrast' else {25, 29, 31, 55}
        require(old_errors == expected_errors, 'cannot replay round 6 on ' + group)
        outputs[group] = dict(
            total=len(items), matches=count['rust'], missed=sorted(errors),
            fixed=sorted(old_errors - errors), lost=sorted(errors - old_errors),
            comparison=count, curve=[selective(items, gap) for gap in GAPS],
            per_task={task: {m: study.metrics([i for i in items if i['task'] == task], m)
                             for m in methods} for task in study.TASKS},
        )
        if group == 'contrast':
            outputs[group]['complete_pairs'] = {m: paired_correct(items, m) for m in methods}
    return outputs


def transfer(core, payload, report):
    """Re-fit four controls on the training rows only. Cross-check every Rust score."""
    rows = study.checked_rows(core, payload)
    source = study.transfer_rows(core)
    trials = report['transfer']
    require([(r['group'], r['task'], r['expected'], r['query']) for r in trials]
            == [tuple(row) for row in source], 'missing, reordered or relabelled transfer case')
    results = {r['query']: r for r in report['records'] + trials}
    details = []
    development = []
    for task in study.TASKS:
        old = fixed_training(core, rows, task)
        train = [r for r in rows if r['task'] == task and r['group'] == 'train']
        arms = dict(legacy=fit(old, False), examples_only=fit(train, False),
                    cues_only=fit(old, True), both=fit(train, True))
        for row in rows:
            if row['task'] != task:
                continue
            label, score, margin = arms['both'](row)
            require(label == row['prediction'] and abs(score - row['similarity']) < 1e-9,
                    'Rust and independent replay differ')
            if row['group'] in ('train', 'contrast', 'audit', 'boundary', 'novel', 'spec9', 'spec10'):
                continue
            saved = results[row['query']]
            require(saved['rust'] == label and saved['cosine'] == round(score, 6), 'incorrect prediction')
            item = dict(saved, gap=margin, **{k: model(row)[0] for k, model in arms.items()})
            if row['group'] == 'transfer':
                require(not saved['overlaps_train'], 'split contamination')
                details.append(item)
            else:
                development.append(item)
    require(len(details) == study.TRANSFER_TOTAL, 'wrong transfer denominator')
    prior = [i for i, r in enumerate(details, 1) if r['legacy'] != r['expected']]
    require(prior == PRIOR_FAILURES, 'cannot reproduce the original control')
    missed = [i for i, r in enumerate(details, 1) if r['rust'] != r['expected']]
    methods = ['legacy', 'examples_only', 'cues_only', *study.MODELS]
    return dict(
        total=len(details), matches=len(details) - len(missed), missed=missed,
        fixed=sorted(set(prior) - set(missed)), lost=sorted(set(missed) - set(prior)),
        new_misses=sorted(set(missed) - FIRST_FAILURES),
        comparison={arm: sum(r[arm] == r['expected'] for r in details) for arm in methods},
        familiar={arm: sum(r[arm] == r['expected'] for r in development) for arm in methods},
        per_task={task: {arm: study.metrics([r for r in details if r['task'] == task], arm)
                         for arm in methods} for task in study.TASKS},
        curve=[selective(details, gap) for gap in GAPS],
        # These are hypothetical design sizes, NOT confidence statements about this run.
        planning_only=[zero_error_plan(e, comparisons=k) for e in (0.01, 0.001) for k in (1, len(GAPS))],
    )


# The baseline text was read through and its timing branches are pinned. A
# second-turn answer has to match *both* complete outputs with one substitution,
# not merely mention the expected number. No arbitrary student source is run.
FOUR_CLOCKS = ('Sample the ADC every 30 ms. Toggle the LED every 500 ms. '
               'Print a report every 900 ms. Check the button for each press.')
CLOCKS = {
    'Sample': ('sample = Every::ms({})', 30, 'retime'),
    'Report': ('report = Every::ms({})', 900, 'reprint'),
    'LED toggle': ('light = Every::ms({})', 500, 'relight'),
    'Debounce': ('wrapping_sub(changed) >= {}', 20, 'restable'),
}
BODY_HASH = 'c43642f1663c74726b1bec5893b8e6e0abedf982479617ae04bc3d001d23a5b6'
STARTERS = {
    study.C3: '3488a51461208eba7223e1bd9b36361697bec4169fdf327edc46c4cedaea6b1a',
    study.ZERO: '80bbdc4731d84819208b11658135ac1348bdf358d2225531af0da3e0e6f1b5a8',
}


def conversations():
    for board in STARTERS:
        def check(name, *turns, kind='clarify', buttons=(), says=(), voice='ask/coach-retry', **options):
            spec = study.case(board + '/' + name, FOUR_CLOCKS, kind, board=board, then=turns,
                              says=says, voice=voice, resume=True, **options)
            return dict(spec, buttons=list(buttons))

        def revised(name, key, ms, *turns):
            marker, old, sound = CLOCKS[key]
            label = 'Toggle' if key == 'LED toggle' else key
            spec = check(name, *turns, kind='program', voice='ask/coach-' + sound,
                         change=f'{label}: {old} ms to {ms} ms.', code=(marker.format(ms),),
                         avoid=(marker.format(old),))
            return dict(spec, replace=[marker.format(old), marker.format(ms)])

        yield check('original', kind='program', voice='ask/coach-station',
                    code=[f.format(value) for f, value, _ in CLOCKS.values()])
        missing = 'Can you change it to 175 ms?'
        yield check('which', missing, buttons=[*CLOCKS, 'Cancel'], says=('Which setting?', '175 ms'))
        for label in CLOCKS:
            field = 'Change the ' + label.lower() + ' interval.'
            yield check('how long/' + label, field, buttons=['Cancel'], says=(label, 'how long'))
            yield revised('value first/' + label, label, 175, missing, label)
            yield revised('name first/' + label, label, 325, field, '0.325 s')
        yield revised('replace time', 'Sample', 215, missing, 'Instead use 215000 us.', 'Sample')
        yield revised('override', 'Report', 750, missing, 'Change the report interval to 750 ms')
        yield check('cancel', missing, 'Cancel', says=('cancelled', 'unchanged'))
        yield check('after cancel', missing, 'Cancel', 'Report', buttons=['Cancel'], says=('how long',))
        for index, answer in enumerate(['either', 'both', 'not the report', 'yes', 'the other one']):
            yield check(f'not a field/{index}', missing, answer, says=('which setting',))
        for index, value in enumerate(['25', '0 ms', '2 Hz', '1/2 s', '0.9ms', '4294968 ms', '1,200 ms']):
            yield check(f'not a duration/{index}', 'Change my sampling period', value)
        for index, condition in enumerate(['when hot', 'if needed', 'conditionally', 'or 400 ms']):
            yield check(f'conditional/{index}', 'Change my report interval to 125 ms ' + condition)
        yield study.case(board + '/topic', FOUR_CLOCKS, 'explain', board=board,
                         then=(missing, 'What is borrowing?'), voice='ask/borrowing', code=('&mut Light',))
    # Independent behavioral regressions added AFTER inspecting first-pass misses.
    # Never count these as additional unseen examples of route accuracy.
    for name, prompt, cues in [
        ('missing-toggle', 'periodically toggle the lamp and poll a button', ('toggle interval', 'button')),
        ('missing-clocks', 'print ADC results much less often than I read them', ('sample interval', 'report interval')),
        ('missing-stability', 'stop phantom clicks from a chattering switch', ('stable', 'press')),
        # "How do I read a sensor?" and "read the sensor" stood here until Round 22. A note answers them now: the three
        # kinds there are, the lines of two of them, and "Tell me its name".
        ('missing-part', 'measure the sensor', ('sensor model', 'interface')),
    ]:
        yield study.case(name, prompt, 'clarify', says=cues, voice='ask/coach-clarify')
    yield study.case('missing-printout', FOUR_CLOCKS, 'clarify', then=('adjust the printout interval',),
                     says=('how long', 'report'), resume=True, voice='ask/coach-retry')
    alarm = 'Sample ADC every 45 ms. LED on above 2.1 V and off below 1.2 V.'
    yield study.case('missing-limits', alarm, 'clarify', then=('change both activation voltages',),
                     says=('voltage limits', 'units', 'on and off'), resume=True, voice='ask/coach-retry')
    # Regression probes, not extra independent routing observations. The complete
    # window/limits pair, an unsupported qualifier, and recovery on the same plan.
    for board in STARTERS:
        for topic, start, turn, qualifier, invalid, voice, summary in [
            ('window', FOUR_CLOCKS, 'Change the window to 9 samples', 'Which fixed window',
             ['Change the window to 9 kg', 'Set the averaging window to roughly 9 samples',
              'Change the window to 9 samples on demand', 'Now change the window to 9 samples per packet',
              'Set the window to 9 samples conditionally'],
             'resize', 'Window: 1 to 9 samples.'),
            ('band', alarm, 'Change the thresholds: LED on below 700 mV and off above 2.7 V',
             'Which two limits',
             ['Change the limits to LED on above 2.6 V and off below 1.6 V during startup',
              'Change thresholds on on above 2.6 V and off below 1.6 V',
              'Change the limits: on below 1 V and off above 2 V maybe',
              'Change the limits: on above below 1 V and off above 2 V',
              'Change the limits: on above 2 V and off below 1 V and keep it lit'],
             'reband', 'Limits: 1200 and 2100 mV to 700 and 2700 mV. On below the lower limit.'),
        ]:
            name = board + '/guard/' + topic
            for n, request in enumerate(invalid):
                yield study.case(name + '/stop' + str(n), start, 'clarify', board=board,
                                 then=(request,), resume=True, says=(qualifier,), voice='ask/coach-retry')
            for suffix, sequence in [('direct', (turn,)), ('retry', (invalid[0], turn))]:
                spec = study.case(name + '/' + suffix, start, board=board, then=sequence,
                                  voice='ask/coach-' + voice, resume=True, change=summary)
                yield dict(spec, reviewed=topic)
        # Probe 31 stays a classification error even if this downstream barrier works.
        yield study.case(board + '/guard/reference',
                         'What is the voltage represented by count 412 at 10 bit resolution',
                         'clarify', board=board, voice='ask/coach-clarify', says=('reference voltage', 'mV'))
        yield study.case(board + '/guard/resolution', 'Convert ADC code 100 to millivolts',
                         'clarify', board=board, voice='ask/coach-clarify', says=('resolution', 'reference'))
        yield study.case(board + '/guard/convert',
                         'What voltage is count 301 at 10 bit resolution with a 2.5 V reference?',
                         'program', board=board, voice='ask/coach-convert',
                         says=('301 counts give 736 mV', 'endpoint model'),
                         code=('to_mv(301)', 'raw > 1023', 'u64::from(raw) * 2500',
                               '(scaled + 511) / 1023'))
        yield study.case(board + '/guard/bounds',
                         'Convert raw ADC count 4096 to voltage at 12 bits with a 3300 mV reference.',
                         'program', board=board, voice='ask/coach-convert',
                         says=('4096 exceeds', 'None'), code=('raw > 4095', 'return None', 'to_mv(4096)'))


# Evaluator-reviewed golden outputs include both visible and complete code. A change
# to the generator requires inspecting the whole diff, not just the changed number.
GUARDED = {
    'window': {
        'body': 'c68d5ebdf7be796512097a44ec1397ba77e10ff971d9cb36c0235471aee18e00',
        'esp32-c3-supermini': '6b2273422e4f58374c3d8989eb475516576e9b9a06fc94d0de3f7d6bcbdbf1ac',
        'rp2040-zero': '33cf31576254525f726f4c3febf75d8cf3033237831e404d55ae709bc1350b4f',
    },
    'band': {
        'body': '09d2efa3df8921a9b3919ae5937885f7affc9597d1e6c67e7afaf317373be215',
        'esp32-c3-supermini': '7cd6d8f19ba67226c37a465528bb04c501c193410718b73859bb5563a3162130',
        'rp2040-zero': '46a6483c7564046ea0f767b64a81ad8a936986c18d981a33681254ba68070289',
    },
}


def grade(spec, answer, bases):
    errors = study.judge(spec, answer)
    board = spec['board']
    if 'buttons' in spec and answer.get('related') != [[s, s] for s in spec['buttons']]:
        errors.append('wrong choices or click payload')
    if spec['kind'] == 'program' and spec['resume']:
        if 'reviewed' in spec:
            pins = GUARDED[spec['reviewed']]
            for key, pin in [('code', pins['body']), ('practice', pins[board])]:
                if hashlib.sha256((answer[key] or '').encode()).hexdigest() != pin:
                    errors.append('changed guarded edit: ' + key)
        elif 'replace' not in spec:
            bases[board] = answer
            for key, pin in [('code', BODY_HASH), ('practice', STARTERS[board])]:
                if hashlib.sha256((answer[key] or '').encode()).hexdigest() != pin:
                    errors.append('initial program changed: ' + key)
        else:
            before, after = spec['replace']
            for key in ('code', 'practice'):
                source = bases[board][key] or ''
                if source.count(before) != 1 or source.replace(before, after) != answer[key]:
                    errors.append('not a single isolated edit: ' + key)
    return errors


def dialogues(ask):
    bases = {}
    records = []
    for spec in conversations():
        answer = ask(spec['board'], spec['turns'])
        records.append(dict(spec=spec, answer=answer, errors=grade(spec, answer, bases)))
    return records


DIALOGUE_KINDS = {'program': 34, 'clarify': 76, 'explain': 2}


def score_dialogues(records):
    specs = list(conversations())
    require(Counter(s['kind'] for s in specs) == DIALOGUE_KINDS, 'changed dialogue denominator')
    require(len(set(s['name'] for s in specs)) == len(specs), 'duplicate dialogue')
    require([record['spec'] for record in records] == specs, 'missing, modified or repeated dialogue')
    failed = []
    stops = answers = wrong_code = refused = 0
    bases = {}
    for record in records:
        spec, answer = record['spec'], record['answer']
        errors = grade(spec, answer, bases)
        require(errors == record['errors'], 'incorrect dialogue grade')
        if errors:
            failed.append(spec['name'])
        if spec['kind'] == 'clarify':
            stops += not errors
            wrong_code += bool(answer['practice'] is not None or answer['code'].strip() or answer['put'])
        else:
            answers += not errors
            refused += study.disposition(answer) not in ('program', 'explain')
    return dict(total=len(specs), matches=len(specs) - len(failed), failed=failed,
                correct_answers=answers, correct_stops=stops, unexpected_code=wrong_code,
                false_refusals=refused)
