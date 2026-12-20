# Round 16: the files behind study 26

[Study 26](../26-lia-two-signals.md) | [Guide](../round16-guide.md) | [Addendum 1](../round16-addendum-1.md) | [Addendum 2](../round16-addendum-2.md) | [Addendum 3](../round16-addendum-3.md) | [Handbook](../README.md)

Round 16 (20 December 2026) wrote a rule down, failed it on new questions, found what the numbers ask of a judge,
and turned on a narrower gate that was then measured once on 7,371 sealed questions. This folder keeps what the
study rests on, as it was used.

| File | What it is |
|---|---|
| `ledger.json` | Every step of the round with its time and result, in the order it happened, with the SHA-256 of the guide, of each addendum, of the pools, of the replies and of each sheet of grades. |
| `../round16_field.py` | The collector: Round 14's two rules taken deeper, with a cache of every answer of the API, the split by hash, and the sheet of one half. Prints counts only. |
| `candidate.py` | The first candidate worked out on the development half from Round 13's replies, the nearness and the checker; writes the blind sheet and reads its grades back. |
| `dev-blind-sheet.tsv` | That sheet as it was graded: the candidate's 59 answers and 59 that only Round 13 gives, in the seeded order, with the grade of each and, added afterwards, whether the candidate gives it. |
| `dev-router-notes.tsv` | Every one of the 370 notes Round 13's router gave to the development questions, graded by reading, with the number each signal gave it. |
| `span_judge.py` | A reader trained on SQuAD 2.0 (deepset/minilm-uncased-squad2, CC BY 4.0) written layer by layer, tried as a judge: does the note hold the answer? |
| `embed.py` | Round 14's encoder in PyTorch, held to the Rust one, to work out the numbers of many questions at once. |
| `audit.py` | Asks a named `liyab-check.exe` everything `tools/verify.py` asks Lia (1,357 questions) and says what the verification would refuse: which guards a change breaks, which earlier field answers change. |
| `sealed.py` | Writes the sealed questions of Rounds 14 and 16 as one file to ask, without showing a title. |
| `sealed_grade.py` | The sealed run's grading: the sheets of the two blind passes, and the result from their grades. |
| `sealed-grades.tsv` | The 150 answers that were graded (75 of the frozen program, 75 that only Round 13 gives) with both grades and each title's link, author and licence. |
| `result.json`, `picture.py` | The counts the picture is drawn from, and the script that draws `docs/pictures/lia-round16.png` with the model of the study. |

## What is not here

- **The questions and the replies.** 8,936 new titles (2,228 read for development, 6,708 sealed until the run) and
  Round 14's 663, with what both programs answered, stay in the developer's working folder (`scratch/round16`). They
  are public titles under CC BY-SA; the two files above hold the ones that were graded, with their authors. The
  ledger holds the SHA-256 of every file.
- **The checker and the reader.** The checker of Round 15 (`v2-final`, 87 MB) and the SQuAD 2.0 reader (133 MB) were
  used in the study only. Neither is in Liyab.
- **The sealed questions as fresh evidence.** They were answered once. From now on they are regression cases.

## Running it again

The scripts expect the layout of the working folder: this folder as `scratch/round16` with `round16-guide.md` and
`round16_field.py` in it, Round 14's and Round 15's folders beside it, and for `span_judge.py` and `embed.py` Round
15's Python environment (PyTorch on the processor, tokenizers, safetensors, numpy). The rest needs Python 3.11
and nothing else; `picture.py` needs matplotlib, numpy and scipy.

```text
python round16_field.py --collect field/pool.json --dev field/dev.tsv --cache field/cache --exclude ...
liyab-check ask-each runs/dev-questions.txt --sense 400 > runs/dev-r13.jsonl      (Round 13's program)
python candidate.py pairs      then liyab-check check-each, then: decide, sheet, result
python audit.py PROGRAM runs/audit.json
python sealed.py               then liyab-check ask-each runs/sealed-questions.txt, with both programs
python sealed_grade.py sheets  then the two passes of grading, then: result
```

The Stack Exchange API gives 300 requests a day without a key; the collection took 238.
