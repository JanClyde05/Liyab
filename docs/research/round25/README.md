# Round 25: a question goes on from the one before

Liyab IDE | Created by Jan Clyde T. Talosig | 28 December 2026

The studies are [37. A question goes on](../37-a-question-goes-on.md) and [38. The first hour, and a class with its parts on the table](../38-the-first-hour.md). Here are their files.

| File | What it is |
|---|---|
| `acts.tsv` | 1,721 phrases that want something of the last answer, with the wish each one is, and where it is from |
| `goes_on.py` | trains the small judge on them and writes `crates/liyab-core/answers/goes-on.bin`. Run it with `--write` and the path of a checker |
| `pairs-open.tsv` | 59 pairs of questions that were used while the program was written |
| `pairs-sealed.tsv`, `pairs-sealed-graded.tsv` | the first 80 pairs, and what she said to them before and with the round |
| `pairs-sealed-2.tsv`, `pairs-sealed-2-graded.tsv` | the second 80 |
| `go-on-sealed.tsv`, `go-on-sealed-graded.tsv` | 120 forms from real talks that name nothing, behind a question of the common 600 |
| `pairs-forum-sealed.tsv`, `pairs-forum-graded.tsv` | 100 titles of Arduino Stack Exchange that name one part, with "it" in the place of the name. The third column is the number of the question there |
| `pairs-students-sealed.tsv`, `pairs-students-graded.tsv` | 120 questions in the words of students, which language models wrote for study 32 and which were never taught to her, made the same way |
| `plain-questions.tsv` | the lists of study 38, 1,384 questions with what she said at the first reading and the number of that program. "asks back" stands before the rows she offered, "guesses" before a best guess. Lists 1 to 3 of the first hour and the forum titles have no grades beside them: they were counted as they were read, and the grades were not kept |
| `first-hour-4-graded.tsv` | the fourth list of the first hour, kept back until lists 1 to 3 were mended, with a grade for each answer at its first reading |
| `lab-class-1-graded.tsv` to `lab-class-5-graded.tsv` | five lists of a lab class, each written before it was asked and read once with the program frozen, with a grade for each answer. Lists 1 to 3 were graded again on 29 December from the saved answers |
| `lab-class-6-graded.tsv` | a sixth list, a week of projects, written and read after the round was committed, with the program of that commit (87p): 63 right at once, 29 offered, 8 wrong of 100 |
| `two-parts-graded.tsv` | 110 questions that name two parts, "rfid and servo code", before `tutor/pairs.rs` and with it: whole, partly, both cards, a choice or nothing, wrong |

A graded file has the first question, the second, what was wanted (or where it is from), the grade before the round with the title of the answer, and the same with it.

- **right:** what was wanted, at once
- **offered:** she asks which is meant, and it is among the rows
- **partly:** on the subject, and it does not say what was asked
- **wrong:** the rest

An AI assistant wrote the first sets, set the rules for the others, and graded all of them. No person did.

## Where the words come from

- OpenAssistant Conversations, release 2, Apache License 2.0
- WildChat-1M of the Allen Institute for AI, ODC-BY 1.0
- Titles of questions on Arduino Stack Exchange, CC BY-SA 4.0. `https://arduino.stackexchange.com/q/` with the number behind it leads to each

## To ask her two questions yourself

```text
liyab-check go-on FILE
```

`FILE` has a first question, a tab, and the second one, a pair on each line. For each pair it prints how the second question reads by itself and behind the first, the wish the judge hears, the usual question that comes nearest, and what she
says.
