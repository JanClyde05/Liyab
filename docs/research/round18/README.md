# Round 18: the files behind study 28

[Study 28](../28-lia-mends-and-a-second-set.md) | [Guide](../round18-guide.md) | [Round 17](../round17/README.md) |
[Handbook](../README.md)

Round 18 (20 December 2026) mended what the misses of Rounds 16 and 17 named, froze the program after a passing
verification, and measured it on 533 new questions that another assistant wrote from the lesson titles. Of her 64
answers 56 help: 87.5%. Round 16's program gives 52 answers to the same questions, 45 helpful. The gate of nine in
ten is not met, and the guide said the result stands.

| File | What it is |
|---|---|
| `ledger.json` | Every step with its time: the guide, the development on questions already read, the freeze with the SHA-256 of the program, the new set, the run, both graded sheets, the result. |
| `set-aside-notes-graded.tsv` | Development: the 419 notes she set aside in Round 17, each beside the question it was found for, with its grade (375 graded once and not blind, 44 blind twice in Round 17) and whether the question is now declared in `answers/asked.tsv`. |
| `collect.py` | Round 17's collector with the two changes the guide announces: a line with a link is dropped (not one with the letters http), and a question of Round 17 is a repeat. |
| `grade.py` | The two blind sheets and the result, for three programs: the frozen one, Round 16's and Round 13's. |
| `questions.tsv` | The 533 new questions with the piece of the course, the shelf, the student, and what each of the three programs did. |
| `graded.tsv` | The 106 answers that were graded, with both grades. |
| `result.json` | The counts `grade.py` prints. |
| `picture.py` | Draws `docs/pictures/lia-round18.png`. |

## What is not here

The replies of the assistant and what the three programs answered stay in the developer's working folder
(`scratch/round18`), with the programs themselves. The ledger holds their SHA-256.

## Running it again

As in [Round 17](../round17/README.md), with `scratch/round18` for this folder and `scratch/round17` beside it.

```text
collect.collect(search, shift=1, name='pass1')        from the agent, which supplies search
liyab-check ask-each runs/questions-pass1.txt > runs/pass1-frozen.jsonl      and -committed, -r13
python grade.py sheets pass1     then the two passes of grading, then: python grade.py result pass1
```
