# Round 18 guide: mend what two rounds name, then measure once more

Written on 20 December 2026 at 18:45 by the computer's clock, before any question of this round
exists and before any change to Lia. What has to be added later goes into an addendum with its own time.

## 1. What is asked

Round 17 measured the committed program on 1,085 questions that another assistant wrote from the lesson titles: 95
of her 106 answers help, 89.6%, one answer short of the owner's nine in ten. Its eleven misses, and the 34 of
Round 16, name causes that can be mended. This round mends them and measures once more, on new questions made by
the same rule.

## 2. What may be used to mend

Every question read so far: the field sets of Rounds 9 to 16 and the 1,085 questions of Round 17, which are
development questions since they were read. No question of this round is collected before the mended program is
frozen. Frozen means: every test of the core passes, a quick verification passes on the source, and the SHA-256
of the program that verification built is in the ledger.

## 3. The mends that are planned

They may be dropped or narrowed if a test or a contract of the verification says so. What was done is written
into the ledger at the freeze.

1. **Words about the open sketch and the build** are given when the question comes within `STANDS` of a way of
   asking that they declare and is of the same kind, as notes are, in place of their bar of 0.60. A question
   about an error keeps its explanation when a real build with its error is behind it.
2. **What a note declares and does not say** is taken out of what it declares, where reading the note shows it
   (the point of the SPI note on SPI and I2C is the first).
3. **A recipe is no answer to a why.**
4. **The notes she set aside in Round 17 are graded once,** each question beside its note, and a question to which
   the note is helpful is declared by that note in `answers/asked.tsv`, with where it is from. The same for the
   words about the open sketch that helped.

Not in this round: new notes, changed texts of notes (they are recorded in her voice), the words of the libraries
and the programs of the coach on public questions.

## 4. The new set

Round 17's collector and prompt, with two changes that are announced here:

- The students are shifted by one: piece i gets student (i + 1) mod 6. If she gives fewer than 60 answers, further
  passes are added in the order of the shifts 4, 2 and 5 until she gives at least 60. The rule looks at the count
  of answers only.
- A line is dropped when it holds a link ("http://", "https://" or "www."), not when it holds the letters "http":
  Round 17's rule lost questions about HTTP.

A question that repeats one of Round 17's, or an earlier one of this round, is dropped as a repeat. The agent sends
the requests and saves every reply unread; the collector prints counts only.

## 5. The run, once

Three programs answer every question with `liyab-check ask-each`, as in Round 17: the frozen program of this
round, the committed program of Round 16 (`018ff2e0...`) and Round 13's (`33d1ca5d...`).

## 6. Grading

On one sheet: the answers of the frozen program (all of them, or 120 drawn with seed 18200 when she gives more);
every answer that Round 16's program gives and the frozen one does not; and of the answers that only Round 13
gives as many as the frozen program's on the sheet, at most 40 (seed 18201). Graded twice in two seeded orders
(18202 and 18203), with no word of who gives which and no number: helpful, off or mis, by the rubric of Round 11.
An answer counts as helpful only when both passes say so. An answer is a reply that is not a stop and not a
question back, as in Rounds 16 and 17.

## 7. What decides

**Gate 4 on this set is met** if the frozen program gives at least 60 answers and at least 90% of the graded ones
are helpful. Its exact 95% interval is reported beside it. **The result stands whatever it is:** no further set is
made in this round, and Round 17's result is reported beside it in every place.

Reported with it: her answers that do not help for each hundred questions; how many questions she answers; what
Round 16's program does on the same questions; the share of what she sets aside that would have helped.

## 8. What is not claimed

- The mends were chosen on Round 17's questions. The new set comes from the same lessons and the same assistant,
  with other students. So this is a test on new questions of the same kind, not on another kind of question.
- These are not students' questions, and one developer grades: as in Round 17.
- Declaring the questions of Round 17 that a note answers teaches her the assistant's way of asking. How far that
  carries to what students type is not measured here.
- Whatever the result, whether v0.1.0 is released is for the owner to say.
