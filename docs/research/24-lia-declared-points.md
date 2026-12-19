# 24. Lia, Round 14: notes that declare what they answer, a sentence encoder in Rust, and no candidate

[Handbook](README.md) | [Round 13](23-lia-named-things.md) | [Guide, written first](round14-guide.md) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 14 on development questions: every rule that keeps the earlier tests stays near two answers in three; the rules near nine in ten break the tests](../pictures/lia-round14.png)

**In one line.** Every note now lists the questions it answers ("points", 867, written from its own words), and a
small sentence encoder that runs in Rust inside Liyab measures how near a question comes to them. On the 678
development questions no rule reached the gate: answering only when a question comes within 0.85 of a declared
question gives 81 to 83% helpful answers but answers 25 questions in 678 and breaks 14 earlier tests; keeping the
router's note only when the question comes near enough keeps every earlier test and gives 58 to 66%. By the
guide's own fallback rule no candidate was frozen, and the 663 sealed questions stay sealed for the next one.
v0.1.0 stays held.

## Why this round

The owner set Gate 4 on 19 December: at least 90% of the answers Lia gives are helpful (95% the aim), with at
least 60 answers, on new learners' questions sealed before she is changed for them
([RELEASE-0.1.0.md](../RELEASE-0.1.0.md)). In Round 13's sealed half 8 of her 22 answers were helpful (36%).
Rounds 11 to 13 had made her safer by stopping more, not by answering better: her wrong answers are on the right
subject and miss the point ([23](23-lia-named-things.md)). The groundwork of Round 14 found that the cheap signals
(her own scores, word coverage, two sentence encoders, two cross-encoders, two small language models as judges)
separate a helpful answer from an off-target one hardly better than chance (AUC 0.50 to 0.62).

## What was built

1. **Points.** Each note declares two to five questions it answers (`points` in `crates/liyab-core/answers/*.toml`),
   written from its own `say`, `more` and figures. A check against all 782 field titles of Rounds 9 to 14
   (`scratch/round14/contamination_check.py`) found 10 points that copied the wording of a title the developer had
   seen; they were rewritten from the notes' words before any candidate was built, and the PWM point on frequency,
   the guide's own example of what is not a point, was removed (`scratch/round14/points-corrections.md`).
2. **The encoder** (`crates/liyab-core/src/sense.rs`): all-MiniLM-L6-v2 of sentence-transformers ([Reimers and
   Gurevych 2019](https://arxiv.org/abs/1908.10084); [Wang et al. 2020](https://arxiv.org/abs/2002.10957)),
   Apache-2.0, at a fixed revision, stored as float16 in `assets/lia-sense.bin` (45 MB, made by
   `tools/make_sense.py`, not in Git, like the voice bank). Word pieces as BERT's uncased tokenizer cuts them,
   six layers of attention, mean pooling, unit length; about 50 to 100 ms a question on the owner's laptop. Held
   to the Python/ONNX reference: on 4,045 sentences the cosine of the two vectors is at least 0.999999, and the
   similarity of 2,000 random pairs moved by at most 0.0003. Without the file Liyab builds and Lia answers as in
   Round 13.
3. **Declared questions** (`crates/liyab-core/answers/declared.bin`, 4,390, made by `liyab-check declared`): each
   note's points, ways of asking, title and the 146 questions in students' own words that the tests ask; the
   ways of asking about the open board and sketch; and the 375 requests of the coach's own training corpus. A test
   holds the file to the notes as they are, and a stale file turns the encoder off rather than mixing old numbers
   with new notes.
4. **Rules tried, chosen on development data only** (`scratch/round14/dev_eval.py`): a strict rule, in which a note
   answers only when the question comes within a bar of one of its declared questions, else the nearest note
   above the bar answers; and a gentle rule, in which the router's note stands unless the question comes less
   near than a lower bar, a lesson step or a crate's card is not read out as an answer (the stop offers its
   lesson), and the coach's questions back answer only questions near one of its requests. Slips of the keys are
   put right before the encoder reads the question, as the router puts them right.

## Results on development questions

An answer counts as helpful when its note is in the question's key, or when the same answer was graded helpful
before; graded unhelpful before counts against; the few left were read.

| Rule | Earlier tests | Answers (of 678) | Helpful | New development half (154) |
|---|---|---:|---:|---|
| Round 13 as it is | pass | 193 | 93 (48%) | 31 answered, 6 helpful |
| Gentle, bar 0.50 | pass | 139 | 81 (58%) | 18, 5 |
| Gentle, bar 0.60 | pass | 120 | 76 (63%) | 17, 5 |
| Gentle, bar 0.70 | pass | 87 | 57 (66%) | 9, 3 |
| Gentle, bar 0.75 | pass | 67 | 43 (64%) | 5, 2 |
| Strict, bar 0.85 | 14 fail | 26 | 21 (81%) | 2, 2 |
| Strict, 0.85, the coach's programs held too | fail | 24 | 20 (83%) | 2, 2 |
| Strict, bar 0.90 | fail | 14 | 11 (79%) | 2, 2 |
| Strict, 0.85, no ways of asking declared | fail | 10 | 7 (70%) | 2, 2 |

- **The strict rule stops questions a student types.** "how do I wait 2 seconds" comes 0.81 near its recipe,
  "what is the syntax for the led color" 0.77, "Explain my sketch" 0.77; a slip such as "what is borowing" reads
  as other word pieces; the coach's questions back for a missing detail come 0.37 to 0.66 near its requests.
- **The gentle rule stops only part of the off-point answers.** On the clean new development half, 5 of its 17
  answers help.
- **What is wrong is on the subject and off the point.** "How do I create a timer interrupt with Arduino?" gets what
  a timer is; "How is this Pushbutton Debounce code?" gets a debounce program; "How to avoid E0463 ... for `test`"
  gets what E0463 means. Of the 32 keyed new development questions, the key note was the nearest in 18, at 0.45 to
  0.78: the same range as notes that answer nothing.
- **Why.** In about four public titles in five no note answers the question at all, and nearness of meaning
  cannot tell a note *on* the subject from a note that *answers* the question.

## Decision, by the guide's rule

No rule reached 90%. The fallback, written before the sample (the most precise variant that still answers at
least 15% of the new development half), is met only by Round 13 itself: every rule with the encoder answers
fewer than 15% of it. So Round 14 froze no candidate (guide, Addendum 2, 20:00). The 663 sealed questions (356
public titles and 307 concept questions, collected by fixed rules in [round14_field.py](round14_field.py) and
[round14_concepts.py](round14_concepts.py)) were not read and stay sealed for the next candidate. The encoder, the declared questions
and the gate are in the repository with the gate switched off (`ANSWER_GATE` in `tutor.rs`), so she answers as in
Round 13 (quick verification `20261220-003129`); the development switches are gone. Round 15 builds on them.

## What was learned

- A developer who has read field questions writes points in their words without meaning to: 10 of 867. Check
  points against every field title before measuring anything on them.
- A rule tuned on field titles alone can wreck what students in the window ask. Measure both every time: the
  earlier tests are the student's side, the field titles the world's.
- Nearness of meaning is a weak judge of whether a text answers a question; it ranks the right note first in
  about half the answerable questions, and as near as notes that answer nothing.
- The pre-registered fallback did its job: it chose "no change" over a candidate that only looked better on
  development data.

## Next: Round 15

1. **A note checker that learned the question it is for**: does this note answer this question? A small
   cross-encoder (MiniLM, 22 M weights) fine-tuned from a relevance model ([Nogueira and Cho
   2019](https://arxiv.org/abs/1901.04085)) on pairs written from each note by a teacher (questions it answers, and
   questions on the same subject that it does not) and on the graded development answers, then run in Rust like
   the encoder: distillation of a large model's judgement into one that runs offline ([Hinton, Vinyals and Dean
   2015](https://arxiv.org/abs/1503.02531); [Hofstätter et al. 2020](https://arxiv.org/abs/2010.02666)).
2. **More notes**, with sources, for the questions learners ask most on each subject of the course.
3. Then freeze, key and run the 663 sealed questions, and more by the same rule until 60 answers.
