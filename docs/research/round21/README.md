# Round 21: the files behind study 32

[Study 32](../32-what-people-ask.md) | [Round 20](../round20/README.md) | [Handbook](../README.md)

Round 21 (25 December 2026) began with the second sealed set of Round 20, which had been opened that morning. It asked eighty-eight
people of a language model's making, and then two hundred more, what they would type; wrote 176 notes for what nobody had a note for;
taught a second network to read a question and a note together; and prepared a third sealed set to measure all of it on.

| File | What it is |
|---|---|
| `../round20/ledger.json` | Every step of Rounds 20 and 21 with its time: what was frozen, with its SHA-256, before a set was read, how it was going to be judged, what was expected, and what came out. |
| `people_22.py`, `people_23.py`, `people_24.py` | The people and situations the questions to learn from were asked of, and the prompt. `people-24.json` holds the two hundred people and hundred and eighty situations that the model thought of itself. |
| `astray_25.py` | The prompts for questions the app cannot help with: a word of the trade in another sense, prices, broken phones, poems. |
| `astray-by-hand.tsv` | The pairs of such a question and a note that the teacher called helping, and what a reader said. 288 of 366 were wrong. |
| `sealed_22.py` | The prompt of the third sealed set, written before the program it judges was frozen. |
| `judge_sealed.py` | How a sealed set is judged, from the frozen program to the numbers. Written before the set was opened. |
| `sealed-3.tsv` | The third sealed set, 1,944 questions, one a line: who asked, what each of three programs did, and how the note the newest one said was graded, by hand and twice by the large model. |
| `picture.py` | Draws the picture of study 32 from the numbers of the ledger. |
| `whole_study.py` | Every graded question of both rounds, and the 35 signs of a question and a note as the program works them out. |
| `train_judge_gpu.py`, `score_judge_gpu.py` | Teaching the second reader on a graphics card with 2 GB, and asking it. |
| `assistant_check.py` | The questions of Rounds 2 to 13 put to one checker, and what fails. |

## Teaching the judge again

The base is `cross-encoder/ms-marco-MiniLM-L6-v2`, pinned by its revision in `tools/make_sense.py`. `train_judge_gpu.py` wants a file
of pairs (`whole_study.py` writes the grades, `round_tools_4.py` in the developer's folder the pairs) and a card with 2 GB: 32 pairs a step
in two halves, a learning rate of 0.00003, 160 word pieces. 140,000 pairs take two and a half hours on a GeForce MX110. Then

```text
python tools/make_sense.py --judge-taught FOLDER_OF_THE_MODEL --judge-from FOLDER_OF_THE_BASE
```

writes the difference (`crates/liyab-core/training/judge.delta`) and the network with one byte for a weight (`assets/lia-check.bin`), and
the line that weighs its word has to be fitted again: `training/judge.json` names the judge it was fitted for, and without that match
Lia answers as if she had no judge.

## What is not here

The 527,640 grades of the teacher, the studies and the weights stay in the developer's working folder (`scratch/round20`). The questions she
was taught with are in the program (`crates/liyab-core/training/taught.tsv`).
