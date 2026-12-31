# Round 28: why she misses

Liyab IDE | Created by Jan Clyde T. Talosig | 30 and 31 December 2026

The study is [41. Why she misses](../41-why-she-misses.md). Here are its files. "By hand" means by the AI assistant that develops Liyab: it wrote the scripts,
mended the program and graded every answer. No person did.

## What was measured

| File | What it is |
|---|---|
| `why-she-misses.tsv` | the 142 misses on six sealed lists, each with its cause |
| `how-far-to-trust.tsv` | how often each kind of answer of hers was right, on 456 questions |
| `search-box-eight-graded-before.tsv`, `search-box-nine-graded-before.tsv` | two lists before the round began |
| `search-box-twelve-graded.tsv`, `-thirteen-`, `-fourteen-`, `-sixteen-` | sealed lists of the fourth and the sixth pool, with a grade before and after and what she said |
| `class-seven-graded.tsv`, `class-eight-graded.tsv` | whole sentences of made-up students, before and after |
| `search-box-eighteen-graded.tsv`, `search-box-nineteen-graded.tsv` | whole questions that people typed, before and after. The rest of the same pool is in the bank |
| `search-box-twenty-graded.tsv`, `search-box-twenty-one-graded.tsv` | the same, with beginnings and things that no pool before had: the first contact |
| `bank-sample-graded.tsv`, `bank-sample-two-graded.tsv` | 200 answers of the bank and 62 of those to whole questions, drawn by chance and read |
| `why-she-misses.png` | the picture of the study |

- **right:** said at once, or as her best guess
- **offered:** the right one stands among the choices, below a question back or below a guess that is another one
- **wrong:** neither
- **stopped, spoke:** the question is none of hers, and she said nothing sure, or answered it all the same. These are not counted in the shares

## The scripts

| File | What it does |
|---|---|
| `search_box_three.py` to `search_box_eight.py` | ask a search box what it suggests behind fixed beginnings, leave out what an earlier pool had, order the rest by a hash and deal the lists. The seventh begins like a question: "how do I connect", "why is my". The eighth has other beginnings and other things, to see how far the bank carries over |
| `bank.py` | how the bank of answers was made: every request to the teacher word for word, and the readings |
| `known_bank.py` | the signs of the bank counted as the program counts them, and what adds answers to it |
| `train_picker.py` | teaches the small net that says whether two questions ask for the same |
| `sentences.py` | the requests for whole sentences, and how the line was taught that says whether a sentence is one of her world |

To add answers to the bank: collect questions, run the steps of `bank.py`, then `known_bank.py add`, the numbers of the new forms from an encoder with the weights
of `assets/lia-sense.bin`, `known_bank.py numbers` and `known_bank.py reference`. What the teacher says of a row is kept beside the words of the row. It was kept by its number at first, and one late reply gave 1,374 answers the verdict of a neighbor ([what was learned](../../LEARNED.md)). The tests of `known.rs` say whether all of it fits together. `liyab-check known FILE`
writes the numbers from nothing, in a quarter of an hour.

## Lists that are still sealed

Nobody has read these: eleven `92c357f1a8f3cee9` and seventeen `03c9cb69a3a23d80` (the first 16 digits of the SHA-256 of the list as it was dealt). Ten `e860571201cad58c` and fifteen
`cfecef3505db199b` were opened in [Round 29](../round29/README.md). And of those that were read: twelve `793957a0631aa8aa`, thirteen `a304776dc1a35140`, fourteen `c8c62fa2b0216717`, sixteen `21e2434ab6462228`, class seven `9675717205fca0bd`, class eight `256dc9e092122940`,
eighteen `9aa0b8a0b49dcb16`, nineteen `e6255f74d51a71da`, twenty `d3f49781a50c4daa`, twenty-one `a99c9d9a3de8b7db`. The programs: before the round's mends 93l `985c4b34b67c27f4`, with the bank 93s `5f069fbfd191edd5`, 93u `12493c6a075f60b1` and 93v `e010f044c4106444`, with the guess at whole sentences 93x `e1cf9b27d9a553ec`, with the first answers to whole questions 93y `c8ace6f836cd35d8`, after the third reading 94a `cb2e3df6a0610992`, and the one that stays 94d `61d8ebdc3aa76c36`. Between those two the bank lost second ways of asking that asked for something else, and gained six answers and two entries that the guard set and the old field questions had asked for. No sealed list was read with 94d.

## Where the words come from

The questions are what a large search engine shows to somebody who types, asked for in English from the Philippines on 29 to 31 December 2026: short phrases
that many people have typed, without a name or an author. The sentences of the classes were written by a language model. 2,761 titles of public questions on
arduino.stackexchange.com, electronics.stackexchange.com and stackoverflow.com were used to measure a distance, and neither they nor their numbers are kept in
the program or here.
