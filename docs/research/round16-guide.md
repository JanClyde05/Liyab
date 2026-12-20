# Round 16 guide: two signals, a count the rule can reach, and what each part of her must do

Written 20 December 2026, about 13:00 (UTC+8), after Round 15 (study 25, commit `2c814a6`) and before any Round 16
question is collected, any model is trained or any sealed question is read. The topic definitions of the
[Round 9 guide](../../docs/research/round9-guide.md), the rubric of the Round 11 guide and the stops of the Round 10
guide apply. The owner's words of 20 December: "continue improving Lia until we can publish it. research those bad
parts about her and find the solution. make mathematical models or what, just to make this work." He did not choose
between the two ways of counting that study 25 put to him, so Gate 4 stays as it is written: on learners'
questions sealed before she is changed for them and graded blind, at least 90% of the answers she gives are helpful
(95% the aim), with at least 60 answers given. Any change to this file after results are seen is reported with the
old and the new result side by side.

## 1. The model

For a question drawn the way the sealed ones are drawn:

- `c`: one of her notes answers it;
- `r`: given that, the note she would give is such a note;
- `w`: she would give a note (or another reply) that does not answer it;
- `t`: the rule lets a right reply stand; `f`: the rule lets a wrong reply stand.

Answers per question: `a = c*r*t + w*f`. Share of her answers that help: `p = c*r*t / a`. The gate asks for
`p >= 0.90` and, on `N` sealed questions, `N*a >= 60`.

Measured on the 154 development questions of Round 14, which were sampled as the sealed ones were (Round 15):
`c = 31/154 = 0.20`; with the router choosing, `c*r = 6/154 = 0.039` and `w = 22/154 = 0.14`; with the rule found at
the end of Round 15, `t = 2/6` and `f = 0/22`, so `a = 2/154 = 0.013`. Then `N >= 60 / 0.013`, about 4,600 questions.

Three things follow, and Round 16 does them in this order:

1. **The rule first** (section 2): it decides `t` and `f`. It is fixed here, from Round 15's data alone.
2. **More questions of the same kind** (section 3): `N` is the one quantity that can be raised today without changing
   what she says. The sealed set is extended by the rules that made it, unread, and a development half of the same
   collection shows `a` and `p` before any sealed question is read.
3. **More of `c` and `r`** (section 6): notes for what the development half asks most, and a judge taught on real
   questions, so that she answers more. These change her, so they come after the sealed run of the rule, or in the
   next round.

Why not let the encoder choose the note where the router stops: on Round 15's data the encoder's nearest note is
right for 104 of the 577 questions on which the router's note does not stand (18%), and no pair of bars on nearness
and the checker brings that above 60% with more than a handful of answers. The judge is not good enough for it yet.

## 2. The candidate

Round 13's router chooses as it does now. Then, with the gate on:

- **A note** is given as her answer only when the question, with slips of the keys put right, comes within **0.82**
  of a question that note declares (the encoder of Round 14), or the checker's number for the question and the note
  (its title, a full stop, what she says; 128 word pieces) is **3.0 or more**. The checker is trained by Round 15's
  recipe on everything Round 15 had (its "final" run, which Round 15 did not make), before any Round 16 question
  is read. Both numbers are those written in Round 15's ledger at 06:19.
- **Otherwise the note is not given.** She says that she has no sure answer and offers the note with the nearest ones
  (the reply titled "I have no note on that yet", a stop). No other note takes its place.
- **A step of a lesson and the card of a crate** are offered, not given, as in Round 14.
- **A reply of the coach** (a program, a question back for a detail, a word about the board) is given only when the
  question comes within 0.45 of one of the requests the coach declares, the bar Round 14 chose for its questions
  back.
- **What an error code means** is given when the question is the code, the compiler's own line, or the code with
  small words around it ("what does E0463 mean"); a question that asks something else and names a code goes by the
  rule for notes.
- **What is said about the open board and sketch** keeps Round 14's bar of 0.60 to the ways of asking it declares.
  A note asked for by its exact title, a line of the sketch, a hint for the open step, a follow-up of a plan are
  answered as now.

Every earlier test must pass with the gate on. Where a test asks a question in a student's words that the rule
turns down, the note that answers it declares that question (it is one of the ways the note is asked for), and
the ledger lists each such question. The students' side is also measured where no test can be taught to: every
declared question of every note is held out in turn, and the share that would still stand by the other declared
questions of its note, or by the checker, is reported (no bar: it says how often a student's own wording of a
known question gets its note).

## 3. The questions

- **Collection.** The parts and concepts rules of Round 14 (`round14_field.py`, `round14_concepts.py`), deeper: for
  each of the 60 phrases, the 100 top-voted titles of Arduino and of Electrical Engineering that hold the phrase;
  for each of the 60 tags, the titles in question form among the 200 top-voted. Titles used in Rounds 9 to 14,
  sealed ones among them, are left out by their numbers, unread. The third rule of Round 14 (every question tagged
  rust and an embedded tag) has no titles left.
- **Split**, by the SHA-256 of a salt, the site and the question's number, blind to content: one quarter is the
  **development half** and is read; three quarters are the **sealed half** and are not.
- **Development questions sampled as the sealed ones are:** Round 14's 154 and the new development half.
- **The sealed set:** Round 14's 663 and the new sealed half, as Round 14's and Round 15's guides allow ("more
  questions are taken by the same rules and pooled, before any change").

## 4. Before the sealed run

On the development questions sampled as the sealed ones are, the candidate's replies are worked out from Round 13's
replies, the encoder's nearness and the checker's number, as `candidate.py` did in Round 15. Each answer it gives
is then graded by reading, with the Round 11 rubric (helpful; off the point; misleading), in a seeded order and
mixed with as many answers of Round 13 that the candidate does not give, so that the grader does not know which
are which. An answer graded in an earlier round keeps its grade.

**The candidate is frozen only if** at least 90% of those answers are helpful, with at least 12 answers or with
every answer helpful; every earlier test passes with the gate on; and a quick verification passes. **The sealed
set is run only if** the development rate predicts at least 60 answers on the sealed questions in hand; if it
predicts fewer, more are collected by the same rules first (the next pages), unread, or the round ends without a
sealed run and the sealed questions stay unread.

## 5. The sealed run

Run once, on the frozen candidate. No keys are written: with thousands of questions only her answers are read.
Every answer she gives is graded by reading with the Round 11 rubric, in a seeded order, mixed with as many
answers that Round 13's build gives to other sealed questions and the candidate does not, so that the grader
cannot take every reply for the candidate's. A second pass in another order follows, and the agreement of the two
is reported; where they differ the answer counts as not helpful.

**Primary outcome (the gate):** helpful answers over answers given, with an exact Clopper-Pearson 95% interval,
and the number of answers given; met when the share is at least 0.90 with at least 60 answers. Reported beside it:
the share of questions she stops on, each stratum apart, and Round 14's 663 apart from the new sealed half.
Reported whatever it shows. v0.1.0 stays held until the owner releases it.

## 6. After the rule: more of what she knows

Not part of the candidate above. From the development half: which subjects and which aspects are asked most with
no note that answers (a sample is keyed for this), notes written for them from sources and not from the
questions' wording, and pairs of a real question and a note judged by the developer as teacher, to train a judge
on real questions. Each is measured on development questions before it is adopted, and needs a sealed run of its
own.

## 7. Size and speed

The checker adds about 45 MB to the program (the package grows from 223.5 MB to about 270 MB) and about half a
second to an answer that the nearness does not already settle. Reported to the owner before it ships.
