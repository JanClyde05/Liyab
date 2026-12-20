"""Round 19: a larger set of questions from the course, written by another assistant (round19-guide.md,
section 4).

Round 18's collector and prompt, with what the guide of Round 19 announces: a second list of six students for
the later passes, and a question that repeats one of Rounds 17 or 18, or an earlier one of this round, is a
repeat.

Python 3.11+, standard library only. It cannot ask by itself: the assistant is reached through a tool of the
developer's agent, so `collect` is given a function `search(prompt) -> (answer, citations)`. Everything else
is here: the pieces of the course, the students, the prompt, the rule from a reply to questions, and the files.
It prints counts only. Nobody reads a reply or a question before both programs have answered.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CURRICULUM = ROOT / 'docs' / 'CURRICULUM.md'
CURRICULUM_SHA = 'bc6f96ae9fb90a6e1bc0d0897adcd082a197971083eac4e94654568006f86bdc'
MOST = 24
ASKED_FOR = 25
TOO_FEW = 15
LINKS = ('http://', 'https://', 'www.')
ROUND17 = HERE.parent / 'round17' / 'field'
ROUND18 = HERE.parent / 'round18' / 'field'
# The students of Rounds 17 and 18.
STUDENTS = [
    'a first-year electronics student who has never programmed',
    'a first-year electronics student who has used an Arduino a little and has never seen Rust',
    'a second-year electronics student who knows C and has never seen Rust',
    'a second-year electronics student who knows Python and has never seen Rust',
    'a hobbyist who has used Arduino boards for years and is new to Rust',
    'a computer science student who knows Rust on a PC and is new to electronics and microcontrollers',
]
# Round 19: a second list, written into the guide before any question of this round existed.
OTHER_STUDENTS = [
    'a senior-high student in a robotics club who has used block coding only',
    'a third-year electronics student doing a thesis with sensors, who knows Arduino well',
    'a teacher of electronics preparing a class, new to Rust',
    'a web developer who knows JavaScript and is new to hardware',
    'a technician who repairs electronics and has never programmed',
    'a second-year computer engineering student who knows C++ and a little Rust',
]
LISTS = dict(first=STUDENTS, second=OTHER_STUDENTS)
PROMPT = (
    "You are writing a test for a teaching assistant inside a beginner IDE for programming microcontrollers "
    "(ESP32, Raspberry Pi RP2040, STM32) in Rust. These are some of the course's lessons: {titles}. "
    "Imagine one student: {student}. Write 25 questions this student would type to the assistant while taking "
    "these lessons: what a thing is, how to do something, why something happens or fails, which part or way to "
    "choose, how much or how many, and error messages they meet. Use the student's own words, short, as people "
    "type, with a few typos. Do not write answers. Do not group the questions by lesson. Output one question per "
    "line and nothing else."
)
LESSON = re.compile(r'^- \*\*(.+?)\*\* \((\d+) min, ([^)]+)\)')
# A list mark is a bullet or a number followed by a space: "3.3v or 5v" and "-5 V" begin with neither.
# A backtick marks code and is no quote mark.
QUOTES = '"\'\u201c\u201d\u2018\u2019'
START = re.compile(r'^\s*(?:[-*\u2022]+\s+|\d+[.)]\s+)?[' + re.escape(QUOTES) + r']*\s*')
END = re.compile(r'\s*[' + re.escape(QUOTES) + r']*\s*$')


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def lessons() -> list[tuple[str, str]]:
    data = CURRICULUM.read_bytes()
    assert sha(data) == CURRICULUM_SHA, 'the course list is another than the guide names'
    shelf, found = None, []
    for line in data.decode('utf-8').split('\n'):
        if line.startswith('## '):
            shelf = line[3:].strip()
        elif shelf and (match := LESSON.match(line)):
            found.append((shelf, match.group(1)))
    assert len(found) == 401, len(found)
    return found


def pieces() -> list[dict]:
    """Each shelf, in course order, in the fewest pieces of at most MOST lessons, sizes as equal as can be."""
    shelves: list[tuple[str, list[str]]] = []
    for shelf, title in lessons():
        if not shelves or shelves[-1][0] != shelf:
            shelves.append((shelf, []))
        shelves[-1][1].append(title)
    found = []
    for shelf, titles in shelves:
        count = -(-len(titles) // MOST)
        base, extra = divmod(len(titles), count)
        start = 0
        for part in range(count):
            size = base + (1 if part < extra else 0)
            found.append(dict(shelf=shelf, part=part + 1, of=count, titles=titles[start:start + size]))
            start += size
    assert len(found) == 22 and sum(len(piece['titles']) for piece in found) == 401
    return found


def prompt_for(piece: dict, student: int, students: str = 'first') -> str:
    return PROMPT.format(titles='; '.join(piece['titles']), student=LISTS[students][student])


def questions_of(answer: str) -> tuple[list[str], dict]:
    """Round 17's rule (its guide, section 6) with Round 18's rule on links, but for repeats, which are dropped
    across the whole collection."""
    kept, dropped = [], dict(empty=0, short=0, long=0, link=0)
    for line in answer.split('\n'):
        line = ' '.join(END.sub('', START.sub('', line)).split())
        if not line:
            dropped['empty'] += 1
        elif len(line) < 8:
            dropped['short'] += 1
        elif len(line) > 200:
            dropped['long'] += 1
        elif any(mark in line.lower() for mark in LINKS):
            dropped['link'] += 1
        else:
            kept.append(line)
    return kept, dropped


def key_of(question: str) -> str:
    return re.sub(r'[^a-z0-9]', '', question.lower())


def collect(search, shift: int = 0, name: str = 'pass1', pause: float = 1.0, earlier: tuple = (),
            students: str = 'first') -> dict:
    """Asks for every piece once (twice when a reply is too short) and writes the questions. Prints counts only.
    A question of Rounds 17 or 18, or of an `earlier` pass of this round, counts as asked already and is dropped
    as a repeat. `students` names the list the students are taken from."""
    calls = HERE / 'field' / 'calls'
    calls.mkdir(parents=True, exist_ok=True)
    out = HERE / 'field' / f'questions-{name}.json'
    assert not out.exists(), 'this pass is already collected'
    seen, rows, report = set(), [], []
    before_files = [ROUND17 / 'questions-pass1.json', ROUND17 / 'questions-pass2.json', ROUND18 / 'questions-pass1.json']
    before_files += [HERE / 'field' / f'questions-{before}.json' for before in earlier]
    for file in before_files:
        for row in json.loads(file.read_text(encoding='utf-8')):
            seen.add(key_of(row['question']))
    for index, piece in enumerate(pieces()):
        student = (index + shift) % len(LISTS[students])
        prompt = prompt_for(piece, student, students)
        tries = []
        for attempt in (1, 2):
            started = time.time()
            answer, citations = search(prompt)
            record = dict(piece=index, student=student, attempt=attempt, asked=time.strftime('%Y-%m-%d %H:%M:%S'),
                          seconds=round(time.time() - started, 1), prompt=prompt, answer=answer, citations=citations)
            data = (json.dumps(record, indent=1, ensure_ascii=False) + '\n').encode('utf-8')
            (calls / f'{name}-{index:02d}-{attempt}.json').write_bytes(data)
            kept, dropped = questions_of(answer)
            tries.append(dict(attempt=attempt, sha256=sha(data), lines=len(answer.split('\n')), kept=len(kept),
                              dropped=dropped, seconds=record['seconds']))
            if len(kept) >= TOO_FEW:
                break
            time.sleep(pause)
        repeats = 0
        for question in kept:
            key = key_of(question)
            if key in seen:
                repeats += 1
                continue
            seen.add(key)
            rows.append(dict(number=len(rows), piece=index, shelf=piece['shelf'], student=student, students=students,
                             question=question))
        mine = [row['question'] for row in rows if row['piece'] == index]
        report.append(dict(piece=index, shelf=piece['shelf'], student=student, tries=tries, repeats=repeats,
                           questions=len(mine), mean_length=round(sum(map(len, mine)) / max(1, len(mine)), 1),
                           end_with_a_question_mark=sum(q.endswith('?') for q in mine),
                           hold_a_bracket=sum('[' in q or ']' in q for q in mine),
                           hold_a_star_or_hash=sum('*' in q or '#' in q for q in mine)))
        print(f"piece {index:2d} student {student}: {tries[-1]['lines']:3d} lines, {len(mine):2d} questions kept, "
              f"{repeats} repeats, dropped {tries[-1]['dropped']}, {len(tries)} request(s), {tries[-1]['seconds']} s")
        time.sleep(pause)
    data = (json.dumps(rows, indent=1, ensure_ascii=False) + '\n').encode('utf-8')
    out.write_bytes(data)
    text = ''.join(row['question'] + '\n' for row in rows).encode('utf-8')
    (HERE / 'runs').mkdir(exist_ok=True)
    (HERE / 'runs' / f'questions-{name}.txt').write_bytes(text)
    summary = dict(name=name, shift=shift, students=students, questions=len(rows), questions_sha256=sha(data),
                   asked_sha256=sha(text), pieces=report)
    print(f"{len(rows)} questions in all; file {sha(data)[:16]}")
    return summary
