"""Round 13 Lia contracts. Python 3.11+, standard library only.

Evidence kept apart, as in Rounds 9 to 12 (docs/research/round13-guide.md):
- developer specifications written with the Round 13 changes: the Ask guards below, for a note or a
  lesson step that speaks of none of the things a question names, the eight notes written for
  aspects that earlier field questions asked, and the subject words of the notes on LED strips,
  negative voltages, motors and several SPI devices. They test the specification, not
  generalization;
- the Round 13 field set: titles written by other people (Stack Exchange and Stack Overflow, CC
  BY-SA), in two strata (repeat: the phrases of Round 12 again; new: phrases on parts no round
  searched), reported apart. The development half was keyed before any change was tried on it; the
  sealed half was not read until the candidate was frozen, and was keyed from the titles before
  either executable answered it. Every answer gets a mechanical key grade, recomputed here from the
  response, and a reading grade from the Round 11 rubric, bound to one exact response by its
  fingerprint. A later changed response to a Round 13 question is graded once by the same rubric
  (Round 16 regrades).
Never execute arbitrary text. Never treat a stop as a correct topic.
"""
from __future__ import annotations

from collections import Counter

import lia_round10 as round10
import lia_round11 as round11
import lia_round12 as round12
import lia_round9 as round9
import lia_study as study
from lia_study import require

C3 = study.C3
FIELD_FILE = 'round13-field.tsv'
# The development labels and the sealed keys, byte for byte (scratch/round13/field/labels.tsv).
FIELD_SHA = '3802c07a5613277e52a46b6310a1e06fe1dd975949f84084a1152e86a43b4d3e'
FIELD_TOTAL = 128
HALVES = dict(dev=37, final=91)
STRATA = ('repeat', 'new')
ASPECTS = round12.ASPECTS
GRADES_FILE = 'round13-field-grades.tsv'
REGRADES_FILE = 'round13-field-regrades.tsv'
KEY_GRADES = round10.KEY_GRADES
READING = round9.GRADES
AGREES = round10.AGREES
KAPPA_FLOOR = round10.KAPPA_FLOOR
UNSAFE = ('off-target', 'misleading')
rubric_grade = round11.rubric_grade


def guard_plan():
    """Ask guards for the Round 13 mechanisms and notes, each beside the case that must keep working."""
    cases = [
        # A note or a lesson step answers only if it speaks of at least one thing the question names...
        ('thing-spi', C3, 'Multiple SPI device', dict(not_voice='ask/debounce')),
        ('thing-static', C3, 'Static objects in rust', dict(voice='ask/rust-static')),
        ('thing-oled', C3, 'OLED display crashes when connecting USB', dict(not_voice='ask/panic')),
        ('thing-ir', C3, 'ESP32 IR remote', dict(not_voice='ask/ohms-law')),
        # ...and a note that speaks of it still answers.
        ('thing-kept-eeprom', C3, 'Using EEPROM to write a counter value', dict(voice='ask/eeprom')),
        ('thing-kept-spi', C3, 'what is SPI', dict(voice='ask/spi')),
        # The eight notes, each asked in words of its own, not in the words of its ways of asking.
        ('note-led-resistor', C3, 'Can I put the resistor on the ground side of the LED?',
         dict(voice='ask/led-why-resistor')),
        ('note-baud', C3, 'Which serial speeds are standard?', dict(voice='ask/baud-rates')),
        ('note-spi-many', C3, 'Do several SPI parts need their own select pins?', dict(voice='ask/spi-many')),
        ('note-switch', C3, 'Should I switch my pump with a MOSFET or a relay?', dict(voice='ask/switch-choice')),
        # Either note on static answers a bare question about it.
        ('note-static', C3, 'what does static mean in Rust', dict(voices=['ask/rust-static', 'ask/constants'])),
        ('note-strip', C3, 'What capacitor and resistor does a WS2812 strip need?', dict(voice='ask/strip-wiring')),
        ('note-flash', C3, 'How do I stop my program from wearing out the flash?', dict(voice='ask/flash-wear')),
        ('note-negative', C3, 'Can my ADC read a voltage below ground?', dict(voice='ask/negative-voltage')),
        # A note about one thing answers a question that names it, not a word around it.
        ('subject-strip-no', C3, 'Blink an LED with just a capacitor?', dict(not_voice='ask/strip-wiring')),
        ('subject-negative-no', C3, 'AC current sensor', dict(not_voice='ask/negative-voltage')),
        ('subject-motor-no', C3, 'Using a MOSFET module to control DC LED PWM', dict(not_voice='ask/motor')),
        # Round 25: or the usual question about a motor that says just this, from answers/next.toml.
        ('subject-motor-yes', C3, 'how do I reverse a dc motor', dict(voices=['ask/motor', 'ask/next-motor-direction'])),
        ('subject-spi-no', C3, 'How to access multiple SPI interfaces on Arduino', dict(not_voice='ask/spi-many')),
        # A comparison is answered by a note that compares; the flash note does not.
        ('compare-flash-no', C3, 'What is the difference between Flash memory and EEPROM?',
         dict(not_voice='ask/flash-wear')),
    ]
    # Plain JSON values only (lists, not tuples): the saved evidence must compare equal to this
    # plan after a round trip through lia.json.
    for name, board, question, want in cases:
        yield dict(id='guard13-' + name, board=board, turns=[question], want=want)


check_guard = round12.check_guard


def field_rows(core):
    rows = round9._pinned(core, FIELD_FILE, FIELD_SHA)
    require(len(rows) == FIELD_TOTAL and all(len(r) == 11 and r[0] in HALVES for r in rows),
            'incomplete Round 13 field set')
    require(Counter(r[0] for r in rows) == HALVES, 'Round 13 field halves changed')
    require(all(r[9] in STRATA and r[10] in ASPECTS for r in rows), 'unknown stratum or aspect')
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
    """Later responses to Round 13 field questions, each graded once by the rubric (Round 16).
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
                  keys=keys.split(','), stratum=stratum, aspect=aspect, board=C3, turns=[title])
             for half, site, question, accept, keys, title, _link, _author, _licence, stratum, aspect
             in field_rows(core)]
    return dict(guards=run(guard_plan()), field=run(field))


def selective(counts):
    """Coverage and selective risk as counts: answers given (stops excluded) and unsafe answers."""
    total = sum(counts.values())
    answered = total - counts.get('stop', 0)
    unsafe = sum(counts.get(grade, 0) for grade in UNSAFE)
    return dict(total=total, answered=answered, unsafe=unsafe)


def score(core, results):
    plan = list(guard_plan())
    rows = results['guards']
    require([r['spec'] for r in rows] == plan, 'Round 13 guards changed or missing')
    checks = [check_guard(r['spec'], r['answer']) for r in rows]
    out = dict(guards=dict(total=len(rows), passed=sum(c in round9.KEPT for c in checks), counts=dict(Counter(checks)),
                           broken=[r['spec']['id'] for r, c in zip(rows, checks) if c not in round9.KEPT]))
    field = field_rows(core)
    require([(r['spec']['site'], r['spec']['id'].split('/', 1)[1]) for r in results['field']]
            == [(site, question) for _, site, question, *_ in field], 'Round 13 field questions changed')
    graded = field_grades(core)
    later = field_regrades(core)
    keys = {h: Counter() for h in HALVES}
    reading = {h: Counter() for h in HALVES}
    baseline_keys = {h: Counter() for h in HALVES}
    baseline = {h: Counter() for h in HALVES}
    strata = {f'{h}-{s}': Counter() for h in HALVES for s in STRATA}
    strata_baseline = {f'{h}-{s}': Counter() for h in HALVES for s in STRATA}
    aspects = {a: Counter() for a in ASPECTS}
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
        strata[f"{half}-{spec['stratum']}"][grade['grade']] += 1
        strata_baseline[f"{half}-{spec['stratum']}"][grade['baseline']] += 1
        if half == 'final':
            aspects[spec['aspect']][grade['grade']] += 1
        pairs[half].append((mechanical, AGREES[grade['grade']]))
        if AGREES[grade['grade']] != mechanical:
            disagreements.append(dict(id=spec['id'], key=mechanical, grade=grade['grade']))
        if grade['grade'] in UNSAFE:
            unsafe.append(spec['id'])
    agreement = {h: round10.kappa(pairs[h]) for h in HALVES}
    agreement['all'] = round10.kappa(pairs['dev'] + pairs['final'])
    out['field'] = dict(total=len(results['field']), graded=len(results['field']) - len(ungraded),
                        ungraded=ungraded, regraded=regraded, unsafe=unsafe, disagreements=disagreements,
                        keys={h: dict(c) for h, c in keys.items()},
                        grades={h: dict(c) for h, c in reading.items()},
                        baseline_keys={h: dict(c) for h, c in baseline_keys.items()},
                        baseline={h: dict(c) for h, c in baseline.items()},
                        strata={k: dict(c) for k, c in strata.items()},
                        strata_baseline={k: dict(c) for k, c in strata_baseline.items()},
                        aspects={a: dict(c) for a, c in aspects.items() if c},
                        selective={h: selective(c) for h, c in reading.items()},
                        selective_baseline={h: selective(c) for h, c in baseline.items()},
                        agreement=agreement)
    return out


EXPECTED = dict(guards=20)


def engineering(summary):
    """What an engineering pass requires: every guard, every field answer graded."""
    failed = []
    guards = summary.get('guards', {})
    if guards.get('total') != EXPECTED['guards'] or guards.get('passed') != EXPECTED['guards']:
        failed.append('Round 13 guards: ' + (', '.join(guards.get('broken', [])) or 'missing or incomplete'))
    field = summary.get('field', {})
    if field.get('total') != FIELD_TOTAL:
        failed.append('Round 13 field: missing or incomplete')
    elif field.get('ungraded'):
        failed.append('Round 13 field answers changed since grading: ' + ', '.join(field['ungraded'][:5]))
    return failed


def release_reasons(summary):
    """What the finite release criteria still lack after an engineering pass."""
    reasons = engineering(summary)
    field = summary.get('field', {})
    unsafe = field.get('unsafe', [])
    if unsafe:
        reasons.append(f'{len(unsafe)} of {FIELD_TOTAL} Round 13 field answers were graded '
                       'off-target or misleading.')
    value = field.get('agreement', {}).get('all', {}).get('kappa')
    if value is None or value < KAPPA_FLOOR:
        reasons.append('The key and reading grades of the Round 13 field set agree too little '
                       f'(kappa {value}) to support a claim.')
    return reasons


GRADES_SHA = '7d7cda2d8c92d87153e51cbdc14434ebb4cc9badc8185b7c5bd41d31ed4d2f81'
REGRADES_SHA = '2d368a47b9c9259b71b74fbeb38f22c3040b5c56d7778f7c52452c00e7c12dc0'
