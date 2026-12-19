# Round 15 guide: a note checker taught by a teacher, written before its data

Written 19 December 2026, about 21:00 (UTC+8), after Round 14's development results (study 24) and before any
Round 15 data is written, any model is trained or any sealed question is read. The topic definitions of the
[Round 9 guide](../../docs/research/round9-guide.md), the keys of the Round 10 guide, the rubric of the Round 11
guide and the stricter key of the Round 12 guide apply. Gate 4 is unchanged: on learners' questions sealed
before Lia is changed for them and graded blind, at least 90% of the answers she gives are helpful (95% the
aim), with at least 60 answers given. Any change to this file after results are seen is reported with the old
and the new result side by side.

## Why

Round 14 showed that nearness of meaning finds a note on the subject of a question, not a note that answers
it, and that a strict bar on nearness stops the questions students type in the window. What is missing is a
judge of the one thing that matters: does this note answer this question? Large language models judge that
well, but cannot run inside Liyab. So the judgement is taught to a small model that can: distillation
(Hinton, Vinyals and Dean 2015; Hofstätter et al. 2020), as in the owner's request of 17 December to train Lia
"using knowledge distillation".

## The checker

- A cross-encoder: one network reads the question and the note together and gives one number, how likely the
  note answers the question (Nogueira and Cho 2019). It starts from `cross-encoder/ms-marco-MiniLM-L6-v2`
  (Apache-2.0, MiniLM, 22.7 million weights, trained to rank passages that answer a query), at a fixed revision
  checked by SHA-256, and is fine-tuned here. It reads the note's title and what she says (`say`), up to 256
  word pieces. It runs in Rust like the encoder of Round 14, offline.
- Where it is used: on the note the router chose, and on the notes the Round 14 encoder finds nearest. A note
  answers only when the checker's number for it is above a bar; otherwise she stops and offers the lesson, as
  in Round 14. Context answers (the open board and sketch), the coach's programs and questions back, error
  codes, library words and parts stay as in Round 14's gentle rule.

## The teacher's data

Written by the developer acting as teacher, from each note's own words only, never from a field question:

1. **Yes:** for each of the 291 notes, questions it answers, in a learner's words: short and long, casual and
   exact, with and without a board named, with slips a learner makes. Its `points` count among them.
2. **No, same subject:** for each note, questions on its subject that its words do not answer: another aspect,
   a number it does not give, a fault it does not explain, a part or platform it does not cover.
3. **No, other subject:** questions that belong to other notes, sampled.

Before any training, every teacher question is compared with all field titles of Rounds 9 to 14, as the
points were in Round 14, and any that copies a title is rewritten from the note.

The graded development answers (the 628 field questions of Rounds 9 to 13 and the 154 development questions of
Round 14, with their keys and grades) are also used, but only with five folds split by question: a fold's
questions are scored by a checker that did not see them. Those out-of-fold scores are the development evidence.

## Decision rules

- Development evidence: the out-of-fold scores on the 782 development questions, and the earlier tests.
- Every earlier routing case, contract, trap, guard and stop still holds, as in every round; the Rust tests,
  `tools/lia_*.py` contracts and the window runs are run before a candidate is frozen.
- Among the bars tried, keep the one that answers the most development questions while at least 90% of its
  development answers are helpful (out of fold) and every earlier test passes.
- If no bar reaches 90%, no candidate is frozen and the sealed questions stay sealed. The checker may still
  be kept for a later round, unshipped.
- The sealed set is the 663 questions of Round 14 (356 public titles, 307 concept questions), unread. They are
  keyed from their titles alone before any executable answers them, run once on the frozen candidate and on
  the Round 13 candidate, and graded blind with the Round 11 rubric in a seeded order. If fewer than 60
  answers are given, more questions are taken by the same rules of Round 14 (the next unused titles and pages)
  and pooled, before any change.
- Primary outcome (the gate): helpful answers over answers given on the sealed questions, with an exact
  Clopper-Pearson 95% interval, and the number of answers given. Met when the share is at least 0.90 with at
  least 60 answers.
- Reported whatever it shows. v0.1.0 stays held until the owner releases it.
- Size: the checker adds about 45 MB to the program (23 MB if its weights are kept as 8-bit numbers and that
  does not change its decisions on development questions); this is reported to the owner before it ships.
