# Round 17 guide: her answers to questions from the course, written by another assistant

Written on 20 December 2026 at 18:25, before any question of this round exists. Nothing in it may be
changed after the first reply is asked for; what has to be added goes into an addendum with its own time.

## 1. What is asked

Round 16 measured Lia on 7,371 public questions. The owner's gate (of the answers she gives, at least nine in
ten helpful, and at least 60 answers) is not met there: 41 of 75. The model of study 26 says why, and says
where the gate could be met: on questions about the course, where most of the notes her router finds are the
right ones. With four notes in five right before the gate it predicts about 95%.

That was worked out from questions the developer wrote. This round tests it on questions the developer did
not write, did not choose and does not read before she has answered them.

## 2. What is measured

The program as it is committed (`ac1c2c3`): `liyab-check.exe` of verification `20261220-160528`, SHA-256
`018ff2e0911bd5804ba1e30e6669fa2fff551dfb765833dc768cecc97c7e1d49`. Nothing of Lia is changed in this round
before the run. Round 13's program (`33d1ca5db6062526d820471e35e40c76e5ba88e49d6cd75af83069df7c332a3a`)
answers the same questions, for what the gate of meaning costs and saves on them.

## 3. Who writes the questions

Another assistant: the web search assistant among the developer's tools, an answer engine that writes from
what it finds on the web. It is given the prompt of section 5 with lesson titles and nothing else. It has not
seen her notes, the questions her notes declare, or any earlier question of a round.

This is choice 2 of the plan of 19 December (`scratch/round14/learner-questions-plan.md`), with one
difference. The plan had the owner carry the prompt to an assistant and save its reply. He was asked three
times and said to go on without him, so the developer's agent sends the prompt and saves every reply unread.

An assistant is not a student. The result is reported as its own stratum, "course questions written by an
assistant", and never as questions of students.

## 4. Lessons and students

The 401 lessons of `docs/CURRICULUM.md` (SHA-256 `bc6f96ae9fb90a6e1bc0d0897adcd082a197971083eac4e94654568006f86bdc`),
by shelf, in the order of the course. Each shelf is cut into the fewest pieces of at most 24 lessons, of
sizes as equal as can be, the earlier pieces taking the lesson that is over: 22 pieces. Piece number i,
counted from 0, is given student i mod 6:

0. a first-year electronics student who has never programmed
1. a first-year electronics student who has used an Arduino a little and has never seen Rust
2. a second-year electronics student who knows C and has never seen Rust
3. a second-year electronics student who knows Python and has never seen Rust
4. a hobbyist who has used Arduino boards for years and is new to Rust
5. a computer science student who knows Rust on a PC and is new to electronics and microcontrollers

## 5. The prompt

The prompt of the plan, for one student and one piece at a time. `{titles}` is the titles of the piece joined
by "; " and `{student}` the student of the piece:

> You are writing a test for a teaching assistant inside a beginner IDE for programming microcontrollers
> (ESP32, Raspberry Pi RP2040, STM32) in Rust. These are some of the course's lessons: {titles}. Imagine
> one student: {student}. Write 25 questions this student would type to the assistant while taking these
> lessons: what a thing is, how to do something, why something happens or fails, which part or way to
> choose, how much or how many, and error messages they meet. Use the student's own words, short, as
> people type, with a few typos. Do not write answers. Do not group the questions by lesson. Output one
> question per line and nothing else.

22 requests, 25 questions each: 550 questions if every reply is whole.

## 6. From a reply to questions

No hand edits. Of a reply only the answer is taken, not its list of sources. One line is one question. A
bullet, a number, a quote mark and spaces at the start of a line are taken off, and spaces and quote marks at
its end. A line is dropped when it has fewer than 8 characters or more than 200, or holds "http". A question
that repeats an earlier one (compared by its letters and digits alone, in lower case) is dropped. A reply
that gives fewer than 15 questions is asked for once more, and the second reply stands whatever it holds.

The developer does not read a reply or a question. The collector prints counts only: questions kept and
dropped for each piece, and lengths. The SHA-256 of every reply and of the file of questions goes into the
ledger before the run.

## 7. The run, once

Both programs answer every question with `liyab-check ask-each`, as in every sealed run: the ESP32-C3
SuperMini with its first example as the sketch. The replies are hashed into the ledger.

## 8. Grading

As in Round 16 (`sealed_grade.py`). An answer is a reply that is not a stop and not a question back. Onto
one sheet go the answers of the committed program (all of them, or 120 drawn with seed 17200 when she gives
more) and as many answers that only Round 13 gives (drawn with seed 17201, at most 60). The sheet is graded
twice in two seeded orders (17202 and 17203), without a word of who gives which and without any number:
helpful, off (off the point) or mis (misleading), by the rubric of Round 11. An answer counts as helpful
only when both passes say so.

## 9. What decides

- **Gate 4 on this set is met** if the committed program gives at least 60 answers and at least 90% of the
  graded ones are helpful. The gate is a share of the answers given, so the measured share decides; its exact
  95% interval is reported beside it, so that nobody reads nine in ten of a hundred as a certainty.
- **If she gives fewer than 60 answers**, a second pass over the same pieces is collected with the students
  shifted by three (piece i gets student (i + 3) mod 6), answered and graded in the same way, and the two
  passes are reported together. This rule looks at the count of answers only, never at a grade.
- Reported beside it: her answers that do not help for each hundred questions; her stops, and how many of
  them offer a note; the share of the answers only Round 13 gives that would have helped, which is what the
  gate of meaning costs on these questions; all of it by shelf and by student.

## 10. What is not claimed

- These are not students' questions. An assistant that is shown lesson titles asks about what the titles
  name. Students also ask about what goes wrong on their desk. A result here stands for course questions
  written by an assistant, and wants confirming with questions that classmates write.
- One developer grades, blind as to which program answered, twice.
- The questions are read only after the run. From then on they are development questions.
- Whatever the result, whether v0.1.0 is released is for the owner to say.

## 11. After the run

If the gate is met on this set: it is written into `docs/RELEASE-0.1.0.md` as met on this stratum, with what
is not claimed. If it is not met: the answers that do not help are read and sorted by cause, and a next
round changes Lia and measures her again on a new set made by the same rule with the students shifted.
