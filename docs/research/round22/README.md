# Round 22: the files behind study 33

[Study 33](../33-who-teaches-the-teacher.md) | [Round 21](../round21/README.md) | [Handbook](../README.md)

Round 22 (26 December 2026) began where every note Lia said on the third sealed set had been read by hand and 75 of 100 were right, while the
large language model that had taught her said 90. It looked for a way to ask that model that agrees with the hand, fitted the labels on what
had been read, taught the judge and the net again, wrote 48 notes for plain sentences nobody had a note for, widened 18 others by the
sentence that was missing, wrote down what a first course, a shelf of parts and a compiler hold and asked for all of it, and prepared a fourth
sealed set to measure all of it on. "By hand" is [the AI assistant that develops Liyab](../README.md#who-graded-by-hand), and no person.

| File | What it is |
|---|---|
| `../round20/ledger.json` | Every step of Rounds 20 to 22 with its time: what was frozen, with its SHA-256, before a set was read, how it was going to be judged, what was expected, and what came out. |
| `teacher_strict.py` | The ways of asking the large model that were tried, and how a reply is read. `each_prompt` is the one that agrees best with the hand: it answers the question itself, grades each of four notes and names the best. |
| `label_line.py` | How a comparison becomes a chance that the note helps: the signs, and the line that was fitted on pairs that were read by hand. |
| `by-hand.tsv` | Every pair of a question and a note that was read by hand in this round: the question, the set it comes from, and the grade of each note (2 gives the thing asked, 1 is on the same subject, 0 is about something else). |
| `sealed_25.py` | The people, the situations and the prompt of the fourth sealed set. |
| `judge_sealed_4.py` | How the fourth sealed set is judged. Written, and hashed in the ledger, before the set was opened. |
| `sealed-4.tsv` | The fourth sealed set, one question a line: who asked, what each program did, and how its reply was graded by hand. |
| `asked-back.tsv` | 200 of the questions Round 22 asked back about, the notes it offered, and whether one of them helps. |
| `second-reader.html` | **For a person:** sixty of the answers, three buttons, and at the end how well the two readers agree. One file, no network. Open it with a double click. |
| `second_reader.py` | Draws the sixty and writes that page. |
| `soup_judge.py` | The average of several judges, which brought nothing. |
| `codes.tsv` | The 518 numbers the compiler explains (`rustc --explain`), and what it says when it builds the wrong example of its own explanation. Where the second column is empty that example does not fail any more. |
| `picture.py` | Draws the picture of study 33 from the numbers of the ledger. |

The training of the judge on a graphics card, the signs of the net and the way a sealed set is opened are those of
[Round 21](../round21/README.md).

## Teaching the judge with these labels

`round21/train_judge_gpu.py` with 16 pairs a step in two halves, a learning rate of 0.000025, a weight of 0.3 for the order of the notes of
one question, and one pass over the pairs. What was read by hand stands in the file twice. Each stage begins from the judge before it and mixes
in some thousand older pairs, so that nothing is forgotten. 46,000 pairs take 45 minutes on a GeForce MX110.

## What is not here

The replies of the large model (some 70,000), the studies and the weights stay in the developer's working folder (`scratch/round20`). The
questions she was taught with and the chance of each note are in the program (`crates/liyab-core/training/taught.tsv`).
