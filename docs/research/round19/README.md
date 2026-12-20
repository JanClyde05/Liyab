# Round 19: the files behind study 29

[Study 29](../29-lia-notes-that-say.md) | [Guide](../round19-guide.md) |
[Where the notes' facts come from](../round19-note-sources.md) | [Round 18](../round18/README.md) |
[Handbook](../README.md)

Round 19 (20 and 21 December 2026) read every note beside the questions it had been found for and had not
answered, mended 31 notes, wrote 38, froze the program after a passing verification, and measured it on 2,528
new questions that another assistant wrote from the lesson titles. She gives 419 answers. Of 320 graded blind
twice, 311 help: 97.2% (exact 95% interval 94.7 to 98.7%). Round 18's program gives 239 answers to the same
questions, and about 91% of them help. The gate of nine in ten is met on this set. Study 29, section 8, says
what the number rests on: one grader, who wrote the notes, and 29 close calls.

| File | What it is |
|---|---|
| `ledger.json` | Every step with its time: the guide, the mends, the freeze with the SHA-256 of the program, the new set, the run, both graded sheets, the result, and what was counted and written afterwards. |
| `notes-audit-sheet.txt` | Development: every note as it stood before the round (title, what she says, ways, points) with the questions of Rounds 17 and 18 that its words were found for and that it did not answer. 291 notes, 444 such questions under 159 of them. This is the sheet the developer read. |
| `notes-changed.json` | The notes the round wrote or changed, listed before the freeze: 38 new, 31 whose said or shown text changed, those whose ways or points changed, those that gained declared questions. `grade.py` reads it to sort the answers. |
| `collect.py` | Round 18's collector with what the guide announces: a second list of six students, and a question of Rounds 17 or 18 or of an earlier pass is a repeat. |
| `grade.py` | The two blind sheets and the result, for three programs: the frozen one, Round 18's and Round 13's. |
| `questions.tsv` | The 2,528 new questions with the pass, the piece of the course, the shelf, the list of students and the student, and what each of the three programs did. |
| `graded.tsv` | The 400 answers that were graded, with both grades: 320 of the frozen program's, 40 that Round 18's program gives and the frozen one does not give so, 40 that only Round 13 gives. |
| `close-calls.tsv` | The 29 of her 311 helpful answers that the grader marked as close calls while grading, with the question and the title of the reply. Study 29, section 8, counts what the result is without them. |
| `result.json` | The counts `grade.py` prints. |
| `picture.py` | Draws `docs/pictures/lia-round19.png`. |

## A second grader

One developer graded the answers, and that developer wrote the notes. Forty answers read by someone else would
say whether that grading is kind. `graded.tsv` holds every graded row with the question, the title of the reply
and both grades, and `close-calls.tsv` the 29 where a second reader is most likely to differ. For the owner a
sheet was made after the result: forty of the 320 graded answers of the frozen program, drawn with seed 19300,
each with the question and her reply word for word, and the developer's grades in a file of their own beside it
(`scratch/round19/second-grader/sheet.md` and `key.tsv`, in the working folder). By the developer's grades 37 of
those forty help, and four are close calls. The rubric is the one of Round 11, as the guide says in section 6:
an answer helps when it holds the main thing asked, correctly.

## What is not here

The replies of the assistant and what the three programs answered stay in the developer's working folder
(`scratch/round19`), with the programs themselves. The ledger holds their SHA-256.

## Running it again

As in [Round 17](../round17/README.md), with `scratch/round19` for this folder and `scratch/round17` and
`scratch/round18` beside it.

```text
collect.collect(search, shift=4, name='pass1')                      from the agent, which supplies search
collect.collect(search, shift=0, name='pass4', earlier=('pass1', 'pass2', 'pass3'), students='second')
                                                                    the second list of students
liyab-check ask-each runs/questions-pass1.txt > runs/pass1-frozen.jsonl      and -r18, -r13
python -B grade.py sheets pass1 pass2 pass3 pass4 pass5
then the two passes of grading, then: python -B grade.py result pass1 pass2 pass3 pass4 pass5
```
