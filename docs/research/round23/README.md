# Round 23: the files behind study 34

[Study 34](../34-when-this-happens-do-that.md) | [Round 22](../round22/README.md) | [Handbook](../README.md)

Round 23 (26 and 27 December 2026) began with what somebody types in the first week and what is no question: "beep when somebody comes near". Lia puts a small program together for it, from pieces that
stand once each in [`answers/wishes.toml`](../../../crates/liyab-core/answers/wishes.toml), and only where she knows every word of the wish. "By hand" is
[the AI assistant that develops Liyab](../README.md#who-graded-by-hand), and no person.

| File | What it is |
|---|---|
| `../round20/ledger.json` | Every step of Rounds 20 to 23 with its time: what was frozen, with its SHA-256, before a set was read, what was expected, and what came out. |
| `wishes_23.py` | The people, the subjects and the prompts of the two lists of wishes: one to learn from, one that stayed sealed. |
| `learning-wishes.tsv` | The 2,479 wishes to learn from: which got a program or an answer by a rule from the frozen program, and the notes that were read for the others (2 settles the wish, 1 a part of it, 0 not it). |
| `judge_sealed_wishes.py` | How the sealed wishes are judged. Written, and hashed in the ledger, before one of them was opened. It uses `../round21/judge_sealed.py` and `../round22/judge_sealed_4.py`. |
| `sealed-wishes.tsv` | The 388 sealed wishes, one a line: who wished, what each program did, the whole reply of Round 23, its mark, and the reason wherever the mark is not the highest. |
| `asked-back.tsv` | 100 of the 116 wishes Round 23 asked back about, the notes it offered, and the best mark among them. |
| `picture.py` | Draws the picture of study 34 from the numbers of the ledger. |

## Doing it again

`liyab-check ask-each FILE` asks a program every line of a file and writes one reply a line. `ask-each FILE --by-rule` asks only the rules, some three thousand lines a second. `liyab-check recipes` writes every
program she can put together, and builds it for the board that is named.

The set is open now. It can teach and it can guard, and it measures nothing any more.
