# Round 16, addendum 1: the candidate fails on new questions, what the numbers ask of a judge, and a second candidate

Written 20 December 2026, about 14:15 (UTC+8), after the development half of Round 16 was read and graded and
before any sealed question is read. It changes what the [guide](round16-guide.md) says will be run on the sealed
questions; the guide itself is unchanged (SHA-256 `8ee2c75c...`).

## 1. What the development half showed

2,382 development questions sampled as the sealed ones are (154 of Round 14, 2,228 new). Round 13 answers 425 of
them: 370 notes, 40 lesson steps, 5 replies of the coach, 5 crate cards, 5 words about the open board.

- **The candidate of section 2** gives 59 answers; graded blind (mixed with 59 answers only Round 13 gives), **20 are
  helpful: 34%** (95% interval 22 to 47%). By signal: within 0.82 of a declared question 10 of 22, checker at 3.0 or
  more 8 of 31, coach 2 of 5, open board 0 of 1. Section 4 asks for 90%: **it is not frozen and no sealed question
  is read for it.**
- Every note Round 13's router gave was then graded (103 in the blind sheet, 267 note by note, no scores in
  sight): **51 of 370 help (14%)**, 280 are off the point, 39 misleading. Most misses are a note on the right
  subject that does not hold the particular thing asked.
- Round 15's 32 of 33 did not carry over: its questions were those of Rounds 10 to 13, whose wording the notes had
  been taught.

## 2. The model, with these numbers

A question gets a note from the router with probability `g = 370/2382 = 0.155`. Such a note helps with probability
`pi = 51/370 = 0.138`. A gate keeps a helpful note with probability `T` and an unhelpful one with `F`.

- Share of her answers that help: `p = pi*T / (pi*T + (1-pi)*F)`. For `p >= 0.9`: `T/F >= 9*(1-pi)/pi = 56`.
- Answers on `N` questions: `N*g*(pi*T + (1-pi)*F)`. For 60 answers at 90% on the 7,371 sealed questions in hand:
  `T >= 54 / (7371*g*pi) = 0.34`, with `F <= 6 / (7371*g*(1-pi)) = 0.006`.
- If the judge's numbers for helpful and unhelpful notes are two bell curves of one width, `T = 0.34` at
  `F = 0.006` asks for an AUC of about **0.93**. A judge of AUC 0.70 keeps 4% of the helpful notes at that `F`:
  six answers. With more sealed questions the count is easier and the bar on `F` harder: 30,000 questions
  still ask for an AUC of 0.87.

Measured on the 370 graded notes: nearness to declared questions AUC 0.70, the checker 0.70, a reader trained on
SQuAD 2.0 (deepset/minilm-uncased-squad2, looks for the answer inside the note) 0.62, the router's own score 0.63
and cover 0.63; all of them together, cross-validated, 0.70. Dense examples do not help either: the nearest
question of the teacher's sets or of other graded real questions adds no helpful answer at 0.82. **No judge here
comes near 0.93, so Gate 4 as written is out of reach of this round**, whatever the bar: within 0.90 of a declared
question she is right 5 times of 6, and that is 6 answers in 2,382 questions.

The same gate does two other things that can be measured:

- **Wrong answers per question.** Round 13 gives a note that does not help to 319 of 2,382 questions (13.4%). Within
  0.82: 12 (0.50%).
- **Where most notes are right, the gate is right.** With `pi = 0.8`, as for a student asking what a lesson
  taught, `T/F = 5.2` gives `p = 0.95`. On the teacher's questions of Round 15 (written for each note: 1,049 that it
  answers, 1,203 on its subject that it does not), within 0.82 keeps 72% of the right notes the router gives to
  questions in plain words (345 of 480), 24% to questions worded as people post them (19 of 80), and 6% of the
  wrong ones (14 of 234).

## 3. What is dropped

The checker of Round 15. On real questions its additions to the nearness are right 8 times of 31 (`T/F = 2.2`);
no rule with it beats the nearness alone. It is not shipped: no 45 MB, no half second. `sense::checker` stays in the
program, unused, with Round 15's study.

## 4. The second candidate (C16b)

As section 2 of the guide, with the rule for a note replaced:

- **A note the router found is given only when** the question, slips put right, comes within **0.82** of a question
  that note declares, **and is of the same kind as that declared question**: it tells of no fault that the declared
  question does not tell of (the faults of Round 12: a "not" in any spelling, "problem", "wrong", "stuck" and
  the like), it does not only announce a question ("question", "help", "assistance", "advice") unless the declared
  one does, and it does not point at something she cannot see ("this", "these", "those", "below", "above",
  "following") unless the declared one does. "Relay module not working" is near "relay module" and is not
  answered by what a relay is.
- No checker. Everything else as in section 2: the note that does not stand is offered first in the stop; a lesson
  step and a crate card are offered; a reply of the coach needs 0.45; an error code is explained when it is what
  is asked; the open board and sketch keep 0.60; a part or a word of the Liyab libraries as now.

The kind rule was found on the development half, so its numbers there flatter it: 16 notes kept, 10 helpful
(62%), 6 wrong (0.25% of the questions); on the teacher's questions it loses 4 of 345 right notes.

## 5. What is run on the sealed questions, and what decides

C16b is frozen when every earlier test passes with the gate on and a quick verification passes. Then the 7,371
sealed questions are answered once by C16b and by Round 13 (commit `2c814a6`). Every answer C16b gives is graded by
reading with the Round 11 rubric, in a seeded order, mixed with as many answers that only Round 13 gives, drawn
with a seed; then again in another order. Where the two passes differ the answer counts as not helpful.

- **Whether the gate stays on** (primary): the share of sealed questions that get an answer graded not helpful.
  The gate stays on if for C16b it is at most 1%, and at most a fifth of Round 13's (estimated from the graded
  sample of its answers). Otherwise the gate goes back off.
- **Gate 4 as written**: helpful answers over answers given, with an exact 95% interval, and the number of
  answers. Expected not to be met (development: about 60% of the notes, fewer with the coach). Reported whatever
  it shows. v0.1.0 stays held until the owner releases it.
- Reported beside them: each stratum, Round 14's 663 apart, the share of questions she stops on, and how often
  the note offered first in a stop is one that Round 13 gave.
