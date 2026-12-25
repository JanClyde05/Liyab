# Round 20 guide: learning from labelled questions of real use (written 22 December 2026, before any new question)

## Why this round
Round 19 left Lia right when she speaks (311 of 320 graded answers helped, 97.2 %) and silent too often: she stopped
on 2,109 of 2,528 course questions (83 %), many of which one of her 329 notes answers. A student who gets
"I have no note on that yet" five times in six will not ask a seventh. This round is about answering more
without answering worse.

## What is new
1. A teacher that labels at scale. The web-search assistant, told not to search, reads one note and at most
   twelve questions a call and gives 2 (gives the thing asked), 1 (same subject, the thing is not in it) or 0
   (`lab/teacher.py`). On 166 hard pairs it agreed with the hand grades 82.5 % of the time (kappa 0.65) and was
   the stricter of the two.
2. Labelled questions as knowledge. A question that is near a question whose answer is known can be answered.
3. A decision learned from labels and set by a bound, in place of one bar fixed by hand.
4. Three kinds of reply: sure, she says the note; fairly sure, she asks which of up to three things is meant;
   nothing near, an honest stop.

## Data
- Development: the 4,146 course questions of Rounds 17, 18 and 19 (all read before, all spent).
  - `pool`: Rounds 17 and 18 and passes 1 to 3 of Round 19 (3,138 questions).
  - `held out`: passes 4 and 5 of Round 19 (1,008 questions, written for another list of students).
  - Whatever is fitted is fitted on the pool. The held-out part chooses between candidates and sets the bars.
  - When a held-out question is asked, no copy of a held-out question may be among the declared ones.
- Regression: the 7,371 public questions of Round 16 (read since) and every named test of earlier rounds.
- Final test, sealed: at least 2,000 new course questions, written after everything is frozen, for a third list
  of students that no earlier round used. Not read before the freeze is hashed in `prereg.json`.

## Measures
- Answer rate: questions that get a note at once, of all questions.
- Helpful share: of the answers given, those that help (rubric of Round 11: two blind passes, helpful only when both
  say so; a second, separate grader is the teacher).
- Unhelpful answers per hundred questions.
- One press away: of the questions not answered at once, those where one of the titles shown helps.
- Every share with its Clopper-Pearson interval at 95 %. Where the teacher grades everything and a hand grade is
  held for a random part, the estimate is prediction-powered: the mean of the teacher's grades plus the mean
  difference on the part graded by hand.

## Rules for choosing
1. The bar for saying a note is the lowest one whose helpful share on the held-out part has a lower bound (95 %, one
   side) of at least 0.88 by the teacher's grades, the teacher being the stricter grader. At least 0.90 is the
   aim for the point estimate.
2. A candidate replaces the present gate only if, on the held-out part, it answers at least twice as many questions with
   a helpful share that is not lower than 0.90, and on the public questions its helpful share is not lower
   than the present one.
3. Of candidates that are alike (within one standard error), the simplest and lightest wins. No second network
   unless it brings at least five points more answers at the same helpful share.
4. All earlier tests are run on every candidate before the freeze.
5. If nothing passes rule 2, the present gate stays and the result is recorded as it is.

## Goal for the sealed test
At least 40 of 100 course questions answered at once, at least 90 % of those answers helping (interval stated), and
at least half of the rest one press away.

## What is not claimed
The questions are written by a language model in the voice of students. They are not questions of students. The first
real ones will come from people using the app; the way they are to be collected (only by the student's own press)
is not part of this round.
