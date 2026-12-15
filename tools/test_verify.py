"""Failure fixtures for the offline verifier. No compiler, editor or device is opened."""

from pathlib import Path
import json
import struct
import tempfile
import unittest
from unittest.mock import patch
import zlib

import verify as v


def png(plain=False):
    def chunk(kind, data):
        return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data))

    header = struct.pack('>IIBBBBB', 32, 16, 8, 2, 0, 0, 0)
    scanlines = b''.join(b'\0' + bytes([0 if plain else n]) * 96 for n in range(16))
    return (b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', header)
            + chunk(b'IDAT', zlib.compress(scanlines)) + chunk(b'IEND', b''))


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
        row = dict(generated=80, sketches=79, revisions=8, verified_schedules=9,
                   checker='new', corpus='reviewed')
        header = '62 host models passed. All output lines matched.\n'
        log = header + 'coach-proof ' + json.dumps(row)
        self.assertEqual(v.coach_proof(log, 'new', 'reviewed')['revisions'], 8)
        for mismatch in [dict(generated=79), dict(revisions=0), dict(verified_schedules=8),
                         dict(sketches=80), dict(checker='old'), dict(corpus='old'), dict(sketches=True)]:
            with self.assertRaises(ValueError):
                v.coach_proof(header + 'coach-proof ' + json.dumps(row | mismatch), 'new', 'reviewed')
        for incomplete in [header, log + '\n' + log, log.replace('62 host', '61 host')]:
            with self.assertRaises(ValueError):
                v.coach_proof(incomplete, 'new', 'reviewed')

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

    def test_measurements_must_have_two_real_samples(self):
        first = 'a short program, measured: 97 lines, drawing 1.30 ms a frame, the whole frame 2.40 ms, over 210 frames'
        second = first.replace('short', 'long').replace('97 lines', '2910 lines')
        self.assertEqual(v.read_cost(first + '\n' + second)['long']['lines'], 2910)
        for wrong in (first, first + '\n' + first, first + '\n' + second.replace('210 frames', '1 frames')):
            with self.assertRaises(ValueError):
                v.read_cost(wrong)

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
        }
        return {'profiles': {name: props for name in names},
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
                  for name in [*profile['examples'], *profile['programs'], 'recipes', 'Liyab library samples']]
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
            return {'ok': True, 'log_sha': v.sha(log)}

        with patch('verify.build_group', side_effect=fake_build) as build, patch('builtins.print'):
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            self.assertTrue(build.called)
            build.reset_mock()
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            build.assert_not_called()
            (self.path / 'boards' / 'pico' / 'libraries.log').write_text('other run')
            v.board_matrix(self.path, self.path, {}, lambda *args: None)
            self.assertEqual(build.call_count, 1)

    def test_paused_board_run_does_not_call_the_compiler(self):
        catalog = self.sample_catalog()
        v.write_json(self.path / 'inventory.json', catalog)
        (self.path / 'liyab-check.exe').write_bytes(b'not a program')
        (self.path / 'PAUSE').touch()
        with patch('verify.build_group') as build:
            with self.assertRaises(v.Pause):
                v.board_matrix(self.path, self.path, {}, lambda *args: None)
            build.assert_not_called()


if __name__ == '__main__':
    unittest.main()
