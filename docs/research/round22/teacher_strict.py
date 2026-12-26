"""Round 22: a stricter teacher. It has to say what is wanted and show the words of the note that give it.

The teacher of Round 20 (teacher.py) was too kind where a pupil that learned from it would look: of the notes it gave
its best grade twice, a reader found 80 of 100 right (656 answers of the third sealed set). This file holds the wordings
that were tried, and how a reply is read. The calls are made from the study session.
"""
from __future__ import annotations

import re

from teacher import note_as_seen

HEAD = """You are checking an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
You get one help note, word for word as a student sees it, and numbered questions that students typed. The assistant wants to answer each question with this note and nothing else. Your work is to catch the cases where that would not answer the student.
"""

WORDINGS = {
    "evidence": HEAD + """For every question work in this order:
1. Say what exactly the student wants to know or do.
2. Look for the sentence of the note, or the line of its program, that gives exactly that, and copy its main words. If there is none, write NONE.
3. Only then grade.
Grade 2: the copied words give what is wanted. They may say it in other words, and the main part is enough.
Grade 1: the note is on the same subject, but what is wanted is not in it. Give 1 as well when the question points at something the note cannot know (this line, that part, it, my wiring) and the note only guesses what is meant, and when the student asks for one thing and the note explains another of the same kind.
Grade 0: the note is about something else and shares only a word with the question, or it would mislead.
Reply with one line for each question, in the same order, and nothing else, in this form:
number | what is wanted, at most eight words | the words copied from the note, at most twelve, or NONE | grade
""",
}

AT_MOST = 12


def prompt(wording: str, note: dict, items: list[tuple[int, str]]) -> str:
    parts = [WORDINGS[wording], '=== NOTE ===', note_as_seen(note), '=== QUESTIONS ===']
    parts.extend(f'{number} | {question}' for number, question in items)
    parts.append('=== NOW THE LINES, ONE FOR EACH NUMBER ===')
    return '\n'.join(parts)


def read(body: str) -> dict[int, tuple[int, str, str]]:
    """{number: (grade, what is wanted, the words copied)}; a line that cannot be read is left out, never guessed."""
    found = {}
    for line in body.splitlines():
        cells = [cell.strip(' *`') for cell in line.strip().strip('|').split('|')]
        if len(cells) >= 3 and re.fullmatch(r'\d+', cells[0]):
            grade = next((cell for cell in reversed(cells[1:]) if re.fullmatch(r'(?:grade\s*)?[012]', cell.lower())), None)
            if grade:
                found[int(cells[0])] = (int(grade[-1]), cells[1], cells[2] if len(cells) > 3 else '')
    return found


WORDINGS["strict"] = HEAD + """Imagine the student reads the note and nothing else. Ask yourself: can the student go on now, or does the same question have to be asked again? Work in this order:
1. Say what exactly the student wants to know or do: the thing, and what about it (what it is, why, how, which, where, is it so).
2. Say what the note gives about that thing, or what is missing.
3. Then grade.
Grade 2: the student can go on. The note gives just what is wanted, about the thing that was asked, or tells how to find it out here.
Grade 1: the same subject, and the student has to ask again. For example: the question asks for a definition and the note only uses the word; it asks how and the note says why; it asks about one part and the note about another; it names a fault that has many causes and the note treats one of them; it points at something only the student can see (this line, that part, it) and the note guesses which.
Grade 0: another subject behind the same word, or advice that would lead the student astray.
Examples, with the title of the note:
how to turn on the board -> Switching the light of the board | wants to power the board; the note lights an LED | 0
why does my code not compile -> Why a pin's type says what it is | any cause is possible; the note names one | 0
how to read analog pin on uno -> Reading a knob | a pin of an Uno; the note reads one with the words of Liyab | 1
Why does the light stay on -> Lit when low | fault with many causes; the note names one | 1
is my wiring right for this -> Finding a part on the bus | cannot be seen; a scan only finds parts on a bus | 1
What is a library -> Crates and Cargo | a definition; the note is on Cargo and says it in passing | 1
how to make a task sleep -> Poll and the waker | wants the line that waits; the note explains the inside | 1
can i use f64 -> Numbers with a fraction | wants yes or no for f64; the note speaks of f32 | 1
how do i know which port is mine -> Choosing the port | wants to find the port; pull the cable and see which line goes | 2
my reading keeps jumping -> Readings that jump about | wants calm readings; the mean of several | 2
Reply with one line for each question, in the same order, and nothing else, in this form:
number | what is wanted, at most ten words | what the note gives of it or lacks, at most ten words | grade
"""

NEEDS = """You sort questions that students typed into the help box of an app in which they program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything. The helper cannot see the student's table, wires, screen or earlier talk: it has only the words of the question.
For every question choose one letter:
A: these words are enough. Somebody who knows the subject can give one answer that settles it, whatever the student's sketch or wiring looks like.
B: a fault or a wish in general words. Several quite different answers are possible, and a good helper would first ask which it is, or give a list of things to check.
C: it points at something that only the student can see (this line, that part, it, my wiring, this error), so that an answer would be a guess.
D: it is not about microcontrollers, electronics, programming or this app.
Reply with one line for each question, in the same order, and nothing else, in this form:
number | first three words of the question | letter
"""

CHOICE = """You are checking an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
A student typed one question. The assistant holds the notes below and may answer with one of them, word for word, or say that it is not sure. Find the note that gives exactly what the student wants to know or do. Be hard to please: a note that only shares the subject or a word with the question does not count, nor one that guesses at something only the student can see.
Reply with one line and nothing else, in this form:
what is wanted, at most ten words | the letter of the note that gives it best | FULL if it gives just what is wanted, PART if it gives a part of it or one cause of many, NONE if it does not give it
"""


def needs_prompt(items):
    parts = [NEEDS, '=== QUESTIONS ===']
    parts.extend(f'{number} | {question}' for number, question in items)
    parts.append('=== NOW THE LINES, ONE FOR EACH NUMBER ===')
    return '\n'.join(parts)


def read_needs(body):
    found = {}
    for line in body.splitlines():
        cells = [cell.strip(' *`.') for cell in line.strip().strip('|').split('|')]
        if len(cells) >= 2 and re.fullmatch(r'\d+', cells[0]):
            letter = next((cell.upper()[:1] for cell in reversed(cells[1:]) if re.fullmatch(r'[A-Da-d]', cell)), None)
            if letter:
                found[int(cells[0])] = letter
    return found


def choice_prompt(question, notes):
    parts = [CHOICE]
    for letter, note in zip('ABCDEFGH', notes):
        parts.append(f'=== NOTE {letter} ===')
        parts.append(note_as_seen(note, 260))
    parts.extend(['=== QUESTION ===', question, '=== NOW THE ONE LINE ==='])
    return '\n'.join(parts)


def read_choice(body, how_many):
    for line in body.splitlines():
        cells = [cell.strip(' *`.') for cell in line.strip().strip('|').split('|')]
        if len(cells) >= 3:
            letter = next((cell.upper().replace('NOTE ', '') for cell in cells[1:] if re.fullmatch(r'(?:note )?[a-h]|none|-', cell.lower())), None)
            degree = next((cell.upper() for cell in reversed(cells) if cell.upper() in ('FULL', 'PART', 'NONE')), None)
            if degree:
                place = 'ABCDEFGH'.find(letter) if letter and len(letter) == 1 else -1
                return cells[0], place if place < how_many else -1, degree
    return None


SINGLE = """You are checking an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
A student typed one question. The assistant wants to reply with the note below, word for word, and with nothing else. It cannot see the student's sketch, wires or screen. Decide whether that reply settles the question.
First think of what a good teacher would answer to these words, in one sentence of your own, before you look at the note. Then compare the note with it.
Reply with five lines and nothing else:
WANTED: what exactly the student wants to know or do
TEACHER: what a good teacher would answer, in one sentence, or ASKS BACK if a good teacher would first have to ask what is meant
NOTE: what the note says about exactly that, in one sentence, or NOTHING
ASSUMES: what the note takes for granted that the question does not say (another part, board, cause or program), or NOTHING
VERDICT: SETTLED if the note gives the teacher's answer or its main part, PARTLY if it is on the subject and leaves out what was asked or guesses at one of several causes, NOT if it is about something else or misleads
"""


def single_prompt(question, note):
    return '\n'.join([SINGLE, '=== QUESTION ===', question, '=== NOTE ===', note_as_seen(note), '=== NOW THE FIVE LINES ==='])


def read_single(body):
    found = {}
    for line in body.splitlines():
        match = re.match(r'[\s*`_-]*(WANTED|TEACHER|NOTE|ASSUMES|VERDICT)[\s*`_]*:[\s*`_]*(.*)', line)
        if match:
            found.setdefault(match.group(1).lower().replace('note', 'gives'), match.group(2).strip(' *`_'))
    verdict = re.match(r'(SETTLED|PARTLY|NOT)\b', found.get('verdict', ''))
    if not verdict:
        return None
    found['grade'] = {'SETTLED': 2, 'PARTLY': 1, 'NOT': 0}[verdict.group(1)]
    return found


EACH = """You are checking an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
A student typed one question. The assistant cannot see the student's sketch, wires or screen. It holds the notes below and may reply with one of them, word for word, and nothing else, or say that it is not sure.
First think of what a good teacher would answer to these words, before you look at the notes. Then judge every note by that answer, one at a time, and compare them. Be hard to please: a note that only shares the subject or a word with the question does not settle it, nor one that treats one of several causes, or takes a part, a board or a program for granted that the question does not name.
Reply with these lines and nothing else:
TEACHER: what a good teacher would answer, in one sentence, or ASKS BACK if a good teacher would first have to ask what is meant
{lines}
BEST: the letter of the note that settles it best, or NONE
"""


def each_prompt(question, notes):
    letters = 'ABCDEFGH'[:len(notes)]
    lines = '\n'.join(f'{letter}: what note {letter} gives of that answer, at most ten words | SETTLES, PARTLY or NO' for letter in letters)
    parts = [EACH.replace('{lines}', lines)]
    for letter, note in zip(letters, notes):
        parts.append(f'=== NOTE {letter} ===')
        parts.append(note_as_seen(note, 260))
    parts.extend(['=== QUESTION ===', question, '=== NOW THE LINES ==='])
    return '\n'.join(parts)


def read_each(body, how_many):
    """{'teacher': words, 'grades': [2, 1, 0 or None for each note], 'best': place or -1}"""
    teacher, grades, best = '', [None] * how_many, None
    for line in body.splitlines():
        line = line.strip(' *`')
        match = re.match(r'(TEACHER|BEST|(?:NOTE\s+)?[A-H])\s*\**\s*:\s*(.*)', line)
        if not match:
            continue
        head, rest = match.group(1).replace('NOTE ', '').strip(), match.group(2).strip(' *`')
        if head == 'TEACHER':
            teacher = rest
        elif head == 'BEST':
            letter = re.match(r'(?:NOTE\s+)?([A-H])\b', rest)
            best = 'ABCDEFGH'.find(letter.group(1)) if letter else -1
        else:
            place = 'ABCDEFGH'.find(head)
            word = re.search(r'\b(SETTLES|PARTLY|NO)\b[\s*`.]*$', rest)
            if word and place < how_many:
                grades[place] = {'SETTLES': 2, 'PARTLY': 1, 'NO': 0}[word.group(1)]
    if best is None or all(grade is None for grade in grades):
        return None
    return {'teacher': teacher, 'grades': grades, 'best': best if best < how_many else -1}


APP = """The app is Liyab: the student writes one Rust file, called a sketch, with the app's own short libraries (Board::start, board.led.on(), wait_ms, println!). The board is chosen at the top of the window and every note holds for it, so nobody needs to ask which board it is. The buttons are Verify (builds the sketch), Upload (puts it on the board) and Debug (plays the sketch in the window, without a board). Below the editor are the build output, the serial monitor and the plotter."""

EACH_2 = """You are checking the offline helper of a school app in which students, most of them beginners, program microcontrollers in Rust. Do not search the web and do not cite anything: judge only from the text below.
{app}
A student typed one question into the helper. The helper cannot see the sketch, the wires or the screen. It holds the notes below and may reply with one of them, word for word, and nothing else.
First say what a good teacher who knows the app would answer to these words. Where a question can be meant in one likely way, take that way. Then judge every note by that answer, and compare the notes with each other.
SETTLES: the student can go on after this note. It gives what was asked, or tells how to find it out or what to check here.
PARTLY: it is on the subject and the student would have to ask again. It leaves out just what was asked, treats one of several causes, or takes for granted a part, a fault or a program that the question does not name.
NO: it is about something else that shares a word with the question, or it would mislead.
Reply with these lines and nothing else:
TEACHER: the answer of a good teacher, in one sentence
{lines}
BEST: the letter of the note that settles it best, or NONE if no note settles it
"""


def each_prompt_2(question, notes):
    letters = 'ABCDEFGH'[:len(notes)]
    lines = '\n'.join(f'{letter}: what note {letter} gives of that answer or lacks, at most ten words | SETTLES, PARTLY or NO' for letter in letters)
    parts = [EACH_2.replace('{app}', APP).replace('{lines}', lines)]
    for letter, note in zip(letters, notes):
        parts.append(f'=== NOTE {letter} ===')
        parts.append(note_as_seen(note, 260))
    parts.extend(['=== QUESTION ===', question, '=== NOW THE LINES ==='])
    return '\n'.join(parts)
