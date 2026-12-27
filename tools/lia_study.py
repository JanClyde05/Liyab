"""Offline experiment and answer contracts, not part of the shipped tutor.

Fit from reviewed training rows only. Keep the existing Rust predictions as the
baseline and test the actual Ask path separately. No prompts are collected.
"""

from __future__ import annotations

from collections import Counter, defaultdict
import hashlib
import math
from pathlib import Path
import random


TASKS = {'intent': ('intents', 270, 17), 'timing': ('timing', 107, 6),
         'revision': ('revisions', 120, 8)}
ROUND6_FLOORS = {'intent': 329, 'timing': 141, 'revision': 173}
ROUND7_FLOORS = {'intent': 377, 'timing': 158, 'revision': 200}
# Fixed development contrasts and a separate first reading AFTER freezing the router.
CONTRAST_SHA = '9cb4196098a4f0d6f5455ea4fd143f6bbb4d3ccf1ecee518c17a5a342cb44218'
AUDIT_SHA = 'afa74921793bda6c38c5ac35a7a211ad7b59e3192737b81d6d922ee2abf483be'
CONTRAST_TOTAL = 64
AUDIT_TOTAL = 62
TRANSFER_SHA = '72f5a26114df151843b6bf9c3d28c8700aed1d5ab512d5fff2c4750279e952bf'
TRANSFER_TOTAL = 93
SETS = {('original', 'intent'): 33, ('extended', 'intent'): 32,
        ('roles', 'timing'): 26, ('edits', 'revision'): 32,
        ('challenge', 'intent'): 34, ('challenge', 'timing'): 12, ('challenge', 'revision'): 16}
CONFIG = dict(folds=5, epochs=40, seed=1927, temperature=2.0, alpha=0.35,
              smoothing=0.1, initial_rate=0.35, teacher_scale=10.0)
MODELS = ('rust', 'teacher', 'hard', 'smooth', 'distilled')


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


# Round 10: versioned features. Mirrors SUPERSEDES in crates/liyab-core/src/tutor/coach.rs.
# The export keeps every term; only the current model leaves out superseded ones.
SUPERSEDES = {'@10:counted-async': ('@periodic-async', '@7:key-loop')}
CORRECTIONS_SHA = 'e45d9c4619c9f37f189825e71bef3ff7f2c18ffe68183df72d54ce5b968ee8c0'


def effective(features):
    terms = list(features)
    for newer, older in SUPERSEDES.items():
        if newer in terms:
            terms = [t for t in terms if t not in older]
    return terms


def label(row):
    """The label the current fit uses: a reviewed correction, else the file label."""
    return row.get('corrected', row['expected'])


def corrections(core):
    raw = (core / 'training' / 'corrections.tsv').read_text(encoding='utf-8')
    require(hashlib.sha256(raw.encode()).hexdigest() == CORRECTIONS_SHA, 'label corrections changed')
    out = {}
    for line in raw.splitlines():
        if line and not line.startswith('#'):
            task, original, corrected, query, reason = line.split('\t')
            require(original != corrected and reason.strip(), 'empty or unexplained correction')
            out[(task, query)] = (original, corrected)
    return out


def transfer_rows(core):
    raw = (core / 'evaluation' / 'round6.tsv').read_text(encoding='utf-8')
    require(hashlib.sha256(raw.encode()).hexdigest() == TRANSFER_SHA, 'transfer set changed')
    rows = [s.split('\t') for s in raw.splitlines() if s and not s.startswith('#')]
    require(len(rows) == TRANSFER_TOTAL and all(g == 'transfer' for g, *_ in rows),
            'incomplete transfer set')
    return rows


def _pinned(core, file, group, pin, count):
    raw = (core / 'evaluation' / file).read_text(encoding='utf-8')
    require(hashlib.sha256(raw.encode()).hexdigest() == pin, f'{group} set changed')
    rows = [s.split('\t') for s in raw.splitlines() if s and not s.startswith('#')]
    require(len(rows) == count and all(len(row) == 4 and row[0] == group for row in rows),
            f'incomplete {group} set')
    return rows



ROUND8_FLOORS = {'intent': 437, 'timing': 158, 'revision': 200}
BOUNDARY_TOTAL = 40
NOVEL_TOTAL = 51
BOUNDARY_SHA = '491337ab8a9e826fdab970708f16d7357727dcc0fb04765d772aeca5c4793bd3'
NOVEL_SHA = '72e8b43c6832fdc384bff7a65a4642f16abb592bc6b27d0aef6c913f84dc9f39'


def round8_rows(core, labels):
    pairs = _pinned(core, 'round8.tsv', 'boundary', BOUNDARY_SHA, BOUNDARY_TOTAL)
    later = _pinned(core, 'round8-audit.tsv', 'novel', NOVEL_SHA, NOVEL_TOTAL)
    require(all(r[1] == 'intent' and r[2] in labels['intent'] for r in pairs + later),
            'unknown intent in round 8')
    for a, b in zip(pairs[::2], pairs[1::2], strict=True):
        require((a[2] == 'adc-scale') != (b[2] == 'adc-scale'), 'invalid ADC pair')
    require(Counter(r[2] for r in later) == {label: 3 for label in labels['intent']},
            'missing round 8 intent')
    return pairs + later


def round7_rows(core, labels):
    pairs = _pinned(core, 'round7.tsv', 'contrast', CONTRAST_SHA, CONTRAST_TOTAL)
    for a, b in zip(pairs[::2], pairs[1::2], strict=True):
        require(a[1] == b[1] and a[2] != b[2], 'invalid contrast pair')
    later = _pinned(core, 'round7-audit.tsv', 'audit', AUDIT_SHA, AUDIT_TOTAL)
    classes = {(task, label) for task in labels for label in labels[task]}
    require({(r[1], r[2]) for r in pairs} == classes, 'missing contrast class')
    require(Counter((r[1], r[2]) for r in later) == {key: 2 for key in classes}, 'audit balance')
    return pairs + later


def checked_rows(core: Path, payload: dict) -> list[dict]:
    """Compare the actual checker's rows against an independent read of the split."""
    def records(path):
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                yield line.split('\t')

    rows = payload['rows']
    require(payload['schema'] == 1, 'unknown routing export')
    fixes = corrections(core)
    applied = set()
    training = []
    labels = {}
    for task, (file, minimum, count) in TASKS.items():
        cases = list(records(core / 'training' / (file + '.tsv')))
        labels[task] = {label for label, _ in cases}
        require(len(cases) >= max(ROUND8_FLOORS[task], minimum) and len(labels[task]) == count,
                f'{task}: training drift')
        training.extend(['train', task, *case] for case in cases)
    probes = list(records(core / 'evaluation' / 'routing.tsv'))
    require(Counter((g, t) for g, t, _, _ in probes) == SETS, 'routing probe coverage changed')
    for task in TASKS:
        matched = Counter(y for g, t, y, _ in probes if t == task and g == 'challenge')
        require(matched == {label: 2 for label in labels[task]}, f'{task}: unbalanced challenge')
    fresh = transfer_rows(core)
    require(Counter((task, label) for _, task, label, _ in fresh) ==
            {(task, label): 3 for task in labels for label in labels[task]}, 'transfer balance')
    probes.extend(fresh)
    probes.extend(round7_rows(core, labels))
    probes.extend(round8_rows(core, labels))
    import lia_round9  # Imported here: it builds on this module.
    spec = lia_round9.spec_rows(core)
    require(all(r[2] in labels['intent'] for r in spec), 'unknown intent in round 9')
    probes.extend(spec)
    import lia_round10  # Imported here: it builds on this module.
    spec = lia_round10.spec_rows(core)
    require(all(r[2] in labels['intent'] for r in spec), 'unknown intent in round 10')
    probes.extend(spec)
    require(len(rows) == len(training) + len(probes), 'wrong number of routing rows')
    seen = set()
    patterns = set()
    for row, expected in zip(rows, training + probes, strict=True):
        group, task, label, query = expected
        key = ' '.join(query.casefold().split())
        require(key and key not in seen, 'repeated wording across train or review sets')
        seen.add(key)
        require([row[k] for k in ('group', 'task', 'expected', 'query')] == expected,
                'routing data differs between binary and files')
        fix = fixes.get((task, query)) if group == 'train' else None
        require(row.get('corrected') == (fix[1] if fix else None) and (not fix or fix[0] == label),
                'label correction differs between binary and file')
        if fix:
            applied.add((task, query))
        require(label in labels[task] and row['prediction'] in labels[task] | {'other'}, 'unknown label')
        require(0 <= row['similarity'] <= 1.00000001, 'invalid cosine score')
        terms = row['features']
        require(terms and terms == sorted(set(terms)) and all(isinstance(w, str) and w for w in terms),
                'empty, repeated or malformed features')
        # Don't let added cue terms conceal an identical lexical template.
        key = tuple(w for w in terms if not w.startswith('@'))
        require(key and (group not in ('transfer', 'contrast', 'audit', 'boundary', 'novel') or key not in patterns),
                f'{group} feature overlap')
        patterns.add(key)
    require(applied == set(fixes), 'a label correction matches no training row')
    return rows


def distribution(logits, temperature=1.0):
    require(logits and math.isfinite(temperature) and temperature > 0, 'invalid temperature or class count')
    high = max(logits)
    weights = [math.exp((z - high) / temperature) for z in logits]
    total = sum(weights)
    require(math.isfinite(total) and total > 0, 'invalid model scores')
    return [x / total for x in weights]


def top(labels, logits):
    return labels[max(range(len(logits)), key=logits.__getitem__)]


def unit(vector):
    norm = math.sqrt(sum(v * v for v in vector.values())) or 1.0
    return {term: v / norm for term, v in vector.items()}


def teacher(examples, labels):
    """An ensemble of weighted centroids and nearest utterances. Fold-local IDF."""
    df = Counter()
    for features, _ in examples:
        df.update(features)
    weights = {k: 1 + math.log(len(examples) / n) for k, n in df.items()}

    def encode(features):
        return unit({k: weights[k] for k in features if k in weights})

    sums = {label: Counter() for label in labels}
    neighbors = {label: [] for label in labels}
    for features, label in examples:
        sums[label].update({w: weights[w] for w in features})
        neighbors[label].append(encode(features))
    require(all(neighbors.values()), 'fold without a teacher class')
    centers = {k: unit(v) for k, v in sums.items()}

    def logits(features):
        x = encode(features)

        def dot(y):
            return sum(value * y.get(term, 0.0) for term, value in x.items())

        return [CONFIG['teacher_scale'] * (0.6 * dot(centers[k]) + 0.4 * max(map(dot, neighbors[k])))
                for k in labels]

    return logits


def cross_fit(examples, labels, folds):
    """Hold out whole equal-feature groups together, including spelling variants."""
    require(folds >= 2, 'need at least two folds')
    by_class = defaultdict(set)
    owners = {}
    for key, label in examples:
        require(owners.setdefault(key, label) == label, 'conflicting normalized training labels')
        by_class[label].add(key)
    fold_of = {}
    for label in labels:
        groups = sorted(by_class[label], key=lambda k: hashlib.sha256(repr(k).encode()).digest())
        require(len(groups) >= folds, 'not enough distinct groups per class')
        for i, key in enumerate(groups):
            fold_of[key] = i % folds
    targets = {}
    sizes = []
    for fold in range(folds):
        fit = [(x, y) for x, y in examples if fold_of[x] != fold]
        reserved = [x for x in fold_of if fold_of[x] == fold]
        require(set(reserved).isdisjoint(x for x, _ in fit), 'teacher saw reserved group')
        infer = teacher(fit, labels)
        for x in reserved:
            targets[x] = infer(x)
        sizes.append(len(reserved))
    require(len(targets) == len(owners), 'incomplete teacher targets')
    return targets, sizes


def gradient(logits, gold, soft, alpha, temperature, smoothing):
    """Derivative of (1-alpha) CE + alpha T^2 KL(teacher_T || student_T)."""
    require(0 <= alpha <= 1 and 0 <= smoothing < 1, 'invalid mixing weight')
    p = distribution(logits)
    uniform = smoothing / len(logits)
    delta = [(1 - alpha) * (v - uniform - (1 - smoothing) * (i == gold)) for i, v in enumerate(p)]
    if alpha:
        tempered = distribution(logits, temperature)
        require(len(soft) == len(logits) and all(0 <= q <= 1 for q in soft)
                and math.isclose(sum(soft), 1.0), 'bad soft labels')
        for i, q in enumerate(soft):
            delta[i] += alpha * temperature * (tempered[i] - q)
    return delta


def student(examples, labels, targets, mode):
    """Unigrams plus atomic cues, same linear student, order and schedule in all arms."""
    require(mode in ('hard', 'smooth', 'distilled'), 'unknown student')
    alpha = CONFIG['alpha'] if mode == 'distilled' else 0.0
    smoothing = CONFIG['smoothing'] if mode == 'smooth' else 0.0
    temp = CONFIG['temperature']
    words = sorted({w for x, _ in examples for w in x if ' ' not in w})
    weights = {w: [0.0] * len(labels) for w in words}

    def encode(features):
        active = [weights[k] for k in features if k in weights]
        return active, 1.0 / math.sqrt(max(len(active), 1))

    def logits(active, scale):
        if not active:
            return [0.0] * len(labels)
        return [sum(column) * scale for column in zip(*active)]

    train = [(*encode(x), labels.index(y), distribution(targets[x], temp) if alpha else None)
             for x, y in examples]
    order = random.Random(CONFIG['seed'])
    for epoch in range(CONFIG['epochs']):
        order.shuffle(train)
        rate = CONFIG['initial_rate'] / math.sqrt(1 + epoch / 8)
        for active, scale, gold, soft in train:
            delta = gradient(logits(active, scale), gold, soft, alpha, temp, smoothing)
            for vector in active:
                for i, change in enumerate(delta):
                    vector[i] -= rate * scale * change

    def predict(features):
        return logits(*encode(features))

    return predict, len(weights) * len(labels)


def metrics(records, model):
    require(records, 'empty scorecard')
    pairs = Counter((r['expected'], r[model]) for r in records)
    labels = sorted({y for y, _ in pairs})
    f1 = []
    for label in labels:
        all_gold = sum(n for (y, _), n in pairs.items() if y == label)
        all_predictions = sum(n for (_, p), n in pairs.items() if p == label)
        f1.append(2 * pairs[label, label] / (all_gold + all_predictions))
    return dict(matches=sum(pairs[y, y] for y in labels), total=len(records),
                macro_f1=round(sum(f1) / len(f1), 5),
                confusion={a + ' -> ' + b: n for (a, b), n in sorted(pairs.items()) if a != b})


def routing(core, payload):
    rows = checked_rows(core, payload)
    review = {g: [] for g in ('transfer', 'contrast', 'audit', 'boundary', 'novel', 'spec9', 'spec10')}
    records = []
    tasks = {}
    for task in TASKS:
        train = [(tuple(effective(r['features'])), label(r)) for r in rows
                 if r['group'] == 'train' and r['task'] == task]
        labels = sorted({y for _, y in train})
        targets, groups = cross_fit(train, labels, CONFIG['folds'])
        models = {'teacher': teacher(train, labels)}
        for mode in ('hard', 'smooth', 'distilled'):
            models[mode], params = student(train, labels, targets, mode)
        oof = sum(top(labels, targets[x]) == y for x, y in train)
        details = []
        for row in rows:
            if row['task'] != task or row['group'] == 'train':
                continue
            x = tuple(effective(row['features']))
            guesses = {key: top(labels, predict(x)) for key, predict in models.items()}
            out = review.get(row['group'], details)
            out.append(dict(group=row['group'], task=task, query=row['query'], expected=row['expected'],
                                rust=row['prediction'], cosine=round(row['similarity'], 6),
                                overlaps_train=x in targets, **guesses))
        scores = {k: metrics(details, k) for k in MODELS}
        tasks[task] = dict(training=len(train), classes=len(labels), fold_groups=groups,
                           oof_teacher_matches=oof, student_parameters=params, scores=scores)
        records.extend(details)
    clean = [r for r in records if not r['overlaps_train']]
    return dict(config=CONFIG.copy(), tasks=tasks, records=records, **review,
                by_set={g + '/' + t: metrics([r for r in records if r['group'] == g and r['task'] == t], 'rust')
                        for g, t in SETS},
                totals={k: sum(r[k] == r['expected'] for r in records) for k in MODELS},
                nonoverlap={k: sum(r[k] == r['expected'] for r in clean) for k in MODELS},
                nonoverlap_total=len(clean))


# Synthetic end-to-end contracts. Expected values come from the task, not
# from the result of the classifier or a teacher guessing another answer.
C3 = 'esp32-c3-supermini'
ZERO = 'rp2040-zero'
PLAN = 'Sample the ADC every 50 ms and report every 800 ms. Average the last 5 readings.'
NAME_CLOCK = 'Instead use 89 ms.'


def case(name, request, kind='program', *, board=C3, then=(), code=(), says=(), avoid=(),
         exact=None, voice=None, resume=False, change=None):
    return dict(name=name, board=board, turns=[request, *then], kind=kind, code=list(code),
                says=list(says), avoid=list(avoid), exact=exact, voice=voice, resume=resume, change=change)


def blink_code(count, on, off, unit='ms'):
    return (f'for _ in 0..{count} {{\n    board.led.on();\n    wait_{unit}({on});'
            f'\n    board.led.off();\n    wait_{unit}({off});\n}}')


def contracts():
    # Invariance to phrasing, duration order and units. Asymmetric times
    # distinguish inverted phases even when the total elapsed time matches.
    for i, steps in enumerate((
        '12ms on and 38ms off', '38 ms off then 12 ms on', 'on for 12 ms off for 38 ms',
        'off 38ms and on 12ms', '0.012 seconds on and 0.038 seconds off', '12 ms high, 38 ms low',
    )):
        yield case(f'order-{i}', 'Blink 5 times with ' + steps, exact=blink_code(5, 12, 38),
                   says=('On 12 ms, off 38 ms', '250 ms'))
    yield case('swap', 'Blink 5 times with 38ms on and 12ms off', exact=blink_code(5, 38, 12))
    for i, steps in enumerate(('300us on and 700us off', 'on 300us off 700us',
                               '0.7 ms off and 300 microseconds on', '700 us low then 300 us high')):
        yield case(f'micro-{i}', 'Flash the LED 7 times, ' + steps, board=ZERO,
                   exact=blink_code(7, 300, 700, 'us'))
    yield case('period', 'Blink at 5 Hz for 2 seconds', exact=blink_code(10, 100, 100))
    yield case('responsive', 'Blink 7 times on for 40 ms off for 300 ms while checking a button.',
               code=('remaining = 7_u32', 'if lit { 40 } else { 300 }', 'button.is_pressed()'),
               avoid=('wait_ms(', 'wait_us(', 'was_pressed()'))
    yield case('light-only', 'Set the onboard pixel to dim cyan', board=ZERO,
               exact='board.led.color(0, 16, 16);')
    yield case('signed-current', 'Why does -700 microamps show zero milliamps?',
               code=('meter.microAmps()', 'ua / 1000'), says=('-700 uA', '0 whole mA', 'None is not zero'))
    for base, style in [('hexadecimal', 'X'), ('binary', 'b'), ('octal', 'o')]:
        for n in (0, 55, 4294967295):
            yield case(f'{style}-{n}', f'Print {n} in {base} with 8 digits',
                       exact=f'println!("{{:08{style}}}", {n}_u32);', says=('Serial output: ' + format(n, '08' + style),))
    for label, query, fragment in (
        ('duplicate-on', 'Blink the light 5 times, 10 ms on and 40 ms on', 'phase'),
        ('duplicate-off', 'Flash 5 times off for 20 ms and off for 90 ms', 'phase'),
        ('count-vs-rate', 'Blink the LED 6 times at 2 Hz for 10 s', 'count'),
        ('two-counts', 'Blink 4 times then 6 times with 20 ms on and 80 ms off', 'count'),
        ('brightness', 'Blink the LED at 2 Hz for 10 seconds with 25% brightness', 'brightness'),
        ('unavailable-rate', 'Blink the light at 3 Hz for 2 seconds', 'rate'),
        ('zero-wait', 'Blink twice with 0 ms on and 50 ms off', 'positive'),
        ('named-wire', 'Blink 4 times at 15 ms on and 60 ms off on GPIO12', 'pin'),
        ('numbered-pin', 'Blink 5 times on pin 13 with 80us on and 90us off', 'pin'),
        ('bad-integer', 'Print 4294967296 in binary', 'unsigned'),
        ('invalid-width', 'Print 72 in octal with 0 digits', 'width'),
        ('invalid-rate', 'Sample the ADC at 13 Hz and report every 500 ms', 'interval'),
        ('thresholds', 'Sample ADC every 40 ms and set LED on above 1 V and off below 2 V', 'limit'),
        ('missing-clock', 'Change the report interval to 500ms.', 'monitor'),
    ):
        yield case(label, query, 'clarify', says=(fragment,))
    # Until Round 24 this named the Pico. The lines are the same on every board that Liyab builds for, so whoever names
    # another one gets them, with a word on what to choose first (coach.rs, round24). She stops where nothing is built.
    yield case('wrong-board', 'Blink 5 times on the Pico W.', 'board', says=('Pico W', 'nothing'))
    yield case('no-pixel', 'Set the onboard NeoPixel to dim red', 'board', board='pico', says=('pixel',))
    yield case('sensor-protocol', 'Does a DHT22 have an I2C address?', 'explain',
               says=('no I2C address', 'data pin'), voice='ask/kit-dht')
    yield case('not-a-transport', 'Send an analog reading every 200ms over a WebSocket.', 'explain',
               code=('Every::ms(200)', 'to_be_bytes()'), says=('not a complete',), voice='ask/coach-socket')
    for label, prompt in [('unknown-error', 'Explain Rust diagnostic E9999'),
                          ('weather', 'What will the weather be in Paris next week?'),
                          ('weak-match', 'Can you draw me a map of the solar system?')]:
        yield case(label, prompt, 'unknown')
    yield case('typo', 'What is borowing?', 'explain', code=('&mut Light',), voice='ask/borrowing')
    yield case('serial-input', 'How do I read what I type in the serial monitor?', 'explain',
               code=('heard()',), says=('serial monitor',))
    yield case('alarm', 'Sample the ADC every 80ms, turn the LED on below 0.9 V and off above 1.6 V.',
               resume=True, code=('sample = Every::ms(80)', 'if !lit && mv < 900', 'if lit && mv > 1600'),
               avoid=('wait_ms(', 'mv <=', 'mv >='))
    same = ('sample = Every::ms(50)', '[0_u32; 5]')
    yield case('plan', PLAN, resume=True, code=(*same, 'report = Every::ms(800)'))
    yield case('ambiguous', PLAN, 'clarify', then=(NAME_CLOCK,), resume=True, says=('Which setting',))
    yield case('retry-after-ambiguity', PLAN, resume=True, then=(NAME_CLOCK, 'Change just the report to 2 seconds.'),
               code=(*same, 'report = Every::ms(2000)'), avoid=('Every::ms(89)', 'Every::ms(800)'),
               change='Report: 800 ms to 2000 ms.')
    yield case('one-field', PLAN, resume=True, then=('Now set the average window to 9 samples.',),
               code=(same[0], '[0_u32; 9]', 'report = Every::ms(800)'), change='Window: 5 to 9 samples.')
    yield case('new-topic', PLAN, 'explain', then=('What is borrowing?',), voice='ask/borrowing',
               code=('&mut Light',), avoid=('Every::ms',))
    # Reproduce the observed routing misses through Ask as well. The roles
    # probe becomes a clause, revisions require a live predecessor. One
    # unnamed-duration case is already covered by the retry check above.
    yield case('stable-switch', 'Let the switch stabilize without blocking',
               code=('raw != stable', 'button.is_pressed()', 'wrapping_sub(changed)'),
               says=('stable ms',), avoid=('wait_ms(', 'was_pressed()'))
    yield case('burst-incomplete', 'A burst of 12 flashes while staying responsive',
               'clarify', says=('how long',))
    yield case('finite-incomplete', 'A nonblocking sequence of 9 flashes then stop',
               'clarify', says=('how long',))
    yield case('sample-vs-log', 'Read the knob every 12 ms and log those samples every 240 ms.',
               code=('sample = Every::ms(12)', 'report = Every::ms(240)'), resume=True)
    yield case('missing-value', PLAN, 'clarify', then=('Use another sampling period',),
               resume=True, says=('sample',))
    yield case('hyphenated-window', PLAN, then=('Make it a 13-sample window',),
               code=(same[0], '[0_u32; 13]', 'report = Every::ms(800)'),
               change='Window: 5 to 13 samples.', resume=True)
    yield case('unnamed-period', PLAN, 'clarify', then=('Change the period to 700 ms please',),
               resume=True, says=('which setting',))


def disposition(reply):
    if reply['unknown']:
        return 'unknown'
    # Since Round 23 a pin that the board does not bring out is told, with those that are free: more than a question back.
    if reply['voice'] in ('ask/coach-clarify', 'ask/coach-retry', 'ask/pin-not-there'):
        return 'clarify'
    if reply['voice'] == 'ask/coach-profile':
        return 'board'
    return 'program' if reply['practice'] is not None else 'explain'


def judge(spec, reply):
    kind = spec['kind']
    actual = disposition(reply)
    errors = []
    body = reply['code']
    shown = ' '.join((reply['title'], reply['text'], reply['also'])).lower()
    if actual != kind:
        errors.append('response type')
    if reply['board'] != spec['board'] or not reply['title'].strip() or not reply['text'].strip():
        errors.append('board or missing answer')
    if kind == 'program':
        program = reply['practice'] or ''
        if not body.strip() or reply['target'] != spec['board'] or 'fn main() -> !' not in program:
            errors.append('missing or mistargeted starter')
        if ' '.join(body.split()) not in ' '.join(program.split()):
            errors.append('starter differs from visible code')
    elif reply['practice'] is not None or reply['target'] is not None:
        errors.append('unexpected starter')
    if kind == 'explain' and reply['put']:
        errors.append('offered to insert a reference or fragment')
    if kind in ('unknown', 'board', 'clarify') and (body.strip() or reply['put']):
        errors.append('code despite missing information')
    if spec['exact'] is not None and body.strip() != spec['exact']:
        errors.append('different code or phase order')
    if spec['voice'] and reply['voice'] != spec['voice']:
        errors.append('wrong explanation')
    if reply['can_revise'] != spec['resume'] or reply['change'] != spec['change']:
        errors.append('wrong context or revision')
    errors.extend('missing code: ' + term for term in spec['code'] if term not in body)
    errors.extend('missing explanation: ' + term for term in spec['says'] if term.lower() not in shown)
    errors.extend('unexpected code: ' + term for term in spec['avoid'] if term in body)
    return errors


def evaluate(ask):
    results = []
    for spec in contracts():
        reply = ask(spec['board'], spec['turns'])
        results.append(dict(spec=spec, answer=reply, errors=judge(spec, reply)))
    return results


# Every familiar router case must now pass. Round 5 misses are recorded in note 14.
ROUTING_SHA = '5b565bef36b38c67073de6e1b8c70d30f3922fbbda953f3b6c9f679474dc5766'
BASELINE_MISSES = set()
EXPECTED_KINDS = dict(program=31, explain=5, clarify=19, board=2, unknown=3)


def probe_ids(core):
    raw = (core / 'evaluation' / 'routing.tsv').read_text(encoding='utf-8')
    require(hashlib.sha256(raw.encode()).hexdigest() == ROUTING_SHA, 'routing fixtures need review')
    items = [line.split('\t') for line in raw.splitlines() if line and not line.startswith('#')]
    return {q: (n, g, t, y) for n, (g, t, y, q) in enumerate(items, 1)}


def score_answers(results):
    expected = list(contracts())
    require(Counter(s['kind'] for s in expected) == EXPECTED_KINDS, 'changed answer coverage')
    require(len({s['name'] for s in expected}) == len(expected), 'duplicate case')
    require([record['spec'] for record in results] == expected, 'changed, missing or repeated answer')
    misses = []
    detail = Counter()
    handled = {'program', 'explain'}
    for record in results:
        spec, reply = record['spec'], record['answer']
        errors = judge(spec, reply)
        require(errors == record['errors'], 'grade differs from actual answer')
        if errors:
            misses.append(spec['name'])
        needed = spec['kind'] in handled
        tried = disposition(reply) in handled
        detail['required'] += needed
        detail['answered'] += needed and tried
        detail['correct_answers'] += needed and not errors
        detail['wrong_answers'] += bool(needed and tried and errors)
        detail['false_refusals'] += needed and not tried
        detail['necessary_stops'] += not needed
        detail['correct_stops'] += not needed and not errors
        detail['wrong_continuations'] += not needed and tried
        detail['unexpected_code'] += bool(not needed and (reply['practice'] is not None
                                                     or reply['code'].strip() or reply['put']))
    return dict(matches=len(results) - len(misses), total=len(results), failed=misses, **detail)


def score_routing(core, report):
    ids = probe_ids(core)
    data = report['records']
    require(len(data) == len(ids) == sum(SETS.values()) and {r['query'] for r in data} == set(ids),
            'missing or duplicate router result')
    require(report['config'] == CONFIG, 'different experiment settings')
    misses = []
    for row in data:
        number, group, task, label = ids[row['query']]
        require((row['group'], row['task'], row['expected']) == (group, task, label), 'different test label')
        require(type(row['overlaps_train']) is bool and 0 <= row['cosine'] <= 1, 'invalid probe evidence')
        if row['rust'] != label:
            misses.append(number)
    clean = [r for r in data if not r['overlaps_train']]
    require(len(clean) == report['nonoverlap_total'] and len(clean) >= 177,
            'unexpected normalized overlap with training')
    for k in MODELS:
        require(report['totals'][k] == sum(r[k] == r['expected'] for r in data)
                and report['nonoverlap'][k] == sum(r[k] == r['expected'] for r in clean),
                'inconsistent routing totals')
    for task in TASKS:
        records = [r for r in data if r['task'] == task]
        require(report['tasks'][task]['scores'] == {k: metrics(records, k) for k in MODELS},
                'inconsistent per-task scores')
    return dict(total=len(data), matches=len(data) - len(misses), missed=sorted(misses),
                new_misses=sorted(set(misses) - BASELINE_MISSES),
                nonoverlap=len(clean), nonoverlap_matches=report['nonoverlap']['rust'],
                comparison=report['totals'])
