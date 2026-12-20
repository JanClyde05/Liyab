# Round 17: the files behind study 27

[Study 27](../27-lia-course-questions.md) | [Guide](../round17-guide.md) | [Handbook](../README.md)

Round 17 (20 December 2026) changed nothing in Lia. It measured the committed program on 1,085 questions that
another assistant wrote from the titles of the lessons, sealed until both programs had answered. Of her 106
answers 95 help: 89.6%, one answer short of the owner's gate.

| File | What it is |
|---|---|
| `ledger.json` | Every step with its time, in the order it happened, with the SHA-256 of the guide, of every reply of the assistant, of the questions, of what both programs answered and of both graded sheets. |
| `collect.py` | The pieces of the course, the six students, the prompt, and the rule from a reply to questions. It cannot ask by itself: the assistant is reached through a tool of the developer's agent, which hands `collect` a function. It prints counts only. |
| `grade.py` | Writes the two blind sheets (her answers and as many that only Round 13 gives, at most 60) and works out the result from their grades. |
| `questions.tsv` | All 1,085 questions as they were asked, with the pass, the piece of the course, the shelf, the student, and what each program did (a kind of answer, or a stop). |
| `graded.tsv` | The 166 answers that were graded, with both grades. |
| `result.json` | The counts `grade.py` prints. |
| `picture.py` | Draws `docs/pictures/lia-round17.png` from `result.json` and `graded.tsv`. |

The guide's first line gives 18:25 as its hour. The computer's clock said 17:57 when it was hashed, which is the
ledger's time: the hour in the guide was the agent's estimate, and the guide is kept as it was hashed.

## What is not here

- **The replies of the assistant** (44 files, each with its prompt and the pages it cited) and **what both
  programs answered** stay in the developer's working folder (`scratch/round17`). The ledger holds their SHA-256.
- **Students' questions.** These were written by an assistant that was shown lesson titles. The study says what
  that does and does not show.

## Running it again

The scripts expect the layout of the working folder: this folder as `scratch/round17` in the repository, with the
guide in it, and Round 16's programs in `scratch/round16/bin`. Python 3.11 and nothing else; `picture.py` needs
matplotlib.

```text
collect.collect(search, shift=0, name='pass1')                        from the agent, which supplies search
liyab-check ask-each runs/questions-pass1.txt > runs/pass1-committed.jsonl    and the same with Round 13's program
python grade.py sheets pass1                                          counts only; under 60 answers: a second pass
collect.collect(search, shift=3, name='pass2', earlier=('pass1',))
python grade.py sheets pass1 pass2    then the two passes of grading, then: python grade.py result pass1 pass2
```

Set `LIYAB_HOME` to a folder inside `scratch` before running `liyab-check` by hand. `ask-each` writes nothing, but
`lessons`, `examples`, `program` and `setup` build into Liyab's home, which is the user's own unless that is set.
