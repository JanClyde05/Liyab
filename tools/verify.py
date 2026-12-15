"""Offline release checks for Liyab IDE. Python 3.11+, Windows, standard library only.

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
import time
import tomllib
import zlib

ROOT = Path(__file__).resolve().parents[1]
TOOLS = ROOT / 'tools'
CORE = ROOT / 'crates' / 'liyab-core'
SCRATCH = ROOT / 'scratch'
RUNS = SCRATCH / 'verification'
SIZES = ('1280x720', '1366x705', '1100x620', '960x540')
FRAME_MS = 1000 / 60


def sha(path: Path) -> str:
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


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
    check(len(scripts) >= 29, 'missing window scenarios')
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
    minimum = {'generated': 80, 'sketches': 79, 'revisions': 8, 'verified_schedules': 9}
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
    check(code == 0 and number and int(number[1]) >= 17, 'verifier self-test failed; see guardrails.log')
    counts['guardrails'] = int(number[1])
    counts['contrast'] = palette_contrast()
    for name, args, floor in (
        ('kit', ['test', '--manifest-path', CORE / 'kit' / 'Cargo.toml',
                 '--target-dir', SCRATCH / 'kit-target'], 29),
        ('build', ['build', '--release', '--workspace', '-j', '3'], 0),
        ('workspace', ['test', '--release', '--workspace', '--no-fail-fast', '-j', '3'], 322),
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
    for item in ('liyab.exe', 'liyab-check.exe'):
        counts[item] = sha(release / item)
    corpus = hashlib.sha256()
    for filename in ('intents.tsv', 'timing.tsv', 'revisions.tsv'):
        corpus.update((CORE / 'training' / filename).read_bytes())
    counts.update(coach_proof(model_log, counts['liyab-check.exe'], corpus.hexdigest()))
    return counts


def checked_cli(release: Path, env: dict, args, timeout=90) -> str:
    # Deliberately narrow: none of these commands communicate with a device.
    check(args[0] in ('inventory', 'library-guide', 'curriculum', 'ask-lines', 'program',
                      'ask', 'trace', 'boards', 'marks'), 'not a read-only command')
    result = subprocess.run(
        [release / 'liyab-check.exe', *args], cwd=ROOT, env=env, timeout=timeout,
        stdin=subprocess.DEVNULL, capture_output=True, text=True, encoding='utf-8', errors='replace',
    )
    check(result.returncode == 0, f'{args[0]}: {(result.stderr or result.stdout)[-240:]}')
    return result.stdout.rstrip('\n')


def course_audit(run: Path, release: Path, env: dict) -> dict:
    inventory = json.loads(checked_cli(release, env, ['inventory']))
    check(inventory['schema'] == 1, 'unrecognized inventory')
    write_json(run / 'inventory.json', inventory)
    profiles = inventory['profiles']
    minimums = dict(lessons=401, steps=2402, examples=138, notes=283, recipes=44, libraries=34)
    for name, minimum in minimums.items():
        check(inventory[name] >= minimum, f'{name} dropped below {minimum}')
    check(len(profiles) >= 10, 'missing build profiles')
    check({p['family'] for p in profiles.values()} >= {'rp', 'stm32', 'esp'}, 'missing board family')
    errors = {name for name, _, _ in inventory['expected_errors']}
    check(len(errors) == len(inventory['expected_errors']) >= 27, 'missing or duplicate error location')
    seen_errors = {k for p in profiles.values() for k, bad in p['programs'].items() if bad}
    check(seen_errors == errors, 'expected error table does not match the lesson programs')
    for board, info in profiles.items():
        check(info['programs'] and info['examples'], f'{board}: empty program list')
        check(0 < info['marked'] <= info['focused'], f'{board}: no marked lesson steps')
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
    counts.update(boards=len(profiles), quizzes=len(quizzes), error_cases=len(errors),
                  sources=sum(len(p['examples']) + len(p['programs']) + 2 for p in profiles.values()))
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
    'micros()': 'micros is written microsec',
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


def offline_audit(run: Path, release: Path, env: dict) -> dict:
    results = {}
    for question, wanted in ASK_CASES.items():
        answer = checked_cli(release, env, ['ask', question])
        results[question] = dict(expected=wanted, ok=wanted in answer, answer=answer)
    write_json(run / 'answers.json', results)
    wrong = [q for q, record in results.items() if not record['ok']]
    check(not wrong, 'wrong answers: ' + ', '.join(wrong))
    profiles = json.loads((run / 'inventory.json').read_text(encoding='utf-8'))['profiles']
    for board in profiles:
        source = run / f'{board}.rs'
        checked_cli(release, env, ['program', 'time-and-printing', 'bases', '--board', board, '--to', source])
        trace = checked_cli(release, env, ['trace', source, '--board', board])
        visible = re.findall(r'Print: (.+)', trace)
        check(visible[:4] == ['750 us', '42 2A 101010 52'] * 2, f'{board}: wrong debugger output')
    return dict(questions=len(results), traces=len(profiles), checked_loops=2)


def validate_windows(run: Path, release: Path, sizes=SIZES) -> dict:
    folder = run / 'windows'
    matrix = json.loads((folder / 'matrix.json').read_text(encoding='utf-8'))
    check(matrix['complete'], 'incomplete window matrix')
    check(matrix['app_sha'] == sha(release / 'liyab.exe'), 'tested a different executable')
    scripts = {p.stem: (sha(p), *script_plan(p)) for p in sorted((TOOLS / 'scripts').glob('*.script'))}
    wanted = {(size, name) for size in sizes for name in scripts}
    rows = matrix['rows']
    check(len(scripts) >= 29 and len(rows) == len(wanted) == matrix['expected'], 'missing window runs')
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
            timing[size] = row['timing']
    expectations = sum(row['expectations'] for row in rows)
    pictures = sum(len(row['screenshots']) for row in rows)
    check(expectations >= 366 * len(sizes) and pictures >= 203 * len(sizes), 'window coverage fell')
    check(set(timing) == set(sizes), 'missing timing check')
    return dict(runs=len(rows), expectations=expectations, screenshots=pictures, timing=timing)


# Chips sharing a target triple must still get distinct board definitions. Alternating
# the same example in both directions catches accidentally shared Cargo outputs.
SAME_CHIP = (('rp2040-zero', 'pico'), ('esp32-c3-supermini', 'esp32-c3-devkitm-1'))


def elf_filename(env: dict, board: str, info: dict, package: str) -> Path:
    name = re.sub('[^a-z0-9]+', '-', package.lower()).strip('-')
    return (Path(env['LIYAB_HOME']) / 'target' / (info['pack'] + '-' + board)
            / info['target'] / 'release' / name)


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
    if action == 'libraries':
        out = {'Liyab library samples': ('liyab-shelf-check', catalog['libraries'])}
        if profile['extra_libraries']:
            out['library samples'] = ('shelf-check', profile['extra_libraries'])
        return out
    if action == 'examples':
        return {item: ('example-' + item, None) for item in selectors}
    check(action == 'lessons', 'unknown board check')
    rules = {name: (code, line) for name, code, line in catalog['expected_errors']}
    return {
        name: (None, rules[name]) if negative else ('lesson-' + name, None)
        for name, negative in profile['programs'].items() if name.split('/')[0] in selectors
    }


def parse_build(log: str, cases: dict) -> None:
    """Fail closed on missing or duplicate labels, unexpected warnings and unrelated errors."""
    check(cases and not re.search(r'(?im)^\s*(?:WRONG|FAILS)\b|\bok=false\b|'
                                  r'\b[1-9]\d* warnings|^\s*warning:|^\s*error:|panicked at', log),
          'build failure, missing selection, or diagnostic drift')
    seen = []
    for row in log.splitlines():
        result = re.fullmatch(r'\s*ok\s+(.+?)\s+(?:[\d.]+ s\s+\d+ kB\s+0 warnings|'
                              r'fails as it should: \[([^]]+)\] line (\d+): .+)', row)
        if result:
            label = result[1].replace(' / ', '/')
            check(label in cases, f'unexpected program: {label}')
            if result[2]:
                check(cases[label] == (None, (result[2], int(result[3]))),
                      f'{label}: wrong error number or line')
            else:
                check(cases[label][0] is not None, f'{label} should not have built')
            seen.append(label)
            continue
        sample = re.fullmatch(r'.+: (\d+) (recipes|(?:Liyab )?library samples), 0 warnings, ok=true', row)
        if sample:
            check(sample[2] in cases and cases[sample[2]][1] == int(sample[1]), 'wrong sample count')
            seen.append(sample[2])
    check(len(seen) == len(cases) and set(seen) == set(cases), 'missing or duplicate compiler result')


def build_group(run, checker, env, catalog, board, action, selectors, tag, other=None):
    cases = expected_cases(catalog, board, action, selectors)
    folder = run / 'boards' / board
    log_path = folder / (tag + '.log')
    command = [checker, action, '--board', board]
    if selectors:
        command.extend(['--only', ','.join(selectors)])
    code, log = execute(command, ROOT, env, log_path, 3600)
    check(code == 0, f'{board} {tag}: compiler exit {code}')
    parse_build(log, cases)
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
    return {'ok': True, 'programs': list(cases), 'loaded_bytes': sizes, 'log_sha': sha(log_path)}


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
        yield board, 'lessons', early[board], 'teaching', None
    # First touch every target, rather than spending hours on a single chip before
    # discovering that a toolchain or a crate needed by another one is missing.
    for board in profiles:
        yield board, 'libraries', [], 'libraries', None
        yield board, 'recipes', [], 'recipes', None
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
    expected_total = sum(len(p['programs']) + len(p['examples']) + 2 + bool(p['extra_libraries'])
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
        if not (row.get('ok') and logfile.is_file() and row.get('log_sha') == sha(logfile)):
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
    state['complete'] = True
    write_json(path, state)
    return dict(programs=accepted, profiles=len(counts), isolation_turns=len(SAME_CHIP) * 4)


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
        return f"{data['questions']} questions, {data['traces']} simulated board profiles"
    if name == 'windows':
        return f"{data['runs']} runs, {data['expectations']:,} assertions, {data['screenshots']} captures"
    return f"{data['programs']:,} compiler cases on {data['profiles']} targets, including deliberate errors"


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
</style></head><body><main><b>LIYAB IDE</b><h1>Verification <span class="{status.lower()}">{esc(status)}</span></h1>
<p>{esc(info['profile'].title())} / {esc(info['id'])} / Updated {esc(info['updated'])}</p>
<p>Local only. No board is flashed. A pass covers the selected automated checks, not physical hardware.</p>
<div class="grid">{''.join(cards)}</div>{table}<h2>Separate bench and human checks</h2><ul>{manual}</ul>
<p>{esc(info.get('message',''))}</p><p><a href="report.json">Machine-readable results</a> &nbsp;
Source fingerprint: {esc(info['source'][:12])}</p></main></body></html>'''


def source_id() -> str:
    # Keep a run tied to the app, course, assets and rules it actually checked.
    files = {ROOT / p for p in ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
             'docs/LIBRARIES.md', 'docs/CURRICULUM.md', 'assets/lia.bank']}
    for directory, globs in [
        (ROOT / '.cargo', ('*.toml',)),
        (ROOT / 'crates', ('*/Cargo.toml', '*/build.rs', '*/src/**/*.rs')),
        (CORE, ('kit/Cargo.*', 'kit/src/*.rs', 'lessons/**/*.toml', 'lessons/*.json', 'answers/*.toml', 'training/*.tsv',
                'examples-for-boards/**/*.rs')),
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
        output.stage('host', lambda: host(run, release, env))
        output.stage('course', lambda: course_audit(run, release, env))
        output.stage('speech', lambda: voice_audit(run, env))
        output.stage('assistant', lambda: offline_audit(run, release, env))
        if profile in ('desktop', 'full'):
            output.stage('windows', exercise)
        if profile == 'full':
            output.stage('boards', lambda: board_matrix(run, release, env, output.firmware_progress))
        check(all(row['state'] == 'Passed' for row in output.info['stages'].values()), 'incomplete run')
        if source_id() != source:
            output.finish('Stale', 'Input files changed during the run. Start a new verification.')
            return 1
        output.finish('Passed', 'All automated checks in this profile passed.')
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
    args = parser.parse_args()
    if args.status or args.resume or args.pause:
        key = args.status or args.resume or args.pause
        if key == 'latest':
            key = (RUNS / 'latest.txt').read_text(encoding='utf-8').strip()
        check(re.fullmatch(r'\d{8}-\d{6}', key), 'expected a run ID in YYYYMMDD-HHMMSS format')
        run = RUNS / key
        old = read_json(run / 'report.json')
        if args.status:
            print(old['id'], old['profile'], old['status'], 'last update:', old['updated'])
            for label, item in old['stages'].items():
                print(label, item['state'], item.get('detail', ''))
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
    except (ValueError, OSError, KeyError) as error:
        sys.exit(str(error))
