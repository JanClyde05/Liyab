"""Round 10 Lia contracts. Python 3.11+, standard library only.

Evidence kept apart, as in Round 9 (docs/research/round10-guide.md):
- developer specifications written after the Round 10 changes: 12 spec routes in six
  one-factor pairs (round10.tsv) and the Ask guards below. They test the specification,
  not generalization;
- the Round 10 field set: 129 titles written by other people (Stack Exchange, CC BY-SA), each
  with an answer key written from the title before Lia answered any of them. Every answer gets
  two grades: a mechanical grade from the key (key, stop, outside the key), recomputed here
  from the response, and a reading grade (helpful, stop, off-target, misleading) that belongs
  to one exact response, bound by its fingerprint. Their agreement is reported as percent
  agreement and Cohen's kappa.
Never execute arbitrary text. Never treat a stop as a correct topic.
"""
from __future__ import annotations

from collections import Counter

import lia_study as study
import lia_round9 as round9
from lia_study import require

C3 = study.C3
SPEC_FILE = 'round10.tsv'
SPEC_SHA = 'c3e7de54ea2045a80b8bc57a36b4bbff4b1f19dc6361e67fa2ac24ea4299bcef'
SPEC_TOTAL = 12
FIELD_FILE = 'round10-field.tsv'
# The pre-registered labels and keys, byte for byte (scratch/round10/field/labels.tsv).
FIELD_SHA = 'e2a046654dc0cc450085ba64d8e6d26322b2054a9266c235b84bc245ac56d5b3'
FIELD_TOTAL = 129
HALVES = dict(dev=40, final=89)
GRADES_FILE = 'round10-field-grades.tsv'
# Round 11: Round 10 field answers that changed during Round 11 work, graded again by reading.
# The first grades stay as they were: each grade belongs to its own exact response.
REGRADES_FILE = 'round10-field-regrades.tsv'
KEY_GRADES = ('key', 'stop', 'outside')
READING = round9.GRADES
# The key grade each reading grade agrees with.
AGREES = {'helpful': 'key', 'stop': 'stop', 'off-target': 'outside', 'misleading': 'outside'}
# The titles of an honest stop: no note, one detail first, an ADC detail first, wrong board. And since Round 20
# a question back and a lesson that is named: something to press is offered, and nothing is claimed.
STOP_TITLES = frozenset({'I have no note on that yet', 'One detail first', 'ADC conversion',
                         'Check the board', 'Which of these do you mean?', 'A lesson speaks of that',
                         'These lessons speak of it'})
# A claim needs a grading at least this reliable (McHugh 2012).
KAPPA_FLOOR = 0.60
LED_C3 = 'ask/led-esp32-c3-supermini'


def guard_plan():
    """Ask guards for the Round 10 mechanisms, each beside the case that must keep working."""
    cases = [
        # A sketch line is "line N"; a number elsewhere in the question is not a line.
        ('line-yes', 'what does line 3 of my sketch do', dict(voice='ask/not-reached')),
        ('line-no', 'what is the purpose of a 330 ohm resistor on the data line',
         dict(not_voice='ask/not-reached')),
        ('line-no-2', 'how do I line up 5 LEDs on a breadboard', dict(not_voice='ask/not-reached')),
        # A supply voltage is not a level to switch at.
        ('supply-no', 'Running 10 LED strips from a 24V power supply with buck converters',
         dict(not_title='One detail first', code=False)),
        ('supply-level', 'light the LED when the battery voltage drops below 3.3 V',
         dict(title='One detail first', code=False)),
        ('level', 'turn on the LED when the voltage goes above 3 V', dict(title='One detail first', code=False)),
        # A hyphen joins a word she knows, and only then.
        ('hyphen', 'how do I do de-bouncing of a button', dict(voice='ask/debounce')),
        ('hyphen-kept', 'what is a pull-up resistor', dict(voice='ask/pull-up')),
        # A word that says how much is wanted is not the topic.
        ('generic', 'minimal example of debouncing', dict(voice='ask/debounce')),
        # A near tie between notes goes to the confident topic's note.
        ('tie-topic', 'do I need a capacitor to debounce a button', dict(voice='ask/debounce', code=False)),
        ('tie-other', 'what capacitor should I put next to the chip for decoupling',
         dict(voice='ask/decoupling')),
        # A request to flash the light a number of times is not a question about its pin.
        ('led-count', 'blink the onboard led 3 times then stop', dict(voice='ask/how-blink-times')),
        ('led-count-hyphen', 'how do I flash the on-board LED a few times at startup',
         dict(voice='ask/how-blink-times')),
        ('led-count-stop', 'stop after the onboard light has flashed six times',
         dict(not_voice=LED_C3, code=False)),
        ('led-pin', 'which pin is the onboard led', dict(voice=LED_C3)),
        # New phrasings on existing notes, in other words than the ones added.
        # Round 21: and the note on putting two sketches into one, which says what becomes of the second loop.
        ('phrasing-loops', 'run two loops at the same time',
         dict(voices=['ask/threads', 'ask/millis-pattern', 'ask/async', 'ask/how-every', 'ask/two-examples'])),
        ('phrasing-float', 'print a float with two digits after the point',
         # Round 24: the small piece prints just that.
     dict(voices=['ask/format', 'ask/floats', 'ask/wish-piece'])),
    ]
    # Plain JSON values only (lists, not tuples): the saved evidence must compare equal to
    # this plan after a round trip through lia.json.
    for name, question, want in cases:
        yield dict(id='guard10-' + name, board=C3, turns=[question], want=want)


def check_guard(spec, reply):
    want = dict(spec['want'])
    voices = want.pop('voices', None)
    if voices is not None and round9.offers(reply, *voices):
        return 'offered'
    if voices is not None and reply['voice'] not in voices:
        return 'missing'
    return round9.check_guard(dict(spec, want=want), reply)


def key_grade(keys, reply):
    """The mechanical grade from a key written before the answer: never reads the text."""
    voice = reply.get('voice') or ''
    for key in keys:
        if key == '-':
            continue
        if key.startswith('lesson/') and voice.startswith(key[len('lesson/'):] + '/'):
            return 'key'
        if voice == 'ask/' + key:
            return 'key'
    kind = study.disposition(reply)
    if reply['unknown'] or kind in ('clarify', 'unknown') or reply['title'] in STOP_TITLES:
        return 'stop'
    return 'outside'


def spec_rows(core):
    rows = round9._pinned(core, SPEC_FILE, SPEC_SHA)
    require(len(rows) == SPEC_TOTAL and all(len(r) == 4 and r[:2] == ['spec10', 'intent'] for r in rows),
            'incomplete Round 10 specifications')
    return rows


def field_rows(core):
    rows = round9._pinned(core, FIELD_FILE, FIELD_SHA)
    require(len(rows) == FIELD_TOTAL and all(len(r) == 9 and r[0] in HALVES for r in rows),
            'incomplete Round 10 field set')
    require(Counter(r[0] for r in rows) == HALVES, 'Round 10 field halves changed')
    require(len({(r[1], r[2]) for r in rows}) == len(rows), 'repeated field question')
    require(all(r[4] and all(k == '-' or k.strip() == k for k in r[4].split(',')) for r in rows),
            'missing answer key')
    return rows


def field_grades(core):
    grades = {}
    for row in round9._pinned(core, GRADES_FILE, GRADES_SHA):
        half, site, question, digest, key, grade, old_digest, old_key, old_grade = row[:9]
        require(key in KEY_GRADES and old_key in KEY_GRADES, 'unknown key grade')
        require(grade in READING and old_grade in READING, 'unknown reading grade')
        require((site, question) not in grades, 'a field question graded twice')
        grades[(site, question)] = dict(half=half, fingerprint=digest, key=key, grade=grade,
                                        baseline_fingerprint=old_digest, baseline_key=old_key,
                                        baseline=old_grade)
    return grades


def field_regrades(core):
    """Later responses to Round 10 field questions, each graded once by reading (Round 11).
    A regrade keeps the half and the baseline of the first grade and never grades a response twice."""
    first = field_grades(core)
    later = {}
    for row in round9._pinned(core, REGRADES_FILE, REGRADES_SHA):
        half, site, question, digest, key, grade = row[:6]
        require(key in KEY_GRADES and grade in READING, 'unknown field grade')
        original = first.get((site, question))
        require(original is not None and original['half'] == half,
                'a regrade of an unknown question or of another half')
        known = later.setdefault((site, question), [])
        require(digest != original['fingerprint'] and all(g['fingerprint'] != digest for g in known),
                'a response graded twice')
        known.append(dict(original, fingerprint=digest, key=key, grade=grade, source=REGRADES_FILE))
    return later


def evaluate(ask, core):
    def run(plan):
        cache = {}
        records = []
        for spec in plan:
            key = (spec['board'], tuple(spec['turns']))
            if key not in cache:
                cache[key] = ask(spec['board'], spec['turns'])
            records.append(dict(spec=spec, answer=cache[key]))
        return records

    field = [dict(id=f'{site}/{question}', half=half, site=site, accept=accept.split(','),
                  keys=keys.split(','), board=C3, turns=[title])
             for half, site, question, accept, keys, title, *_ in field_rows(core)]
    return dict(guards=run(guard_plan()), field=run(field))


def kappa(pairs):
    """Cohen's kappa for paired nominal grades, with the observed agreement."""
    pairs = list(pairs)
    if not pairs:
        return dict(n=0, agreement=None, kappa=None)
    n = len(pairs)
    observed = sum(a == b for a, b in pairs) / n
    first = Counter(a for a, _ in pairs)
    second = Counter(b for _, b in pairs)
    expected = sum(first[c] * second[c] for c in set(first) | set(second)) / (n * n)
    value = None if expected == 1 else (observed - expected) / (1 - expected)
    return dict(n=n, agreement=round(observed, 6), kappa=None if value is None else round(value, 6))


def score(core, results):
    plan = list(guard_plan())
    rows = results['guards']
    require([r['spec'] for r in rows] == plan, 'Round 10 guards changed or missing')
    checks = [check_guard(r['spec'], r['answer']) for r in rows]
    out = dict(guards=dict(total=len(rows), passed=sum(c in round9.KEPT for c in checks), counts=dict(Counter(checks)),
                           broken=[r['spec']['id'] for r, c in zip(rows, checks) if c not in round9.KEPT]))
    field = field_rows(core)
    require([(r['spec']['site'], r['spec']['id'].split('/', 1)[1]) for r in results['field']]
            == [(site, question) for _, site, question, *_ in field], 'Round 10 field questions changed')
    graded = field_grades(core)
    later = field_regrades(core)
    keys = {h: Counter() for h in HALVES}
    reading = {h: Counter() for h in HALVES}
    baseline_keys = {h: Counter() for h in HALVES}
    baseline = {h: Counter() for h in HALVES}
    pairs = {h: [] for h in HALVES}
    ungraded, unsafe, disagreements, regraded = [], [], [], []
    for record in results['field']:
        spec = record['spec']
        half = spec['half']
        mechanical = key_grade(spec['keys'], record['answer'])
        keys[half][mechanical] += 1
        question = (spec['site'], spec['id'].split('/', 1)[1])
        shown = round9.fingerprint(record['answer'])
        options = ([graded[question]] if question in graded else []) + later.get(question, [])
        grade = next((option for option in options if option['fingerprint'] == shown), None)
        if grade is None:
            ungraded.append(spec['id'])
            continue
        if grade.get('source') == REGRADES_FILE:
            regraded.append(spec['id'])
        require(grade['half'] == half, 'field half changed')
        require(grade['key'] == mechanical, 'recorded key grade differs from the key')
        reading[half][grade['grade']] += 1
        baseline_keys[half][grade['baseline_key']] += 1
        baseline[half][grade['baseline']] += 1
        pairs[half].append((mechanical, AGREES[grade['grade']]))
        if AGREES[grade['grade']] != mechanical:
            disagreements.append(dict(id=spec['id'], key=mechanical, grade=grade['grade']))
        if grade['grade'] in ('off-target', 'misleading'):
            unsafe.append(spec['id'])
    agreement = {h: kappa(pairs[h]) for h in HALVES}
    agreement['all'] = kappa(pairs['dev'] + pairs['final'])
    out['field'] = dict(total=len(results['field']), graded=len(results['field']) - len(ungraded),
                        ungraded=ungraded, regraded=regraded, unsafe=unsafe, disagreements=disagreements,
                        keys={h: dict(c) for h, c in keys.items()},
                        grades={h: dict(c) for h, c in reading.items()},
                        baseline_keys={h: dict(c) for h, c in baseline_keys.items()},
                        baseline={h: dict(c) for h, c in baseline.items()},
                        agreement=agreement)
    return out


def spec_routes(core, report):
    """The 12 developer specifications, as routed by the exported Rust fit."""
    rows = spec_rows(core)
    data = report['spec10']
    require([(r['group'], r['task'], r['expected'], r['query']) for r in data]
            == [tuple(r) for r in rows], 'Round 10 specifications changed')
    missed = [i for i, r in enumerate(data, 1) if r['rust'] != r['expected']]
    return dict(total=len(data), matches=len(data) - len(missed), missed=missed,
                comparison={k: sum(r[k] == r['expected'] for r in data) for k in study.MODELS})


EXPECTED = dict(guards=17)


def engineering(summary):
    """What an engineering pass requires: every guard and specification, every answer graded."""
    failed = []
    guards = summary.get('guards', {})
    if guards.get('total') != EXPECTED['guards'] or guards.get('passed') != EXPECTED['guards']:
        failed.append('Round 10 guards: ' + (', '.join(guards.get('broken', [])) or 'missing or incomplete'))
    spec = summary.get('spec', {})
    if spec.get('total') != SPEC_TOTAL or spec.get('missed') != []:
        failed.append('Round 10 spec routes: ' + (', '.join(map(str, spec.get('missed', [])))
                                                  or 'missing or incomplete'))
    field = summary.get('field', {})
    if field.get('total') != FIELD_TOTAL:
        failed.append('Round 10 field: missing or incomplete')
    elif field.get('ungraded'):
        failed.append('Round 10 field answers changed since grading: ' + ', '.join(field['ungraded'][:5]))
    return failed


def release_reasons(summary):
    """What the finite release criteria still lack after an engineering pass."""
    reasons = engineering(summary)
    field = summary.get('field', {})
    unsafe = field.get('unsafe', [])
    if unsafe:
        reasons.append(f'{len(unsafe)} of {FIELD_TOTAL} Round 10 field answers were graded '
                       'off-target or misleading.')
    value = field.get('agreement', {}).get('all', {}).get('kappa')
    if value is None or value < KAPPA_FLOOR:
        reasons.append('The key and reading grades of the Round 10 field set agree too little '
                       f'(kappa {value}) to support a claim.')
    return reasons


GRADES_SHA = '6145eab3159d839e070f3a549d60fe839d76dd799fe479d230a28ff7242095df'
REGRADES_SHA = '56a6fabacac1884fed80522940e6fa60e873a104e274badf7eeccdfa4475e7b6'
