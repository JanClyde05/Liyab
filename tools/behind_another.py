"""Ask Lia the same question twice: alone, and behind another one that has nothing to do with it.

In a talk every question but the first has one before it. "What is a MAX31865" says all of it itself, so its answer has to
be the same after a word on a servo as it is alone, and nobody needs to know which answer is right to see that two are
not the same. On 30 December 2026 a check was found that stood on the road of a first question only: the checker had been
asked single questions all night, and the window was wrong at the eleventh of a scene.

What the two answers are held to: that she says something, asks back or has no note, and where she says something, its
title, how it begins and its table. A few of the 201 questions differ for a good reason ("is 5 volts enough", after a
word on a display, is asked of the display), so a few are allowed, and each of them is printed.

    python tools/behind_another.py [--checker FILE]
"""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
QUESTIONS = ROOT / 'crates' / 'liyab-core' / 'evaluation' / 'behind-another.tsv'
FEWEST = 200
MOST_THAT_DIFFER = 6
BELOW_NORMAL = 0x4000
NO_WINDOW = 0x08000000


def questions():
    """Each question with the one that is asked before it."""
    rows = [line.split('\t') for line in QUESTIONS.read_text(encoding='utf-8').splitlines() if line and not line.startswith('#')]
    return [(question, before) for question, before in rows]


def begin(checker, talks):
    """One checker that answers the last question of each talk, one line for each."""
    environment = dict(os.environ, LIYAB_HOME=str(ROOT / 'scratch' / 'home'))
    flags = BELOW_NORMAL | NO_WINDOW if os.name == 'nt' else 0
    job = subprocess.Popen([str(checker), 'talk'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
                           env=environment, cwd=ROOT, creationflags=flags)
    asked = ''.join(json.dumps({'board': 'esp32-c3-supermini', 'turns': turns}, ensure_ascii=False) + '\n' for turns in talks)
    return job, asked.encode('utf-8')


def ask(checker, talks):
    """The same talks in two halves at once, which takes half the time."""
    middle = len(talks) // 2
    jobs = [begin(checker, half) for half in (talks[:middle], talks[middle:])]
    with ThreadPoolExecutor(2) as both:
        said = list(both.map(lambda one: one[0].communicate(one[1], timeout=840)[0], jobs))
    if any(job.returncode for job, _ in jobs):
        raise SystemExit('The checker stopped before the last question.')
    return [json.loads(line) for half in said for line in half.decode('utf-8').splitlines() if line.strip()]


def kind(answer):
    """Whether she says something, asks which is meant, or has no note."""
    voice = answer.get('voice') or ''
    if voice.endswith('which-one'):
        return 'asks'
    if voice.endswith(('nothing-near', '/unknown')) or answer['title'].startswith('I have no note'):
        return 'stops'
    return 'says'


def is_the_same(alone, behind):
    """Whether two answers say the same. What is offered when she asks back may differ."""
    if kind(alone) != kind(behind):
        return False
    if kind(alone) != 'says':
        return True
    shown = [(answer['title'], answer['text'][:80], json.dumps(answer.get('rows'))[:200]) for answer in (alone, behind)]
    return shown[0] == shown[1]


def main(args):
    checker = Path(args[args.index('--checker') + 1]) if '--checker' in args else ROOT / 'scratch' / 'verification-target' / 'release' / 'liyab-check.exe'
    asked = questions()
    if len(asked) < FEWEST:
        raise SystemExit(f'Only {len(asked)} questions were read.')
    alone = ask(checker, [[question] for question, _ in asked])
    behind = ask(checker, [[before, question] for question, before in asked])
    if not len(alone) == len(behind) == len(asked):
        raise SystemExit(f'{len(asked)} questions, {len(alone)} answers alone and {len(behind)} behind another.')
    differ = [(question, before, one, other) for (question, before), one, other in zip(asked, alone, behind) if not is_the_same(one, other)]
    for question, before, one, other in differ:
        print(f"{before} / {question}\n    alone:  {one['title']}: {one['text'][:90]}\n    behind: {other['title']}: {other['text'][:90]}")
    print(f'{len(asked)} questions asked twice. {len(differ)} were answered otherwise behind another one.')
    if len(differ) > MOST_THAT_DIFFER:
        raise SystemExit(f'At most {MOST_THAT_DIFFER} may be.')


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
