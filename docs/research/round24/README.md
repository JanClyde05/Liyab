# Round 24: the files behind study 35

[Study 35](../35-what-only-looks-like-a-wish.md) | [Round 23](../round23/README.md) | [Handbook](../README.md)

Round 24 (27 December 2026) taught Lia more kinds of wishes and a table of small programs, and found out what only looks like a wish. "By hand" is
[the AI assistant that develops Liyab](../README.md#who-graded-by-hand), and no person.

| File | What it is |
|---|---|
| `../round20/ledger.json` | Every step of Rounds 20 to 24 with its time: what was frozen, with its SHA-256, before a set was read, what was expected, and what came out. |
| `wishes_24.py` | The people, the situations and the prompts of the second sealed set. |
| `small-programs-learned.tsv` | 805 requests for small programs in the voice of the ten people of Round 23, to learn from, and what the rules make of each at the end of the round: 496 get a small program, 92 a program with parts, 31 a note, and for 186 the reader looks for a note. |
| `judge_sealed_24.py` | How the sealed set is judged. Written, and hashed in the ledger, before it was opened. It uses `../round23/judge_sealed_wishes.py`. |
| `sealed-wishes.tsv` | The 391 sealed lines, one a line: who asked, whether it is a small program, what each of the two programs did, its mark, and the reply of Round 24. |
| `asked-back.tsv` | 80 of the 92 lines Round 24 asked back about, the notes it offered, and the best mark among them. |
| `picture.py` | Draws the picture of study 35. |
| `window-questions.tsv` | 1,711 questions about Liyab itself, each with the note that answers it best ([study 36](../36-what-nobody-outside-asks.md)). |
| `in_window.py` | Teaches the small judge for questions about Liyab from them, and says how often it is right. With `--write` it makes `answers/in-window.bin`. |

## Doing it again

`liyab-check ask-each FILE` asks a program every line of a file and writes one reply a line, and with `--by-rule` it asks only the rules. `python tools/lia_pieces.py --checker PATH` compiles every small program for the computer, runs it, and
compares what it prints with what `answers/pieces.toml` says. `liyab-check study FILE --itself-left-out` measures questions that stand among the graded ones as if they did not.

The set is open now. It can teach and it can guard, and it measures nothing any more.
