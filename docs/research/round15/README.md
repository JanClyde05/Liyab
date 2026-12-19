# Round 15: the files behind study 25

[Study 25](../25-lia-note-checker.md) | [Guide](../round15-guide.md) | [Addendum 1](../round15-addendum-1.md) | [Handbook](../README.md)

Round 15 (19 and 20 December 2026) trained a small cross-encoder to judge one thing: does this note answer this
question? It froze no candidate, and nothing of it ships. This folder keeps what the study rests on, as it was
used, so that the method can be read, checked and reused in another project.

| File | What it is |
|---|---|
| `ledger.json` | Every step of the round with its time and result, in the order it happened, with the SHA-256 of the guide, of the addendum, of every file of scores and of every trained checker. |
| `teacher/*.json` | The first teacher set, written by the developer from each note's own words before any training: for each of the 291 notes, three questions it answers (`yes`) and three on its subject that it does not answer (`no`). |
| `teacher2/*.json` | The second teacher set: 550 questions written the way people post them, for the 110 notes that development questions land on most (two `yes`, three `no` each). |
| `teacher_check.py`, `teacher-corrections.md` | The check that no teacher question copies a field title the developer had seen, and the 24 questions that were rewritten after it. |
| `fetch_base.py` | Fetches the starting model, `cross-encoder/ms-marco-MiniLM-L6-v2` (Apache-2.0), at a fixed revision and checks its SHA-256. |
| `train_checker.py` | Trains and scores: the network is written layer by layer as `crates/liyab-core/src/sense.rs` runs it, so its weights go to Rust as they are. Folds are split by question; a fold's questions are scored by a checker that never saw them. |
| `evaluate.py` | From the scores: how well the checker separates, and for each bar how many questions get an answer and how many of those help. |
| `score_replies.py`, `candidate.py` | The decision: every reply counted as Gate 4 counts it, for the two variants of addendum 1, with the bar its rule gives and an exact interval; `--only round14` counts the questions sampled as the sealed ones were, apart. |
| `combine.py`, `declared_more.py` | Two side questions: do the checker and nearness say more together, and would the teacher's questions help as declared questions? |
| `rust_vs_torch.py` | Holds the checker in Rust to PyTorch on the same pairs in the same run: the word pieces and the scores. |
| `bench_threads.py` | Times a training step with one to four threads under the load of the moment. |
| `picture.py` | Draws the picture of the study, `docs/pictures/lia-round15.png`. |

## What is not here

- **The development questions and their scores.** They are public titles with keys and grades, kept in the
  developer's working folder with Round 14's (`dev-questions.json`, `judge-data.json`, `dev-run-r13sense.jsonl`,
  `probe-pairs.json`); the titles of Rounds 9 to 13 are in `crates/liyab-core/evaluation/`. The ledger holds the
  SHA-256 of each file of scores, so a copy can be matched to this record.
- **The trained checkers** (87 MB each) and the starting model: none ships, and `fetch_base.py` fetches the model.
- **The 663 sealed questions of Round 14.** They were not read in this round either.

## Running it again

The scripts expect the layout of the working folder: this folder as `scratch/round15`, Round 14's development
files beside it in `scratch/round14`, the starting model in `base/`, and a Python environment with PyTorch (CPU),
tokenizers, safetensors and numpy (`picture.py` also needs matplotlib). The teacher sets in the working folder
were kept in the same files as here.

```text
python fetch_base.py
python train_checker.py v2 fold 0        (then: v2 fold 12, v2 fold 34)
python evaluate.py v2-fold0+v2-fold12+v2-fold34
python score_replies.py v2-replies v2-fold0 v2-fold12 v2-fold34
python candidate.py v2-fold0+v2-fold12+v2-fold34
python candidate.py v2-fold0+v2-fold12+v2-fold34 --replies v2-replies
```

One training run took 35 to 90 minutes on the laptop of this project (an Intel Core i5-8250U), by how much of
the processor other programs left it.
