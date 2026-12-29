# 38. The first hour, and a class with its parts on the table

Liyab IDE | Created by Jan Clyde T. Talosig | Study at the end of Round 25, 28 December 2026

[Handbook](README.md) | [The files of the round](round25/README.md) | [Study 37](37-a-question-goes-on.md) |
[How it is built](../DESIGN.md)

## In short

- **"Nine in ten" was true of the wrong questions.** On questions in the style of language models and of forums Lia had come to about 90 of 100. Then lists were written of what somebody types in the first hour, and of what a class
  asks with its parts on the table. On the first reading she was right at once in 52 of 100, and in a lab class in 49.
- **Her first slip was the plainest question there is.** "How do I print something" was answered with "Liyab does not print on paper".
- **More sentences did not help.** 478 taught sentences changed 6 of 155 answers that had been kept back, and none of them became an answer at once. A paper of 2021 had found the same: a search by meaning knows the patterns it has seen, and more examples do not mend that.
- **Tables did.** What a part is, what measures what, what a part is asked next, what two parts are joined for: a class asks a few dozen kinds of question about a hundred parts. A kind that is known answers for every part at once.
- **Five lab classes, each read once with the program frozen: 49, 51, 58, then 72 and 84 of 100 right at once.** Between the third and the fourth stand the tables. Another 10 to 20 have the right answer among the rows she asks back with.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)). It wrote the lists, mended the program and graded the replies. Real classes will ask other things.

## 1. How it was found

By leaving out what one knows. All the sets before this one were made of questions with something in them: a chip, a part, an error message. They came from language models or from forums, and there people write to strangers and explain
themselves. Somebody who sits in front of the window types five words: "how do i print something", "nothing happens", "servo and button code".

So lists were written first and asked after that, a new one after every mending, with the program frozen before each reading.

| List | Questions | right at once | offered | wrong or nothing |
|---|---|---|---|---|
| First hour, 1 | 171 | 84 of 100 | 12 | 4 |
| First hour, 2 | 176 | 78 | 13 | 9 |
| First hour, 3 | 149 | 63 | 27 | 10 |
| First hour, 4, kept back until the end | 155 | 52 | 29 | 19 |
| Titles of Arduino Stack Exchange, the most read ones | 130 | 29 | 42 | 29 |
| A lab class, 1 | 132 | 49 | 24 | 27 |
| A lab class, 2 | 147 | 51 | 20 | 29 |
| A lab class, 3 | 154 | 58 | 21 | 21 |
| A lab class, 4, with the tables | 60 | 72 | 18 | 10 |
| A lab class, 5: a robot, a page of the board, the window, and 30 in Taglish and Bisaya | 80 | 84 | 11 | 5 |
| A lab class, 6: a week of projects, read after this study was written | 100 | 63 | 29 | 8 |

*Offered* means that she asks which of two or three is meant, and the right one is among them. The grades of the fourth list of the first hour and of the five lab classes stand beside each answer in [the files of the
round](round25/README.md). The first three lists and the forum titles were counted as they were read, and no grade was kept, so nobody can check them now. The lab classes had been counted the same way at first, as 51, 54 and 58, and were graded
again from the saved answers. The forum titles are hard in another way: most of them ask about one Arduino board, an old library or a thing that Liyab does not have.

## 2. What others found out

| Source | What it says | What it meant here |
|---|---|---|
| Sciavolino and others, [Simple entity-centric questions challenge dense retrievers](https://arxiv.org/abs/2109.08535), EMNLP 2021 | A search by meaning fails at the simplest questions about a named thing, unless their pattern was seen in training. More examples do not mend it | The part is taken out of the question first, and what is left is a pattern: "how does it work" |
| Ribeiro and others, [Beyond accuracy: behavioral testing of NLP models with CheckList](https://arxiv.org/abs/2005.04118), ACL 2020 | A score on data of the same kind says too much. Tests by kind of ability find three times as many faults | One list for each kind of question, with many parts put into it |
| Rahmani and others, [Synthetic test collections for retrieval evaluation](https://arxiv.org/abs/2405.07767), SIGIR 2024 | Questions written by language models rank systems nearly as real ones do, and may favor models of the same family | The older sets still tell which of two programs is better. They do not tell how good it is in a class |

## 3. What a class asks

These kinds of question came up again and again in the first three classes. Each now has a way of its own.

| Kind | Example | Where it is known | Before | With it |
|---|---|---|---|---|
| What is it, how does it work | "how does a servo work", "is a DHT11 digital or analog" | `answers/about-parts.toml`, 109 parts | the words of its library | the part, and a small table of its kind, supply, current and use |
| What measures it | "which sensor detects smoke" | `answers/measures.toml`, 47 things | 8 of 30 | 28 of 30, and two asked back |
| Two parts in one breath | "rfid and servo code" | `tutor/pairs.rs` | of 110: 46 whole, 3 partly, 61 a choice or nothing | 63 whole, 18 partly, 25 both cards, 4 a choice or nothing |
| It does not work | "my stepper is not working" | `answers/next.toml` | for 29 parts | for 84 |
| What is asked next | "how many can I connect" | `answers/next.toml` | [study 37](37-a-question-goes-on.md) | 426 questions |
| The window | "where do i put my code" | notes about the window | [study 36](36-what-nobody-outside-asks.md) | the same |
| Plain words for what a note says | "how do i make it wait" | `answers/asked.tsv` | | some 4,000 sentences for 330 notes |

"With it" was measured in sight, after the mending, so it says that the kind is covered and not how good she is with strangers. That is what the fourth and the fifth class are for.

### Two parts in one breath

"PIR and buzzer code" says nothing about what shall happen. But most parts have one usual job beside another: a button sets something off, a servo turns, a display shows what a sensor reads. So each part has two short phrases in a table,
"the button is pressed" and "turn the servo", and a wish is made of them: "when the button is pressed, turn the servo". The part of Lia that puts programs together from wishes knows what to do with it. 28 parts that tell and 14 that do are
42 lines of a table, and they make more than 200 programs. Where none can be made, and no note tells what the two are mostly joined for, she shows both cards and says how two programs become one: that is honest, and
no program. The grades of all 110 are in `round25/two-parts-graded.tsv`. "Partly" is mostly a stepper, whose program she leaves half done, and a note whose lines switch another part than the one asked for, which she now says.

### A guess, and what it is called

Between a sure answer and a choice there was nothing. Of 1,056 plain questions 66 had a note that was nearly sure, and for 48 of them it was the right one. Such a note is shown at once now, with an amber mark, "My best guess", and with the
others below it. Below that bar she was right about every second time, and there a choice of all of them helps more.

## 4. What did not work

- **Teaching sentences one by one.** A sentence helps itself and its near ones. For the next class it is mostly another one.
- **Judging by one's own list.** The first list gave 84 of 100 because its writer had the notes in mind. The next ones were written with less of that, and each gave less. The last two may flatter again in the same way: they were written by whoever
  had just made the tables, though before looking and with other parts in them.
- **Counting without keeping the grades.** A table for this study was first filled in from memory, with two columns that no file had. Graded again from the saved answers, one lab class came to 49 and not 51, and another to 51 and not 54.
  Every grade stands in a file now, beside its answer.
- **Lines that switch another part.** "Keypad and servo" got the program of a lock whose relay opens it. She says so now, with the card of the servo below it, and an LED on the breadboard is no longer the light of the board.
- **A judge that hears too much.** The one for questions about the window had learned "print" from "print my sketch on paper". It gives way now to a question that names what is to be printed.

## 5. What is left

- She is not at 90 of 100 in a class, and the numbers above say how near she comes. Every new list still shows some that nobody had thought of.
- Three parts in one question are seldom understood, and a stepper with a sensor gets half of its program: it takes four pins, and the boards here run out of names for them.
- "It does not work" without the name of the part still needs a question back, and that is right.
- The sixth class, read a day later, gave 63. So the 84 of the fifth said more about its list, which had been written by kinds, than about Lia. [Study 39](39-what-people-type.md) takes its questions from a search box instead, where nobody writes them.
- A list of real questions from a real class would be worth more than all of these. Until then a new list is written after every change, read once, and counted.
