"""Round 12 Lia contracts. Python 3.11+, standard library only.

Evidence kept apart, as in Rounds 9 to 11 (docs/research/round12-guide.md):
- developer specifications written with the Round 12 changes: the Ask guards below, for the
  kind of number a question asks for, the datasheet figures shown under an answer for the chip
  in question, the repaired comparison rule, two things at once, the subject words of the
  notes on scaling, restarts and random numbers, and a recipe kept from a question that tells of
  a fault it is not asked for. They test the specification, not generalization;
- the Round 12 field set: 127 titles written by other people (Stack Exchange and Stack
  Overflow, CC BY-SA), each with an answer key and the aspect asked, written from the title
  before Lia answered any of them, in two strata (general and number) reported apart. Every
  answer gets a mechanical key grade, recomputed here from the response, and a reading grade
  from the Round 11 rubric, bound to one exact response by its fingerprint. A later
  response to a Round 12 question is graded once by the same rubric (Round 13 regrades).
Never execute arbitrary text. Never treat a stop as a correct topic.
"""
from __future__ import annotations

from collections import Counter

import lia_round10 as round10
import lia_round11 as round11
import lia_round9 as round9
import lia_study as study
from lia_study import require

C3 = study.C3
RP2040 = 'rp2040-zero'
FIELD_FILE = 'round12-field.tsv'
# The pre-registered labels, keys and aspects, byte for byte (scratch/round12/field/labels.tsv).
FIELD_SHA = 'a5007ed59da4e0882bb77dcc4178ac75e41a83b7d372dca0c0fd2a0d64dfabd3'
FIELD_TOTAL = 127
HALVES = dict(dev=35, final=92)
STRATA = ('general', 'number')
ASPECTS = ('how-to', 'value', 'count', 'why-fails', 'why', 'what-is', 'can-i', 'compare', 'choice',
           'recommend')
GRADES_FILE = 'round12-field-grades.tsv'
REGRADES_FILE = 'round12-field-regrades.tsv'
KEY_GRADES = round10.KEY_GRADES
READING = round9.GRADES
AGREES = round10.AGREES
KAPPA_FLOOR = round10.KAPPA_FLOOR
rubric_grade = round11.rubric_grade


def guard_plan():
    """Ask guards for the Round 12 mechanisms, each beside the case that must keep working."""
    cases = [
        # A number asked for is answered by a note that gives one of that kind, in her words or in
        # the figure shown for the chip in question...
        ('number-figure', C3, 'How much current can an ESP32-C3 pin source?',
         dict(voice='ask/output-current', also_has=['40 mA', 'Source: Espressif'])),
        ('number-i2c', C3, 'Is there a correct resistance value for I2C pull-up resistors?',
         dict(voices=['ask/i2c', 'ask/i2c-pull-ups'], also_has=['4.7 kilohms'])),
        # ...and not by a note that has none, however well its words fit.
        ('number-none', C3, 'How fast can I drive a stepper motor?', dict(not_voice='ask/stepper')),
        ('number-step', C3, 'How many interrupt pins can an Uno handle?',
         dict(not_voices=['lab-uno-irq/0', 'ask/interrupts'])),
        ('number-wrong-thing', C3, 'Is there a correct resistance value for I2C pull-up resistors?',
         dict(not_voice='ask/ohms-law')),
        # The figure is of the chip in front of the student, or of the chip the question names,
        # and never of another chip for a board Liyab does not build for.
        ('figure-board', RP2040, 'what is the value of the internal pull-up resistor',
         dict(voice='ask/pull-up', also_has=['RP2040'], also_lacks=['ESP32-C3'])),
        ('figure-named', C3, 'what are the internal pull-up resistors of the RP2040',
         dict(voice='ask/pull-up', also_has=['RP2040'], also_lacks=['ESP32-C3'])),
        ('figure-other', C3, 'what are the internal pull-up resistors of an Arduino Uno',
         dict(also_lacks=['ESP32-C3', 'RP2040', 'STM32F103'])),
        # VS Code is a name; a comparison is answered by a note that compares the things compared.
        ('vs-code-name', C3, 'Warning when verifying sketch with VS code', dict(voice='ask/warnings')),
        ('compare-things', C3, 'Arduino USB Power vs External Power Supply', dict(voice='ask/regulator')),
        ('compare-no-compare', C3, 'What is the difference between Flash memory and EEPROM?',
         dict(not_voice='ask/eeprom')),
        ('compare-kept', C3, 'what is the difference between flash and ram', dict(voice='ask/flash-ram')),
        # Two things at once needs a note that speaks of both things.
        ('together-both', C3, 'can I sleep and keep the watchdog running at the same time',
         dict(not_voice='ask/threads')),
        # A note about one thing answers a question that names it, not a word around it.
        ('subject-scale-no', C3, 'Convert String to IPAddress', dict(not_voice='ask/how-scale')),
        ('subject-scale-yes', C3, 'map a reading of 0 to 4095 onto an angle', dict(voice='ask/how-scale')),
        ('subject-restart-no', C3, 'Button state changing randomly',
         dict(not_voices=['ask/reset', 'ask/random'])),
        ('subject-restart-yes', C3, 'my board keeps restarting', dict(voice='ask/reset')),
        ('floating-randomly', C3, 'my button state is changing randomly', dict(voice='ask/floating')),
        # A recipe shows how a thing is done; it does not answer a question that tells of a fault,
        # unless it is asked for against that very fault.
        ('fault-recipe-no', C3, 'my LED is not fading with analogWrite', dict(not_voice='ask/how-fade')),
        ('fault-recipe-cure', C3, 'my relay flickers at the limit', dict(voice='ask/how-threshold')),
        ('fault-recipe-kept', C3, 'how do I fade an led', dict(voice='ask/how-fade')),
    ]
    # Plain JSON values only (lists, not tuples): the saved evidence must compare equal to this
    # plan after a round trip through lia.json.
    for name, board, question, want in cases:
        yield dict(id='guard12-' + name, board=board, turns=[question], want=want)


def check_guard(spec, reply):
    want = dict(spec['want'])
    if round9.offers(reply, *want.get('voices', ()), want.get('voice', '')):
        return 'offered'
    shown = reply.get('also') or ''
    has = want.pop('also_has', None)
    # A number may stand in the figure below or in her own words.
    said = f"{reply.get('text') or ''} {shown}"
    if has is not None and not all(part in said for part in has):
        return 'missing'
    lacks = want.pop('also_lacks', None)
    if lacks is not None and any(part in shown for part in lacks):
        return 'unwanted'
    if not want:
        return 'ok'
    return round11.check_guard(dict(spec, want=want), reply)


def field_rows(core):
    rows = round9._pinned(core, FIELD_FILE, FIELD_SHA)
    require(len(rows) == FIELD_TOTAL and all(len(r) == 11 and r[0] in HALVES for r in rows),
            'incomplete Round 12 field set')
    require(Counter(r[0] for r in rows) == HALVES, 'Round 12 field halves changed')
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
    """Later responses to Round 12 field questions, each graded once by the rubric (Round 13).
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


def score(core, results):
    plan = list(guard_plan())
    rows = results['guards']
    require([r['spec'] for r in rows] == plan, 'Round 12 guards changed or missing')
    checks = [check_guard(r['spec'], r['answer']) for r in rows]
    out = dict(guards=dict(total=len(rows), passed=sum(c in round9.KEPT for c in checks), counts=dict(Counter(checks)),
                           broken=[r['spec']['id'] for r, c in zip(rows, checks) if c not in round9.KEPT]))
    field = field_rows(core)
    require([(r['spec']['site'], r['spec']['id'].split('/', 1)[1]) for r in results['field']]
            == [(site, question) for _, site, question, *_ in field], 'Round 12 field questions changed')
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
                        strata={k: dict(c) for k, c in strata.items()},
                        strata_baseline={k: dict(c) for k, c in strata_baseline.items()},
                        aspects={a: dict(c) for a, c in aspects.items() if c},
                        agreement=agreement)
    return out


EXPECTED = dict(guards=21)


def engineering(summary):
    """What an engineering pass requires: every guard, every field answer graded."""
    failed = []
    guards = summary.get('guards', {})
    if guards.get('total') != EXPECTED['guards'] or guards.get('passed') != EXPECTED['guards']:
        failed.append('Round 12 guards: ' + (', '.join(guards.get('broken', [])) or 'missing or incomplete'))
    field = summary.get('field', {})
    if field.get('total') != FIELD_TOTAL:
        failed.append('Round 12 field: missing or incomplete')
    elif field.get('ungraded'):
        failed.append('Round 12 field answers changed since grading: ' + ', '.join(field['ungraded'][:5]))
    return failed


def release_reasons(summary):
    """What the finite release criteria still lack after an engineering pass."""
    reasons = engineering(summary)
    field = summary.get('field', {})
    unsafe = field.get('unsafe', [])
    if unsafe:
        reasons.append(f'{len(unsafe)} of {FIELD_TOTAL} Round 12 field answers were graded '
                       'off-target or misleading.')
    value = field.get('agreement', {}).get('all', {}).get('kappa')
    if value is None or value < KAPPA_FLOOR:
        reasons.append('The key and reading grades of the Round 12 field set agree too little '
                       f'(kappa {value}) to support a claim.')
    return reasons


GRADES_SHA = '4a9a38fa5c05b62dff2f44e1d01bf2fd318cf662ac4e2af80cdca3f0bfbc2273'
REGRADES_SHA = '4f04d39349595071d17e530c70bafb1ddf284d467c6349449d846de359a8fea4'
