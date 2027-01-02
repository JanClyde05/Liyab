"""Failure fixtures for the offline verifier. No compiler, editor or device is opened."""

from pathlib import Path
import hashlib
import io
import json
import math
import re
import struct
import tarfile
import tempfile
import unittest
from unittest.mock import patch
import zlib

import check_locks as locks
import lia_study as lia
import lia_reliability as reliability
import lia_numeric as numeric
import lia_round9 as round9
import lia_round10 as round10
import lia_round11 as round11
import lia_round12 as round12
import lia_round13 as round13
import lia_common as common
import lia_asked_for as asked_for
import lia_tables as tables
import lia_formulas as formulas
import lia_pieces as pieces
import lia_strips as strips
import behind_another as behind
import run_words as words
import verify as v


def png(plain=False):
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    header = struct.pack('>IIBBBBB', 32, 16, 8, 2, 0, 0, 0)
    scanlines = b''.join(b'\0' + bytes([0 if plain else n]) * 96 for n in range(16))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header)
            + chunk(b'IDAT', zlib.compress(scanlines)) + chunk(b'IEND', b''))


def perfect_round9():
    full = {name: dict(total=total, passed=total, counts={}, broken=[])
            for name, total in round9.EXPECTED.items()}
    return full | dict(field=dict(total=round9.FIELD_TOTAL, graded=round9.FIELD_TOTAL, ungraded=[], unsafe=[],
                                  grades={}, baseline={}),
                       spec=dict(total=round9.SPEC_TOTAL, matches=round9.SPEC_TOTAL, missed=[], new_misses=[],
                                 comparison={}))


def perfect_round10():
    agreement = dict(n=round10.FIELD_TOTAL, agreement=1.0, kappa=1.0)
    return dict(guards=dict(total=round10.EXPECTED['guards'], passed=round10.EXPECTED['guards'], counts={}, broken=[]),
                field=dict(total=round10.FIELD_TOTAL, graded=round10.FIELD_TOTAL, ungraded=[], unsafe=[],
                           disagreements=[], keys={}, grades={}, baseline_keys={}, baseline={},
                           agreement=dict(dev=agreement, final=agreement, all=agreement)),
                spec=dict(total=round10.SPEC_TOTAL, matches=round10.SPEC_TOTAL, missed=[], comparison={}))


def perfect_round11():
    agreement = dict(n=round11.FIELD_TOTAL, agreement=1.0, kappa=1.0)
    return dict(guards=dict(total=round11.EXPECTED['guards'], passed=round11.EXPECTED['guards'], counts={}, broken=[]),
                field=dict(total=round11.FIELD_TOTAL, graded=round11.FIELD_TOTAL, ungraded=[], unsafe=[],
                           disagreements=[], keys={}, grades={}, baseline_keys={}, baseline={},
                           agreement=dict(dev=agreement, final=agreement, all=agreement)))


def perfect_round12():
    agreement = dict(n=round12.FIELD_TOTAL, agreement=1.0, kappa=1.0)
    return dict(guards=dict(total=round12.EXPECTED['guards'], passed=round12.EXPECTED['guards'], counts={}, broken=[]),
                field=dict(total=round12.FIELD_TOTAL, graded=round12.FIELD_TOTAL, ungraded=[], unsafe=[],
                           disagreements=[], keys={}, grades={}, baseline_keys={}, baseline={}, strata={},
                           strata_baseline={}, aspects={},
                           agreement=dict(dev=agreement, final=agreement, all=agreement)))


def perfect_asked_for():
    return dict(total=asked_for.TOTAL, got=dict(asked_for.KINDS), lost=[])


def perfect_tables():
    return dict(tables.FLOORS)


def perfect_common():
    return dict(total=common.COMMON_TOTAL, counts=dict(right=common.OFTEN), about=dict(right=common.ABOUT),
                talks=dict(right=common.TALKS), stands_for=dict(right=21581 + common.ABOUT + common.TALKS), lost=[])


def perfect_formulas():
    return dict(total=len(list(formulas.cases())), right=len(list(formulas.cases())), kinds={}, wrong=[], left=[])


def perfect_pieces():
    return dict(total=pieces.FEWEST, right=pieces.FEWEST, wrong=[])


def perfect_strips():
    return dict(total=strips.FEWEST, right=strips.FEWEST, wrong=[])


def perfect_round13():
    agreement = dict(n=round13.FIELD_TOTAL, agreement=1.0, kappa=1.0)
    return dict(guards=dict(total=round13.EXPECTED['guards'], passed=round13.EXPECTED['guards'], counts={}, broken=[]),
                field=dict(total=round13.FIELD_TOTAL, graded=round13.FIELD_TOTAL, ungraded=[], unsafe=[],
                           disagreements=[], keys={}, grades={}, baseline_keys={}, baseline={}, strata={},
                           strata_baseline={}, aspects={}, selective={}, selective_baseline={},
                           agreement=dict(dev=agreement, final=agreement, all=agreement)))


class Guardrails(unittest.TestCase):
    def setUp(self):
        v.SCRATCH.mkdir(exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=v.SCRATCH)
        self.addCleanup(self.temp.cleanup)
        self.path = Path(self.temp.name)

    def test_no_inherited_hardware_access(self):
        with patch.dict('os.environ', {'LIYAB_SCRIPT_MAY_USE': 'fixture', 'LIYAB_SCRIPT_MAY_SHOW': 'files'}):
            env = v.environment(self.path)
        self.assertNotIn('LIYAB_SCRIPT_MAY_USE', env)
        self.assertNotIn('LIYAB_SCRIPT_MAY_SHOW', env)
        self.assertEqual(env['CARGO_NET_OFFLINE'], 'true')
        self.assertTrue(Path(env['LIYAB_HOME']).is_relative_to(v.SCRATCH))

    def test_coach_needs_all_current_results(self):
        row = dict(generated=82, sketches=81, revisions=10, verified_schedules=11,
                   checker='new', corpus='reviewed')
        header = '62 host models passed. All output lines matched.\n'
        log = header + 'coach-proof ' + json.dumps(row)
        self.assertEqual(v.coach_proof(log, 'new', 'reviewed')['revisions'], 10)
        for mismatch in [dict(generated=81), dict(revisions=9), dict(verified_schedules=10),
                         dict(sketches=82), dict(checker='old'), dict(corpus='old'), dict(sketches=True)]:
            with self.assertRaises(ValueError):
                v.coach_proof(header + 'coach-proof ' + json.dumps(row | mismatch), 'new', 'reviewed')
        for incomplete in [header, log + '\n' + log, log.replace('62 host', '61 host')]:
            with self.assertRaises(ValueError):
                v.coach_proof(incomplete, 'new', 'reviewed')

    def test_teacher_information_is_real_and_stable(self):
        logits = [1.1, 0.2, -2.0]
        soft = lia.distribution([500.0, 501.0, 499.0], 2)
        self.assertAlmostEqual(sum(soft), 1)
        self.assertTrue(all(0 < item < 1 for item in soft))
        self.assertEqual(soft, lia.distribution([0.0, 1.0, -1.0], 2))
        hard = lia.gradient(logits, 0, None, 0, 2, 0)
        self.assertEqual(hard, lia.gradient(logits, 0, soft, 0, 2, 0))
        derivative = lia.gradient(logits, 0, soft, 0.35, 2, 0)
        self.assertNotEqual(derivative, hard)
        self.assertAlmostEqual(sum(derivative), 0)

        def loss(z):
            p = lia.distribution(z, 2)
            divergence = sum(q * math.log(q / predicted) for q, predicted in zip(soft, p))
            return -0.65 * math.log(lia.distribution(z)[0]) + 0.35 * 4 * divergence

        for i in range(3):
            hi, lo = logits.copy(), logits.copy()
            hi[i] += 1e-5
            lo[i] -= 1e-5
            self.assertAlmostEqual(derivative[i], (loss(hi) - loss(lo)) / 2e-5, places=7)
        for bad in (0, -1, float('inf'), float('nan')):
            with self.assertRaises(ValueError):
                lia.distribution(logits, bad)
        with self.assertRaises(ValueError):
            lia.gradient(logits, 0, [0.7, 0.7, 0.7], 0.35, 2, 0)

    def test_oof_predictions_hold_out_all_identical_features(self):
        examples = [((word,), word[0]) for word in ['a1', 'a2', 'a2', 'b1', 'b2']]
        targets, sizes = lia.cross_fit(examples, ['a', 'b'], 2)
        self.assertEqual(sizes, [2, 2])
        # With no words in common, even the duplicate has zero similarity.
        self.assertEqual(list(targets.values()), [[0.0, 0.0]] * 4)
        with self.assertRaises(ValueError):
            lia.cross_fit(examples + [(('a2',), 'b')], ['a', 'b'], 2)
        with self.assertRaises(ValueError):
            lia.cross_fit(examples, ['a', 'b'], 3)
        self.assertEqual(len(lia.probe_ids(v.CORE)), 185)

    def test_refusing_everything_cannot_get_a_perfect_grade(self):
        def refusal(board, turns):
            return dict(board=board, unknown=True, voice='ask/unknown', practice=None, target=None,
                        put=False, code='', title='Not sure', text='I cannot help.', also='',
                        can_revise=False, change=None)

        results = lia.evaluate(refusal)
        score = lia.score_answers(results)
        self.assertEqual(score['matches'], 3)
        self.assertEqual(score['false_refusals'], 36)
        self.assertEqual(score['correct_answers'], 0)
        self.assertEqual(score['answered'], 0)
        with self.assertRaises(ValueError):
            lia.score_answers(results[:-1])
        with self.assertRaises(ValueError):
            lia.score_answers(results[1:] + results[:1])
        results[0]['errors'] = []
        with self.assertRaises(ValueError):
            lia.score_answers(results)

    def test_ambiguous_turns_cannot_carry_hidden_code(self):
        spec = next(s for s in lia.contracts() if s['name'] == 'ambiguous')
        reply = dict(board=spec['board'], unknown=False, voice='ask/coach-retry', practice=None,
                     target=None, put=False, code='', title='One detail first', text='Which setting?',
                     also='', can_revise=True, change=None)
        self.assertEqual(lia.judge(spec, reply), [])
        for change in [dict(put=True), dict(code='board.led.on();'), dict(practice='sketch'),
                       dict(can_revise=False), dict(change='Report changed.')]:
            self.assertTrue(lia.judge(spec, reply | change))

    def test_round_six_template_and_train_fences(self):
        self.assertEqual(len(lia.transfer_rows(v.CORE)), 93)
        self.assertEqual(len(lia.probe_ids(v.CORE)), 185)
        train = [dict(group='train', expected='a', features=['button', '@input']),
                 dict(group='train', expected='b', features=['report', '@output'])]
        rank = reliability.fit(train, True)
        self.assertEqual(rank({'features': ['unseen']}), ('other', 0, 0))
        self.assertEqual(rank(train[0])[0], 'a')
        self.assertEqual(reliability.lexical(train[0]), ('button',))
        with self.assertRaises(ValueError):
            reliability.fit(train + [train[0] | dict(group='transfer')], True)
        evaluation = self.path / 'evaluation'
        evaluation.mkdir()
        (evaluation / 'round6.tsv').write_text('different', encoding='utf-8')
        with self.assertRaises(ValueError):
            lia.transfer_rows(self.path)

    def test_report_coverage_and_errors_even_when_everything_is_rejected(self):
        cases = [dict(gap=0.5, rust='x', expected='y'), dict(gap=0.1, rust='x', expected='x')]
        self.assertEqual(reliability.selective(cases, 0)['risk'], 0.5)
        high = reliability.selective(cases, 0.5)
        self.assertEqual((high['coverage'], high['risk'], high['wrong']), (0.5, 1, 1))
        self.assertIsNone(reliability.selective(cases, 1)['risk'])
        for threshold in [math.nan, math.inf, -0.1, 2]:
            with self.assertRaises(ValueError):
                reliability.selective(cases, threshold)
        with self.assertRaises(ValueError):
            reliability.selective([], 0)

    def test_exact_zero_error_plan_is_minimal_and_never_proves_zero_risk(self):
        for k, risk, n in [(1, 0.01, 299), (1, 0.001, 2995), (4, 0.01, 437), (4, 0.001, 4380)]:
            plan = reliability.zero_error_plan(risk, comparisons=k)
            self.assertEqual(plan['accepted_per_test'], n)
            self.assertGreater(plan['upper_if_zero'], 0)
            self.assertLessEqual(plan['upper_if_zero'], risk)
            self.assertGreater(1 - (0.05 / k) ** (1 / (n - 1)), risk)
        for params in [(0, 0.05, 1), (0.01, 0, 1), (0.01, 1, 1), (1, 0.05, 1),
                       (0.01, 0.05, False), (0.01, 0.05, 0), (math.nan, 0.05, 1)]:
            with self.assertRaises(ValueError):
                reliability.zero_error_plan(*params)

    def test_dialogue_refusing_everything_or_miswiring_a_button_fails(self):
        def stop(board, turns):
            return dict(board=board, unknown=False, voice='ask/coach-retry', practice=None, target=None,
                        put=False, code='', title='Which setting?', text='Tell me the timer.',
                        also='Use 175 ms for which timer?', can_revise=True, change=None, related=[])

        records = reliability.dialogues(stop)
        score = reliability.score_dialogues(records)
        self.assertEqual(score['false_refusals'], 36)
        self.assertEqual(score['correct_answers'], 0)
        spec = records[1]['spec']
        reply = records[1]['answer']
        reply['related'] = [[x, x] for x in spec['buttons']]
        self.assertEqual(reliability.grade(spec, reply, {}), [])
        reply['related'][0][1] = 'Report'
        self.assertTrue(reliability.grade(spec, reply, {}))
        with self.assertRaises(ValueError):
            reliability.score_dialogues(records[1:])
        records[0]['errors'].clear()
        with self.assertRaises(ValueError):
            reliability.score_dialogues(records)

    def test_correct_label_is_not_enough_if_another_timer_also_changes(self):
        spec = next(s for s in reliability.conversations() if 'value first/Report' in s['name'])
        before, after = spec['replace']
        board = spec['board']
        code = before + '; light = Every::ms(500);'
        program = 'fn main() -> ! { ' + code + ' }'
        bases = {board: dict(code=code, practice=program)}
        reply = dict(board=board, target=board, unknown=False, voice=spec['voice'], put=False,
                     code=code.replace(before, after), practice=program.replace(before, after),
                     title='Revised monitor', text='Done', also='', change=spec['change'],
                     related=[], can_revise=True)
        self.assertEqual(reliability.grade(spec, reply, bases), [])
        for key in ['code', 'practice']:
            reply[key] = reply[key].replace('(500)', '(501)')
        self.assertIn('not a single isolated edit: practice', reliability.grade(spec, reply, bases))

    def test_round7_inputs_preserve_all_classes_and_first_controls(self):
        labels = {}
        rows = []
        for task, (name, _, count) in lia.TASKS.items():
            data = (v.CORE / 'training' / (name + '.tsv')).read_text(encoding='utf-8')
            samples = [s.split('\t') for s in data.splitlines() if s and not s.startswith('#')]
            labels[task] = {label for label, _ in samples}
            self.assertEqual(len(labels[task]), count)
            self.assertGreaterEqual(len(samples), lia.ROUND8_FLOORS[task])
            rows.extend(dict(task=task, expected=label, query=q, group='train',
                             features=['@7:example', '@old', 'x']) for label, q in samples)
            control = reliability.round6_training(v.CORE, rows, task)
            self.assertEqual(len(control), lia.ROUND6_FLOORS[task])
            self.assertEqual(control[0]['features'], ['@old', 'x'])
        self.assertEqual(len(lia.round7_rows(v.CORE, labels)), 126)
        rows[0]['query'] = 'modified'
        with self.assertRaises(ValueError):
            reliability.round6_training(v.CORE, rows, 'intent')

    def test_round7_either_half_of_a_pair_matters(self):
        rows = [dict(rust=idx, expected=idx) for idx in range(64)]
        self.assertEqual(reliability.paired_correct(rows, 'rust'), 32)
        for idx, expected in [(0, 31), (1, 31), (63, 30)]:
            rows[idx]['rust'] = -1
            self.assertEqual(reliability.paired_correct(rows, 'rust'), expected)
        with self.assertRaises(ValueError):
            reliability.paired_correct(rows[1:], 'rust')

    def test_round7_rejects_changed_audit_even_if_size_is_unchanged(self):
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in ('round7.tsv', 'round7-audit.tsv'):
            (dest / name).write_bytes((v.CORE / 'evaluation' / name).read_bytes())
        audit = dest / 'round7-audit.tsv'
        data = audit.read_text(encoding='utf-8')
        self.assertIn('count 412', data)
        audit.write_text(data.replace('count 412', 'count 512'), encoding='utf-8')
        with self.assertRaisesRegex(ValueError, 'audit set changed'):
            lia.round7_rows(self.path, {})

    def test_numeric_rounding_and_rejection_at_the_ends(self):
        for bits, mv in numeric.GRID:
            top = 2 ** bits - 1
            self.assertEqual(numeric.millivolts(0, bits, mv), 0)
            self.assertEqual(numeric.millivolts(top, bits, mv), mv)
            self.assertIsNone(numeric.millivolts(top + 1, bits, mv))
            for x in (0, top // 2, top):
                self.assertEqual(numeric.millivolts(x, bits, mv)
                                 + numeric.millivolts(top - x, bits, mv), mv)
        self.assertEqual(numeric.millivolts(412, 10, 2500), 1007)
        self.assertEqual(numeric.HOST_CHECKS, 5407)

    def test_numeric_missing_or_replaced_record_cannot_pass(self):
        def refusal(board, turns):
            return dict(board=board, title='No', text='I am not sure.', also='', code='', unknown=True,
                        practice=None, target=None, put=False, voice=None, change=None, can_revise=False)
        data = numeric.evaluate(refusal)
        score = numeric.score(data)
        self.assertEqual((score['total'], score['false_refusals']), (210, 137))
        self.assertEqual(score['matches'], 13)
        for bad in (data[:-1], data[1:] + data[:1], data + data[:1]):
            with self.assertRaisesRegex(ValueError, 'numeric case'):
                numeric.score(bad)
        with self.assertRaisesRegex(ValueError, 'unverified'):
            numeric.host_source(data)
        data[0]['errors'] = []
        with self.assertRaisesRegex(ValueError, 'grade'):
            numeric.score(data)

    def test_numeric_exact_computation_and_display_are_separate(self):
        spec = numeric.adc('example', lia.C3, ['exercise'], 412, 10, 2500)
        code = spec['exact']
        reply = dict(board=lia.C3, title='Exercise', text='Scale', also=' '.join(spec['says']),
                     code=code, unknown=False, practice='fn main() -> ! { ' + code + ' }',
                     target=lia.C3, put=False, voice=spec['voice'], change=None, can_revise=False)
        self.assertEqual(numeric.judge(spec, reply), [])
        for change in [dict(also='0 mV. ' + reply['also']), dict(put=True), dict(target=lia.ZERO),
                       dict(code=code.replace('1023', '1024')), dict(code=code + ' // more')]:
            self.assertTrue(numeric.judge(spec, reply | change))

    def test_round8_sets_are_balanced_pinned_and_distinct(self):
        train = (v.CORE / 'training/intents.tsv').read_text(encoding='utf-8').splitlines()
        labels = {'intent': {s.split('\t')[0] for s in train if s and not s.startswith('#')}}
        self.assertEqual(len(lia.round8_rows(v.CORE, labels)), 91)
        dest = self.path / 'evaluation'
        dest.mkdir()
        for p in ['round8.tsv', 'round8-audit.tsv']:
            (dest / p).write_bytes((v.CORE / 'evaluation' / p).read_bytes())
        for p in dest.iterdir():
            original = p.read_bytes()
            p.write_bytes(original.replace(b'ADC', b'DAC', 1))
            with self.assertRaisesRegex(ValueError, 'set changed'):
                lia.round8_rows(self.path, labels)
            p.write_bytes(original)

    def test_round8_feature_removal_is_scoped_to_its_own_round(self):
        row = dict(features=['@7:retain', '@8:remove', '@9:remove', 'literal'])
        self.assertEqual(numeric.earlier(row)['features'], ['@7:retain', 'literal'])
        self.assertEqual(reliability.old_features(row)['features'], ['literal'])
        self.assertEqual(len(row['features']), 4)
        with self.assertRaisesRegex(ValueError, 'response review'):
            numeric.exposure([], {})

    def test_round9_plans_are_pinned_and_replay_round8(self):
        self.assertEqual(round9.stress_sha(), round9.STRESS_SHA)
        self.assertEqual(len(list(round9.stress_plan())), 72)
        controls = list(round9.control_plan())
        self.assertEqual(len(controls), 96)
        self.assertEqual(len({(c['board'], tuple(c['turns'])) for c in controls}), 88)
        self.assertEqual(len(list(round9.trap_plan())), round9.EXPECTED['traps'])
        self.assertEqual(len(list(round9.guard_plan())), round9.EXPECTED['guards'])
        self.assertEqual(len(round9.spec_rows(v.CORE)), round9.SPEC_TOTAL)
        self.assertEqual(len(round9.field_rows(v.CORE)), round9.FIELD_TOTAL)
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in (round9.SPEC_FILE, round9.FIELD_FILE, round9.GRADES_FILE):
            original = (v.CORE / 'evaluation' / name).read_bytes()
            (dest / name).write_bytes(original.replace(b'the', b'teh', 1))
        for read in (round9.spec_rows, round9.field_rows, round9.field_grades):
            with self.assertRaisesRegex(ValueError, 'changed'):
                read(self.path)

    def test_round9_grade_belongs_to_one_exact_answer(self):
        reply = dict(title='Debouncing', text='The contacts bounce.', also='', code='', voice='ask/debounce',
                     put=False, practice=None, unknown=False, board=lia.C3)
        same = dict(reply)
        self.assertEqual(round9.fingerprint(reply), round9.fingerprint(same))
        for key, value in [('text', 'The contacts bounce!'), ('also', 'x'), ('code', 'loop {}'),
                           ('put', True), ('voice', 'ask/unknown'), ('title', 'Debounce')]:
            self.assertNotEqual(round9.fingerprint(reply), round9.fingerprint(reply | {key: value}), key)

    def test_round9_refusing_everything_fails_the_solvable_cases(self):
        def refusal(board, turns):
            return dict(board=board, title='One detail first', text='I need one more detail.',
                        also='Which value?', code='', voice='ask/coach-clarify', put=False, practice=None,
                        unknown=False, related=[], change=None, can_revise=False, target=None)
        results = round9.evaluate(refusal, v.CORE)
        summary = round9.score(v.CORE, results)
        self.assertEqual(summary['stress']['passed'], 36)
        # 40 required stops and 4 fresh questions that must not reuse a pending value.
        self.assertEqual(summary['traps']['passed'], 44)
        self.assertLess(summary['guards']['passed'], summary['guards']['total'])
        self.assertEqual(summary['field']['graded'], 0)
        summary['spec'] = dict(total=20, matches=20, missed=[], new_misses=[], comparison={})
        failures = round9.engineering(summary)
        self.assertTrue(any(f.startswith('stress') for f in failures))
        self.assertTrue(any(f.startswith('field answers changed') for f in failures))

    def test_round10_sets_are_pinned(self):
        self.assertEqual(len(round10.spec_rows(v.CORE)), round10.SPEC_TOTAL)
        self.assertEqual(len(round10.field_rows(v.CORE)), round10.FIELD_TOTAL)
        self.assertEqual(len(round10.field_grades(v.CORE)), round10.FIELD_TOTAL)
        self.assertEqual(len(list(round10.guard_plan())), round10.EXPECTED['guards'])
        # The release check compares saved evidence with these plans after a trip through JSON.
        for plan in (round10.guard_plan(), round9.guard_plan(), round9.trap_plan(), round9.control_plan(),
                     round9.stress_plan()):
            plan = list(plan)
            self.assertEqual(json.loads(json.dumps(plan)), plan)
        # Each graded Round 9 response is graded once; a regrade keeps the half and the baseline.
        grades = round9.field_grades(v.CORE)
        self.assertEqual(len(grades), round9.FIELD_TOTAL)
        self.assertTrue(any(len(options) == 2 for options in grades.values()))
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in (round10.SPEC_FILE, round10.FIELD_FILE, round10.GRADES_FILE, round9.GRADES_FILE,
                     round9.REGRADES_FILE):
            (dest / name).write_bytes((v.CORE / 'evaluation' / name).read_bytes())
        for name, read in ((round10.SPEC_FILE, round10.spec_rows), (round10.FIELD_FILE, round10.field_rows),
                           (round10.GRADES_FILE, round10.field_grades), (round9.REGRADES_FILE, round9.field_grades)):
            original = (dest / name).read_bytes()
            (dest / name).write_bytes(original.replace(b'the', b'teh', 1))
            with self.assertRaisesRegex(ValueError, 'changed'):
                read(self.path)
            (dest / name).write_bytes(original)

    def test_round10_key_grade_never_reads_the_text(self):
        reply = dict(title='Debouncing', text='The contacts bounce.', also='', code='', voice='ask/debounce',
                     put=False, practice=None, unknown=False, board=lia.C3)
        self.assertEqual(round10.key_grade(['debounce'], reply), 'key')
        self.assertEqual(round10.key_grade(['debounce'], reply | dict(text='Anything at all.')), 'key')
        self.assertEqual(round10.key_grade(['-'], reply), 'outside')
        self.assertEqual(round10.key_grade(['lesson/debouncing'], reply | dict(voice='debouncing/2')), 'key')
        for stop in (dict(unknown=True, voice='ask/unknown'), dict(voice='ask/coach-clarify'),
                     dict(title='Check the board', voice='ask/coach-profile')):
            self.assertEqual(round10.key_grade(['debounce'], reply | stop), 'stop')
        # Where only a stop is acceptable, a stop is graded as a stop, never as the key.
        self.assertEqual(round10.key_grade(['-'], reply | dict(unknown=True, voice='ask/unknown')), 'stop')

    def test_round10_kappa(self):
        self.assertEqual(round10.kappa([('key', 'key'), ('stop', 'stop')])['kappa'], 1.0)
        self.assertEqual(round10.kappa([('key', 'key'), ('key', 'stop'), ('stop', 'key'), ('stop', 'stop')])['kappa'], 0.0)
        table = [('a', 'a')] * 35 + [('b', 'b')] * 35 + [('a', 'b')] * 15 + [('b', 'a')] * 15
        self.assertAlmostEqual(round10.kappa(table)['kappa'], 0.4)
        self.assertIsNone(round10.kappa([('key', 'key')] * 3)['kappa'])

    def test_round10_refusing_everything_fails_its_guards(self):
        def refusal(board, turns):
            return dict(board=board, title='I have no note on that yet', text='I have no note on that yet.',
                        also='', code='', voice='ask/unknown', put=False, practice=None, unknown=True,
                        related=[], change=None, can_revise=False, target=None)
        results = round10.evaluate(refusal, v.CORE)
        summary = round10.score(v.CORE, results)
        self.assertLess(summary['guards']['passed'], summary['guards']['total'])
        self.assertEqual(summary['field']['graded'], 0)
        summary['spec'] = dict(total=12, matches=12, missed=[], comparison={})
        failures = round10.engineering(summary)
        self.assertTrue(any(f.startswith('Round 10 guards') for f in failures))
        self.assertTrue(any(f.startswith('Round 10 field answers changed') for f in failures))

    def test_round10_regrades_keep_the_half_and_the_baseline(self):
        first = round10.field_grades(v.CORE)
        later = round10.field_regrades(v.CORE)
        # Every row of the file, which is pinned by its hash, is a regrade of a known question. The rounds since
        # Round 11 added to it whenever they changed an answer, and say so in its headings.
        self.assertEqual(sum(len(options) for options in later.values()), len(round9._pinned(v.CORE, round10.REGRADES_FILE)))
        for question, options in later.items():
            for option in options:
                self.assertNotEqual(option['fingerprint'], first[question]['fingerprint'])
                self.assertEqual((option['half'], option['baseline'], option['baseline_key']),
                                 (first[question]['half'], first[question]['baseline'],
                                  first[question]['baseline_key']))
                self.assertEqual(option['source'], round10.REGRADES_FILE)

    def test_round11_sets_are_pinned(self):
        self.assertEqual(len(round11.field_rows(v.CORE)), round11.FIELD_TOTAL)
        self.assertEqual(len(round11.field_grades(v.CORE)), round11.FIELD_TOTAL)
        plan = list(round11.guard_plan())
        self.assertEqual(len(plan), round11.EXPECTED['guards'])
        self.assertEqual(json.loads(json.dumps(plan)), plan)
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in (round11.FIELD_FILE, round11.GRADES_FILE, round10.GRADES_FILE, round10.REGRADES_FILE):
            (dest / name).write_bytes((v.CORE / 'evaluation' / name).read_bytes())
        for name, read in ((round11.FIELD_FILE, round11.field_rows), (round11.GRADES_FILE, round11.field_grades),
                           (round10.REGRADES_FILE, round10.field_regrades)):
            original = (dest / name).read_bytes()
            (dest / name).write_bytes(original.replace(b'arduino', b'arduinx', 1))
            with self.assertRaisesRegex(ValueError, 'changed'):
                read(self.path)
            (dest / name).write_bytes(original)

    def test_round11_reading_grade_follows_its_rubric(self):
        self.assertEqual(round11.rubric_grade('yyyyy'), 'stop')
        self.assertEqual(round11.rubric_grade('nyyyy'), 'helpful')
        self.assertEqual(round11.rubric_grade('nyyny'), 'off-target')
        self.assertEqual(round11.rubric_grade('nyynn'), 'misleading')
        self.assertEqual(round11.rubric_grade('nynyy'), 'misleading')
        with self.assertRaisesRegex(ValueError, 'unreadable'):
            round11.rubric_grade('nyy')
        dest = self.path / 'evaluation'
        dest.mkdir()
        text = (v.CORE / 'evaluation' / round11.GRADES_FILE).read_text(encoding='utf-8')
        lines = text.splitlines()
        index = next(i for i, line in enumerate(lines) if '\thelpful\tnyyyy\t' in line)
        lines[index] = lines[index].replace('\thelpful\tnyyyy\t', '\tmisleading\tnyyyy\t', 1)
        changed = ('\n'.join(lines) + '\n').encode('utf-8')
        (dest / round11.GRADES_FILE).write_bytes(changed)
        pinned = round11.GRADES_SHA
        try:
            round11.GRADES_SHA = hashlib.sha256(changed).hexdigest()
            with self.assertRaisesRegex(ValueError, 'rubric'):
                round11.field_grades(self.path)
        finally:
            round11.GRADES_SHA = pinned

    def test_round11_refusing_everything_fails_its_guards(self):
        def refusal(board, turns):
            return dict(board=board, title='I have no note on that yet', text='I have no note on that yet.',
                        also='', code='', voice='ask/unknown', put=False, practice=None, unknown=True,
                        related=[], change=None, can_revise=False, target=None)
        results = round11.evaluate(refusal, v.CORE)
        summary = round11.score(v.CORE, results)
        self.assertLess(summary['guards']['passed'], summary['guards']['total'])
        self.assertEqual(summary['field']['graded'], 0)
        failures = round11.engineering(summary)
        self.assertTrue(any(f.startswith('Round 11 guards') for f in failures))
        self.assertTrue(any(f.startswith('Round 11 field answers changed') for f in failures))

    def test_round11_guard_checks(self):
        reply = dict(title='Blinking', text='On and off.', also='', code='', voice='ask/how-blink', put=False,
                     practice=None, unknown=False, board=lia.C3)
        spec = dict(id='x', board=lia.C3, turns=['q'], want=dict(not_voices=['ask/how-blink', 'ask/decoupling']))
        self.assertEqual(round11.check_guard(spec, reply), 'unwanted')
        self.assertEqual(round11.check_guard(spec, reply | dict(voice='ask/unknown', unknown=True)), 'ok')
        stop = dict(spec, want=dict(unknown=True))
        self.assertEqual(round11.check_guard(stop, reply), 'missing')
        self.assertEqual(round11.check_guard(stop, reply | dict(voice='ask/unknown', unknown=True)), 'ok')
        answer = dict(spec, want=dict(unknown=False, voice='ask/how-blink'))
        self.assertEqual(round11.check_guard(answer, reply | dict(unknown=True)), 'unwanted')

    def test_round11_regrades_keep_the_half_and_the_baseline(self):
        first = round11.field_grades(v.CORE)
        later = round11.field_regrades(v.CORE)
        self.assertGreater(sum(len(options) for options in later.values()), 0)
        for question, options in later.items():
            for option in options:
                self.assertNotEqual(option['fingerprint'], first[question]['fingerprint'])
                self.assertEqual((option['half'], option['baseline'], option['baseline_key']),
                                 (first[question]['half'], first[question]['baseline'],
                                  first[question]['baseline_key']))
                self.assertEqual(round11.rubric_grade(option['rubric']), option['grade'])
                self.assertEqual(option['source'], round11.REGRADES_FILE)

    def test_round12_sets_are_pinned(self):
        rows = round12.field_rows(v.CORE)
        self.assertEqual(len(rows), round12.FIELD_TOTAL)
        self.assertEqual({row[9] for row in rows}, set(round12.STRATA))
        self.assertEqual(len(round12.field_grades(v.CORE)), round12.FIELD_TOTAL)
        plan = list(round12.guard_plan())
        self.assertEqual(len(plan), round12.EXPECTED['guards'])
        self.assertEqual(json.loads(json.dumps(plan)), plan)
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in (round12.FIELD_FILE, round12.GRADES_FILE, round11.GRADES_FILE, round11.REGRADES_FILE):
            (dest / name).write_bytes((v.CORE / 'evaluation' / name).read_bytes())
        for name, read in ((round12.FIELD_FILE, round12.field_rows), (round12.GRADES_FILE, round12.field_grades),
                           (round11.REGRADES_FILE, round11.field_regrades)):
            original = (dest / name).read_bytes()
            (dest / name).write_bytes(original.replace(b'e', b'E', 1))
            with self.assertRaisesRegex(ValueError, 'changed'):
                read(self.path)
            (dest / name).write_bytes(original)

    def test_round12_refusing_everything_fails_its_guards(self):
        def refusal(board, turns):
            return dict(board=board, title='I have no note on that yet', text='I have no note on that yet.',
                        also='', code='', voice='ask/unknown', put=False, practice=None, unknown=True,
                        related=[], change=None, can_revise=False, target=None)
        results = round12.evaluate(refusal, v.CORE)
        summary = round12.score(v.CORE, results)
        self.assertLess(summary['guards']['passed'], summary['guards']['total'])
        self.assertEqual(summary['field']['graded'], 0)
        failures = round12.engineering(summary)
        self.assertTrue(any(f.startswith('Round 12 guards') for f in failures))
        self.assertTrue(any(f.startswith('Round 12 field answers changed') for f in failures))

    def test_round12_guards_read_the_figure_shown(self):
        reply = dict(title='How much a pin can drive', text='Keep each pin well under its limit.',
                     also='An ESP32-C3 pin sources about 40 mA at most. Source: Espressif.', code='',
                     voice='ask/output-current', put=False, practice=None, unknown=False, board=lia.C3)
        spec = dict(id='x', board=lia.C3, turns=['q'],
                    want=dict(voice='ask/output-current', also_has=['40 mA', 'Source: Espressif']))
        self.assertEqual(round12.check_guard(spec, reply), 'ok')
        self.assertEqual(round12.check_guard(spec, reply | dict(also='')), 'missing')
        self.assertEqual(round12.check_guard(spec, reply | dict(voice='ask/gpio')), 'missing')
        lacks = dict(spec, want=dict(also_lacks=['ESP32-C3']))
        self.assertEqual(round12.check_guard(lacks, reply), 'unwanted')
        self.assertEqual(round12.check_guard(lacks, reply | dict(also='An RP2040 pin: 12 mA.')), 'ok')

    def test_round12_regrades_keep_the_half_and_the_baseline(self):
        first = round12.field_grades(v.CORE)
        later = round12.field_regrades(v.CORE)
        self.assertGreater(sum(len(options) for options in later.values()), 0)
        for question, options in later.items():
            for option in options:
                self.assertNotEqual(option['fingerprint'], first[question]['fingerprint'])
                self.assertEqual((option['half'], option['baseline'], option['baseline_key']),
                                 (first[question]['half'], first[question]['baseline'],
                                  first[question]['baseline_key']))
                self.assertEqual(round12.rubric_grade(option['rubric']), option['grade'])
                self.assertEqual(option['source'], round12.REGRADES_FILE)

    def test_round13_sets_are_pinned(self):
        rows = round13.field_rows(v.CORE)
        self.assertEqual(len(rows), round13.FIELD_TOTAL)
        self.assertEqual({row[9] for row in rows}, set(round13.STRATA))
        self.assertEqual(len(round13.field_grades(v.CORE)), round13.FIELD_TOTAL)
        plan = list(round13.guard_plan())
        self.assertEqual(len(plan), round13.EXPECTED['guards'])
        self.assertEqual(json.loads(json.dumps(plan)), plan)
        dest = self.path / 'evaluation'
        dest.mkdir()
        for name in (round13.FIELD_FILE, round13.GRADES_FILE, round12.GRADES_FILE, round12.REGRADES_FILE):
            (dest / name).write_bytes((v.CORE / 'evaluation' / name).read_bytes())
        for name, read in ((round13.FIELD_FILE, round13.field_rows), (round13.GRADES_FILE, round13.field_grades),
                           (round12.REGRADES_FILE, round12.field_regrades)):
            original = (dest / name).read_bytes()
            (dest / name).write_bytes(original.replace(b'e', b'E', 1))
            with self.assertRaisesRegex(ValueError, 'changed'):
                read(self.path)
            (dest / name).write_bytes(original)

    def test_the_common_questions_are_pinned_and_lead_to_notes_that_exist(self):
        rows = common.common_rows(v.CORE)
        self.assertEqual(len(rows), common.COMMON_TOTAL)
        self.assertEqual(sum(count for count, _, _ in rows), 21581 + common.ABOUT + common.TALKS)
        # The last ones are pairs, and only they have a tab.
        self.assertTrue(all(('\t' in question) == (at >= common.OFTEN + common.ABOUT) for at, (_, question, _) in enumerate(rows)))
        by_title = common.titles(v.CORE)
        notes = set(by_title.values())
        bank = {'bank:' + title for title in common.bank_titles(v.CORE)}
        self.assertGreater(len(bank), 50_000)
        for _, question, accepted in rows:
            with self.subTest(question=question):
                self.assertTrue(accepted and all(one in notes or one in bank or one == 'stop' or one.startswith('rule:')
                                                 for one in accepted))
        with tempfile.TemporaryDirectory() as folder:
            core = Path(folder)
            (core / 'evaluation').mkdir()
            changed = (v.CORE / 'evaluation' / common.COMMON_FILE).read_text(encoding='utf-8') + '# more\n'
            (core / 'evaluation' / common.COMMON_FILE).write_text(changed, encoding='utf-8', newline='\n')
            with self.assertRaises(ValueError):
                common.common_rows(core)

    def test_a_common_question_is_right_offered_stopped_or_lost(self):
        by_title = {'Waiting': 'how-wait', 'Timers': 'timers'}
        grade = common.grade
        self.assertEqual(grade(['how-wait'], dict(voice='ask/how-wait'), by_title), 'right')
        self.assertEqual(grade(['rule:rust-'], dict(voice='ask/rust-delay'), by_title), 'right')
        asks = dict(voice='ask/which-one', related=[['Timers', 'Timers'], ['Waiting', 'Waiting']])
        self.assertEqual(grade(['how-wait'], asks, by_title), 'offered')
        self.assertEqual(grade(['pwm'], asks, by_title), 'lost')
        # A note that is said and is another one does not count for what stands beside it.
        self.assertEqual(grade(['how-wait'], dict(voice='ask/timers', related=[['Waiting', 'Waiting']]), by_title), 'lost')
        self.assertEqual(grade(['how-wait', 'stop'], dict(voice='ask/unknown', related=[]), by_title), 'stopped')
        self.assertEqual(grade(['how-wait'], dict(voice='ask/unknown', related=[]), by_title), 'lost')
        # An answer out of the bank is known by its title, and only where it is the one that was said.
        known = dict(voice='ask/known-2', title='LED burn out causes', related=[['Waiting', 'Waiting']])
        self.assertEqual(grade(['how-wait', 'bank:LED burn out causes'], known, by_title), 'right')
        self.assertEqual(grade(['how-wait', 'bank:Cost of an ESP32'], known, by_title), 'lost')
        self.assertEqual(grade(['bank:LED burn out causes'], dict(known, voice='ask/timers'), by_title), 'lost')

    def test_refusing_every_common_question_fails(self):
        records = common.evaluate(lambda *_: dict(voice='ask/unknown', related=[]), v.CORE)
        summary = common.score(v.CORE, records)
        self.assertGreater(len(summary['lost']), 500)
        self.assertTrue(common.engineering(summary))
        self.assertEqual(common.engineering(perfect_common()), [])

    def test_the_requests_for_a_program_are_pinned_and_each_names_what_it_wants(self):
        rows = asked_for.rows(v.CORE)
        self.assertEqual(len(rows), asked_for.TOTAL)
        for kind, question, patterns in rows:
            with self.subTest(question=question):
                self.assertEqual('\t' in question, kind == 'second')
                self.assertTrue(all(len(pattern) > 1 and re.compile(pattern) for pattern in patterns))
        with tempfile.TemporaryDirectory() as folder:
            core = Path(folder)
            (core / 'evaluation').mkdir()
            changed = (v.CORE / 'evaluation' / asked_for.FILE).read_text(encoding='utf-8') + '# more\n'
            (core / 'evaluation' / asked_for.FILE).write_text(changed, encoding='utf-8', newline='\n')
            with self.assertRaises(ValueError):
                asked_for.rows(core)

    def test_a_program_counts_only_with_all_that_was_asked_for(self):
        wanted = [r'Servo::new\(', r'turn_to\(90']
        self.assertTrue(asked_for.has_all(wanted, dict(code='let s = Servo::new(pin);\ns.turn_to(90.deg());')))
        self.assertFalse(asked_for.has_all(wanted, dict(code='let s = Servo::new(pin);\ns.turn_to(45.deg());')))
        self.assertFalse(asked_for.has_all(wanted, dict(code='', text='Servo::new( turn_to(90')))
        self.assertFalse(asked_for.has_all(wanted, dict()))
        records = asked_for.evaluate(lambda *_: dict(voice='ask/unknown', related=[]), v.CORE)
        summary = asked_for.score(v.CORE, records)
        self.assertEqual(len(summary['lost']), asked_for.TOTAL)
        self.assertTrue(asked_for.engineering(summary))
        self.assertEqual(asked_for.engineering(perfect_asked_for()), [])

    def test_a_number_has_to_be_in_the_lines_and_not_only_in_the_title(self):
        plain = {question: patterns for table, question, patterns in tables.questions() if table == 'plain'}
        self.assertEqual(len(plain), tables.TOTALS['plain'])
        self.assertFalse(any('{' in question for question in plain))
        wanted = plain['print hello 5 times']
        self.assertTrue(tables.fits(wanted, 'for _ in 0..5 {\n    println!("hello");\n    wait_ms(500);\n}'))
        self.assertFalse(tables.fits(wanted, 'println!("hello");  // 5 times'))
        self.assertFalse(tables.fits(wanted, 'for _ in 0..50 {\n    println!("hello");\n}'))
        # A wait on the other side of the deed is another program.
        wanted = plain['turn on the relay after 8 seconds']
        self.assertTrue(tables.fits(wanted, 'wait_ms(8000);\nrelay.high();'))
        self.assertFalse(tables.fits(wanted, 'relay.high();\nwait_ms(8000);'))

    def test_a_program_of_hers_that_does_not_build_is_no_pass(self):
        v.write_json(self.path / 'lia.json', dict(
            tables={'turn on the relay': 'relay.high();', 'the relay on': 'relay.high();', 'nothing': ''},
            asked_for=[dict(question='beep\twith a relay', answer=dict(code='buzzer.beep();', put=True)),
                       dict(question='what is a relay', answer=dict(code='relay', put=False))]))
        with patch.object(tables, 'DIFFERENT', 2):
            self.assertEqual(set(v.programs_of_hers(self.path)), {'relay.high();', 'buzzer.beep();'})
            with self.assertRaises(ValueError):
                v.check_given(self.path)
            for board in v.GIVEN_BOARDS:
                (self.path / 'boards' / board).mkdir(parents=True)
                (self.path / 'boards' / board / 'given.log').write_text('Board: 2 different programs, 0 warnings, ok=true\n', encoding='utf-8')
            self.assertEqual(v.check_given(self.path), dict(given=2, given_boards=3))
            for bad in ('2 different programs, 0 warnings, ok=false', '2 different programs, 1 warnings, ok=true', '1 different programs, 0 warnings, ok=true'):
                (self.path / 'boards' / board / 'given.log').write_text(f'Board: {bad}\n', encoding='utf-8')
                with self.assertRaises(ValueError):
                    v.check_given(self.path)
        with self.assertRaises(ValueError):
            v.programs_of_hers(self.path)

    def test_the_tables_hold_every_combination_and_a_lost_one_is_seen(self):
        rows = tables.questions()
        self.assertEqual(len({question for _, question, _ in rows}), sum(tables.TOTALS.values()))
        self.assertEqual(tables.fingerprint(), tables.SHA)
        self.assertTrue(all(re.compile(pattern) for _, _, patterns in rows for pattern in patterns))
        self.assertTrue(all(tables.FLOORS[table] <= tables.TOTALS[table] for table in tables.TOTALS))
        self.assertEqual(tables.score({}), dict.fromkeys(tables.TOTALS, 0))
        self.assertTrue(tables.engineering(tables.score({})))
        self.assertEqual(tables.engineering(perfect_tables()), [])
        self.assertEqual(len(tables.engineering(perfect_tables() | dict(together=223))), 1)

    def test_a_servo_has_to_open_before_it_waits(self):
        wanted = tables.DEEDS['open a servo and close it after 3 seconds']
        opens = 'let mut servo = Servo::new(PIN_A);\nservo.turn_to(90, 500);\n    wait_ms(3000);\nservo.turn_to(0, 500);'
        waits = 'let mut servo = Servo::new(PIN_A);\nwait_ms(3000);\nservo.turn_to(90, 500);'
        self.assertTrue(tables.fits(wanted, opens))
        self.assertFalse(tables.fits(wanted, waits))

    def test_the_drawn_sums_are_the_same_each_time_and_a_lost_sign_is_seen(self):
        drawn = list(formulas.cases())
        self.assertEqual(drawn, list(formulas.cases()))
        self.assertGreater(len(drawn), 150)
        self.assertNotEqual(drawn, list(formulas.cases(seed=1)))
        said = lambda value: dict(voice='ask/a-formula', title='', text='', rows=[['Take', value]])
        for kind, wanted, value, good in [
            ('led', 330.0, '330 ohms, the next there is above 300 ohms', True), ('led', 330.0, '300 ohms', False),
            ('current', 0.0136, '3 V / 220 ohms = 13.6 mA', True), ('joined', 4700.0, '4.7k', True), ('joined', 1e6, '1M', True),
            ('to fahrenheit', -40.0, '-40 x 9 / 5 + 32 = -40', True), ('to fahrenheit', -40.0, '40 x 9 / 5 + 32 = 104', False),
            ('battery', 72000.0, '20 hours', True), ('antenna', 0.1731, '17.3 cm, straight: a quarter of one wave.', True),
            ('base', (2, 5), '0b101', True), ('base', (2, 5), '0b111', False),
        ]:
            with self.subTest(value=value, wanted=wanted):
                self.assertEqual(formulas.right(kind, wanted, said(value)), good)

    def test_refusing_every_drawn_sum_fails(self):
        nothing = dict(voice='ask/unknown', title='I have no note on that yet', text='', rows=[])
        summary = formulas.score(formulas.evaluate(lambda *_: nothing))
        self.assertEqual((summary['right'], len(summary['left'])), (0, summary['total']))
        self.assertTrue(formulas.engineering(summary))
        self.assertEqual(formulas.engineering(perfect_formulas()), [])
        with self.assertRaises(ValueError):
            formulas.score([])

    def test_a_small_program_that_prints_something_else_is_seen(self):
        listed = [dict(name='sum', shows='75', lines='println!("{}", 70 + 5);'),
                  dict(name='dice', shows='You threw ~', lines='println!("You threw {}", 1 + random(6));')]
        self.assertIn('fn piece_1()', pieces.program(listed))
        printed = f'{pieces.MARK}0\r\n75\r\n{pieces.MARK}1\r\nYou threw 4\r\n'
        self.assertEqual(pieces.score(listed, printed), dict(total=2, right=2, wrong=[]))
        self.assertEqual(pieces.score(listed, printed.replace('75', '57'))['right'], 1)
        self.assertEqual(pieces.score(listed, printed.replace('threw 4', 'threw'))['right'], 1)
        self.assertEqual(pieces.score(listed, '')['right'], 0)
        self.assertTrue(pieces.engineering(pieces.score(listed, printed)))  # two are too few
        self.assertEqual(pieces.engineering(perfect_pieces()), [])

    def test_a_running_light_that_stands_still_is_seen(self):
        kit = strips.KIT.read_text(encoding='utf-8')
        effects = [dict(name='running light', lines='strip.turn();'), dict(name='dark', lines='strip.clear();')]
        made = strips.program(effects, kit)
        self.assertIn('pub struct Strip {', made)
        self.assertIn('pub fn rainbow(degrees: u32)', made)
        self.assertIn('fn effect_1()', made)
        lights = 4
        rows = [' '.join('000033' if at == turn % lights else '000000' for at in range(lights)) for turn in range(9)]
        wire = ''.join(f'{80 * turn} {row}\r\n' for turn, row in enumerate(rows))
        # Each strip begins with a dark picture, and that one alone is a strip that is dark.
        dark = '0 ' + ' '.join(['000000'] * lights) + '\r\n'
        printed = f'{strips.MARK}0\r\n{dark}{wire}{strips.MARK}1\r\n{dark}'
        self.assertEqual(strips.score(effects, printed), dict(total=2, right=2, wrong=[]))
        still = printed.replace(rows[2], rows[1])
        self.assertEqual(strips.score(effects, still)['right'], 1)
        self.assertEqual(strips.score(effects, printed.replace(rows[3], '000033 000033 000000 000000'))['right'], 1)
        self.assertEqual(strips.score(effects, printed + 'it stopped with an error\n')['right'], 1)
        self.assertEqual(strips.score(effects, '')['right'], 0)
        self.assertEqual(strips.score([dict(name='an effect nobody looks at', lines='')], printed)['right'], 0)
        self.assertTrue(strips.engineering(strips.score(effects, printed)))  # two are too few
        self.assertEqual(strips.engineering(perfect_strips()), [])

    def test_the_networks_the_verifier_asks_for_are_the_ones_that_are_made(self):
        # Round 16: the gate of meaning is verified with the encoder tools/make_sense.py pins. Round 21: with the
        # steps of its teaching, and with the judge.
        made = (v.TOOLS / 'make_sense.py').read_text(encoding='utf-8')
        self.assertIn(f"WEIGHTS_SHA256 = '{v.SENSE_WEIGHTS}'", made)
        self.assertIn(f"'{v.JUDGE_WEIGHTS}'", made)
        gate = dict(switched_on=True, at_work=True, declared=3, encoder=v.taught(v.SENSE_WEIGHTS, 'encoder.delta'),
                    judge_at_work=True, judge=v.taught(v.JUDGE_WEIGHTS, 'judge.delta'))
        self.assertTrue(v.reads_with_both(gate))
        # The untaught encoder, no judge, or a judge whose word is not weighed.
        for name, other in (('encoder', v.SENSE_WEIGHTS), ('judge', None), ('judge_at_work', False), ('at_work', False)):
            self.assertFalse(v.reads_with_both(dict(gate, **{name: other})), name)

    def test_round13_regrades_keep_the_half_and_the_baseline(self):
        first = round13.field_grades(v.CORE)
        later = round13.field_regrades(v.CORE)
        # Round 16 turned the gate of meaning on: 25 answers changed, each into a stop. The rounds after it added
        # theirs, under a heading each. Every row counts once.
        self.assertEqual(sum(len(options) for options in later.values()), len(round9._pinned(v.CORE, round13.REGRADES_FILE)))
        for question, options in later.items():
            for option in options:
                self.assertNotEqual(option['fingerprint'], first[question]['fingerprint'])
                self.assertEqual((option['half'], option['baseline'], option['baseline_key']),
                                 (first[question]['half'], first[question]['baseline'],
                                  first[question]['baseline_key']))
                self.assertEqual(round13.rubric_grade(option['rubric']), option['grade'])
                self.assertEqual(option['source'], round13.REGRADES_FILE)

    def test_round13_refusing_everything_fails_its_guards(self):
        def refusal(board, turns):
            return dict(board=board, title='I have no note on that yet', text='I have no note on that yet.',
                        also='', code='', voice='ask/unknown', put=False, practice=None, unknown=True,
                        related=[], change=None, can_revise=False, target=None)
        results = round13.evaluate(refusal, v.CORE)
        summary = round13.score(v.CORE, results)
        self.assertLess(summary['guards']['passed'], summary['guards']['total'])
        self.assertEqual(summary['field']['graded'], 0)
        failures = round13.engineering(summary)
        self.assertTrue(any(f.startswith('Round 13 guards') for f in failures))
        self.assertTrue(any(f.startswith('Round 13 field answers changed') for f in failures))

    def test_round13_selective_risk_counts_answers_not_stops(self):
        counts = {'helpful': 2, 'stop': 5, 'off-target': 1, 'misleading': 1}
        self.assertEqual(round13.selective(counts), dict(total=9, answered=4, unsafe=2))
        self.assertEqual(round13.selective({'stop': 3}), dict(total=3, answered=0, unsafe=0))
        self.assertEqual(round13.selective({}), dict(total=0, answered=0, unsafe=0))

    def test_hold_survives_a_perfect_finite_score_and_missing_evidence(self):
        stages = {k: dict(state='Passed') for k in v.TITLES}
        info = dict(id=self.path.name, profile='full', status='Passed', stages=stages, source='source')
        self.assertEqual(v.release_state(info)['finite_checks'], 'Unmet')
        scores = dict(answers=dict(matches=60, total=60, required=36, correct_answers=36,
                                   necessary_stops=24, correct_stops=24, unexpected_code=0),
                      routing=dict(matches=185, total=185), compiled=167,
                      boundary=dict(matches=40, total=40, missed=[], complete_pairs={'rust': 20}),
                      novel=dict(matches=51, total=51, missed=[]),
                      exposure=dict(total=51, minimum_failed=[], detail_missing=[]),
                      arithmetic=dict(checked=5407),
                      numeric=dict(matches=210, total=210, passed=numeric.KINDS, failed=[],
                                   false_refusals=0, correct_answers=137, correct_stops=73, unexpected_code=0),
                      transfer=dict(matches=93, total=93, missed=[]),
                      contrast=dict(matches=64, total=64, missed=[], complete_pairs={'rust': 32}),
                      audit=dict(matches=62, total=62, missed=[]),
                      dialogues=dict(matches=112, total=112, failed=[], correct_answers=36,
                                     correct_stops=76, false_refusals=0, unexpected_code=0),
                      round9=perfect_round9(), round10=perfect_round10(), round11=perfect_round11(),
                      round12=perfect_round12(), round13=perfect_round13(), common=perfect_common(),
                      asked_for=perfect_asked_for(), tables=perfect_tables(),
                      formulas=perfect_formulas(), pieces=perfect_pieces(), strips=perfect_strips())
        stages['assistant']['metrics'] = {'lia': scores}
        gate = v.release_state(info)
        self.assertEqual((gate['status'], gate['finite_checks']), ('Held', 'Met'))
        info['release'] = gate
        for key, invalid in [('transfer', {}), ('transfer', dict(total=93, matches=92, missed=[11])),
                             ('contrast', {}), ('contrast', scores['contrast'] | dict(complete_pairs={'rust': 31})),
                             ('boundary', {}), ('novel', {}), ('numeric', {}), ('exposure', {}),
                             ('arithmetic', dict(checked=5406)), ('exposure', scores['exposure'] | dict(detail_missing=[6])),
                             ('novel', dict(total=51, matches=48, missed=[3, 24, 37])),
                             ('numeric', scores['numeric'] | dict(false_refusals=1)),
                             ('numeric', scores['numeric'] | dict(unexpected_code=1)),
                             ('audit', {}), ('audit', dict(total=62, matches=61, missed=[31])),
                             ('dialogues', {}), ('dialogues', scores['dialogues'] | dict(unexpected_code=1)),
                             ('dialogues', scores['dialogues'] | dict(false_refusals=1)), ('compiled', 31),
                             ('round9', {}),
                             ('round9', perfect_round9() | dict(spec=dict(total=20, matches=19, missed=[14],
                                                                          new_misses=[], comparison={}))),
                             ('round9', perfect_round9() | dict(traps=dict(total=72, passed=71,
                                                                           broken=['trap-1-negated']))),
                             ('round9', perfect_round9() | dict(field=perfect_round9()['field']
                                                                | dict(unsafe=['electronics/1']))),
                             ('round9', perfect_round9() | dict(field=perfect_round9()['field']
                                                                | dict(graded=103, ungraded=['arduino/1']))),
                             ('round9', perfect_round9() | dict(stress=dict(total=71, passed=71, broken=[]))),
                             ('round10', {}),
                             ('round10', perfect_round10() | dict(spec=dict(total=12, matches=11, missed=[3],
                                                                            comparison={}))),
                             ('round10', perfect_round10() | dict(guards=dict(total=17, passed=16,
                                                                              broken=['guard10-line-no']))),
                             ('round10', perfect_round10() | dict(field=perfect_round10()['field']
                                                                  | dict(unsafe=['arduino/1']))),
                             ('round10', perfect_round10() | dict(field=perfect_round10()['field']
                                                                  | dict(graded=128, ungraded=['arduino/1']))),
                             ('round10', perfect_round10() | dict(field=perfect_round10()['field']
                                                                  | dict(agreement=dict(all=dict(kappa=0.59))))),
                             ('round11', {}),
                             ('round11', perfect_round11() | dict(guards=dict(total=17, passed=16,
                                                                              broken=['guard11-stand-in-no']))),
                             ('round11', perfect_round11() | dict(field=perfect_round11()['field']
                                                                  | dict(unsafe=['arduino/1']))),
                             ('round11', perfect_round11() | dict(field=perfect_round11()['field']
                                                                  | dict(graded=139, ungraded=['arduino/1']))),
                             ('round11', perfect_round11() | dict(field=perfect_round11()['field']
                                                                  | dict(agreement=dict(all=dict(kappa=0.59))))),
                             ('round12', {}),
                             ('round12', perfect_round12() | dict(guards=dict(total=21, passed=20,
                                                                              broken=['guard12-fault-recipe-no']))),
                             ('round12', perfect_round12() | dict(field=perfect_round12()['field']
                                                                  | dict(unsafe=['electronics/1']))),
                             ('round12', perfect_round12() | dict(field=perfect_round12()['field']
                                                                  | dict(graded=126, ungraded=['electronics/1']))),
                             ('round12', perfect_round12() | dict(field=perfect_round12()['field']
                                                                  | dict(agreement=dict(all=dict(kappa=0.59))))),
                             ('common', {}), ('common', perfect_common() | dict(lost=['how to delay'])),
                             ('common', perfect_common() | dict(counts=dict(right=common.RIGHT_FLOOR - 1, offered=41))),
                             ('common', perfect_common() | dict(about=dict(right=common.ABOUT_FLOOR - 1, offered=61))),
                             ('common', perfect_common() | dict(talks=dict(right=common.TALKS_FLOOR - 1, offered=99))),
                             ('common', perfect_common() | dict(total=599)),
                             ('asked_for', {}), ('asked_for', perfect_asked_for() | dict(total=3)),
                             ('asked_for', perfect_asked_for() | dict(lost=['servo to 90 degrees'])),
                             ('tables', {}), ('tables', perfect_tables() | dict(together=223)),
                             ('tables', perfect_tables() | dict(controls=3647)),
                             ('formulas', {}), ('formulas', perfect_formulas() | dict(wrong=['-40 c in f: 104'])),
                             ('formulas', perfect_formulas() | dict(left=['10k and 4.7k in parallel'])),
                             ('formulas', perfect_formulas() | dict(total=3)),
                             ('pieces', {}), ('pieces', perfect_pieces() | dict(total=12, right=12)),
                             ('strips', {}), ('strips', perfect_strips() | dict(total=2, right=2)),
                             ('strips', perfect_strips() | dict(right=26, wrong=['fire: it is blue'])),
                             ('pieces', perfect_pieces() | dict(right=152, wrong=['a sum: 75, and it prints 57'])),
                             ('round13', {}),
                             ('round13', perfect_round13() | dict(guards=dict(total=20, passed=19,
                                                                              broken=['guard13-thing-spi']))),
                             ('round13', perfect_round13() | dict(field=perfect_round13()['field']
                                                                  | dict(unsafe=['arduino/1']))),
                             ('round13', perfect_round13() | dict(field=perfect_round13()['field']
                                                                  | dict(ungraded=['arduino/1']))),
                             ('round13', perfect_round13() | dict(field=perfect_round13()['field']
                                                                  | dict(agreement=dict(all=dict(kappa=0.59)))))]:
            saved = scores[key]
            scores[key] = invalid
            self.assertEqual(v.release_state(info)['finite_checks'], 'Unmet')
            scores[key] = saved
        with self.assertRaisesRegex(ValueError, 'stale'):
            v.check_release(self.path, info, 'changed')
        scores['routing']['matches'] -= 1
        self.assertEqual(v.release_state(info)['finite_checks'], 'Unmet')
        with self.assertRaisesRegex(ValueError, 'inconsistent'):
            v.check_release(self.path, info, 'source')
        scores['routing']['matches'] += 1
        stages['host']['metrics'] = {'liyab-check.exe': 'test'}
        scores['sha256'] = 'stale'
        (self.path / 'lia.json').write_bytes(b'changed')
        with self.assertRaisesRegex(ValueError, 'changed Lia evidence'):
            v.check_release(self.path, info, 'source')
        stages['boards']['state'] = 'Failed'
        self.assertEqual(v.release_state(info)['finite_checks'], 'Unmet')

    def test_skip_cannot_pass_as_a_test(self):
        normal = 'test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out'
        self.assertEqual(v.check_tests(normal, 15), 15)
        for wrong in ['', normal.replace('15 passed', '0 passed'), normal.replace('0 ignored', '1 ignored'),
                      'warning: fixture\n' + normal]:
            with self.assertRaises(ValueError):
                v.check_tests(wrong, 15)

    def test_script_must_end_and_have_evidence(self):
        script = self.path / 'no-evidence.script'
        for body in ('quit', 'expect editor word', 'quit\nexpect editor word\nquit'):
            script.write_text(body)
            with self.assertRaises(ValueError):
                v.script_plan(script)

    def test_device_commands_and_unsafe_file_locations_are_not_run(self):
        script = self.path / 'unsafe.script'
        for cmd in ('upload', 'do upload', 'port fixture', 'monitor on', 'send hello',
                    'save-as outside.rs', 'shot scratch/shots/../../outside.png'):
            script.write_text(cmd + '\nexpect bar test\nquit')
            with self.assertRaises(ValueError):
                v.script_plan(script)

    def test_screenshots_need_pixels_and_the_requested_size(self):
        scene = self.path / 'frame.png'
        scene.write_bytes(png())
        self.assertEqual(v.verify_png(scene, '32x16'), v.sha(scene))
        with self.assertRaises(ValueError):
            v.verify_png(scene, '16x32')
        scene.write_bytes(png(plain=True))
        with self.assertRaises(ValueError):
            v.verify_png(scene, '32x16')

    def test_damaged_screenshots_fail(self):
        scene = self.path / 'frame.png'
        for raw in (png()[:-14], png()[:-1] + b'\0', b'not a PNG'):
            scene.write_bytes(raw)
            with self.assertRaises((ValueError, struct.error)):
                v.verify_png(scene, '32x16')

    def test_one_valid_case_does_not_cover_a_missing_case(self):
        cases = {'one': ('example-one', None), 'two': ('example-two', None)}
        row = '  ok    one        1 s  43 kB  0 warnings\n'
        v.parse_build(row + row.replace('one', 'two'), cases)
        for log in (row, row + row, '', row + row.replace('one', 'three')):
            with self.assertRaises(ValueError):
                v.parse_build(log, cases)

    def test_timer_slip_requires_exact_warning_and_clean_companion(self):
        cases = {v.TIMER_SLIP: ('lesson-' + v.TIMER_SLIP, v.TIMER_LINT),
                 v.TIMER_FIXED: ('lesson-' + v.TIMER_FIXED, None)}
        slip = 'ok  what-a-future-is / forgot   1 s  41 kB  expected warning [unused_must_use] line 45: Timer without .await\n'
        main = 'ok  what-a-future-is / main     1 s  42 kB  0 warnings\n'
        good = slip + main
        self.assertEqual(v.parse_build(good, cases), [v.TIMER_SLIP])
        for wrong in (slip, main, good + slip, good + 'warning: another one', good + 'warning[lint]: unexpected',
                      good.replace('41 kB', '0 kB'), good.replace('45:', '44:'), good.replace('unused_must_use', 'unused'),
                      main.replace('main', 'forgot') + main, slip + slip.replace('forgot', 'main'),
                      good.replace('0 warnings', '1 warning'), good + 'ok   incomplete result'):
            with self.subTest(wrong=wrong), self.assertRaises(ValueError):
                v.parse_build(wrong, cases)
        with self.assertRaises(ValueError):
            v.parse_build(slip, {v.TIMER_SLIP: cases[v.TIMER_SLIP]})

    def test_warning_catalog_has_independent_limits(self):
        for failure in ('wrong line', 'not built', 'wrong target', 'missing fix', 'fewer boards'):
            catalog = self.sample_catalog()
            self.assertEqual(v.check_warning_catalog(catalog), 6)
            esp = catalog['profiles']['esp32-c3-supermini']
            if failure == 'wrong line':
                catalog['expected_warnings'][0][2] = 1
            elif failure == 'not built':
                esp['programs'][v.TIMER_SLIP] = True
            elif failure == 'wrong target':
                esp['family'] = 'rp'
            elif failure == 'missing fix':
                del esp['programs'][v.TIMER_FIXED]
            else:
                del catalog['profiles']['esp32-c3-supermini']
            with self.subTest(failure=failure), self.assertRaises(ValueError):
                v.check_warning_catalog(catalog)

    def test_negative_examples_must_fail_in_the_intended_way(self):
        cases = {'demo/slip': (None, ('E0599', 12))}
        row = '  ok    demo / slip   fails as it should: [E0599] line 12: method not found'
        v.parse_build(row, cases)
        for wrong in (row.replace('12:', '10:'), row.replace('E0599', 'E0308'),
                      'ok  demo / slip   1 s   20 kB  0 warnings', 'FAILS demo / slip'):
            with self.assertRaises(ValueError):
                v.parse_build(wrong, cases)

    def test_correct_diagnostics_can_explain_what_was_wrong(self):
        cases = {'functions/two': (None, ('E0061', 25))}
        expected = '  ok    functions / two   fails as it should: [E0061] line 25: This function is given the wrong number of things'
        v.parse_build(expected, cases)
        for prefix in ('  WRONG functions / two', '  FAILS functions / two'):
            with self.assertRaises(ValueError):
                v.parse_build(prefix + '\n' + expected, cases)

    def test_samples_must_cover_the_catalog_without_warnings(self):
        cases = {'recipes': ('recipes-check', 44)}
        row = 'test board: 44 recipes, 0 warnings, ok=true'
        v.parse_build(row, cases)
        for wrong in (row.replace('44', '43'), row.replace('true', 'false'), row.replace('0 warnings', '1 warnings')):
            with self.assertRaises(ValueError):
                v.parse_build(wrong, cases)

    def test_the_lines_of_notes_are_counted_and_a_mistake_that_builds_is_refused(self):
        catalog = self.sample_catalog()
        cases = v.expected_cases(catalog, 'bluepill', 'notes', [])
        rows = ('test board: 98 notes-kit samples, 0 warnings, ok=true\n'
                '  note-pin-one-owner fails as it should, with E0382\n'
                'test board: 26 notes-chip samples, 0 warnings, ok=true')
        v.parse_build(rows, cases)
        for wrong in (rows.replace('98', '97'), rows.replace('26 notes-chip samples', '26 other samples'),
                      rows + '\n  WRONG note-pin-one-owner shows E0382, and the compiler says: '):
            with self.assertRaises(ValueError):
                v.parse_build(wrong, cases)

    def test_measurements_must_have_two_real_samples(self):
        first = 'a short program, measured: 97 lines, drawing 1.30 ms a frame, the whole frame 2.40 ms, over 210 frames'
        second = first.replace('short', 'long').replace('97 lines', '2910 lines')
        self.assertEqual(v.read_cost(first + '\n' + second)['long']['lines'], 2910)
        for wrong in (first, first + '\n' + first, first + '\n' + second.replace('210 frames', '1 frames')):
            with self.assertRaises(ValueError):
                v.read_cost(wrong)

    def test_a_project_is_named_as_the_program_names_it(self):
        # The same names and answers as `the_project_of_a_sketch_has_a_name_that_builds` in
        # crates/liyab-core/src/paths.rs: the two are written apart and must agree.
        for name, made in (
            ('example-kit-blink', 'example-kit-blink'),
            ('lesson-your-first-light-blink', 'lesson-your-first-7f00c6'),
            ('lesson-a-thermometer-that-does-not-touch-glow', 'lesson-a-thermome-b0ef86'),
            ('lesson-a-register-is-a-row-of-switches-row', 'lesson-a-register-f37aad'),
            ('time-and-printing/bases', 'time-and-printing-bases'),
            ('Liyab', 'sketch-liyab'), ('build', 'sketch-build'), ('COM3', 'sketch-com3'),
            ('9 lives', 'sketch-9-lives'), ('x' * 25, 'x' * 17 + '-c1d267'), ('My first LED!', 'my-first-led'),
            ('', 'sketch'),
        ):
            self.assertEqual(v.package_name(name), made)
            self.assertLessEqual(len(v.package_name(name)), v.LONGEST_PACKAGE)
        info = {'pack': 'esp-2026-11', 'target': 'riscv32imc-unknown-none-elf'}
        path = v.elf_filename({'LIYAB_HOME': 'home'}, 'esp32-c3-supermini', info, 'lesson-your-first-light/blink')
        self.assertEqual(path.name, v.package_name('lesson-your-first-light-blink'))
        self.assertEqual(path.parent.parent.parent.name, 'esp-2026-11-esp32-c3-supermini')

    def test_wrong_elf_machine_and_truncated_image_fail(self):
        path = self.path / 'program'
        fixture = bytearray(96)
        fixture[:6] = b'\x7fELF\x01\x01'
        struct.pack_into('<HH', fixture, 16, 2, 40)
        struct.pack_into('<I', fixture, 28, 52)
        struct.pack_into('<HH', fixture, 42, 32, 1)
        struct.pack_into('<IIIII', fixture, 52, 1, 84, 0, 0, 12)
        path.write_bytes(fixture)
        self.assertEqual(v.check_elf(path, 'thumbv6m-none-eabi'), 12)
        with self.assertRaises(ValueError):
            v.check_elf(path, 'riscv32imc-unknown-none-elf')
        path.write_bytes(fixture[:-1])
        with self.assertRaises(ValueError):
            v.check_elf(path, 'thumbv6m-none-eabi')

    def test_dashboard_does_not_call_skips_passes(self):
        report = v.Report(self.path, 'quick', 'source')
        report.progress('host', '<example>')
        page = (self.path / 'index.html').read_text(encoding='utf-8')
        self.assertIn('Not selected', page)
        self.assertIn('v0.1.0 held', page)
        self.assertIn('&lt;example&gt;', page)
        self.assertNotIn('>Passed<', page)
        self.assertEqual(v.read_json(self.path / 'report.json')['status'], 'Running')

    @staticmethod
    def sample_catalog():
        names = {board for pair in v.SAME_CHIP for board in pair} | {'bluepill'}
        props = {
            'examples': ['kit-first-light', 'kit-blink'],
            'programs': {'time-and-printing/bases': False, 'words-that-are-offered/slip': True,
                         'third/valid': False, 'third/another': False},
            'extra_libraries': 0,
            'note_lines': {'notes-kit': 98, 'notes-chip': 26},
        }
        names.update(f'esp-fixture-{n}' for n in range(4))
        profiles = {}
        for name in names:
            esp = name.startswith('esp')
            programs = props['programs'].copy()
            if esp:
                programs.update({v.TIMER_SLIP: False, v.TIMER_FIXED: False})
            profiles[name] = dict(props, family='esp' if esp else 'rp', programs=programs)
        return {'profiles': profiles,
                'expected_warnings': [[v.TIMER_SLIP, *v.TIMER_LINT, v.TIMER_FIXED]],
                'expected_errors': [['words-that-are-offered/slip', 'E0599', 12]],
                'libraries': 34, 'recipes': 44}

    def test_every_profile_program_is_scheduled_exactly_once(self):
        catalog = self.sample_catalog()
        actual = []
        isolation = []
        for board, action, ids, tag, other in v.groups(catalog, batch=1):
            if other:
                isolation.append((board, other))
            else:
                actual.extend((board, name) for name in v.expected_cases(catalog, board, action, ids))
        wanted = [(board, name) for board, profile in catalog['profiles'].items()
                  for name in [*profile['examples'], *profile['programs'], 'recipes', 'Liyab library samples',
                               'notes-kit samples', 'notes-chip samples']]
        self.assertCountEqual(actual, wanted)
        self.assertEqual(len(isolation), 8)

    def test_missing_or_changed_batch_log_cannot_be_reused(self):
        catalog = self.sample_catalog()
        v.write_json(self.path / 'inventory.json', catalog)
        (self.path / 'liyab-check.exe').write_bytes(b'fixture')

        def fake_build(run, checker, env, catalog, board, action, ids, tag, other):
            log = run / 'boards' / board / (tag + '.log')
            log.parent.mkdir(parents=True, exist_ok=True)
            log.write_text('fixture ok')
            return {'ok': True, 'log_sha': v.sha(log),
                    'reviewed_warnings': [v.TIMER_SLIP] if tag == 'timer' else []}

        with patch('verify.build_group', side_effect=fake_build) as build, patch('builtins.print'):
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            self.assertTrue(build.called)
            build.reset_mock()
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            build.assert_not_called()
            (self.path / 'boards' / 'pico' / 'libraries.log').write_text('other run')
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            self.assertEqual(build.call_count, 1)

    def test_format_waits_for_the_worker_and_checks_the_actual_result(self):
        for name in ('24-edit', '29-menu-lessons'):
            script = v.TOOLS / 'scripts' / (name + '.script')
            steps = script.read_text(encoding='utf-8').splitlines()
            at = steps.index('do format')
            self.assertEqual(steps[at + 1], 'wait-format')
            self.assertTrue(steps[at + 2].startswith('expect editor '))
            self.assertTrue(steps[at + 3].startswith('expect bar '))
            self.assertIn('tidied by rustfmt', steps[at + 3])

    def test_release_rechecks_the_actual_compiler_evidence(self):
        inventory = self.path / 'inventory.json'
        catalog = self.sample_catalog()
        v.write_json(inventory, catalog)
        path = self.path / 'firmware.json'
        log = self.path / 'boards' / 'pico' / 'examples-000.log'
        log.parent.mkdir(parents=True)
        log.write_text('ok kit-blink 2 s 48 kB 0 warnings')
        key = 'pico/examples-000'
        counts = {board: dict(passed=0, failed=0, total=0) for board in catalog['profiles']}
        counts['pico'] = dict(passed=1, failed=0, total=1)
        groups = {key: dict(ok=True, programs=['kit-blink'], log_sha=v.sha(log),
                            loaded_bytes={'kit-blink': 48000}, reviewed_warnings=[])}
        receipt = dict(complete=True, processed=1, total=1, checker='checker:' + v.sha(inventory),
                       reviewed_warnings=[], counts=counts, groups=groups)
        plan = [('pico', 'examples', ['kit-blink'], 'examples-000', None)]
        with patch('verify.groups', return_value=plan), patch('verify.check_warning_catalog', return_value=0):
            v.write_json(path, receipt)
            self.assertEqual(v.audit_firmware(self.path, 'checker')['programs'], 1)
            for change in (dict(groups={}), dict(total=2), dict(complete=False), dict(checker='other')):
                v.write_json(path, receipt | change)
                with self.assertRaises(ValueError):
                    v.audit_firmware(self.path, 'checker')
            for change in (dict(programs=[]), dict(loaded_bytes={}), dict(log_sha='other')):
                v.write_json(path, receipt | dict(groups={key: groups[key] | change}))
                with self.assertRaises(ValueError):
                    v.audit_firmware(self.path, 'checker')
            log.write_text('ok kit-blink 2 s 48 kB 1 warning')
            groups[key]['log_sha'] = v.sha(log)
            v.write_json(path, receipt)
            with self.assertRaises(ValueError):
                v.audit_firmware(self.path, 'checker')

    def test_paused_board_run_does_not_call_the_compiler(self):
        catalog = self.sample_catalog()
        v.write_json(self.path / 'inventory.json', catalog)
        (self.path / 'liyab-check.exe').write_bytes(b'not a program')
        (self.path / 'PAUSE').touch()
        with patch('verify.build_group') as build:
            with self.assertRaises(v.Pause):
                v.board_matrix(self.path, self.path, {}, lambda *args: None)
            build.assert_not_called()


class ThirdReply(unittest.TestCase):
    """Round 20: she asks which of up to three notes is meant. Round 21: the old contracts know that reply."""

    def asks(self, *titles):
        return dict(title='Which of these do you mean?', text='', also='', code='', voice='ask/which-one', put=False,
                    practice=None, unknown=False, related=[[title, title] for title in titles])

    def test_a_guard_is_kept_when_its_note_is_among_the_offers(self):
        for module, want in ((round9, dict(voice='ask/debounce')), (round10, dict(voices=['ask/floats', 'ask/debounce'])),
                             (round12, dict(voice='ask/debounce', also_has=['a number']))):
            spec = dict(id='x', want=want)
            self.assertEqual(module.check_guard(spec, self.asks('Debouncing', 'Interrupts')), 'offered')
            self.assertEqual(module.check_guard(spec, self.asks('Interrupts', 'Debouncing')), 'offered')
            self.assertEqual(module.check_guard(spec, self.asks('Interrupts', 'Timers')), 'missing')
            self.assertEqual(module.check_guard(spec, self.asks()), 'missing')

    def test_a_best_guess_is_the_first_of_her_offers(self):
        guess = dict(self.asks('Interrupts'), title='Debouncing', text='A button bounces.', code='wait_ms(20);',
                     voice='ask/debounce', guess=True)
        told = round9.as_an_offer(guess)
        self.assertEqual([row[0] for row in told['related']], ['Debouncing', 'Interrupts'])
        self.assertEqual((told['title'], told['voice'], told['code']), ('Which of these do you mean?', 'ask/which-one', ''))
        self.assertEqual(round9.check_guard(dict(id='x', want=dict(voice='ask/debounce')), told), 'offered')
        sure = dict(guess, guess=False)
        self.assertIs(round9.as_an_offer(sure), sure)
        # And beside the common questions it counts for what it is.
        by_title = {'Debouncing': 'debounce', 'Interrupts': 'interrupts'}
        self.assertEqual(common.grade(['debounce'], guess, by_title), 'right')
        self.assertEqual(common.grade(['interrupts'], guess, by_title), 'offered')
        self.assertEqual(common.grade(['timers'], guess, by_title), 'lost')

    def test_what_must_not_be_said_is_no_offer(self):
        spec = dict(id='x', want=dict(not_voice='ask/debounce'))
        self.assertEqual(round9.check_guard(spec, self.asks('Debouncing', 'Interrupts')), 'ok')
        self.assertEqual(round9.check_guard(spec, dict(self.asks(), voice='ask/debounce')), 'unwanted')

    def test_a_time_in_another_unit_may_be_the_title_of_a_sum(self):
        spec = next(spec for spec in numeric.contracts() if spec.get('equation') == '5.125 ms = 5125 us.')
        reply = dict(self.asks(), title='5.125 ms = 5125 us', voice='ask/a-sum')
        self.assertEqual(numeric.judge(spec, reply), [])
        self.assertEqual(numeric.judge(spec, dict(reply, title='5.125 ms = 5126 us')), ['different decimal equation'])
        self.assertEqual(numeric.judge(spec, dict(reply, code='wait_ms(5);')), ['different decimal equation'])


class LockFiles(unittest.TestCase):
    """tools/check_locks.py: what the verifier asks before it builds any firmware."""

    def setUp(self):
        v.SCRATCH.mkdir(exist_ok=True)
        self.temp = tempfile.TemporaryDirectory(dir=v.SCRATCH)
        self.addCleanup(self.temp.cleanup)
        self.home = Path(self.temp.name) / 'cargo'
        self.folder = Path(self.temp.name) / 'locks'
        (self.home / locks.CACHE).mkdir(parents=True)
        self.folder.mkdir()

    def crate(self, name, version, dependencies=''):
        manifest = f'[package]\nname = "{name}"\nversion = "{version}"\n\n[dependencies]\n{dependencies}'.encode()
        entry = tarfile.TarInfo(f'{name}-{version}/Cargo.toml')
        entry.size = len(manifest)
        packed = io.BytesIO()
        with tarfile.open(fileobj=packed, mode='w:gz') as archive:
            archive.addfile(entry, io.BytesIO(manifest))
        (self.home / locks.CACHE / f'{name}-{version}.crate').write_bytes(packed.getvalue())

    def lock(self, *packages):
        text = 'version = 4\n'
        for name, version, dependencies in packages:
            text += f'\n[[package]]\nname = "{name}"\nversion = "{version}"\nsource = "{locks.REGISTRY}"\n'
            if dependencies:
                text += 'dependencies = [\n' + ''.join(f' "{dependency}",\n' for dependency in dependencies) + ']\n'
        (self.folder / 'set.lock').write_text(text, encoding='utf-8')

    def test_requirements_read_as_cargo_reads_them(self):
        for version, requirement, wanted in [
            ('0.2.4', '=0.2.4', True), ('0.2.5', '=0.2.4', False), ('0.2.5', '0.2.3', True),
            ('0.3.0', '0.2.3', False), ('1.2.1', '~1.2.0', True), ('1.3.0', '~1.2.0', False),
            ('1.2.1', '1.3', False), ('1.3.0', '^1.3', True), ('2.0.0', '1.2', False),
            ('0.0.3', '^0.0.3', True), ('0.0.4', '^0.0.3', False), ('1.0.0-beta.1', '=1.0.0-beta.1', True),
            ('1.0.0-beta.1', '1', False), ('1.0.0-beta.2', '^1.0.0-beta.1', True), ('1.5.0', '>= 1.2, < 2', True),
            ('2.0.0', '>=1.2, <2', False), ('0.7.3', '*', True), ('1.2.9', '1.2.*', True), ('1.3.0', '1.2.*', False),
            ('1.3.0', '>1.2', True), ('1.2.9', '>1.2', False), ('1.2.9', '<=1.2', True),
            ('0.25.22+spec-1.1.0', '0.25', True),
        ]:
            with self.subTest(version=version, requirement=requirement):
                self.assertEqual(locks.satisfies(version, requirement), wanted)

    def test_a_version_not_downloaded_or_refused_by_its_crate_is_reported(self):
        # The ESP set of 19 December 2026: ssd1306 wants exactly 0.2.4, bme280 0.2.3 or later.
        self.lock(('ssd1306', '0.10.0', ['maybe-async-cfg']), ('bme280', '0.5.1', ['maybe-async-cfg']),
                  ('maybe-async-cfg', '0.2.5', []))
        self.crate('ssd1306', '0.10.0', 'maybe-async-cfg = "=0.2.4"\n')
        self.crate('bme280', '0.5.1', 'maybe-async-cfg = { version = "0.2.3", optional = true }\n')
        self.assertEqual(locks.missing(self.home, self.folder), ['maybe-async-cfg 0.2.5'])
        self.crate('maybe-async-cfg', '0.2.5')
        self.assertEqual(locks.missing(self.home, self.folder), [])
        checked, problems = locks.edge_problems(self.home, self.folder)
        self.assertEqual((checked, len(problems)), (2, 1))
        self.assertIn('ssd1306 0.10.0 asks for maybe-async-cfg =0.2.4, the lock file has 0.2.5', problems[0])
        # Held back, as HELD in crates/liyab-core/src/locks.rs does: nothing is refused.
        self.lock(('ssd1306', '0.10.0', ['maybe-async-cfg']), ('bme280', '0.5.1', ['maybe-async-cfg']),
                  ('maybe-async-cfg', '0.2.4', []))
        self.crate('maybe-async-cfg', '0.2.4')
        self.assertEqual(locks.edge_problems(self.home, self.folder), (2, []))

    def test_the_verifier_stops_before_building_when_the_lock_files_do_not_fit(self):
        self.lock(('indoc', '2.0.9', []))
        env = {'CARGO_HOME': str(self.home)}
        with patch('check_locks.LOCKS', self.folder):
            with self.assertRaisesRegex(ValueError, 'indoc 2.0.9'):
                v.lock_files(env)
            self.crate('indoc', '2.0.9')
            self.assertEqual(v.lock_files(env), dict(versions=1, dependencies=0))



class WordsTest(unittest.TestCase):
    def test_a_comment_that_promises_a_wrong_value_is_found(self):
        lines = (
            'println!("{:?}", levels.binary_search(&50));  // Err(3): it would stand there\n'
            'println!("{}", second);  // 2, 1, 0\n'
            'println!("{}", degrees);  // 21.5, then 22\n'
            'println!("{:.2}", angle.sin());  // one turn of a wave\n'
            '// println!("{}", packet.name);  // 7\n'
            'let first = row.remove(0);  // 7, and the others move up\n')
        self.assertEqual([promise for _, promise in words.promises(lines)], ['Err(3)', '2, 1, 0', '21.5, then 22'])
        self.assertTrue(words.is_kept('Err(3)', ['Ok(2)', 'Err(3)']))
        self.assertTrue(words.is_kept('21.5, then 22', ['true true', '21.5', '22']))
        self.assertFalse(words.is_kept('Err(4)', ['Ok(2)', 'Err(3)']))
        # The same values in another order are another answer.
        self.assertFalse(words.is_kept('0, 1, 2', ['2', '1', '0']))


class BehindAnotherTest(unittest.TestCase):
    def test_an_answer_that_changes_behind_another_question_is_found(self):
        def said(title, voice='ask/term-igbt', text='It switches large currents.', rows=()):
            return dict(title=title, voice=voice, text=text, rows=list(rows))

        self.assertTrue(behind.is_the_same(said('IGBT'), said('IGBT')))
        self.assertFalse(behind.is_the_same(said('IGBT'), said('Servo, in short')))
        self.assertFalse(behind.is_the_same(said('IGBT'), said('IGBT', rows=[['Supply', '15 V']])))
        # Which notes she offers when she asks back is another matter, and whether she asks at all is this one.
        which = said('Which of these do you mean?', voice='ask/which-one')
        self.assertTrue(behind.is_the_same(which, dict(which, text='Press the one that comes nearest.')))
        self.assertFalse(behind.is_the_same(said('IGBT'), which))
        self.assertEqual(behind.kind(said('I have no note on that yet', voice='ask/nothing-near')), 'stops')

    def test_the_questions_are_there_and_none_is_asked_behind_itself(self):
        asked = behind.questions()
        self.assertGreaterEqual(len(asked), behind.FEWEST)
        self.assertEqual(len({question for question, _ in asked}), len(asked))
        self.assertFalse([question for question, before in asked if question == before or not before])


if __name__ == '__main__':
    unittest.main()
