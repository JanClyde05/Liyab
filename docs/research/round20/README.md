# Round 20: the files behind studies 30 and 31

[Study 30](../30-what-goes-wrong-and-how-it-is-said.md) | [Study 31](../31-lia-weighs-the-signs.md) |
[Round 19](../round19/README.md) | [Round 21](../round21/README.md) | [Handbook](../README.md)

Round 20 began on 22 December 2026 with the owner's order to look for what is wrong with Lia, and to search the
published research for better ways. It has two parts.

- **Sketches that do not build** (study 30): 1,372 wrong sketches, a module that names the slip and writes the line, a
  frozen set by another author, a change of the libraries, and 534 broken examples that were judged once.
- **Questions she did not answer** (study 31): a large language model graded pairs of a question and a note, a small
  encoder and a net learned from its grades, and two sealed sets of questions were asked once each.

| File | What it is |
|---|---|
| `ledger.json` | Every step of Rounds 20 and 21 with its time: what was frozen, with its SHA-256, before a set was read; how a set was going to be judged; and what came out, also where it is not flattering. |
| `guide.md` | The guide of the second part, written before any new question: the data, the measures, the rules for choosing. |
| `mutants.py` | Breaks the examples of the app, each in one place, in the way a beginner does: 93 habits in two families. It writes a development half and a sealed half. |
| `teacher.py` | The words the teacher is asked with, what a note looks like to it, and how a reply is read. |
| `gather.py` | The prompts that asked for questions to learn from. |
| `sealed_20.py`, `sealed_21.py` | The prompts of the two sealed sets. Each was written before the program it judges was frozen. |
| `sealed-1.tsv` | The 2,208 questions of the first sealed set, what the released program and the new one did with each, 120 grades by hand, and the teacher's two passes. |
| `sealed-2.tsv` | The same for the 2,069 questions of the second set, and three programs. |
| `train_encoder.py` | Teaches the encoder on the teacher's grades. |
| `decide_study.py`, `train_table_net.py` | The signs of a question and a note, the line through them, and the small nets. |
| `step_questions.py`, `lesson_adapter.py` | Two things that were tried for finding the lesson step, and left out. |
| `picture.py` | Draws `docs/pictures/lia-round20.png`. |

In the two tables `does` says what a program did: it says a note, asks back, stops, or gives something that is no note
(an error's words, a word of the libraries, the coach). `note` holds the note's name, or the titles it offered with a
slash between them. A grade is 2 when the note gives the thing asked, 1 when it is on the subject without it, and 0
when it is about something else. The two passes of the teacher stand side by side: `21` is a 2 and a 1.

## Where the rest is

- **The wrong sketches with what is said to them** are a test, and live with the program:
  `crates/liyab-core/slips/tried.jsonl`. One row holds a sketch, the compiler's own answer, and Lia's: the words, the
  steps and the line. A change in any answer fails the build.
- **The rules** are in `crates/liyab-core/src/slips/`. Each file says at its head what it is about.
- **The graded questions** are in the program too, as `crates/liyab-core/training/taught.tsv`: a question, the notes
  that helped it and those that did not. `tools/make_sense.py` makes `answers/taught.bin` of it.
- **What the encoder and the judge learned** is stored as two differences from the published networks,
  `training/encoder.delta` and `training/judge.delta`.
- **The compiler's own words** for every sketch, and the sketches after one press, are not in the repository. They
  are made again by building the rows of the test, one to two seconds each.
- **The 400,000 grades** of the teacher stay in the developer's working folder (`scratch/round20/data`), about 60 MB.

## Breaking the examples again

```text
python -B docs/research/round20/mutants.py crates/liyab-core/examples-for-boards/kit OUT_FOLDER 12 20261224 one
```

The numbers are how many places one habit may break, and the seed. `two` in place of `one` takes the second family.
The same seed on the same examples gives the same broken sketches. Whoever judges the rules again needs a new seed, and
writes it into a ledger before looking: the rows of the seeds in `ledger.json` have been read.

## Asking a set again

`liyab-check study FILE` reads a file with one question in a line and prints a reply for each, as JSON. A program
that has been changed since a set was opened proves nothing on that set. It can show what the change did.

## What to be careful with

- One slip in a good sketch is not a student's sketch. Study 30 says so in section 8, with the source.
- The questions are a language model's, and so are most of the grades. Study 31 says in section 9 what that means.
- The developer who wrote the rules and the notes graded by hand. The compiler and the comparison with the example do
  not depend on that person, the judgment "the words fit" does.
