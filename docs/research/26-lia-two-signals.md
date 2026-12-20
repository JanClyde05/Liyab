# 26. Lia, Round 16: two signals, the gate turned on, and what nine in ten asks of a judge

[Handbook](README.md) | [Round 15](25-lia-note-checker.md) | [Guide, written first](round16-guide.md) | [Addendum 1](round16-addendum-1.md) | [Addendum 2](round16-addendum-2.md) | [Addendum 3](round16-addendum-3.md) | [The files of the round](round16/README.md) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 16. Left: of every 1,000 sealed questions, Round 13 gave 15 answers that help and 176 that do not; with the gate on she gives 6 that help and 5 that do not. Right: how many answers the sealed questions give when nine in ten must help, by how well a judge tells a note that answers from one that does not; 60 answers ask for an AUC of 0.93, and the judges of this round have 0.62 to 0.70](../pictures/lia-round16.png)

**In one line.** On 7,371 questions of other people, sealed before she was changed and graded blind twice, Lia now
gives an answer that does not help to 34 of them (0.46%); as she was in Round 13 it was about 1,300 (17.7%). The
gate of meaning is on and stays on. The owner's gate for the release is not met: of the 75 answers she still gives,
41 help (55%), and it asks for 90%. The round also shows why no rule of this size can meet it on public questions,
and where it can be met.

## What the round set out to do

Round 15 ended with a rule that looked right 32 times in 33: give the note the router found only when the question
comes within 0.82 of a question the note declares, or the note checker gives 3.0 or more
([25](25-lia-note-checker.md)). The [guide](round16-guide.md) fixed that rule, a larger set of questions and what
would decide, before anything was collected. The owner's words of 20 December: "continue improving Lia until we can
publish it. research those bad parts about her and find the solution. make mathematical models or what, just to
make this work."

## The questions

The two rules of Round 14 that still had titles left, taken deeper ([round16_field.py](round16_field.py)): for each
of 60 phrases, the 100 top-voted titles of Arduino and of Electrical Engineering that hold it (parts); for each of
60 tags, the titles in question form among the 200 top-voted (concepts). 238 requests gave 8,936 titles that no
earlier round had used. A hash of the site and the number, blind to the title, made 2,228 the development half and
kept 6,708 sealed. With Round 14's, the development questions are 2,382 and the sealed ones 7,371. No sealed title
was shown until the run.

## The first candidate fails, and the reason is not the bar

Round 13 answers 425 of the 2,382 development questions: 370 notes, 40 steps of lessons, 5 replies of the coach, 5
crate cards, 5 words about the open board. The candidate of the guide keeps 59. Graded blind, mixed with 59
answers that only Round 13 gives: **20 help, 34%** (95% interval 22 to 47%). The guide asked for 90%, so it was not
frozen.

Then every one of the 370 notes was graded ([dev-router-notes.tsv](round16/dev-router-notes.tsv)): **51 help,
280 are off the point, 39 mislead.** One note in seven. The misses are mostly not a wrong subject. They are a
note on the right subject that does not hold the one thing asked: "Why stop bit in UART?" gets what a UART is,
"Upper limit for resistance values in voltage divider?" gets what a divider is. Round 15's 32 of 33 came from
questions of Rounds 10 to 13, whose wording the notes had been taught over four rounds.

## The model

A question gets a note from the router with probability `g`. Such a note helps with probability `pi`. A gate keeps
a helpful note with probability `T` and an unhelpful one with `F`
([Altman and Bland 1994](https://doi.org/10.1136/bmj.309.6947.102); [Deeks and Altman
2004](https://doi.org/10.1136/bmj.329.7458.168)).

- The share of her answers that help: `p = pi*T / (pi*T + (1-pi)*F)`. For `p >= 0.9`, `T/F >= 9*(1-pi)/pi`.
- Answers on `N` questions: `N*g*(pi*T + (1-pi)*F)`.
- Wrong answers for each question asked: `g*(1-pi)*F`.

On the development half `g = 370/2382 = 0.155` and `pi = 51/370 = 0.138`. So nine in ten asks for `T/F >= 56`, and
60 answers on 7,371 sealed questions ask for `T >= 0.34` with `F <= 0.006`. If a judge's numbers for helpful and
unhelpful notes are two bell curves of one width, that is an AUC of about **0.93** ([Hanley and McNeil
1982](https://doi.org/10.1148/radiology.143.1.7063747)); 30,000 sealed questions would still ask for 0.87. This is
the right panel of the picture.

What the judges of this round reach on the 370 graded notes:

| Judge | AUC |
|---|---:|
| Nearness of the question to the questions the note declares (Round 14's encoder) | 0.70 |
| The note checker of Round 15, trained on everything it had (`v2-final`) | 0.70 |
| A reader trained on SQuAD 2.0 that looks for the answer inside the note ([deepset/minilm-uncased-squad2](https://huggingface.co/deepset/minilm-uncased-squad2); [Rajpurkar, Jia and Liang 2018](https://arxiv.org/abs/1806.03822)) | 0.62 |
| The router's own score, and how much of the question the note covers | 0.63, 0.63 |
| All of them together, cross-validated | 0.70 |

More examples do not help either. The teacher's 1,049 questions of Round 15, added as declared questions, add no
helpful answer at 0.82 and two wrong ones; other graded real questions as neighbours add none. Real questions are
too far apart for a nearest neighbour. **No judge of this size comes near 0.93, so the gate as written cannot be
met on public questions by a rule**: within 0.90 of a declared question she is right 5 times in 6, and that is 6
answers in 2,382 questions.

The same model says what a gate can do:

- **Wrong answers for each question.** `F` falls much faster than `p` rises. At 0.82 the notes that do not help
  fall from 319 to 12 in 2,382 questions.
- **Where most notes found are right, the same gate is right.** With `pi = 0.8`, as for a student who asks what a
  lesson taught, `T/F = 5.2` gives `p = 0.95`. The share of right answers depends more on what is asked than on
  the rule. This is the base rate of a test, and it is why a public sample cannot show nine in ten for a tutor
  of one course.

## The second candidate: how near, and what kind

Written in [addendum 1](round16-addendum-1.md) after the development half was graded and before any sealed
question was read; [addendum 2](round16-addendum-2.md) and [addendum 3](round16-addendum-3.md) hold what the tests
and the verification then asked.

- **A note the router found is said only when** the question, slips of the keys put right, comes within **0.82** of
  a question that note declares, **and is of the same kind** as that declared question: it tells of no fault that
  the declared question does not tell of (Round 12's list: a "not" in any spelling, "problem", "wrong", "stuck"),
  it does not only announce a question ("question", "help", "assistance") and it does not point at something she
  cannot see ("this", "these", "below"), unless the declared one does. "Relay module not working" comes near "relay
  module" and is not answered by what a relay is.
- **What does not pass is offered, not said.** She says that she has no note on that yet, and the note stands
  first among the buttons under her reply; pressed, it is given. No other note takes its place.
- **No checker.** On real questions what it adds to the nearness is right 8 times in 31 (`T/F = 2.2`). Nothing of
  Round 15 ships: no 45 MB, no half second.
- A step of a lesson and the card of a crate are offered. What an error code means is given when the code is what
  is asked ("what does E0382 mean", the compiler's own line), not when a question that asks something else names
  one. The coach as in Round 14: a whole program stands, a sum between units stands, a question back needs 0.45
  to the requests the coach declares; and a note the coach gives as its guide needs that 0.45 and not the 0.82
  (its own router is the second signal there).

| Rule, on the 370 graded notes | Kept | Help | Do not | Wrong for each question |
|---|---:|---:|---:|---:|
| Round 13, no gate | 370 | 51 | 319 | 13.4% |
| Within 0.70 | 91 | 24 | 67 | 2.8% |
| Within 0.82 | 22 | 10 | 12 | 0.50% |
| Within 0.82, or checker at 3.0 (the first candidate) | 53 | 18 | 35 | 1.47% |
| **Within 0.82 and of the same kind (the second candidate)** | 16 | 10 | 6 | 0.25% |
| Within 0.90 | 6 | 5 | 1 | 0.04% |

The kind rule was found on these questions, so its line flatters it. The bar of 0.82 is Round 15's, unchanged.

### What it costs where notes are right

The teacher's questions of Round 15 were written for each note and are not declared. The frozen program on them:

| | Round 13 | With the gate |
|---|---|---|
| 829 plain questions a note answers | that note said for 480 (58%), stops 97 | said for 344 (41%); stops 430, the note offered under 312 of them |
| 873 plain questions on a note's subject that it does not answer | that note or another said for 454 (52%) | for 49 (5.6%) |
| 220 questions a note answers, worded as people post them | said for 80 (36%) | said for 18 (8%); offered under 159 stops |
| 330 worded as posted that the note does not answer | a note said for 62 (19%) | for 1 |

She says a right note less often and a wrong one about a tenth as often. Counting a note offered as found, the
right note is in front of the student for 79% of the plain questions it answers, against 58% said before.

### What the tests asked

Every test passes with the gate on (254 in the core). To get there:

- **Questions that notes now declare** (`crates/liyab-core/answers/asked.tsv`, 101 lines, each with where it is
  from): 9 questions of the program's tests, 12 of the verification's guards (one of them declared by two notes)
  and one of its review of Round 8, which
  the rule had turned down; 4 requests the coach declares; and 74 real questions to which a note was graded helpful
  in Rounds 9 to 14 and in this round's development half, with their link, author and licence. A real question that
  tells of a fault is declared only where the note answers that very fault (7 of them).
- **Earlier field answers.** Of the 628 field questions of Rounds 9 to 13, 96 answers changed, 95 of them into
  stops; each is graded again in the regrade file of its round. Before: 178 answers, 97 helpful, 81 not. After:
  88 answers, 81 helpful, 7 not. These are regression cases, not evidence.
- **The verifier** refuses a program in which the gate is not at work (`liyab-check gate`): a build without the
  encoder answers as in Round 13 and must not pass for one that has the gate. Its mark of the source now takes in
  `answers/asked.tsv`, `answers/declared.bin` and the encoder. `liyab --version` says when the encoder is missing,
  and the packaging script refuses such a build.

## The sealed run

Frozen at quick verification `20261220-154212`. The 7,371 sealed questions were answered once by the frozen
program and by Round 13 (`2c814a6`). Every answer of the frozen program (75) and as many that only Round 13 gives
(75 of 1,338, drawn with a seed) were graded by reading with the Round 11 rubric, with no word of who gave which,
then again in another order ([sealed-grades.tsv](round16/sealed-grades.tsv)). The two passes agree on helpful or
not for 148 of 150; the two that differ count as not helpful.

| | Round 13 | Round 16, the gate on |
|---|---:|---:|
| Answers given, of 7,371 | 1,413 | **75** |
| Of them helpful | about 112 (8%): 41 of the 75 she still gives, and 4 of the sample of 75 others (5%, interval 1 to 13%) | **41 (54.7%, interval 43 to 66%)** |
| Answers that do not help | about 1,301 | **34** |
| For each question asked | 17.7% | **0.46%** (interval 0.32 to 0.64%) |
| Honest stops | 80.8% | 99.0% |

- **Whether the gate stays on** (what addendum 1 said decides): at most 1% of the questions with an answer that
  does not help, and at most a fifth of Round 13's. It is 0.46% and a thirty-eighth. **It stays on.**
- **The owner's gate** (at least 90% of her answers helpful, at least 60 answers): 75 answers, **55% helpful. Not
  met.**
- All 1,157 notes of Round 13 that she no longer says are offered first under her stop. About 71 of them would
  have helped: they are one press away now.
- By what she answered with: notes 37 of 59, the coach 3 of 9, words of the Liyab libraries 1 of 4, an error code
  0 of 1, the open board 0 of 2. By stratum: Round 14's 663 gave 9 answers, 5 helpful; the new parts 22 of 41, the
  new concepts 14 of 25.

The program that was verified last (`20261220-160528`, after a comment and the `--version` line) is not the same
file as the frozen one, so it answered the sealed questions again: all 7,371 replies are the same, byte for
byte.

## What it means

1. **What the owner complained of is mended in measure.** "Lia's response on my code queries are sometimes not
   related." To a question of somebody else she now says something unrelated once in about 220 questions, not
   once in six.
2. **The gate for the release is not met, and no bar will meet it on public questions.** For about 2% of them
   the note she finds helps, and telling those from the rest nine times in ten asks more of a judge than a
   network of this size gives. The count of 60 can be reached (75 here); the share cannot.
3. **Where it can be met** is where most notes found are right: questions from the course. A sealed set of those
   is the next step and needs the owner: classmates, or another assistant given only the course list
   (`scratch/round14/learner-questions-plan.md` has the prompt). The public questions stay as the check on what
   she says beyond the course, with wrong answers for each question as its measure.
4. **She says less.** For plain questions a note answers, she says the note for 41% and offers it for most of
   the rest. If that is too quiet in use, the bar is one number (`STANDS` in `tutor.rs`), and the table above
   says what each value costs.

## Next

From the 34 answers that did not help:

- A word of the Liyab libraries is answered wherever it stands: "Why bootloader sizes differs from 0.5 to 8 kilo
  bytes" gets the word `kilo`. Three of four such answers were wrong. Hold a word to a question that asks nothing
  else, as a part already is.
- What she says of the open board passes at 0.60 and was wrong both times ("Why don't LEDs have built-in
  resistors?"). It needs the stricter rule too.
- The coach gives a debouncing program to questions about debouncing as a subject ("How does an SR latch prevent
  switch bouncing?"): 3 of 9 helpful.
- Notes: 37 of 59. The rest ask a particular thing of the subject. That is what a judge would have to see, and
  what more notes on what people ask would answer.

## What is in the repository

`crates/liyab-core/src/tutor.rs` (the gate on, `STANDS`, `same_kind`, the stop that offers), `answers/asked.tsv`,
`answers/declared.bin` (4,491 declared questions), the regrade files of Rounds 9 to 13, `liyab-check gate` and
`ask-each --fits`, `tools/verify.py` and the round tools, this study with its [guide](round16-guide.md), three
addenda and [files](round16/README.md). The 8,936 questions and the replies to them stay in the developer's working
folder; the ledger holds their SHA-256.
