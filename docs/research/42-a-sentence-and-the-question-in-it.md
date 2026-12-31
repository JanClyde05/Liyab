# 42. A sentence and the question in it

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 29, first half, 31 December 2026

[Handbook](README.md) | [The files of the round](round29/README.md) | [Study 41](41-why-she-misses.md) | [Study 43](43-what-is-stored-and-what-is-chosen.md) |
[How it is built](../DESIGN.md)

[Study 41](41-why-she-misses.md) ended with two holes. On lists with new beginnings and new things she got 41 of 100, and whole sentences lay too far from the
short questions that are stored. This half of the round worked on both.

## In short

- **Answers spread over the things they were written for, and no further.** 33,744 new answers took a sealed list about the same things from 34 to 63 right of 100, and one
  about other things from 30 to 34. More questions about servos bring nothing for memory cards.
- **A short question lies inside a long one, and it can be found.** 13,982 stored questions were wrapped into a sentence each. A step was learned from them that moves
  the numbers of a sentence towards the short question in it. Of 400 such sentences that it had not seen she answers 277 now and 127 before.
- **On sentences of a class that brought nothing at all:** 67 of 109 before and 66 after. The sentences I had made to learn from were not like the ones it was for. That
  is what [study 43](43-what-is-stored-and-what-is-chosen.md) is about.
- **An answer that holds in C has to say so.** 1,221 of them begin with "In C", "In C++" or "With Arduino" now, and rows below them lead to the same in Rust.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

## 1. The reach grows by thing

Two pools were asked for. The ninth has the ground under a first project: electricity as a school teaches it, computers, C, Rust in general, whole projects. The tenth
has other beginnings and other things, and only its two sealed lists were kept. The answers were written and read as in [study 41](41-why-she-misses.md#3-what-the-large-model-knows-stored).
The bank grew from 57,509 to 91,253 answers, asked in 127,746 ways.

| Sealed list, 100 questions each | Hers | Right before | Right after | Wrong before | Wrong after |
|---|---:|---:|---:|---:|---:|
| Twenty-two, same pool as the new answers | 71 | 20 | 38 | 46 | 25 |
| Twenty-three, same pool | 73 | 25 | 46 | 44 | 20 |
| Twenty-four, other things | 42 | 14 | 15 | 23 | 22 |
| Twenty-five, other things | 56 | 17 | 19 | 35 | 30 |

The tables with every question and both answers are in [`round29`](round29/README.md). So a bank does not grow into what it was not asked about, and the way on is by thing:
a list of 1,173 things that are hers, and those with few stored questions first.

The search box that gave the questions answered with a refusal (403) when five collectors asked at once. It was left alone after that. The next questions will come out of an
open collection: GooAQ of the Allen Institute for AI ([Khashabi and others 2021](https://arxiv.org/abs/2104.08727)), 3,112,679 questions that people typed, under the Apache
License 2.0.

## 2. The question in a sentence

"We are creating a graphical interface for our class project, so could you show me some sample Arduino code for using a TFT display?" In the notebook stands "arduino tft
display code". The numbers of the encoder found it, and the net that says whether two questions ask for the same threw it away: a sentence has a dozen words that no stored
question has.

The teacher wrapped 13,982 stored questions into a sentence each, in one of several manners. So for each sentence the right stored question is known, and the wrong ones are
those that lie nearest and belong to something else. A single linear step of 384 by 384 numbers was taught on them ([`train_step.py`](round29/train_step.py)). The stored
questions keep their numbers, so nothing has to be worked out anew, and the step takes no time.

| | Before | With the step |
|---|---:|---:|
| The right stored question is the nearest, of 100 held-out sentences | 69.9 | 75.8 |
| Right in the whole program, of 400 | 127 | 277 |

In three of ten examples the right one was hidden, so that the net also learned what it looks like when nothing fits.

## 3. A page of the notebook below a sure note

Where a sure note leaves out a telling word of the question and the bank has a line with it, that line stands below the note now, in a frame of its own. Of 289 sure answers 37
left out such a word. 10 of those notes were beside the question, and the line of the bank was right all ten times.

## 4. In which language an answer holds

The bank was written to what people type, and much of that is about Arduino and C. A student who writes Rust reads `printf("%.2f", x)` and is misled. The teacher said of 10,108
answers in which language they hold, a second reading checked it, and 1,221 say it in their first words now. Below them stand rows to the same in Rust, for 93 words of C and
Arduino, and a test asks each row whether it leads to something of hers.

12,115 answers with a number, a yes or a no were read once more. 18 were false and were put right. 2,161 began with a yes or a no that nobody had asked for.

## 5. What did not work

- **No guess where nothing stored lies near.** It stops 92 of 100 questions that are none of hers. It also took some 25 good guesses of the class lists away, and went.
- **A mark that was replaced everywhere.** A semicolon in prose became a full stop, and in 205 answers it had stood in a line of code. They were made again.
- **A quicker kernel for the sums** of the networks was half as fast again by itself and changed nothing in the program.
