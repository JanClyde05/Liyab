# Round 29: what is stored and what is chosen

Liyab IDE | Created by Jan Clyde T. Talosig | 31 December 2026 and 1 January 2027

The studies are [42. A sentence and the question in it](../42-a-sentence-and-the-question-in-it.md) and [43. What is stored and what is chosen](../43-what-is-stored-and-what-is-chosen.md). Here are
their files. "By hand" means by the AI assistant that develops Liyab: it wrote the scripts, mended the program and graded every answer. No person did.

## What was measured

| File | What it is |
|---|---|
| `search-box-twenty-two-graded.tsv`, `-twenty-three-` | whole questions that people typed, out of the pool whose rest was answered and stored in this round, before and after |
| `search-box-twenty-four-graded.tsv`, `-twenty-five-` | the same with other beginnings and other things, of which nothing was stored |
| `class-nine-graded.tsv` | 110 sentences of made-up students, before the round and after its first half |
| `class-ten-graded.tsv`, `class-eleven-graded.tsv` | 200 more about new projects, sealed before anything was taught on such sentences. After the first half, and at the end |
| `search-box-ten-graded.tsv`, `search-box-fifteen-graded.tsv` | two lists of search words that had been sealed since Round 28. After the first half, and at the end |
| `sample-of-sixty.tsv` | 60 of the new answers, drawn by chance and read: 57 right, 3 half |
| `stored-and-shown.png` | the picture of study 43 |

- **right:** said at once, or as her best guess
- **offered:** the right one stands among the choices, below a question back or below a guess that is another one
- **half:** about the right thing, and the wanted thing is not in it. New in the last four lists, and not counted as right
- **wrong:** none of these
- **stopped, spoke:** the question is none of hers, and she said nothing sure, or answered it all the same. These are not counted in the shares

The last four lists were graded blind: the two answers to a question in an order drawn by chance, and which program gave which looked up after the last grade.

## The scripts

| File | What it does |
|---|---|
| `search_box_nine.py`, `search_box_eleven.py` | ask a search box what it suggests, about the ground under a first project and about each thing on her own list |
| `train_step.py` | teaches the step from the numbers of a sentence to those of the short question in it |
| `sentences.py` | wraps stored questions into sentences and writes the step. Its tasks `judge` and `reference` are the first version of the choice, and `choose.py` has taken their place |
| `teacher_requests.py` | every request to the teacher of this round, word for word |
| `choose.py` | the choice over all that is stored: the signs of every candidate, the net, and a reference for the test of the program |
| `line.py` | the small net that weighs her own net and the judge, and why it has to know how near a graded question lies |

How a judge network is taught again: write pairs of a question and an answer with a grade between 0 and 1, among them some of every older lesson. One round on a graphics card. Average the
weights with those before. Then, in this order, for each needs the one before it: `python tools/make_sense.py --judge-taught FOLDER --judge-from FOLDER` writes `training/judge.delta` and
`assets/lia-check.bin`, `line.py write` the net that weighs it, `choose.py teach` the choice, `choose.py reference` the numbers its test compares. Then the guard set, all of it.

## Lists that are still sealed

Nobody has read the search word lists eleven `92c357f1a8f3cee9` and seventeen `03c9cb69a3a23d80` of Round 28 (the first 16 digits of the SHA-256 of the list as it was dealt).
