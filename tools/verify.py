"""Offline engineering checks for Liyab IDE. Python 3.11+, Windows, standard library only.

Run python tools/verify.py --help for profiles. This runner never programs hardware.
Local screenshots, questions and compiler logs are private, under scratch/verification.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import html
import json
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import threading
import time
import tomllib
import zlib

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
import check_locks as locks

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / 'tools'
CORE = ROOT / 'crates' / 'liyab-core'
SCRATCH = ROOT / 'scratch'
RUNS = SCRATCH / 'verification'
SIZES = ('1280x720', '1366x705', '1100x620', '960x540')
# The weights of the two networks Lia reads with, as tools/make_sense.py pins them: the encoder (Round 14) and the
# judge (Round 21).
SENSE_WEIGHTS = '53aa51172d142c89d9012cce15ae4d6cc0ca6895895114379cacb4fab128d9db'
JUDGE_WEIGHTS = '821d1aa69520101d6e0737f78a042ae25b19e5cb9160701909d10434f4aeb0ae'
FRAME_MS = 1000 / 60


def sha(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def taught(weights: str, steps: str) -> str:
    """The name of a network as Liyab carries it: the pinned weights with the steps of its teaching. The program says
    which one it holds, and it has to be the one that these two make (tools/make_sense.py, with_delta)."""
    return hashlib.sha256(weights.encode() + (CORE / 'training' / steps).read_bytes()).hexdigest()


def reads_with_both(gate: dict) -> bool:
    """Whether a program weighs what a question means, and reads a note with it before she says the note."""
    return (gate.get('switched_on') is True and gate.get('at_work') is True and gate.get('declared', 0) > 0
            and gate.get('encoder') == taught(SENSE_WEIGHTS, 'encoder.delta')
            and gate.get('judge_at_work') is True and gate.get('judge') == taught(JUDGE_WEIGHTS, 'judge.delta'))


def now() -> str:
    return dt.datetime.now().astimezone().isoformat(timespec='seconds')


def replace_file(path: Path, content: str) -> None:
    temp = path.with_suffix(path.suffix + '.new')
    temp.write_text(content, encoding='utf-8', newline='\n')
    os.replace(temp, path)


def write_json(path: Path, data) -> None:
    replace_file(path, json.dumps(data, ensure_ascii=False, indent=2) + '\n')


def check(condition, why: str) -> None:
    if not condition:
        raise ValueError(why)


def environment(target: Path) -> dict:
    # Never inherit permission from a manual hardware or native file-picker test.
    env = os.environ.copy()
    for name in list(env):
        if name.upper().startswith('LIYAB_'):
            del env[name]
    env.update(
        LIYAB_HOME=str(SCRATCH / 'home'), CARGO_NET_OFFLINE='true',
        CARGO_TARGET_DIR=str(target), CARGO_TERM_COLOR='never',
        PYTHONUTF8='1', RUST_BACKTRACE='0',
    )
    return env


def execute(argv, cwd: Path, env: dict, logfile: Path, timeout: int) -> tuple[int, str]:
    """Write the log immediately, including the partial log on timeout or interruption."""
    logfile.parent.mkdir(parents=True, exist_ok=True)
    with logfile.open('wb') as output:
        job = subprocess.run(
            list(map(str, argv)), cwd=cwd, env=env, stdin=subprocess.DEVNULL,
            stdout=output, stderr=subprocess.STDOUT, timeout=timeout, check=False,
        )
    return job.returncode, logfile.read_text(encoding='utf-8', errors='replace')


def verify_png(path: Path, size: str) -> str:
    """Verify the non-interlaced RGB(A) captures the editor writes, not just their names."""
    raw = path.read_bytes()
    check(raw[:8] == b'\x89PNG\r\n\x1a\n', f'{path.name}: bad PNG signature')
    offset = 8
    packed = bytearray()
    stride = 0
    while offset < len(raw):
        length, kind = struct.unpack_from('>I4s', raw, offset)
        end = offset + 8 + length
        check(end + 4 <= len(raw), f'{path.name}: truncated PNG chunk')
        chunk = raw[offset + 8:end]
        crc = struct.unpack_from('>I', raw, end)[0]
        check(zlib.crc32(kind + chunk) == crc, f'{path.name}: damaged PNG chunk')
        if kind == b'IHDR':
            width, height, bits, color, compression, filters, interlace = struct.unpack('>IIBBBBB', chunk)
            check(f'{width}x{height}' == size, f'{path.name}: got {width}x{height}, expected {size}')
            check(bits == 8 and color in (2, 6) and not (compression or filters or interlace),
                  f'{path.name}: unexpected screenshot encoding')
            stride = width * (4 if color == 6 else 3) + 1
        elif kind == b'IDAT':
            packed.extend(chunk)
        offset = end + 4
        if kind == b'IEND':
            break
    check(stride and kind == b'IEND' and offset == len(raw), f'{path.name}: incomplete PNG')
    rows = zlib.decompress(packed)
    check(len(rows) == stride * height, f'{path.name}: missing scan lines')
    check(max(rows[::stride]) <= 4, f'{path.name}: unknown row filter')
    # A flat fill produces at most a few different filtered rows. This is a smoke test,
    # not proof of contrast, absence of clipping or correct artwork.
    variants = set()
    for start in range(0, len(rows), stride):
        variants.add(rows[start:start + stride])
        if len(variants) >= 12:
            break
    check(len(variants) >= 12, f'{path.name}: blank or almost flat capture; inspect it')
    return hashlib.sha256(raw).hexdigest()


def script_plan(path: Path) -> tuple[int, list[str]]:
    commands = [s.strip() for s in path.read_text(encoding='utf-8-sig').splitlines()
                if s.strip() and not s.strip().startswith('#')]
    check(commands and commands[-1] == 'quit' and commands.count('quit') == 1,
          f'{path.stem}: needs one final quit')
    pictures = []
    for line in commands:
        verb, _, arg = line.partition(' ')
        forbidden = {'upload', 'port', 'monitor', 'send', 'native', 'real-file', 'choose'}
        check(verb not in forbidden and not (verb == 'do' and arg.split(' ')[0] in forbidden),
              f'{path.stem}: physical or native test not allowed')
        if verb in ('shot', 'open-file', 'save-as'):
            relative = arg.replace('\\', '/')
            check(re.fullmatch(r'scratch/(?:shots|elsewhere)/[\w./-]+', relative)
                  and '..' not in relative.split('/'), f'{path.stem}: path outside the test run')
            if verb == 'shot':
                pictures.append(relative)
    check(len(set(pictures)) == len(pictures), f'{path.stem}: duplicate picture name')
    expectations = sum(line.startswith('expect ') for line in commands)
    check(expectations or pictures or path.stem == '06-cost', f'{path.stem}: has no evidence')
    return expectations, pictures


def read_cost(log: str) -> dict:
    pairs = re.findall(
        r'^a (short|long) program, measured: (\d+) lines, drawing ([\d.]+) ms a frame, '
        r'the whole frame ([\d.]+) ms, over (\d+) frames', log, re.M,
    )
    check(len(pairs) == 2 and [p[0] for p in pairs] == ['short', 'long'], 'missing frame samples')
    metrics = {}
    for kind, lines, draw, frame, count in pairs:
        check(int(count) >= 60 and 0 < float(draw) <= float(frame), f'{kind}: invalid sample')
        metrics[kind] = dict(lines=int(lines), draw_ms=float(draw), frame_ms=float(frame), frames=int(count))
    check(metrics['long']['lines'] >= 10 * metrics['short']['lines'], 'long editor sample did not grow')
    return metrics


def windows(run: Path, release: Path, sizes=SIZES, update=None) -> list[dict]:
    """Each scenario is run in its own new working folder. No previous capture can pass."""
    env = environment(release.parent)
    folder = run / 'windows'
    folder.mkdir(parents=True, exist_ok=False)
    program = folder / 'liyab.exe'
    shutil.copy2(release / program.name, program)
    digest = sha(program)
    scripts = sorted((TOOLS / 'scripts').glob('*.script'))
    check(len(scripts) >= 39, 'missing window scenarios')
    plans = [(script, sha(script), *script_plan(script)) for script in scripts]
    total = len(plans) * len(sizes)
    results = []
    for size in sizes:
        for script, script_hash, expectations, pictures in plans:
            if (run / 'PAUSE').exists():
                raise Pause('Paused before the next window scenario.')
            case = folder / size / script.stem
            case.mkdir(parents=True)
            started = time.monotonic()
            row = dict(size=size, name=script.stem, script_sha=script_hash,
                       expectations=expectations, screenshots={}, ok=False)
            try:
                check(sha(script) == script_hash, 'script changed while running')
                for relative in pictures:
                    (case / relative).parent.mkdir(parents=True, exist_ok=True)
                (case / 'scratch' / 'elsewhere' / 'class').mkdir(parents=True, exist_ok=True)
                code, log = execute([program, '--aside', '--size', size, '--script', script],
                                    case, env, case / 'app.log', 900)
                row['exit'] = code
                check(code == 0, f'editor exit {code}: see app.log')
                check('panicked at' not in log, 'panic in window log')
                for relative in pictures:
                    row['screenshots'][relative] = verify_png(case / relative, size)
                if len(pictures) > 1:
                    check(len(set(row['screenshots'].values())) > 1, 'the entire scene stayed still')
                if script.stem == '06-cost':
                    row['timing'] = read_cost(log)
                    check(max(v['frame_ms'] for v in row['timing'].values()) <= FRAME_MS,
                          'mean frame cost over 60 Hz budget; retest alone')
                row['ok'] = True
            except (OSError, ValueError, struct.error, zlib.error, subprocess.TimeoutExpired) as exc:
                row['error'] = str(exc)
            row['seconds'] = round(time.monotonic() - started, 2)
            results.append(row)
            write_json(folder / 'matrix.json', dict(
                expected=total, app_sha=digest, complete=len(results) == total, rows=results,
            ))
            print(f'[{len(results)}/{total}] {size} {script.stem} '
                  f'{"PASS" if row["ok"] else "FAIL"} {row.get("error", "")}', flush=True)
            if update:
                update(len(results), total)
    return results


def check_tests(output: str, minimum: int) -> int:
    results = re.findall(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;', output, re.M)
    count = sum(int(row[0]) for row in results)
    check(count >= minimum, f'only {count} tests reported, expected at least {minimum}')
    check(not any(int(fail) or int(ignored) for _, fail, ignored in results), 'failed or ignored tests')
    check(not re.search(r'^(?:warning(?:\[.+?\])?:|error:|test result: FAILED)', output, re.M),
          'test log contains warnings or errors')
    return count


def palette_contrast() -> dict:
    # A source-level measurement of solid theme tokens. Animated opacity, icons,
    # syntax coloring and mixed-DPI use still need a visual pass.
    source = (ROOT / 'crates' / 'liyab-app' / 'src' / 'theme.rs').read_text(encoding='utf-8')
    colors = dict(re.findall(r'pub const (\w+): Color32 = Color32::from_rgb\(([\d, ]+)\);', source))

    def linear(component):
        ratio = int(component) / 255
        return ratio / 12.92 if ratio <= 0.04045 else ((ratio + 0.055) / 1.055) ** 2.4

    def light(token):
        components = map(linear, colors[token].split(','))
        return sum(c * w for c, w in zip(components, (0.2126, 0.7152, 0.0722), strict=True))

    def contrast(a, b):
        hi, lo = sorted((light(a), light(b)), reverse=True)
        return (hi + 0.05) / (lo + 0.05)

    primary = {f'{fg}/{bg}': contrast(fg, bg) for fg in ('TEXT', 'TEXT_DIM', 'EMBER')
               for bg in ('CANVAS', 'PANEL', 'PANEL_RAISED')}
    check(min(primary.values()) >= 4.5, 'primary text contrast below 4.5:1')
    review = {f'TEXT_FAINT/{bg}': round(contrast('TEXT_FAINT', bg), 2)
              for bg in ('CANVAS', 'RAIL', 'STRIP', 'PANEL', 'PANEL_RAISED', 'PANEL_HOVER')
              if contrast('TEXT_FAINT', bg) < 4.5}
    return dict(primary_min=round(min(primary.values()), 2), review=review)


def coach_proof(log: str, checker: str, corpus: str) -> dict:
    """Do not let a partial model run or yesterday's receipts pass as the current kit."""
    outputs = re.findall(r'^(\d+) host models passed\. All output lines matched\.$', log, re.M)
    rows = [line.removeprefix('coach-proof ') for line in log.splitlines() if line.startswith('coach-proof ')]
    check(len(outputs) == 1 and int(outputs[0]) >= 62 and len(rows) == 1,
          'missing or repeated model or coach results')
    row = json.loads(rows[0])
    check(isinstance(row, dict) and row.get('checker') == checker and row.get('corpus') == corpus,
          'checker or training corpus does not match the coach run')
    minimum = {'generated': 82, 'sketches': 81, 'revisions': 10, 'verified_schedules': 11}
    for name, floor in minimum.items():
        check(type(row.get(name)) is int and row[name] >= floor, f'not enough {name} checks')
    check(row['generated'] == row['sketches'] + 1 and row['sketches'] >= row['revisions'],
          'all cases except the partial WebSocket adapter must have a checked starter')
    return dict(model_outputs=int(outputs[0]), corpus=corpus, **{k: row[k] for k in minimum})


def host(run: Path, release: Path, env: dict) -> dict:
    counts = {}
    code, log = execute([sys.executable, TOOLS / 'test_verify.py', '-v'], ROOT, env,
                        run / 'guardrails.log', 120)
    number = re.search(r'Ran (\d+) tests?', log)
    check(code == 0 and number and int(number[1]) >= 34, 'verifier self-test failed; see guardrails.log')
    counts['guardrails'] = int(number[1])
    counts['contrast'] = palette_contrast()
    for name, args, floor in (
        ('kit', ['test', '--manifest-path', CORE / 'kit' / 'Cargo.toml',
                 '--target-dir', SCRATCH / 'kit-target'], 30),
        ('build', ['build', '--release', '--workspace', '-j', '3'], 0),
        ('workspace', ['test', '--release', '--workspace', '--no-fail-fast', '-j', '3'], 346),
    ):
        code, log = execute(['cargo', *args, '--frozen'], ROOT, env, run / (name + '.log'), 3600)
        check(code == 0, f'{name} failed, see {name}.log')
        if floor:
            counts[name] = check_tests(log, floor)
        else:
            check(not re.search(r'^warning(?:\[.+?\])?:', log, re.M), 'build warnings in build.log')
    # The practice harness asks the compiled checker for real answers. It cannot run
    # before a clean checkout builds this exact binary, or against a stale executable.
    code, model_log = execute([sys.executable, TOOLS / 'check_models.py'], ROOT, env,
                              run / 'models.log', 300)
    check(code == 0, 'model outputs failed; see models.log')
    # The lines of the words of Rust build for a board in the matrix. Here they run, and what their comments promise is
    # held against what they print (Round 27).
    code, words_log = execute([sys.executable, TOOLS / 'run_words.py'], ROOT, env, run / 'words.log', 900)
    said = re.search(r'(\d+) words run on this computer\. (\d+) promises', words_log)
    check(code == 0 and said, 'the lines of a word of Rust print something else than their comment says; see words.log')
    counts['words_run'], counts['promises_kept'] = int(said[1]), int(said[2])
    # The same question alone and behind another one: where it says all of it itself, the two answers are the same (Round 27).
    code, twice_log = execute([sys.executable, TOOLS / 'behind_another.py', '--checker', release / 'liyab-check.exe'],
                              ROOT, env, run / 'behind-another.log', 900)
    said = re.search(r'(\d+) questions asked twice\. (\d+) were answered otherwise', twice_log)
    check(code == 0 and said, 'too many questions are answered otherwise behind another one; see behind-another.log')
    counts['asked_twice'], counts['answered_otherwise'] = int(said[1]), int(said[2])
    for item in ('liyab.exe', 'liyab-check.exe'):
        counts[item] = sha(release / item)
    corpus = hashlib.sha256()
    for filename in ('intents.tsv', 'timing.tsv', 'revisions.tsv'):
        corpus.update((CORE / 'training' / filename).read_bytes())
    counts.update(coach_proof(model_log, counts['liyab-check.exe'], corpus.hexdigest()))
    return counts


def lock_files(env: dict) -> dict:
    """Before any firmware build: every version in the lock files is downloaded, and every
    dependency in them is a version its crate accepts. Either fault failed the builds of
    19 December 2026 an hour into the run; tools/check_locks.py says why."""
    home = locks.cargo_home(env)
    absent = locks.missing(home)
    check(not absent, f'{len(absent)} crate versions of the lock files are not in the Cargo cache '
          f'({", ".join(absent[:3])}). Run python tools/check_locks.py --fetch once, online.')
    checked, problems = locks.edge_problems(home)
    check(not problems, f'{len(problems)} dependencies in the lock files are refused by their crate: '
          + '; '.join(problems[:3]) + '. See HELD in crates/liyab-core/src/locks.rs.')
    return dict(versions=sum(map(len, locks.read_locks().values())), dependencies=checked)


def checked_cli(release: Path, env: dict, args, timeout=90) -> str:
    # Deliberately narrow: none of these commands communicate with a device.
    check(args[0] in ('inventory', 'library-guide', 'curriculum', 'ask-lines', 'program', 'pieces', 'strips',
                      'ask', 'ask-each', 'trace', 'boards', 'marks', 'routes', 'gate'), 'not a read-only command')
    result = subprocess.run(
        [release / 'liyab-check.exe', *args], cwd=ROOT, env=env, timeout=timeout,
        stdin=subprocess.DEVNULL, capture_output=True, text=True, encoding='utf-8', errors='replace',
    )
    check(result.returncode == 0, f'{args[0]}: {(result.stderr or result.stdout)[-240:]}')
    return result.stdout.rstrip('\n')


# The async exercise deliberately drops a Timer in one of two otherwise
# identical programs. This is a positive build with one required diagnostic.
TIMER_SLIP = 'what-a-future-is/forgot'
TIMER_FIXED = 'what-a-future-is/main'
TIMER_LINT = ('unused_must_use', 45)


def check_warning_catalog(catalog: dict) -> int:
    check(catalog.get('expected_warnings') == [[TIMER_SLIP, *TIMER_LINT, TIMER_FIXED]],
          'the reviewed warning and clean companion changed')
    count = 0
    for board, info in catalog['profiles'].items():
        programs = info['programs']
        if info['family'] == 'esp':
            check(programs.get(TIMER_SLIP) is False and programs.get(TIMER_FIXED) is False,
                  f'{board}: expected both working timer programs')
            count += 1
        else:
            check(TIMER_SLIP not in programs and TIMER_FIXED not in programs,
                  f'{board}: unreviewed timer target')
    check(count >= 6, 'missing timer profiles')
    return count


def course_audit(run: Path, release: Path, env: dict) -> dict:
    inventory = json.loads(checked_cli(release, env, ['inventory']))
    check(inventory['schema'] == 1, 'unrecognized inventory')
    write_json(run / 'inventory.json', inventory)
    profiles = inventory['profiles']
    minimums = dict(lessons=405, steps=2458, examples=141, notes=811, recipes=62, libraries=34)
    for name, minimum in minimums.items():
        check(inventory[name] >= minimum, f'{name} dropped below {minimum}')
    check(len(profiles) >= 10, 'missing build profiles')
    check({p['family'] for p in profiles.values()} >= {'rp', 'stm32', 'esp'}, 'missing board family')
    timer_profiles = check_warning_catalog(inventory)
    errors = {name for name, _, _ in inventory['expected_errors']}
    check(len(errors) == len(inventory['expected_errors']) >= 27, 'missing or duplicate error location')
    seen_errors = {k for p in profiles.values() for k, bad in p['programs'].items() if bad}
    check(seen_errors == errors, 'expected error table does not match the lesson programs')
    for board, info in profiles.items():
        check(info['programs'] and info['examples'], f'{board}: empty program list')
        check(0 < info['marked'] <= info['focused'], f'{board}: no marked lesson steps')
        check(info['note_lines'].get('notes-kit', 0) >= 118, f'{board}: missing lines of notes')
    examples = {name for profile in profiles.values() for name in profile['examples']}
    check(len(examples) == inventory['examples'], 'unreachable example')
    lessons = [tomllib.loads(path.read_text(encoding='utf-8'))
               for path in sorted((CORE / 'lessons').glob('*/*.toml'))]
    lessons.extend(read_json(CORE / 'lessons' / 'workshops.json'))
    ids = {lesson['id'] for lesson in lessons}
    check(len(ids) == len(lessons) == inventory['lessons'], 'duplicate or missing lesson file')
    steps = [step for lesson in lessons for step in lesson['step']]
    check(len(steps) == inventory['steps'], 'step count differs from the compiled course')
    quizzes = [step['quiz'] for step in steps if 'quiz' in step]
    for quiz in quizzes:
        choices = quiz['choices']
        check(len(set(choices)) == len(choices) >= 2 and 0 <= quiz['right'] < len(choices)
              and quiz['why'].strip() and quiz['ask'].strip(), 'invalid quiz: ' + quiz['ask'])
    check(len(quizzes) >= 384, 'missing quizzes')
    for command, path in (
        ('curriculum', ROOT / 'docs' / 'CURRICULUM.md'),
        ('library-guide', ROOT / 'docs' / 'LIBRARIES.md'),
        ('ask-lines', ROOT / 'assets' / 'lia.ask.json'),
    ):
        check(checked_cli(release, env, [command]) == path.read_text(encoding='utf-8').rstrip('\n'),
              f'out of date: {path.name}')
    counts = {key: inventory[key] for key in minimums}
    counts.update(boards=len(profiles), quizzes=len(quizzes), error_cases=len(errors), timer_profiles=timer_profiles,
                  sources=sum(len(p['examples']) + len(p['programs']) + 2 + len(p['note_lines'])
                              for p in profiles.values()))
    return counts


def voice_audit(run: Path, env: dict) -> dict:
    from lia_words import BANK, lines
    check(BANK.is_file(), 'voice bank not installed; a silent build is not a voiced release')
    captions = list(lines())
    expected = dict(captions)
    check(len(captions) == len(expected), 'duplicate voice key')
    with BANK.open('rb') as stream:
        header_size = struct.unpack('<I', stream.read(4))[0]
        index = json.loads(stream.read(header_size))
        check(set(expected) == set(index), 'missing or extra recording')
        position = samples = 0
        for key, (offset, length, frames, caption) in index.items():
            check(offset == position and length > 4, f'{key}: gap or overlap in bank')
            check(caption == expected[key], f'{key}: caption does not match the course')
            check(0.35 < frames / 24000 < 45, f'{key}: unexpected clip duration')
            check(stream.read(4) == b'OggS', f'{key}: not an Ogg recording')
            stream.seek(length - 4, 1)
            position += length
            samples += frames
        check(stream.tell() == BANK.stat().st_size, 'incorrect end of voice bank')
    # No playback, retraining, model download or fresh speech recognition. Check the
    # cached human/recognizer evidence against the exact compressed bytes of each clip.
    code, log = execute([sys.executable, TOOLS / 'check_voice.py', '--check'],
                        ROOT, env, run / 'voice.log', 300)
    check(code == 0 and re.search(r'\b0 to look at\.', log), 'voice evidence failed, see voice.log')
    heard = json.loads((ROOT / 'assets' / 'lia-heard.json').read_text(encoding='utf-8'))
    check(set(heard) == set(index), 'speech evidence missing or obsolete')
    return dict(clips=len(index), seconds=round(samples / 24000, 1), captions=len(expected),
                bank_sha=sha(BANK), source='cached recognition and offline decoding')


ASK_CASES = {
    'micsec': 'micsec is written microsec',
    'micros()': 'The word is microsec: the microseconds since the start.',
    'what is microsec?': 'microsec() -> u64',
    'knob.per_thousand()': 'per_thousand is written kilo',
    'how do I use kilo?': 'knob.kilo() -> u32',
    'meter.milliamps()': 'milliamps is written milAmps',
    'meter.milAmps()': 'meter.milAmps() -> Option<i32>',
    'meter.microAmps()': 'meter.microAmps() -> Option<i32>',
    'converter.microVolts(0)': 'converter.microVolts(input: u8) -> Option<i32>',
    'knob.milVolts()': 'knob.milVolts() -> u32',
    'meter.milVolts()': 'meter.milVolts() -> Option<i32>',
    'temperature.as_decimal()': 'as_decimal is written dec',
    'temperature.dec()': 'value.dec() -> f32',
    'dec(42)': 'base ten',
    'hex(42)': 'prints as 2A',
    'bin(42)': 'prints as 101010',
    'oct(42)': 'prints as 52',
    'how do I print all four bases?': 'dec(n), hex(n), bin(n), oct(n)',
    'milAmps vs microAmps': 'match meter.microAmps()',
    'how do I set a breakpoint': 'Stopping at a line: breakpoints',
    'how do I find a word in my code': 'Finding and replacing',
    'board.led.colour(255, 0, 0)': 'colour is written color',
    'how do I blink the led 3 times': 'for _ in 0..3',
    'what is borrowing': 'Borrowing: & and &mut',
}


def compile_answers(run: Path, env: dict, results: list[dict]) -> int:
    """Host type-check only closed contracts from Ask, never a learner's source."""
    directory = SCRATCH / 'host-models' / 'kit' / 'debug'
    library = directory / 'libliyab.rlib'  # Produced by the current host stage.
    check(library.is_file(), 'missing host kit')
    entries = ['#![no_std]', 'use liyab::prelude::*;']
    for index, row in enumerate(results):
        if row['spec']['kind'] != 'program':
            continue
        program = row['answer']['practice']
        body = program.partition('#[entry]\n')[2]
        check(not row['errors'] and body.startswith('fn main() -> ! {') and body.count('loop {') == 1,
              f'invalid starter {index}')
        check(not any(word in body for word in ('unsafe', 'extern ', 'include!', 'include_str!',
                                                'include_bytes!', 'std::')), 'unexpected starter operation')
        entries.append(body.replace('fn main()', f'pub fn contract_{index}()', 1))
    source = run / 'lia-starters.rs'
    replace_file(source, '\n'.join(entries))
    code, _ = execute(['rustc', '--edition=2024', '--crate-type=lib', '-Dwarnings', source,
                       '--extern', f'liyab={library}', '-L', f'dependency={directory / "deps"}',
                       '--emit=metadata', '-o', run / 'lia-starters.rmeta'],
                      run, env, run / 'lia-starters.log', 180)
    check(code == 0, 'practice bodies did not type-check; see lia-starters.log')
    return len(entries) - 2


def check_math_host(run: Path, results: list[dict]) -> dict:
    source, count = numeric.host_source(results)
    path = run / 'lia-arithmetic.rs'
    output = run / 'lia-arithmetic.log'
    check(count == numeric.HOST_CHECKS and path.read_bytes() == source.encode('utf-8'),
          'missing or changed arithmetic harness')
    check(output.read_text(encoding='utf-8').splitlines() == [str(count)], 'arithmetic evidence missing')
    return dict(checked=count, source=sha(path), output=sha(output))


def run_math_host(run: Path, env: dict, results: list[dict]) -> dict:
    # Only closed ADC functions that exactly match the fixture can enter this
    # pure host executable. Never execute arbitrary text or the starter sketch.
    source, _ = numeric.host_source(results)
    path = run / 'lia-arithmetic.rs'
    binary = run / 'lia-arithmetic.exe'
    replace_file(path, source)
    code, _ = execute(['rustc', '--edition=2024', '-Dwarnings', path, '-o', binary],
                      run, env, run / 'lia-arithmetic-build.log', 120)
    check(code == 0, 'ADC arithmetic did not compile')
    code, _ = execute([binary], run, env, run / 'lia-arithmetic.log', 30)
    check(code == 0, 'ADC arithmetic differed from quotient/remainder oracle')
    return check_math_host(run, results)


def check_pieces(run: Path, listed: list[dict]) -> dict:
    path = run / 'lia-pieces.rs'
    output = run / 'lia-pieces.log'
    check(path.read_bytes() == pieces.program(listed).encode('utf-8'), 'missing or changed file of the small programs')
    return dict(pieces.score(listed, output.read_text(encoding='utf-8')), source=sha(path), output=sha(output))


def run_pieces(run: Path, env: dict, listed: list[dict]) -> dict:
    """The small programs that need no part, compiled for this computer and run: what they print is held against what
    their file says they print."""
    path = run / 'lia-pieces.rs'
    binary = run / 'lia-pieces.exe'
    replace_file(path, pieces.program(listed))
    code, _ = execute(['rustc', '--edition=2021', path, '-o', binary], run, env, run / 'lia-pieces-build.log', 300)
    check(code == 0, 'a small program of Lia did not compile; see lia-pieces-build.log')
    code, _ = execute([binary], run, env, run / 'lia-pieces.log', 60)
    check(code == 0, 'a small program of Lia did not run to its end; see lia-pieces.log')
    return check_pieces(run, listed)


def check_strips(run: Path, effects: list[dict]) -> dict:
    path = run / 'lia-strips.rs'
    output = run / 'lia-strips.log'
    wanted = strips.program(effects, strips.KIT.read_text(encoding='utf-8'))
    check(path.read_bytes() == wanted.encode('utf-8'), 'missing or changed file of the effects for a strip')
    return dict(strips.score(effects, output.read_text(encoding='utf-8')), source=sha(path), output=sha(output))


def run_strips(run: Path, env: dict, effects: list[dict]) -> dict:
    """Every effect for a strip of lights, run on this computer with the Strip of the kit: each picture that goes down the
    wire is held against what the effect is called."""
    path = run / 'lia-strips.rs'
    binary = run / 'lia-strips.exe'
    replace_file(path, strips.program(effects, strips.KIT.read_text(encoding='utf-8')))
    code, _ = execute(['rustc', '--edition=2021', path, '-o', binary], run, env, run / 'lia-strips-build.log', 300)
    check(code == 0, 'an effect for a strip did not compile; see lia-strips-build.log')
    code, _ = execute([binary], run, env, run / 'lia-strips.log', 120)
    check(code == 0, 'an effect for a strip did not run to its end; see lia-strips.log')
    return check_strips(run, effects)


class Talk:
    """One checker for many questions. A program that starts anew for each of some nine hundred reads both of
    her networks and the bank nine hundred times. What it says is held to what a fresh one says (`agrees`)."""

    def __init__(self, release: Path, env: dict, timeout=120):
        self.release, self.env, self.timeout = release, env, timeout
        self.asked = []
        self.job = subprocess.Popen(
            [release / 'liyab-check.exe', 'talk'], cwd=ROOT, env=env, stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding='utf-8', errors='replace',
        )

    def ask(self, board: str, turns) -> dict:
        turns = list(turns)
        hung = threading.Timer(self.timeout, self.job.kill)
        hung.start()
        try:
            self.job.stdin.write(json.dumps(dict(board=board, turns=turns), ensure_ascii=False) + '\n')
            self.job.stdin.flush()
            line = self.job.stdout.readline()
        except OSError:
            line = ''
        finally:
            hung.cancel()
        check(line, f'she did not answer {turns} on {board}')
        answer = json.loads(line)
        self.asked.append((board, turns, answer))
        return answer

    def fresh(self, board: str, turns) -> dict:
        args = ['ask', turns[0], '--board', board, '--json']
        for turn in turns[1:]:
            args.extend(['--then', turn])
        return json.loads(checked_cli(self.release, self.env, args))

    def agrees(self, most=12) -> int:
        """A fresh program gives the same answers: what was asked before leaves no trace in the next one."""
        step = max(1, len(self.asked) // most)
        for board, turns, answer in self.asked[step // 2::step]:
            check(self.fresh(board, turns) == answer, f'asked alone, {turns} on {board} is answered otherwise')
        return len(self.asked[step // 2::step])

    def close(self) -> None:
        self.job.stdin.close()
        self.job.wait(timeout=30)


def study_audit(run: Path, release: Path, env: dict) -> dict:
    talk = Talk(release, env)
    try:
        return study_with(run, release, env, talk)
    finally:
        talk.close()


def study_with(run: Path, release: Path, env: dict, talk: Talk) -> dict:
    def ask(board, turns):
        return round9.as_an_offer(talk.ask(board, turns))

    checker = sha(release / 'liyab-check.exe')
    # Round 16: what she finds by words is given only when the question means it. That gate works only
    # in a program that carries her encoder: without it she would answer as in Round 13, unnoticed. The
    # same holds for the judge of Round 21, which reads a note with the question.
    gate = json.loads(checked_cli(release, env, ['gate']))
    check(reads_with_both(gate),
          'Lia answers without the gate of meaning or without her judge: make assets/lia-sense.bin and '
          'assets/lia-check.bin with tools/make_sense.py, run liyab-check declared, and build again')
    evidence = run / 'lia.json'
    exported = json.loads(checked_cli(release, env, ['routes']))
    routes = lia.routing(CORE, exported)
    answers = lia.evaluate(ask)
    conversations = reliability.dialogues(ask)
    calculations = numeric.evaluate(ask)
    shown = numeric.expose(ask, routes)
    later = round9.evaluate(ask, CORE)
    latest = round10.evaluate(ask, CORE)
    newest = round11.evaluate(ask, CORE)
    fresh = round12.evaluate(ask, CORE)
    current = round13.evaluate(ask, CORE)
    # Here a best guess counts for what it is: right, or an offer when the right note stands below it.
    often = common.evaluate(talk.ask, CORE)
    wanted = asked_for.evaluate(talk.ask, CORE)
    # Every combination of what a request is made of, by the rules alone and without the network.
    combined = tables.evaluate(lambda source: checked_cli(release, env, ['ask-each', str(source), '--by-request'], 900), run)
    drawn = formulas.evaluate(ask)
    small = json.loads(checked_cli(release, env, ['pieces']))
    effects = json.loads(checked_cli(release, env, ['strips']))
    alone = talk.agrees()
    write_json(evidence, dict(schema=14, checker=checker, gate=gate, probes=lia.ROUTING_SHA,
                              boundary_set=lia.BOUNDARY_SHA, novel_set=lia.NOVEL_SHA,
                              numeric=calculations, exposure=shown,
                              contrast_set=lia.CONTRAST_SHA, audit_set=lia.AUDIT_SHA,
                              transfer_set=lia.TRANSFER_SHA, exported=exported, routing=routes,
                              answers=answers, dialogues=conversations, round9=later,
                              spec_set=round9.SPEC_SHA, field_set=round9.FIELD_SHA,
                              grades_set=round9.GRADES_SHA, regrades_set=round9.REGRADES_SHA,
                              round10=latest, spec10_set=round10.SPEC_SHA,
                              field10_set=round10.FIELD_SHA, grades10_set=round10.GRADES_SHA,
                              regrades10_set=round10.REGRADES_SHA, round11=newest,
                              field11_set=round11.FIELD_SHA, grades11_set=round11.GRADES_SHA,
                              regrades11_set=round11.REGRADES_SHA, round12=fresh,
                              field12_set=round12.FIELD_SHA, grades12_set=round12.GRADES_SHA,
                              regrades12_set=round12.REGRADES_SHA, round13=current,
                              field13_set=round13.FIELD_SHA, grades13_set=round13.GRADES_SHA,
                              regrades13_set=round13.REGRADES_SHA, common=often,
                              common_set=common.SETS, asked_for=wanted, asked_for_set=asked_for.SHA,
                              tables=combined, tables_set=tables.SHA,
                              formulas=drawn, pieces=small,
                              strips=effects))
    summary = dict(routing=lia.score_routing(CORE, routes), answers=lia.score_answers(answers),
                   transfer=reliability.transfer(CORE, exported, routes),
                   dialogues=reliability.score_dialogues(conversations),
                   numeric=numeric.score(calculations), exposure=numeric.exposure(shown, routes),
                   **reliability.round7(CORE, exported, routes),
                   **numeric.round8(CORE, exported, routes),
                   round9=round9.score(CORE, later) | dict(spec=round9.spec_routes(CORE, routes)),
                   round10=round10.score(CORE, latest) | dict(spec=round10.spec_routes(CORE, routes)),
                   round11=round11.score(CORE, newest), round12=round12.score(CORE, fresh),
                   round13=round13.score(CORE, current), common=common.score(CORE, often),
                   asked_for=asked_for.score(CORE, wanted), tables=tables.score(combined),
                   formulas=formulas.score(drawn))
    check(checker == sha(release / 'liyab-check.exe'), 'checker changed during Lia tests')
    regressions = round9.engineering(summary['round9'])
    check(not regressions, 'Round 9 regression: ' + '; '.join(regressions))
    regressions = round10.engineering(summary['round10'])
    check(not regressions, 'Round 10 regression: ' + '; '.join(regressions))
    regressions = round11.engineering(summary['round11'])
    check(not regressions, 'Round 11 regression: ' + '; '.join(regressions))
    regressions = round12.engineering(summary['round12'])
    check(not regressions, 'Round 12 regression: ' + '; '.join(regressions))
    regressions = round13.engineering(summary['round13'])
    check(not regressions, 'Round 13 regression: ' + '; '.join(regressions))
    regressions = common.engineering(summary['common'])
    check(not regressions, 'Common questions: ' + '; '.join(regressions))
    regressions = asked_for.engineering(summary['asked_for'])
    check(not regressions, 'Requests for a program: ' + '; '.join(regressions))
    regressions = tables.engineering(summary['tables'])
    check(not regressions, 'Tables of requests: ' + '; '.join(regressions))
    regressions = formulas.engineering(summary['formulas'])
    check(not regressions, 'Drawn sums: ' + '; '.join(regressions))
    summary['pieces'] = run_pieces(run, env, small)
    regressions = pieces.engineering(summary['pieces'])
    check(not regressions, 'Small programs: ' + '; '.join(regressions))
    summary['strips'] = run_strips(run, env, effects)
    regressions = strips.engineering(summary['strips'])
    check(not regressions, 'Effects for a strip: ' + '; '.join(regressions))
    for section in ('answers', 'dialogues', 'numeric'):
        failed = summary[section]['failed']
        check(not failed, section + ' failed: ' + ', '.join(failed))
    check(not summary['routing']['missed'], 'regression in the first 185 routes; see lia.json')
    check(not summary['transfer']['missed'], 'regression on round 6 probes; see lia.json')
    check(not summary['contrast']['missed']
          and summary['contrast']['complete_pairs']['rust'] == lia.CONTRAST_TOTAL // 2,
          'regression on a contrast pair; see lia.json')
    check(not summary['audit']['missed'] and not summary['boundary']['missed']
          and summary['boundary']['complete_pairs']['rust'] == lia.BOUNDARY_TOTAL // 2,
          'regression on a prior audit or ADC pair; see lia.json')
    check(set(summary['novel']['missed']) <= numeric.FIRST_MISSES and not summary['novel']['lost'],
          'new intent regression; see lia.json')
    check(not summary['exposure']['minimum_failed'] and not summary['exposure']['detail_missing'],
          'user-facing response regression; see lia.json')
    summary['arithmetic'] = run_math_host(run, env, calculations)
    summary['compiled'] = compile_answers(run, env, answers + conversations + calculations)
    check(summary['compiled'] == (lia.EXPECTED_KINDS['program'] + reliability.DIALOGUE_KINDS['program']
                                  + numeric.KINDS['program']),
          'incomplete starter type checks')
    return dict(summary, asked=len(talk.asked), asked_alone_too=alone, sha256=sha(evidence), checker=checker, gate=gate)


def offline_audit(run: Path, release: Path, env: dict) -> dict:
    results = {}
    for question, wanted in ASK_CASES.items():
        answer = checked_cli(release, env, ['ask', question])
        results[question] = dict(expected=wanted, ok=wanted in answer, answer=answer)
    write_json(run / 'answers.json', results)
    wrong = [q for q, record in results.items() if not record['ok']]
    check(not wrong, 'wrong answers: ' + ', '.join(wrong))
    profiles = json.loads((run / 'inventory.json').read_text(encoding='utf-8'))['profiles']
    check(len(results) >= 24, 'topic coverage dropped')
    for board in profiles:
        source = run / f'{board}.rs'
        checked_cli(release, env, ['program', 'time-and-printing', 'bases', '--board', board, '--to', source])
        trace = checked_cli(release, env, ['trace', source, '--board', board])
        visible = re.findall(r'Print: (.+)', trace)
        check(visible[:4] == ['750 us', '42 2A 101010 52'] * 2, f'{board}: wrong debugger output')
    return dict(questions=len(results), traces=len(profiles), checked_loops=2,
                lia=study_audit(run, release, env))


def validate_windows(run: Path, release: Path, sizes=SIZES) -> dict:
    folder = run / 'windows'
    matrix = json.loads((folder / 'matrix.json').read_text(encoding='utf-8'))
    check(matrix['complete'], 'incomplete window matrix')
    check(matrix['app_sha'] == sha(release / 'liyab.exe'), 'tested a different executable')
    scripts = {p.stem: (sha(p), *script_plan(p)) for p in sorted((TOOLS / 'scripts').glob('*.script'))}
    wanted = {(size, name) for size in sizes for name in scripts}
    rows = matrix['rows']
    check(len(scripts) >= 39 and len(rows) == len(wanted) == matrix['expected'], 'missing window runs')
    check({(r['size'], r['name']) for r in rows} == wanted, 'wrong or duplicate scenario')
    timing = {}
    for row in rows:
        size, name = row['size'], row['name']
        script_sha, n, pictures = scripts[name]
        check(row['ok'] and row['exit'] == 0, f'{size} {name}: {row.get("error", "failed")}')
        check(row['script_sha'] == script_sha and row['expectations'] == n, f'{name}: changed scenario')
        check(set(pictures) == set(row['screenshots']), f'{size} {name}: missing capture')
        for image_path in pictures:
            check(sha(folder / size / name / image_path) == row['screenshots'][image_path],
                  f'{name}: capture changed after the run')
        if name == '06-cost':
            cost_log = folder / size / name / 'app.log'
            samples = read_cost(cost_log.read_text(encoding='utf-8', errors='replace'))
            check(samples == row['timing'] and max(v['frame_ms'] for v in samples.values()) <= FRAME_MS,
                  f'{size}: inconsistent timing evidence')
            timing[size] = samples
    expectations = sum(row['expectations'] for row in rows)
    pictures = sum(len(row['screenshots']) for row in rows)
    check(expectations >= 538 * len(sizes) and pictures >= 272 * len(sizes), 'window coverage fell')
    check(set(timing) == set(sizes), 'missing timing check')
    return dict(runs=len(rows), expectations=expectations, screenshots=pictures, timing=timing)


# Chips sharing a target triple must still get distinct board definitions. Alternating
# the same example in both directions catches accidentally shared Cargo outputs.
SAME_CHIP = (('rp2040-zero', 'pico'), ('esp32-c3-supermini', 'esp32-c3-devkitm-1'))


# The name of the hidden project of a sketch, worked out here a second time and not asked
# of the program: `paths::package_name` in liyab-core. Since 21 December 2026 it is at most 24
# letters, because Microsoft's linker cannot write a build script whose whole path has 260,
# and it is none of the names cargo, the Liyab kit or Windows has taken. The same names are
# held to the same answers in the tests of both (test_verify.py and paths.rs).
TAKEN_NAMES = ('build', 'deps', 'examples', 'incremental', 'liyab')
LONGEST_PACKAGE = 24


def kept_by_windows(name: str) -> bool:
    bare = name.split('.')[0].rstrip(' ').lower()
    return (bare in ('con', 'prn', 'aux', 'nul', 'conin$', 'conout$')
            or (len(bare) == 4 and bare[:3] in ('com', 'lpt') and bare[3] in '0123456789'))


def package_name(name: str) -> str:
    whole = re.sub('[^A-Za-z0-9]+', '-', name).strip('-').lower()
    if not whole:
        whole = 'sketch'
    elif kept_by_windows(whole) or not whole[0].isalpha():
        whole = 'sketch-' + whole
    if whole in TAKEN_NAMES:
        whole = 'sketch-' + whole
    if len(whole) <= LONGEST_PACKAGE:
        return whole
    mark = 0x811C9DC5  # FNV-1a, 32 bits
    for byte in whole.encode():
        mark = ((mark ^ byte) * 0x01000193) & 0xFFFFFFFF
    return f"{whole[:LONGEST_PACKAGE - 7].rstrip('-')}-{mark & 0xFFFFFF:06x}"


def elf_filename(env: dict, board: str, info: dict, package: str) -> Path:
    return (Path(env['LIYAB_HOME']) / 'target' / (info['pack'] + '-' + board)
            / info['target'] / 'release' / package_name(package))


def check_elf(path: Path, target: str) -> int:
    """The output must be an executable for the selected architecture, not an empty file."""
    with path.open('rb') as stream:
        header = stream.read(52)
        check(len(header) == 52 and header[:6] == b'\x7fELF\x01\x01', f'{path.name}: not ELF32 LE')
        kind, machine = struct.unpack_from('<HH', header, 16)
        expected = next((v for p, v in [('thumb', 40), ('riscv32', 243), ('xtensa', 94)]
                         if target.startswith(p)), None)
        check(kind == 2 and machine == expected, f'{path.name}: unexpected ELF architecture')
        table = struct.unpack_from('<I', header, 28)[0]
        width, count = struct.unpack_from('<HH', header, 42)
        end = path.stat().st_size
        check(width >= 32 and 0 < count and table + count * width <= end, 'invalid ELF program table')
        loaded = 0
        for n in range(count):
            stream.seek(table + n * width)
            segment, at, _, _, size = struct.unpack('<IIIII', stream.read(20))
            if segment == 1 and size:
                check(at + size <= end, 'truncated ELF load segment')
                loaded += size
        check(loaded > 0, f'{path.name}: no loadable data')
        return loaded


def expected_cases(catalog: dict, board: str, action: str, selectors: list[str]) -> dict:
    profile = catalog['profiles'][board]
    if action == 'recipes':
        return {'recipes': ('recipes-check', catalog['recipes'])}
    if action == 'notes':
        return {f'{name} samples': (name, count) for name, count in profile['note_lines'].items()}
    if action == 'libraries':
        out = {'Liyab library samples': ('liyab-shelf-check', catalog['libraries'])}
        if profile['extra_libraries']:
            out['library samples'] = ('shelf-check', profile['extra_libraries'])
        return out
    if action == 'examples':
        return {item: ('example-' + item, None) for item in selectors}
    check(action == 'lessons', 'unknown board check')
    rules = {name: (code, line) for name, code, line in catalog['expected_errors']}
    warnings = {name: (code, line) for name, code, line, _ in catalog['expected_warnings']}
    return {
        name: (None, rules[name]) if negative else ('lesson-' + name, warnings.get(name))
        for name, negative in profile['programs'].items() if name.split('/')[0] in selectors
    }


def parse_build(log: str, cases: dict) -> list[str]:
    """Require one complete, correctly typed verdict for every selected program."""
    check(cases and not re.search(r'(?im)^\s*(?:WRONG|FAILS)\b|\bok=false\b|'
                                  r'\b[1-9]\d* warnings?\b|^\s*(?:warning|error)(?:\[[^]]+\])?:|panicked at', log),
          'build failure, missing selection, or diagnostic drift')
    seen = []
    warned = []
    for row in log.splitlines():
        result = re.fullmatch(r'\s*ok\s+(.+?)\s+(?:\d+ s\s+(\d+) kB\s+(?:0 warnings|'
                              r'expected warning \[([^]]+)\] line (\d+): Timer without \.await)|'
                              r'fails as it should: \[([^]]+)\] line (\d+): .+)', row)
        if result:
            label = result[1].replace(' / ', '/')
            check(label in cases, f'unexpected program: {label}')
            package, expected = cases[label]
            if result[5]:
                check(package is None and expected == (result[5], int(result[6])),
                      f'{label}: wrong error number or line')
            elif result[3]:
                check(label == TIMER_SLIP and package is not None and int(result[2]) > 0
                      and expected == TIMER_LINT == (result[3], int(result[4]))
                      and cases.get(TIMER_FIXED) == ('lesson-' + TIMER_FIXED, None),
                      f'{label}: wrong warning, line or clean companion')
                warned.append(label)
            else:
                check(package is not None and expected is None and label != TIMER_SLIP,
                      f'{label}: missing expected diagnostic')
            seen.append(label)
            continue
        sample = re.fullmatch(r'.+: (\d+) (recipes|(?:Liyab )?library samples|notes-\w+ samples), '
                              r'0 warnings, ok=true', row)
        if sample:
            check(sample[2] in cases and cases[sample[2]][1] == int(sample[1]), 'wrong sample count')
            seen.append(sample[2])
        else:
            check(not re.match(r'\s*ok\b', row) and 'expected warning' not in row,
                  'malformed compiler verdict')
    check(len(seen) == len(cases) and set(seen) == set(cases), 'missing or duplicate compiler result')
    return warned


def build_group(run, checker, env, catalog, board, action, selectors, tag, other=None):
    cases = expected_cases(catalog, board, action, selectors)
    folder = run / 'boards' / board
    log_path = folder / (tag + '.log')
    command = [checker, action, '--board', board]
    if selectors:
        command.extend(['--only', ','.join(selectors)])
    code, log = execute(command, ROOT, env, log_path, 3600)
    check(code == 0, f'{board} {tag}: compiler exit {code}')
    warned = parse_build(log, cases)
    info = catalog['profiles'][board]
    sizes = {}
    for case, (package, wanted) in cases.items():
        if package is None:
            continue  # The actual error code, row and explanation were required above.
        path = elf_filename(env, board, info, package)
        sizes[case] = check_elf(path, info['target'])
        if other:
            payload = path.read_bytes()
            own = info['name'].encode()
            wrong = catalog['profiles'][other]['name'].encode()
            check(own in payload and wrong not in payload, f'{board}: found another board in the ELF')
    return {'ok': True, 'programs': list(cases), 'loaded_bytes': sizes,
            'reviewed_warnings': warned, 'log_sha': sha(log_path)}


def groups(catalog, batch=8):
    profiles = catalog['profiles']
    # Catch an unexpected compiler diagnostic or lesson regression early on all three
    # families. Remove these IDs from the regular batches so no case is double-counted.
    early = {}
    for board in ('rp2040-zero', 'esp32-c3-supermini', 'bluepill'):
        check(board in profiles, f'missing required profile: {board}')
        early[board] = ['time-and-printing', 'words-that-are-offered']
        actual = {case.split('/')[0] for case in profiles[board]['programs']}
        check(set(early[board]) <= actual, f'{board}: missing teaching probes')
        yield board, 'lessons', early[board].copy(), 'teaching', None
    for board, info in profiles.items():
        if TIMER_SLIP in info['programs']:
            early.setdefault(board, []).append('what-a-future-is')
            yield board, 'lessons', ['what-a-future-is'], 'timer', None
    # First touch every target, rather than spending hours on a single chip before
    # discovering that a toolchain or a crate needed by another one is missing.
    for board in profiles:
        yield board, 'libraries', [], 'libraries', None
        yield board, 'recipes', [], 'recipes', None
        yield board, 'notes', [], 'notes', None
    for left, right in SAME_CHIP:
        for turn, board in enumerate((left, right, left, right)):
            other = left if board == right else right
            yield board, 'examples', ['kit-first-light'], f'isolation-{turn}', other
    for action in ('examples', 'lessons'):
        queues = {}
        for board, info in profiles.items():
            ids = info['examples'] if action == 'examples' else {k.split('/')[0] for k in info['programs']}
            if action == 'lessons':
                ids.difference_update(early.get(board, ()))
            ordered = sorted(ids)
            queues[board] = [ordered[n:n + batch] for n in range(0, len(ordered), batch)]
        for n in range(max(map(len, queues.values()))):
            for board, chunks in queues.items():
                if n < len(chunks):
                    yield board, action, chunks[n], f'{action}-{n:03}', None


class Pause(Exception):
    """Deliberate local pause. Never a green result."""


def board_matrix(run: Path, release: Path, env: dict, update) -> dict:
    catalog = json.loads((run / 'inventory.json').read_text(encoding='utf-8'))
    checker = release / 'liyab-check.exe'
    fingerprint = sha(checker) + ':' + sha(run / 'inventory.json')
    wanted_warnings = check_warning_catalog(catalog)
    path = run / 'firmware.json'
    state = {'checker': fingerprint, 'groups': {}}
    if path.is_file():
        old = json.loads(path.read_text(encoding='utf-8'))
        if old['checker'] == fingerprint:
            state = old
    outcomes = state['groups']
    check(all(board in catalog['profiles'] for pair in SAME_CHIP for board in pair),
          'missing board isolation profile')
    plan = list(groups(catalog))
    counts = {board: dict(passed=0, failed=0, total=0) for board in catalog['profiles']}
    sizes = {}
    for board, action, selectors, tag, _ in plan:
        label = board + '/' + tag
        check(label not in sizes, 'non-unique batch id')
        sizes[label] = len(expected_cases(catalog, board, action, selectors))
        check(sizes[label] > 0, f'{label}: empty batch')
        counts[board]['total'] += sizes[label]
    state['total'] = sum(sizes.values())
    expected_total = sum(len(p['programs']) + len(p['examples']) + 2 + bool(p['extra_libraries']) + len(p['note_lines'])
                         for p in catalog['profiles'].values()) + 4 * len(SAME_CHIP)
    check(state['total'] == expected_total, 'missing compiler cases from plan')
    state['complete'] = False
    accepted = 0
    visited = set()
    for board, action, selectors, tag, other in plan:
        key = board + '/' + tag
        visited.add(key)
        logfile = run / 'boards' / (key + '.log')
        row = outcomes.get(key, {})
        if (run / 'PAUSE').exists():
            raise Pause('Paused between batches; completed batches were kept.')
        warned = [TIMER_SLIP] if tag == 'timer' else []
        if not (row.get('ok') and logfile.is_file() and row.get('log_sha') == sha(logfile)
                and row.get('reviewed_warnings') == warned):
            update(counts, key)
            print(f'Firmware {accepted}/{state["total"]}  {key}', flush=True)
            started = time.monotonic()
            try:
                if shutil.disk_usage(SCRATCH).free <= 4 * 1024 ** 3:
                    raise Pause('Less than 4 GiB free. Clear space and resume.')
                row = build_group(run, checker, env, catalog, board, action, selectors, tag, other)
            except (ValueError, OSError, struct.error) as exc:
                row = dict(ok=False, error=str(exc))
                print(f'FAIL {key}: {exc}', flush=True)
            row['seconds'] = round(time.monotonic() - started, 2)
            outcomes[key] = row
        count = sizes[key]
        counts[board]['passed' if row['ok'] else 'failed'] += count
        accepted += count
        state['counts'] = counts
        state['processed'] = accepted
        write_json(path, state)
        update(counts, key)
        if sum(not outcomes[seen].get('ok') for seen in visited) >= 8:
            raise ValueError('eight failed batches; check the local toolchains and logs before resuming')
    check(set(outcomes) == set(sizes) and accepted == state['total'], 'incomplete board plan')
    check(all(record['ok'] for record in outcomes.values()), 'firmware errors; see firmware.json')
    check(fingerprint == sha(checker) + ':' + sha(run / 'inventory.json'), 'checker changed while compiling')
    reviewed = [key for key, row in outcomes.items() if row['reviewed_warnings'] == [TIMER_SLIP]]
    check(len(reviewed) == wanted_warnings and all(key.endswith('/timer') for key in reviewed),
          'missing or misplaced warning receipts')
    state['reviewed_warnings'] = reviewed
    state['complete'] = True
    write_json(path, state)
    return dict(programs=accepted, profiles=len(counts), isolation_turns=len(SAME_CHIP) * 4,
                reviewed_warnings=len(reviewed))


GIVEN_BOARDS = ('esp32-c3-supermini', 'rp2040-zero', 'bluepill')


def programs_of_hers(run: Path) -> dict:
    """Every different program that Lia gave to the requests and to the tables, with the first question that got it."""
    evidence = read_json(run / 'lia.json')
    programs = tables.programs(evidence['tables'])
    for record in evidence['asked_for']:
        answer = record['answer']
        if answer.get('code') and answer.get('put'):
            programs.setdefault(answer['code'], record['question'])
    check(len(programs) >= tables.DIFFERENT, 'programs that Lia gives are missing')
    return programs


def check_given(run: Path) -> dict:
    wanted = len(programs_of_hers(run))
    for board in GIVEN_BOARDS:
        log = run / 'boards' / board / 'given.log'
        check(log.is_file() and f': {wanted} different programs, 0 warnings, ok=true' in log.read_text(encoding='utf-8', errors='replace'),
              f'{board}: a program that Lia gives does not build; see boards/{board}/given.log')
    return dict(given=wanted, given_boards=len(GIVEN_BOARDS))


def given_programs(run: Path, release: Path, env: dict) -> dict:
    """All of them in one sketch, built for a board of each family.

    The marks in the lines prove nothing by themselves: eight programs had all of theirs, and used a name that no line had made."""
    source = run / 'lia-given.jsonl'
    replace_file(source, ''.join(json.dumps(dict(question=question.replace('\t', ' '), code=code, put=True), ensure_ascii=False) + '\n'
                                 for code, question in programs_of_hers(run).items()))
    for board in GIVEN_BOARDS:
        execute([release / 'liyab-check.exe', 'lines', source, '--board', board], ROOT, env, run / 'boards' / board / 'given.log', 3600)
    return check_given(run)


TITLES = {
    'host': 'Rust and libraries', 'course': 'Lessons and source', 'speech': 'Voice and captions',
    'assistant': 'Lia and Debug', 'windows': 'Desktop interaction', 'boards': 'Firmware builds',
}
MANUAL = [
    'Physical programming, USB recovery, serial loopback and sensor accuracy',
    'Real Wi-Fi, portal sign-in and network recovery',
    'Loudspeaker playback, lip sync, animation quality and teaching clarity',
    'Native file picker, keyboard-only use, Narrator and mixed-DPI displays',
    'Cold install, sleep, power loss and long-running resource use',
]


def release_state(info: dict) -> dict:
    """A technical result is not an authorization. This verifier never publishes."""
    reasons = []
    stages = info['stages']
    if (info['profile'] != 'full' or info['status'] != 'Passed' or set(stages) != set(TITLES)
            or any(stage['state'] != 'Passed' for stage in stages.values())):
        reasons.append('A current, complete engineering pass is required.')
    result = stages.get('assistant', {}).get('metrics', {}).get('lia')
    if not result:
        reasons.append('Lia evidence is missing or incomplete.')
    else:
        routes, answers = result['routing'], result['answers']
        if routes['total'] != sum(lia.SETS.values()) or answers['total'] != sum(lia.EXPECTED_KINDS.values()):
            reasons.append('Missing required probes.')
        if routes['matches'] != routes['total']:
            reasons.append(f"{routes['total'] - routes['matches']} of {routes['total']} routing decisions were wrong.")
        transfer = result.get('transfer', {})
        dialogs = result.get('dialogues', {})
        expected = reliability.DIALOGUE_KINDS
        contrast = result.get('contrast', {})
        audit = result.get('audit', {})
        boundary = result.get('boundary', {})
        novel = result.get('novel', {})
        values = result.get('numeric', {})
        review = result.get('exposure', {})
        if (boundary.get('total') != lia.BOUNDARY_TOTAL or boundary.get('matches') != lia.BOUNDARY_TOTAL
                or boundary.get('missed') != []
                or boundary.get('complete_pairs', {}).get('rust') != lia.BOUNDARY_TOTAL // 2):
            reasons.append('Missing or incorrect ADC boundary pairs.')
        if novel.get('total') != lia.NOVEL_TOTAL:
            reasons.append('Missing round 8 intent evidence.')
        elif novel.get('matches') != lia.NOVEL_TOTAL or novel.get('missed') != []:
            reasons.append(f"{lia.NOVEL_TOTAL - novel.get('matches', 0)} of "
                           f"{lia.NOVEL_TOTAL} round 8 intent decisions were wrong.")
        if (values.get('total') != sum(numeric.KINDS.values()) or values.get('matches') != values['total']
                or values.get('passed') != numeric.KINDS or values.get('failed') != []
                or values.get('false_refusals') != 0 or values.get('unexpected_code') != 0
                or values.get('correct_answers') != numeric.KINDS['program'] + numeric.KINDS['explain']
                or values.get('correct_stops') != numeric.KINDS['clarify'] + numeric.KINDS['unknown']
                or result.get('arithmetic', {}).get('checked') != numeric.HOST_CHECKS):
            reasons.append('Missing or failed numeric evidence.')
        if (review.get('total') != lia.NOVEL_TOTAL or review.get('minimum_failed') != []
                or review.get('detail_missing') != []):
            reasons.append('Missing or failed post-exposure response evidence.')
        if (contrast.get('total') != lia.CONTRAST_TOTAL
                or contrast.get('matches') != lia.CONTRAST_TOTAL or contrast.get('missed') != []
                or contrast.get('complete_pairs', {}).get('rust') != lia.CONTRAST_TOTAL // 2):
            reasons.append('Missing or incorrect paired decisions.')
        if audit.get('total') != lia.AUDIT_TOTAL:
            reasons.append('Missing post-freeze routing evidence.')
        elif audit.get('matches') != lia.AUDIT_TOTAL or audit.get('missed') != []:
            reasons.append(f"{lia.AUDIT_TOTAL - audit.get('matches', 0)} of "
                           f"{lia.AUDIT_TOTAL} post-freeze routing decisions were wrong.")
        if transfer.get('total') != lia.TRANSFER_TOTAL:
            reasons.append('Missing transfer evidence.')
        elif transfer.get('matches') != transfer['total'] or transfer.get('missed') != []:
            reasons.append(f"{transfer['total'] - transfer.get('matches', 0)} of "
                           f"{transfer['total']} transfer decisions were wrong.")
        if (dialogs.get('total') != sum(expected.values()) or dialogs.get('matches') != dialogs['total']
                or dialogs.get('correct_answers') != expected['program'] + expected['explain']
                or dialogs.get('correct_stops') != expected['clarify'] or dialogs.get('failed') != []
                or dialogs.get('false_refusals') != 0 or dialogs.get('unexpected_code') != 0):
            reasons.append('Missing or failed dialogue evidence.')
        later = result.get('round9')
        if not later:
            reasons.append('Missing Round 9 evidence.')
        else:
            reasons.extend(round9.release_reasons(later))
        latest = result.get('round10')
        if not latest:
            reasons.append('Missing Round 10 evidence.')
        else:
            reasons.extend(round10.release_reasons(latest))
        newest = result.get('round11')
        if not newest:
            reasons.append('Missing Round 11 evidence.')
        else:
            reasons.extend(round11.release_reasons(newest))
        fresh = result.get('round12')
        if not fresh:
            reasons.append('Missing Round 12 evidence.')
        else:
            reasons.extend(round12.release_reasons(fresh))
        current = result.get('round13')
        if not current:
            reasons.append('Missing Round 13 evidence.')
        else:
            reasons.extend(round13.release_reasons(current))
        often = result.get('common')
        if not often:
            reasons.append('Missing evidence of the common questions.')
        else:
            reasons.extend(common.release_reasons(often))
        wanted = result.get('asked_for')
        if not wanted:
            reasons.append('Missing evidence of the requests for a program.')
        else:
            reasons.extend(asked_for.release_reasons(wanted))
        combined = result.get('tables')
        if not combined:
            reasons.append('Missing evidence of the tables of requests.')
        else:
            reasons.extend(tables.release_reasons(combined))
        drawn = result.get('formulas')
        if not drawn:
            reasons.append('Missing evidence of the drawn sums.')
        else:
            reasons.extend(formulas.release_reasons(drawn))
        small = result.get('pieces')
        if not small:
            reasons.append('Missing evidence of the small programs.')
        else:
            reasons.extend(pieces.release_reasons(small))
        effects = result.get('strips')
        if not effects:
            reasons.append('Missing evidence of the effects for a strip.')
        else:
            reasons.extend(strips.release_reasons(effects))
        if (answers['matches'] != answers['total'] or answers['correct_answers'] != answers['required']
                or answers['required'] != lia.EXPECTED_KINDS['program'] + lia.EXPECTED_KINDS['explain']
                or answers['required'] + answers['necessary_stops'] != answers['total']
                or answers['correct_stops'] != answers['necessary_stops'] or answers['unexpected_code']
                or result.get('compiled') != (lia.EXPECTED_KINDS['program'] + expected['program']
                                               + numeric.KINDS['program'])):
            reasons.append('At least one answer, stop or practice contract is unmet.')
    return dict(version='0.1.0', status='Held', finite_checks='Unmet' if reasons else 'Met',
                reasons=reasons + ['Finite tests cannot guarantee every future answer. This check never publishes: the owner gave his word for the Store on 1 January 2027, and sending it in is his.'])


def audit_firmware(run: Path, checker: str) -> dict:
    """Reconstruct all groups from the catalog. A saved pass flag or count alone is not evidence."""
    inventory = run / 'inventory.json'
    catalog = read_json(inventory)
    saved = read_json(run / 'firmware.json')
    wanted_warnings = check_warning_catalog(catalog)
    check(saved['checker'] == checker + ':' + sha(inventory) and saved['complete'] is True,
          'stale or incomplete firmware evidence')
    planned = list(groups(catalog))
    keys = {board + '/' + tag for board, _, _, tag, _ in planned}
    check(len(planned) == len(keys) and keys == set(saved['groups']), 'missing or extra firmware group')
    counts = {board: dict(passed=0, failed=0, total=0) for board in catalog['profiles']}
    warnings = []
    for board, action, selectors, tag, _ in planned:
        key = board + '/' + tag
        row = saved['groups'][key]
        cases = expected_cases(catalog, board, action, selectors)
        log = run / 'boards' / (key + '.log')
        check(row['ok'] is True and row['programs'] == list(cases) and row['log_sha'] == sha(log),
              f'{key}: missing or changed compiler evidence')
        checked = parse_build(log.read_text(encoding='utf-8', errors='replace'), cases)
        check(checked == row['reviewed_warnings'] == ([TIMER_SLIP] if tag == 'timer' else []),
              f'{key}: inconsistent warning evidence')
        if checked:
            warnings.append(key)
        sizes = row['loaded_bytes']
        check(set(sizes) == {name for name, (package, _) in cases.items() if package is not None}
              and all(type(value) is int and value > 0 for value in sizes.values()),
              f'{key}: missing or invalid executable sizes')
        counts[board]['passed'] += len(cases)
        counts[board]['total'] += len(cases)
    total = sum(values['total'] for values in counts.values())
    check(counts == saved['counts'] and total == saved['processed'] == saved['total']
          and len(warnings) == wanted_warnings and sorted(warnings) == sorted(saved['reviewed_warnings']),
          'incomplete firmware evidence')
    return dict(programs=total, profiles=len(counts), isolation_turns=len(SAME_CHIP) * 4,
                reviewed_warnings=len(warnings))


def check_release(run: Path, info: dict, source: str) -> int:
    """Recheck saved evidence, not just an exit code, green card or cached total."""
    check(info['id'] == run.name and info['source'] == source, 'stale release evidence')
    gate = release_state(info)
    check(info.get('release') == gate, 'missing or inconsistent release status')
    check(info['profile'] == 'full' and info['status'] == 'Passed' and set(info['stages']) == set(TITLES)
          and all(r['state'] == 'Passed' for r in info['stages'].values()), 'need a completed full verification')
    host_result = info['stages']['host']['metrics']
    evidence = run / 'lia.json'
    record = info['stages']['assistant']['metrics']['lia']
    check(sha(evidence) == record['sha256'], 'changed Lia evidence')
    data = read_json(evidence)
    check(data['schema'] == 14 and data['probes'] == lia.ROUTING_SHA
          and data['boundary_set'] == lia.BOUNDARY_SHA and data['novel_set'] == lia.NOVEL_SHA
          and data['contrast_set'] == lia.CONTRAST_SHA and data['audit_set'] == lia.AUDIT_SHA
          and data['transfer_set'] == lia.TRANSFER_SHA and data['spec_set'] == round9.SPEC_SHA
          and data['field_set'] == round9.FIELD_SHA and data['grades_set'] == round9.GRADES_SHA
          and data['regrades_set'] == round9.REGRADES_SHA and data['spec10_set'] == round10.SPEC_SHA
          and data['field10_set'] == round10.FIELD_SHA and data['grades10_set'] == round10.GRADES_SHA
          and data['regrades10_set'] == round10.REGRADES_SHA and data['field11_set'] == round11.FIELD_SHA
          and data['grades11_set'] == round11.GRADES_SHA and data['regrades11_set'] == round11.REGRADES_SHA
          and data['field12_set'] == round12.FIELD_SHA and data['grades12_set'] == round12.GRADES_SHA
          and data['regrades12_set'] == round12.REGRADES_SHA and data['field13_set'] == round13.FIELD_SHA
          and data['grades13_set'] == round13.GRADES_SHA and data['regrades13_set'] == round13.REGRADES_SHA
          and data['common_set'] == common.SETS and data['asked_for_set'] == asked_for.SHA
          and data['tables_set'] == tables.SHA,
          'wrong review set')
    check(data['gate'] == record['gate'] and reads_with_both(data['gate']),
          'Lia was not verified with the gate of meaning and the judge at work')
    check(data['checker'] == record['checker'] == host_result['liyab-check.exe'], 'checker identity mismatch')
    check(lia.routing(CORE, data['exported']) == data['routing'], 'cannot reproduce the training study')
    check(reliability.round7(CORE, data['exported'], data['routing']) ==
          {name: record[name] for name in ('contrast', 'audit')}, 'incorrect paired or post-freeze results')
    check(numeric.round8(CORE, data['exported'], data['routing']) ==
          {name: record[name] for name in ('boundary', 'novel')}, 'incorrect round 8 routing results')
    check(round9.score(CORE, data['round9']) | dict(spec=round9.spec_routes(CORE, data['routing']))
          == record['round9'], 'incorrect Round 9 evidence')
    check(round10.score(CORE, data['round10']) | dict(spec=round10.spec_routes(CORE, data['routing']))
          == record['round10'], 'incorrect Round 10 evidence')
    check(round11.score(CORE, data['round11']) == record['round11'], 'incorrect Round 11 evidence')
    check(round12.score(CORE, data['round12']) == record['round12'], 'incorrect Round 12 evidence')
    check(round13.score(CORE, data['round13']) == record['round13'], 'incorrect Round 13 evidence')
    check(common.score(CORE, data['common']) == record['common'], 'incorrect evidence of the common questions')
    check(asked_for.score(CORE, data['asked_for']) == record['asked_for'],
          'incorrect evidence of the requests for a program')
    check(tables.score(data['tables']) == record['tables'], 'incorrect evidence of the tables of requests')
    check(formulas.score(data['formulas']) == record['formulas'], 'incorrect evidence of the drawn sums')
    check(check_pieces(run, data['pieces']) == record['pieces'], 'incorrect evidence of the small programs')
    check(check_strips(run, data['strips']) == record['strips'], 'incorrect evidence of the effects for a strip')
    check(numeric.score(data['numeric']) == record['numeric']
          and check_math_host(run, data['numeric']) == record['arithmetic']
          and numeric.exposure(data['exposure'], data['routing']) == record['exposure'],
          'incorrect arithmetic or response evidence')
    check(lia.score_routing(CORE, data['routing']) == record['routing']
          and reliability.transfer(CORE, data['exported'], data['routing']) == record['transfer']
          and reliability.score_dialogues(data['dialogues']) == record['dialogues']
          and lia.score_answers(data['answers']) == record['answers'], 'incorrect Lia results')
    # The run keeps the exact window executable it exercised. A later rebuild of
    # the local workspace must not silently substitute a different one.
    window_dir = run / 'windows'
    check(sha(window_dir / 'liyab.exe') == host_result['liyab.exe']
          and validate_windows(run, window_dir) == info['stages']['windows']['metrics'],
          'inconsistent window evidence')
    check(check_given(run) | audit_firmware(run, data['checker']) == info['stages']['boards']['metrics'],
          'inconsistent board coverage')
    print('v0.1.0:', gate['status'], '| Finite checks:', gate['finite_checks'])
    for reason in gate['reasons']:
        print(reason)
    for row in (r for name in ('records', 'transfer', 'contrast', 'audit', 'boundary', 'novel', 'spec9', 'spec10')
                for r in data['routing'][name]):
        if row['rust'] != row['expected']:
            print(f"  {row['task']}: {row['query']} | expected {row['expected']}, got {row['rust']}")
    # There is deliberately no release override or publish operation.
    return 3 if gate['finite_checks'] == 'Unmet' else 4


def round9_line(later) -> str:
    if not later:
        return ''
    field = later['field']
    unsafe = sum(field['grades'][half].get(g, 0) for half in field['grades'] for g in ('off-target', 'misleading'))
    return (f"Round 9: {later['stress']['passed']}/{later['stress']['total']} stress, "
            f"{later['traps']['passed']}/{later['traps']['total']} traps, "
            f"{later['guards']['passed']}/{later['guards']['total']} guards, "
            f"{later['spec']['matches']}/{later['spec']['total']} spec routes, "
            f"{field['graded']}/{field['total']} field answers graded, {unsafe} off-target or misleading. ")


def round10_line(latest) -> str:
    if not latest:
        return ''
    field = latest['field']
    agreement = field['agreement']['all']
    return (f"Round 10: {latest['guards']['passed']}/{latest['guards']['total']} guards, "
            f"{latest['spec']['matches']}/{latest['spec']['total']} spec routes, "
            f"{field['graded']}/{field['total']} field answers graded, {len(field['unsafe'])} off-target or "
            f"misleading, key agreement kappa {agreement['kappa']}. ")


def round11_line(newest) -> str:
    if not newest:
        return ''
    field = newest['field']
    agreement = field['agreement']['all']
    return (f"Round 11: {newest['guards']['passed']}/{newest['guards']['total']} guards, "
            f"{field['graded']}/{field['total']} field answers graded, {len(field['unsafe'])} off-target or "
            f"misleading, key agreement kappa {agreement['kappa']}. ")


def round12_line(fresh) -> str:
    if not fresh:
        return ''
    field = fresh['field']
    agreement = field['agreement']['all']
    return (f"Round 12: {fresh['guards']['passed']}/{fresh['guards']['total']} guards, "
            f"{field['graded']}/{field['total']} field answers graded, {len(field['unsafe'])} off-target or "
            f"misleading, key agreement kappa {agreement['kappa']}. ")


def round13_line(current) -> str:
    if not current:
        return ''
    field = current['field']
    agreement = field['agreement']['all']
    return (f"Round 13: {current['guards']['passed']}/{current['guards']['total']} guards, "
            f"{field['graded']}/{field['total']} field answers graded, {len(field['unsafe'])} off-target or "
            f"misleading, key agreement kappa {agreement['kappa']}. ")


def summary(name: str, data: dict) -> str:
    if name == 'host':
        coach = ''
        if 'generated' in data:
            coach = (f"{data['generated']} snippets, {data['sketches']} starters, "
                     f"{data['revisions']} revisions, {data['verified_schedules']} simulated schedules. ")
        return (f"{data['workspace']} workspace, {data['kit']} kit and {data['guardrails']} verifier tests. "
                f"{coach}Primary contrast {data['contrast']['primary_min']}:1")
    if name == 'course':
        return f"{data['lessons']} lessons, {data['quizzes']} quizzes, {data['sources']:,} programs parsed"
    if name == 'speech':
        return f"{data['clips']:,} clips. Captions, decoding and stored recognition evidence"
    if name == 'assistant':
        study = data['lia']
        return (f"{data['questions']} topic probes, {data['traces']} simulated board profiles. "
                f"{study['answers']['total']} answer and {study['dialogues']['total']} dialogue checks. "
                f"{study['compiled']} starters type-checked. "
                f"{len(study['routing']['missed'])} familiar, {len(study['transfer']['missed'])} transfer misses. "
                f"{study['contrast']['complete_pairs']['rust']} complete pairs. "
                f"{study['audit']['matches']}/{study['audit']['total']} on the prior audit. "
                f"Round 8: {study['novel']['matches']}/{study['novel']['total']} new intents; "
                f"{study['numeric']['total']} numeric checks, {study['arithmetic']['checked']:,} runtime cases. "
                + round9_line(study.get('round9')) + round10_line(study.get('round10'))
                + round11_line(study.get('round11')) + round12_line(study.get('round12'))
                + round13_line(study.get('round13')) + common.line(study.get('common'))
                + asked_for.line(study.get('asked_for')) + tables.line(study.get('tables'))
                + formulas.line(study.get('formulas')) + pieces.line(study.get('pieces')) + strips.line(study.get('strips'))
                + "See the release hold.")
    if name == 'windows':
        return f"{data['runs']} runs, {data['expectations']:,} assertions, {data['screenshots']} captures"
    return (f"{data['programs']:,} compiler cases on {data['profiles']} targets including deliberate errors. "
            f"{data['reviewed_warnings']} reviewed timer warnings with clean fixes."
            + (f" {data['given']:,} programs that Lia gives, on {data['given_boards']} targets." if data.get('given') else ''))


def dashboard(info: dict) -> str:
    esc = html.escape
    status = info['status']
    cards = []
    for key, title in TITLES.items():
        item = info['stages'].get(key, {})
        label = item.get('state', 'Not selected')
        detail = item.get('detail', '')
        cards.append(
            f'<section><span class="{label.lower()}">{esc(label)}</span>'
            f'<h2>{esc(title)}</h2><p>{esc(detail)}</p></section>'
        )
    parts = []
    for board, cells in info.get('targets', {}).items():
        total, good, bad = cells['total'], cells['passed'], cells['failed']
        parts.append(f'<tr><td>{esc(board)}</td><td><progress value="{good}" max="{total}"></progress></td>'
                     f'<td>{good} / {total}</td><td class="{("failed" if bad else "")}">{bad}</td></tr>')
    table = ''
    if parts:
        table = ('<h2>Target progress</h2><table><thead><tr><th>Profile</th><th>Passed</th>'
                 '<th>Cases</th><th>In failed batches</th></tr></thead><tbody>'
                 + ''.join(parts) + '</tbody></table>')
    perf = info['stages'].get('windows', {}).get('metrics', {}).get('timing', {})
    if perf:
        frames = ''.join(
            f'<tr><td>{esc(size)}</td><td>{row["short"]["frame_ms"]:.2f} ms</td>'
            f'<td>{row["long"]["frame_ms"]:.2f} ms</td><td>{row["long"]["lines"]:,}</td></tr>'
            for size, row in perf.items()
        )
        table += ('<h2>Mean frame cost</h2><table><thead><tr><th>Window</th><th>Short</th>'
                  '<th>Long</th><th>Long sketch lines</th></tr></thead><tbody>' + frames + '</tbody></table>')
    review = info['stages'].get('host', {}).get('metrics', {}).get('contrast', {}).get('review', {})
    notes = ['Review subdued text on these backgrounds: ' + ', '.join(
        f'{pair} ({ratio}:1)' for pair, ratio in review.items()
    )] if review else []
    manual = ''.join(f'<li>{esc(item)}</li>' for item in notes + MANUAL)
    gate = info['release']
    hold = '<section><span class="failed">v0.1.0 held</span><ul>'
    hold += ''.join(f'<li>{esc(s)}</li>' for s in gate['reasons']) + '</ul>'
    receipt = info['stages'].get('assistant', {}).get('metrics', {}).get('lia')
    if receipt:
        r = receipt['routing']
        a = receipt['answers']
        t = receipt['transfer']
        d = receipt['dialogues']
        c = receipt['contrast']
        unseen = receipt['audit']
        b = receipt['boundary']
        n = receipt['novel']
        numbers = receipt['numeric']
        hold += (f"<p>Round 8: {b['complete_pairs']['rust']}/{b['total'] // 2} complete ADC pairs. "
                 f"New intents: {n['matches']}/{n['total']} (prior {n['comparison']['prior']}). "
                 f"Numeric regression suite: {numbers['matches']}/{numbers['total']}, "
                 f"including {numbers['correct_stops']} stops. "
                 f"{receipt['arithmetic']['checked']:,} host checks of the generated pure functions. "
                 'Post-exposure response checks are not independent accuracy or hardware tests.</p>')
        hold += (f"<p>Routing: {r['matches']}/{r['total']}. Without exact feature overlap: "
                 f"{r['nonoverlap_matches']}/{r['nonoverlap']}. Distilled trial: "
                 f"{r['comparison']['distilled']}/{r['total']} (not deployed).</p>"
                 f"<p>Separate transfer set: {t['matches']}/{t['total']} "
                 f"(previous model {t['comparison']['legacy']}, distilled {t['comparison']['distilled']}). "
                 f"Misses still open: {len(t['missed'])}.</p>"
                 f"<p>Development: {c['complete_pairs']['rust']} of {c['total'] // 2} complete pairs. "
                 f"Post-freeze routing: {unseen['matches']}/{unseen['total']} "
                 f"(previous {unseen['comparison']['prior']}, distilled {unseen['comparison']['distilled']}). "
                 'Synthetic, not a population estimate. Raw misses count even after clarification.</p><p>'
                 f"Dialogue checks: {d['matches']}/{d['total']}, including {d['correct_stops']} correct stops. "
                 f"Unexpected code: {d['unexpected_code']}. False refusals: {d['false_refusals']}.</p>"
                 f"<p>Original required answers: {a['correct_answers']}/{a['required']}. "
                 f"Correct stops: {a['correct_stops']}/{a['necessary_stops']}. "
                 f"Incorrect refusals: {a['false_refusals']}. Unexpected code: {a['unexpected_code']}.</p>"
                 '<a href="lia.json">View the prompts, predictions and checked answers</a>')
    hold += '</section>'
    refresh = '<meta http-equiv="refresh" content="20">' if status == 'Running' else ''
    return f'''<!doctype html><html lang="en"><head><meta charset="utf-8">{refresh}
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Liyab | Verification</title><style>
:root {{color-scheme:dark}} * {{box-sizing:border-box}} body {{margin:0;color:#ededf1;background:#0d0e12;
font:16px/1.5 'Segoe UI',sans-serif}} main {{max-width:1090px;padding:32px 5vw;margin:auto}}
small, p {{color:#b9bdc9}} b {{color:#ff8149;letter-spacing:.12em}} h1 {{font-size:2.1rem;margin:.4em 0}}
h2 {{font-size:1.12rem;margin:.5em 0}} h1 span {{margin-left:.5em}} span {{color:#bfc6d6;letter-spacing:.08em;
font-size:.82rem;font-weight:700;text-transform:uppercase}} section {{background:#191b22;padding:19px;
border:1px solid #333540;border-radius:12px;overflow-wrap:anywhere}} .grid {{display:grid;gap:12px;
grid-template-columns:repeat(auto-fit,minmax(min(100%,240px),1fr));margin:24px 0}} .passed {{color:#45dca4}}
.failed,.stale {{color:#ff8585}} .paused,.running {{color:#ffad68}} p {{margin:0}} table {{width:100%;
text-align:left;border-collapse:collapse;margin-bottom:28px;font-size:.9rem}} td,th {{padding:8px 4px;
border-bottom:1px solid #30333c;overflow-wrap:anywhere}} progress {{width:100%;accent-color:#ff783c}}
a {{color:#ffad68}} li {{margin:.3rem 0}} @media(max-width:550px){{table {{table-layout:fixed}}}}
</style></head><body><main><b>LIYAB IDE</b><h1>Engineering checks <span class="{status.lower()}">{esc(status)}</span></h1>
<p>{esc(info['profile'].title())} / {esc(info['id'])} / Updated {esc(info['updated'])}</p>
<p>Local only. No board is flashed. A pass covers the selected automated checks, not physical hardware.</p>
{hold}
<div class="grid">{''.join(cards)}</div>{table}<h2>Separate bench and human checks</h2><ul>{manual}</ul>
<p>{esc(info.get('message',''))}</p><p><a href="report.json">Machine-readable results</a> &nbsp;
Source fingerprint: {esc(info['source'][:12])}</p></main></body></html>'''


def source_id() -> str:
    # Keep a run tied to the app, course, assets and rules it actually checked.
    files = {ROOT / p for p in ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
             'docs/LIBRARIES.md', 'docs/CURRICULUM.md', 'assets/lia.bank', 'assets/lia-sense.bin']}
    for directory, globs in [
        (ROOT / '.cargo', ('*.toml',)),
        (ROOT / 'crates', ('*/Cargo.toml', '*/build.rs', '*/src/**/*.rs')),
        (CORE, ('kit/Cargo.*', 'kit/src/*.rs', 'lessons/**/*.toml', 'lessons/*.json', 'answers/*.toml', 'answers/*.tsv',
                'answers/*.bin', 'training/*.tsv', 'evaluation/*.tsv', 'examples-for-boards/**/*.rs')),
        (TOOLS, ('*.py', 'scripts/*.script')),
        (ROOT / 'assets', ('*.json', '*.ico', 'lia/*.png', 'fonts/*.ttf')),
    ]:
        for pattern in globs:
            files.update(directory.glob(pattern))
    digest = hashlib.sha256()
    for path in sorted(files):
        digest.update(path.relative_to(ROOT).as_posix().encode())
        digest.update((sha(path) if path.is_file() else 'absent').encode())
    return digest.hexdigest()


def read_json(path):
    return json.loads(path.read_text(encoding='utf-8'))


class Report:
    def __init__(self, run: Path, profile: str, source: str):
        self.run = run
        stages = list(TITLES)[:{'quick': 4, 'desktop': 5, 'full': 6}[profile]]
        self.info = dict(schema=1, id=run.name, profile=profile, started=now(), source=source,
                         status='Running', manual=MANUAL,
                         stages={k: dict(state='Pending') for k in stages})
        self.save()

    def save(self):
        self.info['updated'] = now()
        self.info['release'] = release_state(self.info)
        write_json(self.run / 'report.json', self.info)
        replace_file(self.run / 'index.html', dashboard(self.info))

    def progress(self, name, detail):
        self.info['stages'][name].update(state='Running', detail=detail)
        self.save()

    def firmware_progress(self, counts, key):
        self.info['targets'] = counts
        passed = sum(item['passed'] for item in counts.values())
        total = sum(item['total'] for item in counts.values())
        self.progress('boards', f'{passed:,} of {total:,} accepted. Batch: {key}')

    def stage(self, key, fn):
        if (self.run / 'PAUSE').exists():
            raise Pause('Paused before ' + TITLES[key])
        started = time.monotonic()
        print(f'Checking {TITLES[key]}', flush=True)
        self.progress(key, 'Checking...')
        item = self.info['stages'][key]
        try:
            metrics = fn()
            item.update(state='Passed', detail=summary(key, metrics), metrics=metrics)
        except Pause:
            item['state'] = 'Paused'
            raise
        except Exception as exc:
            item.update(state='Failed', detail=str(exc))
            raise
        finally:
            item['seconds'] = round(time.monotonic() - started, 2)
            self.save()
        print('PASS', item['detail'], flush=True)

    def finish(self, status, message):
        self.info.update(status=status, message=message, finished=now())
        self.save()
        print(status, message, flush=True)
        print('v0.1.0: HELD.', ' '.join(self.info['release']['reasons']), flush=True)
        print(self.run / 'index.html', flush=True)


def verify(run: Path, profile: str, source: str, target: Path) -> int:
    env = environment(target)
    release = target / 'release'
    output = Report(run, profile, source)
    output.info['cache'] = target.relative_to(SCRATCH).as_posix()

    def exercise():
        old = run / 'windows'
        if old.exists():
            try:
                return validate_windows(run, release)
            except (ValueError, KeyError, OSError, TypeError):
                old.rename(run / f'windows-old-{time.time_ns()}')
        windows(run, release, update=lambda n, total: output.progress('windows', f'{n} of {total} runs'))
        return validate_windows(run, release)

    try:
        if profile in ('desktop', 'full'):
            # Seconds, not an hour into the run: the window and board stages build firmware.
            output.info['locks'] = lock_files(env)
            output.save()
            print('Lock files:', output.info['locks'], flush=True)
        output.stage('host', lambda: host(run, release, env))
        output.stage('course', lambda: course_audit(run, release, env))
        output.stage('speech', lambda: voice_audit(run, env))
        output.stage('assistant', lambda: offline_audit(run, release, env))
        if profile in ('desktop', 'full'):
            output.stage('windows', exercise)
        if profile == 'full':
            # Hers first: it takes a minute, and the boards take hours.
            output.stage('boards', lambda: given_programs(run, release, env) | board_matrix(run, release, env, output.firmware_progress))
        check(all(row['state'] == 'Passed' for row in output.info['stages'].values()), 'incomplete run')
        if source_id() != source:
            output.finish('Stale', 'Input files changed during the run. Start a new verification.')
            return 1
        output.finish('Passed', 'Engineering checks passed for this profile. Not a release approval.')
        return 0
    except (KeyboardInterrupt, Pause) as exc:
        output.finish('Paused', str(exc) or 'Interrupted. Check any active compilation before resuming.')
        return 2
    except Exception as exc:
        output.finish('Failed', f'{type(exc).__name__}: {exc}')
        return 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--profile', choices=('quick', 'desktop', 'full'),
                        help='default: quick. Full includes all offline cross-builds and can take hours.')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--resume', metavar='ID', help='reuse completed checks for identical inputs')
    mode.add_argument('--pause', metavar='ID', help='request a pause after the current stage or board batch')
    mode.add_argument('--status', metavar='ID', nargs='?', const='latest', help='read the latest saved results')
    mode.add_argument('--release-check', metavar='ID', nargs='?', const='latest',
                      help='audit full evidence and report the v0.1.0 hold; never publishes')
    args = parser.parse_args()
    if args.status or args.resume or args.pause or args.release_check:
        key = args.status or args.resume or args.pause or args.release_check
        if key == 'latest':
            key = (RUNS / 'latest.txt').read_text(encoding='utf-8').strip()
        check(re.fullmatch(r'\d{8}-\d{6}', key), 'expected a run ID in YYYYMMDD-HHMMSS format')
        run = RUNS / key
        old = read_json(run / 'report.json')
        if args.release_check:
            return check_release(run, old, source_id())
        if args.status:
            print(old['id'], old['profile'], old['status'], 'last update:', old['updated'])
            for label, item in old['stages'].items():
                print(label, item['state'], item.get('detail', ''))
            print('v0.1.0: HELD.', ' '.join(old.get('release', {}).get('reasons', ['No release assessment.'])))
            print(run / 'index.html')
            return 0
        if args.pause:
            check(old['status'] == 'Running', 'run is not marked active')
            (run / 'PAUSE').touch()
            print('Pause requested. This takes effect between stages or compiler batches.')
            return 0
        profile = old['profile']
        check(not args.profile or args.profile == profile, 'resume the original profile')
    else:
        profile = args.profile or 'quick'
        run = RUNS / dt.datetime.now().strftime('%Y%m%d-%H%M%S')
    check(sys.platform == 'win32', 'the desktop runner requires Windows')
    import msvcrt
    RUNS.mkdir(parents=True, exist_ok=True)
    with (RUNS / 'runner.lock').open('a+b') as lock:
        lock.seek(0)
        try:
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        except OSError as exc:
            raise ValueError('another verification is running; use --status') from exc
        source = source_id()
        if args.resume:
            check(source == old['source'], 'source changed; start a new run instead of using old results')
            (run / 'PAUSE').unlink(missing_ok=True)
        else:
            run.mkdir()
        replace_file(RUNS / 'latest.txt', run.name + '\n')
        default_target = os.environ.get('CARGO_TARGET_DIR', SCRATCH / 'verification-target')
        if args.resume and old.get('cache'):
            default_target = SCRATCH / old['cache']
        target = Path(default_target).resolve()
        if not target.is_relative_to(SCRATCH.resolve()):
            target = SCRATCH / 'verification-target'
        print('Report:', run / 'index.html', flush=True)
        return verify(run, profile, source, target)


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (ValueError, OSError, KeyError, TypeError, AttributeError) as error:
        sys.exit(str(error))
