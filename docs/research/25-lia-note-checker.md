# 25. Lia, Round 15: a note checker taught by a teacher, proved in Rust, and no candidate

[Handbook](README.md) | [Round 14](24-lia-declared-points.md) | [Guide, written first](round15-guide.md) | [Addendum 1](round15-addendum-1.md) | [The files of the round](round15/README.md) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 15. Left: of 154 development questions sampled as the sealed ones were, a note answers 31, the router gives that note for 6, and the checker keeps 1 at its bar. Right: the higher the checker's bar, the more of the kept answers help and the fewer of the students' own questions get through](../pictures/lia-round15.png)

**In one line.** A small cross-encoder was taught one judgement, "does this note answer this question?", from 2,296
questions the developer wrote out of the notes' own words and from the graded development answers, and it runs in
Rust inside Liyab with PyTorch's numbers. On the 678 development questions, each scored by a checker that never saw
it, its highest scores are right (16 notes of 16 above 3.0), but it separates only weakly (AUC 0.67), keeps almost
nothing of the questions sampled the way the sealed ones were (1 answer in 154 at its bar), and at that bar turns
down half of what students ask in the window: 32 of the 59 earlier tests fail. By the guide's rule no candidate was
frozen, the 663 sealed questions stay unread, and v0.1.0 stays held.

## Why this round

Round 14 showed that nearness of meaning finds a note on the subject of a question, not a note that answers it
([24](24-lia-declared-points.md)). What was missing was a judge of the one thing that matters. Large language models
judge that well and cannot run inside Liyab, so the judgement was to be taught to a small model that can:
distillation ([Hinton, Vinyals and Dean 2015](https://arxiv.org/abs/1503.02531); [Hofstätter et al.
2020](https://arxiv.org/abs/2010.02666)), as the owner asked on 17 December. The gate is unchanged: on learners'
questions sealed before she is changed for them, at least 90% of the answers she gives help, with at least 60
answers given ([RELEASE-0.1.0.md](../RELEASE-0.1.0.md)).

## What was built

1. **The teacher's questions** ([round15/teacher](round15/teacher), [round15/teacher2](round15/teacher2)). Written
   by the developer from each note's own words, before any training. First set: for each of the 291 notes, three
   questions it answers and three on its subject that it does not answer (another aspect, a number it does not
   give, a part it does not cover): 873 and 873. Second set, written after two runs showed the first to be short
   and clean beside real questions: 550 more, the way people post them, for the 110 notes that development
   questions land on most. Every teacher question was compared with all 782 field titles of Rounds 9 to 14; 24
   that copied a title the developer had seen were rewritten from the note
   ([teacher-corrections.md](round15/teacher-corrections.md)).
2. **The checker** ([train_checker.py](round15/train_checker.py)). `cross-encoder/ms-marco-MiniLM-L6-v2`
   (Apache-2.0, 22.7 million weights, trained to rank passages that answer a query: [Nogueira and Cho
   2019](https://arxiv.org/abs/1901.04085); [Wang et al. 2020](https://arxiv.org/abs/2002.10957)) at a fixed
   revision checked by SHA-256, fine-tuned for two epochs. It reads the question, then the note's title and what
   she says, up to 128 word pieces, and gives one number: above zero, the note answers. A run learns from 4,174
   teacher pairs (2,071 yes: the teacher's, the notes' points and the 146 questions in students' own words; 1,203
   no; 900 with another note drawn at random) and from the graded development pairs of the other folds (2,206 pairs
   on 678 questions in all: the router's note, the encoder's three nearest notes and the keys). Folds are split by
   question, so a question is scored only by a checker that never saw it. Three runs: fold 0 held out; folds 1 and
   2; folds 3 and 4.
3. **The checker in Rust** (`crates/liyab-core/src/sense.rs`, `liyab-check check-each`). The same network code as
   the encoder of Round 14 with a head for pairs, weights as float16. Held to PyTorch with the starting weights
   on 400 development pairs in one run ([rust_vs_torch.py](round15/rust_vs_torch.py)): the word pieces are the
   same in all 400, the scores differ by 0.0035 at most (0.0008 on average, on scores from -11.5 to 5.9),
   correlation 0.99999998. The forward pass was made faster for it: AVX2 and FMA found when the program runs,
   rows sixteen at a time, up to four threads, GELU from a table. A check took 0.35 s on average and 0.5 s for
   the longest texts on the owner's laptop while other programs filled it (0.7 s at the median before); no
   timing on a free processor was possible.
4. **The decision as a script** ([candidate.py](round15/candidate.py)). Every reply is counted as Gate 4 counts it
   (a question back is a stop, as since Round 10), for the two variants of [addendum 1](round15-addendum-1.md),
   written before any score of the final version existed: **A**, notes stand only above the checker's bar and the
   rest stays as Round 14's gentle rule leaves it; **B**, everything she states stands only above the bar. The bar
   is the lowest one for which at least 90% of the answers help at every higher bar that gives ten answers or more.

What the guide said and was done differently is in the table of addendum 1 (128 word pieces and not 256; 678
questions with keys and not 782; two teacher sets; three runs and not five). After the addendum: the final
checker on all folds was not trained, because no candidate was frozen.

## Results on development questions

An answer is right when its note is in the question's key or the same answer was graded helpful before; no reply
had to be graded anew. Every number is out of fold.

| Rule | Answers (of 678) | Right | The 154 sampled as the sealed were | Earlier tests (59) |
|---|---:|---:|---|---|
| Round 13 as it is | 175 | 93 (53%) | 28 answers, 6 right | pass |
| A: notes above 2.0, the rest as Round 14 leaves it | 34 | 26 (76%) | 4, 2 right | 9 fail |
| A, by the rule for the bar | no bar | | | |
| Notes alone above 3.0 | 16 | 16 (100%) | 1, right | |
| B: everything above 5.445, the bar its rule gives | 11 | 10 (91%, interval 59 to 100%) | 1, right | **32 fail** |
| A, or within 0.85 of a question the note declares | | | | 4 fail |
| A, or within 0.75 | | | | 2 fail |
| A, or within 0.60 | | | | pass |

- **It separates weakly.** AUC 0.674 over all pairs and 0.673 on the router's notes; the untrained model, reading
  256 pieces, had 0.60.
  Variant A has no bar at all: five replies that are not notes (programs of the coach, the meaning of an error
  code) stay whatever the bar, three of them wrong, so the share at the tenth answer is 70%.
- **What it is sure of is right, and is little.** Variant B's bar keeps 11 answers in 678 (1.6%). Run by the
  program itself with the gate on, each question with the checker that did not see it, the replies are the same
  as the script works out (11 answers, 10 right) and no note's number differs from PyTorch's by more than 0.05.
- **It keeps almost nothing of the questions that matter.** The questions of Rounds 10 to 13 were found by
  searching for the notes' subjects; those of Round 14 were taken by the sites' own tags, as the sealed ones were.
  On the first kind Round 13 gives 147 answers, 87 right; on the second, 28 answers, 6 right. The checker's bar
  comes from the first kind (9 right of 10 there). On the second it keeps one answer.
- **One bar cannot serve both sides** (the picture, right). At the bar where field answers help nine times in
  ten, the checker turns down students' own questions that it was trained on: at 2.0, 31 of the 146 questions in
  students' words and 52 notes asked for by their first way of asking; at 5.445, more than half. The rule that
  lets every earlier test pass ("or within 0.60 of a declared question") is close to Round 14's gentle rule: of
  the notes it keeps here, 70 of 101 are right.
- **More data of the same kind taught nothing.** With the second teacher set the checker went from 0.730 to 0.725
  on the same held-out questions (the router's notes of fold 0), and the two versions' scores agree to 0.98.
  Adding the 1,093 teacher questions to the notes' declared questions brought no development question rightly
  nearer either. What a developer writes from a note is not what a learner writes about a problem ([Thakur et
  al. 2021](https://arxiv.org/abs/2104.08663) measured the same loss when a ranking model leaves the kind of
  text it was trained on).

**Where the answers are lost** (the picture, left). Of the 154 questions sampled as the sealed ones were, a note
answers 31 by the keys. The answering note is among the three the encoder finds nearest for 23, is the nearest for
17, and is the note the router gives for 6. So a judge of the router's notes that never erred would keep 6 right
answers in 154, about 26 in the 663 sealed questions, and the gate asks for 60.

**Found afterwards, and so not evidence.** Read again once the results were in: on the 144 notes the router gave,
the encoder's nearness to a question the note declares tells right from wrong better (AUC 0.78) than the checker
(0.67), and the two err in different places. "Within 0.82 of a declared question, or the checker at 3.0 or more"
keeps 33 notes, 32 right; six of them are the checker's alone. Both numbers were picked on these same questions,
so the 97% flatters. Of the 154 questions sampled as the sealed were, that rule keeps 2, both right. It is the
first rule of Round 16, to be written down before new questions are collected.

## Decision, by the guide's rule

"Keep the bar that answers the most development questions while at least 90% of its development answers are
helpful and every earlier test passes. If no bar reaches 90%, no candidate is frozen." Variant A has no bar.
Variant B has one and fails 32 of the 59 earlier tests. The rules that keep the tests stay near two answers in
three. So Round 15 froze no candidate (ledger, 20 December 06:20). The 663 sealed questions were not read. The
checker's code, the faster forward pass and `liyab-check check-each` are in the repository; no checker file ships,
the gate stays off (`ANSWER_GATE` in `tutor.rs`) and she answers as in Round 13.

## What this says about the gate

On questions sampled as the sealed ones were, the best rule in hand keeps 2 answers in 154. At that rate the 663
sealed questions give 8 or 9 answers, and 60 answers would take about 4,600 such questions; the rules that
collected the sealed set can give perhaps 2,000 more. The judge is no longer the narrow point. The notes are: one
public question in five is answered by any of them, and the router finds that note one time in five. The gate
as it is written needs her to answer about one public question in eleven rightly. That is the work of several
rounds (more notes, a better choice of note), or a decision of the owner's about which questions the count of 60
is taken on ([RELEASE-0.1.0.md](../RELEASE-0.1.0.md), Gate 4).

## What was learned

- Report every result apart for the questions that were sampled as the test will be, and choose a rule on those.
  All 678 together looked like nine in ten and said almost nothing about the sealed questions.
- Count what a perfect filter could keep before building one. The funnel took ten minutes and shows where a round
  has to work.
- A judge tuned on the world's questions turned down the students'. Run the earlier tests on every bar before it
  is looked at twice, and measure a judge on in-scope questions kept out of its training.
- After each batch of written data, measure what it added. The second batch should have been real questions with
  a label, not more written ones.
- The script that decides takes its definitions from the contract's code. Round 14's table had counted a question
  back as an answer; counted as the gate counts, the signal of Round 14 is better than it looked.
- Look at the signals together before training a new one. Nearness and the checker were only set side by side at
  the end.
- A check of two programs feeds both the same input in the same run, and compares the word pieces themselves, not
  how many there are.
- On a shared computer, measure the share of the processor a job gets before calling it slow: at below-normal
  priority the training had 0.28 of a core.

The same list with the detail of each case is in [LEARNED.md](../LEARNED.md).

## Next: Round 16

1. **Write the rule down first**: the router's note stands when the question comes within 0.82 of a question the
   note declares, or the checker gives 3.0 or more; the five test questions it turns down are declared by their
   notes. Two signals of this kind, how near a question is to a known question and how well the answer fits, are
   what FAQ retrieval combines ([Sakata et al. 2019](https://arxiv.org/abs/1905.02851)).
2. **A development pool sampled exactly as the sealed set was**, by the same collectors and the next titles, split
   by a hash into a development half and a sealed half that extends the 663. The rule is measured there, on
   answers graded blind, before any sealed question is read.
3. **The students' side out of sample**: a share of each note's declared questions held out of the declared file
   and of the training, and the share of them that still get their note.
4. **Coverage**: let the encoder's nearest note stand in when the router stops, under the same rule; write notes
   for what the pool asks most; and label real questions for the checker instead of writing more: the teacher
   judges pairs of a real question and a note, which is how distillation is done for ranking ([Hofstätter et al.
   2020](https://arxiv.org/abs/2010.02666); [Wang et al. 2022](https://arxiv.org/abs/2112.07577)), and generated
   questions are kept only when they pass a filter ([Bonifacio et al. 2022](https://arxiv.org/abs/2202.05144)).
5. **The count**, which is the owner's to decide: 60 answers on public questions (about 4,600 questions at today's
   rate), or the same 90% measured on questions classmates write from the course list, with the public questions
   kept as a check of what she says when asked beyond it.
