# Round 15, addendum 1: how a candidate is put together, and three runs instead of five

Written 20 December 2026, 03:50 (UTC+8), before any score of version 2 is read: its first fold is still
training and no file of its scores exists. The guide (`round15-guide.md`, hashed in `prereg.json`) stands; this
adds to it. Everything below was decided on development data only (version 1, folds 0 and 1: 271 questions).

## What the guide said and what was done differently, so far

| The guide | What was done | Why, and when |
|---|---|---|
| The checker reads up to 256 word pieces | 128 | Training time on this laptop. Set before fold 0 of version 1 was trained (19 December, about 21:10). The zero-shot scores of 21:09 had read 256 and are kept under that name. |
| Out-of-fold scores on the 782 development questions | 678 | The 104 questions of Round 9 have no key; `dev-questions.json` holds Rounds 10 to 14. |
| One teacher set | Two (version 2) | Folds 0 and 1 of version 1 showed the first set to be short and clean beside real questions. Decided on development data (20 December, 01:15). |
| Five folds | Three runs (section 4) | Time: other programs of the owner's fill the processor. Decided before any version 2 score. |

## 1. What counts as an answer

As in every round since Round 10: a **stop** is a reply in which she says that she has no note, asks a
question back, or says that the board does not match (the titles "I have no note on that yet", "One detail
first", "ADC conversion" and "Check the board"). Everything else is an answer, and Gate 4 is the share of
answers that help. Round 14's development table counted a question back as an answer, which is stricter than
the rule; `candidate.py` counts as the rule does and shows the questions back beside it.

## 2. The candidate

Round 13's router chooses as it does now. Then:

- **A note** is given only when the checker's number for the question and the note (its title, a full stop,
  what she says) is at least the bar. Otherwise she stops and offers the lesson. This holds whichever way the
  note was found: by the router, or by the coach.
- **A, notes only.** What is not a note stays as Round 14's gentle rule leaves it: a step of a lesson and the
  card of a crate are not given, a program of the coach is, a question back needs the question to be a request.
- **B, everything she states.** A step of a lesson, the card of a crate and a program of the coach are given
  under the same bar, each checked against its own title and words.
- In both: what is said about the open board and sketch keeps Round 14's rule; a note asked for by its exact
  title, a line of the sketch, a hint for the open step, a follow-up of a plan, and what an error code means
  are answered as now.
- No other note is put in the place of one the checker turns down: version 1 showed that the best-scoring
  note among the nearest answers worse than the router's own.

## 3. The bar

For each variant, over all development questions, each scored by a checker that did not see it:

- share(b) is helpful answers over answers given when the bar is b;
- the bar is the lowest b for which share(b') is at least 0.90 at every b' from b upward that gives at least
  10 answers. A single lucky stretch lower down does not count.
- The variant that gives more answers at its bar is kept; when they give the same, A.
- An answer never graded before counts as not helpful, except that such answers are read and graded with the
  Round 11 rubric before the bar is fixed, in an order that hides the scores.
- If no bar qualifies in either variant: no candidate, as the guide says.

## 4. Three runs instead of five

The folds stay as they are (a question's fold is the SHA-256 of its text, modulo five). Fold 0 is held out
alone, as in the run that is training now; folds 1 and 2 are held out together, and folds 3 and 4 together. A
checker of the two later runs learns from three fifths of the graded development pairs instead of four fifths,
and from all the teacher's pairs as before, so its scores are if anything a little worse than a five-fold
checker's would be: the evidence errs on the careful side. Then the final checker is trained on everything, as
the guide says. Each run keeps its checker, so that the replies that are not notes can be scored out of fold too.

## 5. How the training runs

Since 03:41 the training runs at above-normal priority with two threads, as the owner's other long jobs on this
laptop do; at normal priority it had about a tenth of the processor. This changes how long a run takes and not
what it computes.

## 6. What stays as it is

The length (128 pieces), the seed, the two epochs, the rate, the batch, the two teacher sets, the starting
model, and the sealed questions (663, unread).
