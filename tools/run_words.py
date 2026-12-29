"""Run the lines of the words of Rust on this computer, and hold what they print against what their comments promise.

`liyab-check recipes` builds these lines for every board, which shows that they are Rust. It cannot show that a comment
is true: `println!("{:?}", levels.binary_search(&50));  // Err(3)` builds with any number behind the two slashes, and a
student believes it. So each word of answers/syntax.toml whose lines need no board becomes a function of one program
here, with the crates at the versions that a sketch gets. It is built without the network, run, and read.

A comment is a promise when it begins as a value does: with a figure, a quote, a bracket, or true, false, Some, None, Ok
or Err. What follows a colon explains it. Anything else is a remark, and remarks are not checked.

Compile only the checked-in answers with this, and no text of others.
"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
ANSWERS = ROOT / 'crates' / 'liyab-core' / 'answers' / 'syntax.toml'
# What only a board has. A loop that never ends is left out as well.
NEEDS_A_BOARD = re.compile(
    r'\bboard\.|\bPIN_|\bANALOG\b|\bSDA\b|\bWire|\bheard\(|\bbus\b|cortex_m|esp_|\bpac::|liyab|interrupt|\brestart\(|deep_sleep|loop \{')
# What the kit of a sketch brings, as far as these lines use it.
OF_THE_KIT = '''#![allow(warnings)]
fn milsec() -> u32 { 5 }
fn microsec() -> u32 { 5 }
fn wait_ms(_: u32) {}
fn wait_us(_: u32) {}
fn random(below: u32) -> u32 { below / 2 }
'''
A_VALUE = re.compile(r'''^(?:-?\d|["'\[(]|true\b|false\b|Some\(|None\b|Ok\(|Err\()''')
FEWEST_WORDS = 190
FEWEST_PROMISES = 155


def words():
    found = tomllib.loads(ANSWERS.read_text(encoding='utf-8'))['word']
    return [word for word in found if word.get('lines') and not NEEDS_A_BOARD.search(word['lines'])]


def promises(lines):
    """The value that each comment behind a println promises, without what explains it."""
    for line in lines.splitlines():
        code, slashes, comment = line.rpartition('//')
        comment = comment.strip()
        if not slashes or 'println!' not in code or code.lstrip().startswith('//') or not A_VALUE.match(comment):
            continue
        # "21.5, then 22" and "2, 3 and 5" are printed on lines of their own, so each piece is looked for by itself.
        yield line.strip(), re.split(r': |, still |, for |, which |, with |, the ', comment)[0].strip()


def is_kept(promise, printed):
    """Whether what was promised was printed, whole or piece by piece and in this order."""
    whole = ' '.join(printed)
    if promise in whole:
        return True
    at = 0
    for piece in re.split(r',? then |,? and |, ', promise):
        found = whole.find(piece.strip(), at)
        if found < 0:
            return False
        at = found + len(piece.strip())
    return True


def write_program(folder, chosen):
    (folder / 'src').mkdir(parents=True, exist_ok=True)
    (folder / 'Cargo.toml').write_text(
        '[package]\nname = "words"\nversion = "0.1.0"\nedition = "2024"\n\n[workspace]\n\n[dependencies]\n'
        'heapless = { version = "=0.9.4", default-features = false }\nmicromath = "=2.1.0"\n'
        'critical-section = { version = "1.2.0", features = ["std"] }\n', encoding='utf-8')
    functions = ''.join('fn word_%d() {\n%s\n}\n' % (at, word['lines'].strip('\n')) for at, word in enumerate(chosen))
    calls = ''.join('    println!("\\n== %d");\n    word_%d();\n' % (at, at) for at in range(len(chosen)))
    (folder / 'src' / 'main.rs').write_text(OF_THE_KIT + functions + 'fn main() {\n' + calls + '}\n', encoding='utf-8')


def main():
    chosen = words()
    folder = ROOT / 'scratch' / 'host-words'
    write_program(folder, chosen)
    environment = dict(os.environ, CARGO_NET_OFFLINE='true', CARGO_TARGET_DIR=str(ROOT / 'scratch' / 'host-words-target'))
    built = subprocess.run(['cargo', 'build', '-j', '2'], cwd=folder, env=environment, capture_output=True, text=True,
                           encoding='utf-8', errors='replace', timeout=600)
    if built.returncode:
        raise SystemExit('The lines of the words do not build here:\n' + built.stderr[-3000:])
    program = ROOT / 'scratch' / 'host-words-target' / 'debug' / ('words.exe' if os.name == 'nt' else 'words')
    ran = subprocess.run([program], cwd=folder, capture_output=True, text=True, encoding='utf-8', timeout=60)
    if ran.returncode:
        raise SystemExit('The program of the words stopped: ' + ran.stderr[-1500:])
    printed = {}
    for block in ran.stdout.split('\n== ')[1:]:
        number, _, said = block.partition('\n')
        printed[int(number)] = [' '.join(line.split()) for line in said.splitlines() if line.strip()]
    count, broken = 0, []
    for at, word in enumerate(chosen):
        for line, promise in promises(word['lines']):
            count += 1
            if not is_kept(' '.join(promise.split()), printed[at]):
                broken.append(f"{word['name']}: {line}\n    printed: {' | '.join(printed[at])}")
    if broken:
        raise SystemExit(f'{len(broken)} comments promise what is not printed:\n' + '\n'.join(broken))
    if len(chosen) < FEWEST_WORDS or count < FEWEST_PROMISES:
        raise SystemExit(f'Only {len(chosen)} words and {count} promises were read.')
    print(f'{len(chosen)} words run on this computer. {count} promises in their comments are what they print.')


if __name__ == '__main__':
    sys.exit(main())
