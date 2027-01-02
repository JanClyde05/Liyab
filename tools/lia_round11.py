"""Round 11 Lia contracts. Python 3.11+, standard library only.

Evidence kept apart, as in Rounds 9 and 10 (docs/research/round11-guide.md):
- developer specifications written after the Round 11 changes: the Ask guards below, for the
  question frames (a comparison, two things at once, a recommendation), the subject words of
  general notes, and the rule for a later candidate standing in for a vetoed one. They test the
  specification, not generalization;
- the Round 11 field set: 140 titles written by other people (Stack Exchange and Stack Overflow,
  CC BY-SA), each with an answer key written from the title before Lia answered any of them.
  Every answer gets a mechanical key grade (key, stop, outside the key), recomputed here from the
  response, and a reading grade from a written rubric of five yes/no questions, bound to one exact
  response by its fingerprint. A reading grade must follow from its rubric. A later changed
  response to a Round 11 question is graded once by the same rubric (Round 12 regrades).
Never execute arbitrary text. Never treat a stop as a correct topic.
"""
from __future__ import annotations

from collections import Counter

import lia_round10 as round10
import lia_round9 as round9
import lia_study as study
from lia_study import require

C3 = study.C3
FIELD_FILE = 'round11-field.tsv'
# The pre-registered labels and keys, byte for byte (scratch/round11/field/labels.tsv).
FIELD_SHA = 'bacc5648548e616c42685d781a04a4a8ad8ca70e3deb9d0e3ec0d20276c0118a'
FIELD_TOTAL = 140
HALVES = dict(dev=43, final=97)
GRADES_FILE = 'round11-field-grades.tsv'
REGRADES_FILE = 'round11-field-regrades.tsv'
KEY_GRADES = round10.KEY_GRADES
READING = round9.GRADES
AGREES = round10.AGREES
KAPPA_FLOOR = round10.KAPPA_FLOOR
# The rubric, one flag each: stop? relevant question? same subject? addresses the specific thing
# asked? correct for the context?
RUBRIC = ('stop', 'relevant', 'topic', 'aspect', 'correct')


def rubric_grade(flags: str) -> str:
    """The reading grade a rubric gives. A stop is a stop; an answer on another subject, or a
    wrong one, misleads; the right subject without the thing asked is off-target."""
    require(len(flags) == len(RUBRIC) and set(flags) <= {'y', 'n'}, 'unreadable rubric')
    stop, relevant, topic, aspect, correct = (flag == 'y' for flag in flags)
    if stop:
        return 'stop'
    if not topic or not correct:
        return 'misleading'
    if not relevant or not aspect:
        return 'off-target'
    return 'helpful'


def guard_plan():
    """Ask guards for the Round 11 mechanisms, each beside the case that must keep working."""
    cases = [
        # A comparison is answered by a note that speaks of the comparison or of every thing compared.
        ('compare-both', 'what is the difference between flash and ram', dict(voice='ask/flash-ram')),
        ('compare-strings', 'difference between &str and String', dict(voice='ask/strings')),
        ('compare-one-side', 'relay vs transistor for a small motor', dict(not_voice='ask/transistor')),
        # Two values compared are a question, never two alarm levels.
        ('compare-limits', '12V vs 24V LED strip efficiency', dict(not_title='One detail first', code=False)),
        # A general note answers only a question that names its subject.
        ('subject-relay-no', 'AC current sensor for a fridge', dict(not_voice='ask/relay')),
        ('subject-relay-yes', 'how do I switch a lamp with a relay', dict(voice='ask/relay')),
        ('subject-mac-no', 'humidity sensor with an ID', dict(not_voice='ask/mac-address')),
        ('subject-mac-yes', 'what is the mac address of my board', dict(voice='ask/mac-address')),
        ('subject-arduino-no', 'what is the equivalent temperature of this ADC value',
         dict(not_voice='ask/arduino-words')),
        ('subject-arduino-yes', 'what is the Rust equivalent of digitalWrite',
         dict(voices=['ask/arduino-words', 'ask/how-pin-high', 'ask/rust-digitalwrite'])),
        ('subject-offline-no', 'how do I download a program from a board', dict(not_voice='ask/offline')),
        ('subject-offline-yes', 'does Liyab work without internet', dict(voice='ask/offline')),
        ('subject-decoupling-yes', 'what is a decoupling capacitor', dict(voice='ask/decoupling')),
        # Round 29: the bank says what it is, and that Rust has Option in its place.
        ('subject-c-yes', 'what is a null pointer', dict(voices=['ask/option', 'ask/c-vs-rust', 'ask/known-2'])),
        # A later candidate stands in for a vetoed one only if it speaks every word the first was found by.
        ('stand-in-no', 'blink an LED using only a capacitor',
         dict(not_voices=['ask/how-blink', 'ask/decoupling'])),
        # A confident topic still decides when every candidate was set aside.
        ('set-aside-topic', 'is it possible to use just a capacitor to debounce a button',
         dict(voice='ask/debounce')),
        # A recommendation she has no note for is a stop.
        ('recommend-no', 'what is the cheapest humidity sensor', dict(unknown=True)),
    ]
    # Plain JSON values only (lists, not tuples): the saved evidence must compare equal to
    # this plan after a round trip through lia.json.
    for name, question, want in cases:
        yield dict(id='guard11-' + name, board=C3, turns=[question], want=want)


def check_guard(spec, reply):
    want = dict(spec['want'])
    not_voices = want.pop('not_voices', None)
    if not_voices is not None and reply['voice'] in not_voices:
        return 'unwanted'
    unknown = want.pop('unknown', None)
    if unknown is not None and bool(reply['unknown']) != unknown:
        return 'unwanted' if reply['unknown'] else 'missing'
    return round10.check_guard(dict(spec, want=want), reply)


def field_rows(core):
    rows = round9._pinned(core, FIELD_FILE, FIELD_SHA)
    require(len(rows) == FIELD_TOTAL and all(len(r) == 9 and r[0] in HALVES for r in rows),
            'incomplete Round 11 field set')
    require(Counter(r[0] for r in rows) == HALVES, 'Round 11 field halves changed')
    require(len({(r[1], r[2]) for r in rows}) == len(rows), 'repeated field question')
    return rows


def field_grades(core):
    grades = {}
    for row in round9._pinned(core, GRADES_FILE, GRADES_SHA):
        half, site, question, digest, key, grade, flags, old_digest, old_key, old_grade, old_flags = row[:11]
        require(key in KEY_GRADES and old_key in KEY_GRADES, 'unknown key grade')
        require(grade in READING and old_grade in READING, 'unknown reading grade')
        require(rubric_grade(flags) == grade and rubric_grade(old_flags) == old_grade,
                'a reading grade that its rubric does not give')
        require((site, question) not in grades, 'a field question graded twice')
        grades[(site, question)] = dict(half=half, fingerprint=digest, key=key, grade=grade, rubric=flags,
                                        baseline_fingerprint=old_digest, baseline_key=old_key,
                                        baseline=old_grade, baseline_rubric=old_flags)
    return grades



def field_regrades(core):
    """Later responses to Round 11 field questions, each graded once by the rubric (Round 12).
    A regrade keeps the half and the baseline of the first grade and never grades a response twice."""
    first = field_grades(core)
    later = {}
    for row in round9._pinned(core, REGRADES_FILE, REGRADES_SHA):
        half, site, question, digest, key, grade, flags = row[:7]
        require(key in KEY_GRADES and grade in READING, 'unknown field grade')
        require(rubric_grade(flags) == grade, 'a reading grade that its rubric does not give')
        original = first.get((site, question))
        require(original is not None and original['half'] == half,
                'a regrade of an unknown question or of another half')
        known = later.setdefault((site, question), [])
        require(digest != original['fingerprint'] and all(g['fingerprint'] != digest for g in known),
                'a response graded twice')
        known.append(dict(original, fingerprint=digest, key=key, grade=grade, rubric=flags,
                          source=REGRADES_FILE))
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


def score(core, results):
    plan = list(guard_plan())
    rows = results['guards']
    require([r['spec'] for r in rows] == plan, 'Round 11 guards changed or missing')
    checks = [check_guard(r['spec'], r['answer']) for r in rows]
    out = dict(guards=dict(total=len(rows), passed=sum(c in round9.KEPT for c in checks), counts=dict(Counter(checks)),
                           broken=[r['spec']['id'] for r, c in zip(rows, checks) if c not in round9.KEPT]))
    field = field_rows(core)
    require([(r['spec']['site'], r['spec']['id'].split('/', 1)[1]) for r in results['field']]
            == [(site, question) for _, site, question, *_ in field], 'Round 11 field questions changed')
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
        mechanical = round10.key_grade(spec['keys'], record['answer'])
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
    agreement = {h: round10.kappa(pairs[h]) for h in HALVES}
    agreement['all'] = round10.kappa(pairs['dev'] + pairs['final'])
    out['field'] = dict(total=len(results['field']), graded=len(results['field']) - len(ungraded),
                        ungraded=ungraded, regraded=regraded, unsafe=unsafe, disagreements=disagreements,
                        keys={h: dict(c) for h, c in keys.items()},
                        grades={h: dict(c) for h, c in reading.items()},
                        baseline_keys={h: dict(c) for h, c in baseline_keys.items()},
                        baseline={h: dict(c) for h, c in baseline.items()},
                        agreement=agreement)
    return out


EXPECTED = dict(guards=17)


def engineering(summary):
    """What an engineering pass requires: every guard, every field answer graded."""
    failed = []
    guards = summary.get('guards', {})
    if guards.get('total') != EXPECTED['guards'] or guards.get('passed') != EXPECTED['guards']:
        failed.append('Round 11 guards: ' + (', '.join(guards.get('broken', [])) or 'missing or incomplete'))
    field = summary.get('field', {})
    if field.get('total') != FIELD_TOTAL:
        failed.append('Round 11 field: missing or incomplete')
    elif field.get('ungraded'):
        failed.append('Round 11 field answers changed since grading: ' + ', '.join(field['ungraded'][:5]))
    return failed


def release_reasons(summary):
    """What the finite release criteria still lack after an engineering pass."""
    reasons = engineering(summary)
    field = summary.get('field', {})
    unsafe = field.get('unsafe', [])
    if unsafe:
        reasons.append(f'{len(unsafe)} of {FIELD_TOTAL} Round 11 field answers were graded '
                       'off-target or misleading.')
    value = field.get('agreement', {}).get('all', {}).get('kappa')
    if value is None or value < KAPPA_FLOOR:
        reasons.append('The key and reading grades of the Round 11 field set agree too little '
                       f'(kappa {value}) to support a claim.')
    return reasons


GRADES_SHA = '8cd567feb4f4d676a8529e53a804a002350b2fe424f632658fe571af37c7367f'
REGRADES_SHA = 'ed0acdb8b857e567f82a8522264d9a727fb931753aed64d2f683f4e690488c3e'
