# 43. What is stored and what is chosen

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 29, second half, 31 December 2026 and 1 January 2027

[Handbook](README.md) | [The files of the round](round29/README.md) | [Study 42](42-a-sentence-and-the-question-in-it.md) | [Study 41](41-why-she-misses.md) |
[How it is built](../DESIGN.md)

[Study 41](41-why-she-misses.md) asked why her scores fail, and its answer was: half of what she missed had never been written. After 91,253 answers more that is no longer true of a
class. This study asks the question once more.

## In short

- **What is known was there, and the choosing was weak.** 4,800 sentences of a class were read together with everything that could be said to them. Something that is stored answers 89 of
  100. What she showed answered 44.
- **The judge had never been asked.** The network that reads a question together with an answer had learned from short questions and from her own notes. Nobody had shown it a whole
  sentence, or an answer of the bank. Taught on both, it tells what fits from what does not at an area of 0.86 where it was 0.73.
- **One choice in place of a row of gates.** Her notes and the bank had each their own door, and what came to the first door was taken. Now all candidates are weighed by one small net.
- **On sealed lists, graded blind:** sentences of a class 109 to 137 right of 200, search words 122 to 136 of 184.
- **A network forgets what it is not shown.** Taught on the new, the judge lost what it had known of the window: "how do I make Lia quiet" came to a buzzer. A short lesson with the old and
  the new mixed, and the middle of the weights before and after it, brought that back and kept the rest.
- **A number is honest where it was learned, and nowhere else.** On old questions out of forums the new choice was sure of 105 answers that were beside the question, where it had been 14. So
  "for sure" needs two voices that agree now. It is 22, and the rest is shown as her best guess.
- **The goal of 90 is not reached,** and by this way it cannot be: something that is stored answers 89 of 100, so perfect choosing would end there. At questions that are none of hers she
  answered 3 of 16 before and 7 now.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

![Left: of 914 class sentences something that is stored answers 89 of 100, she showed it at 48, and shows it at 61 now. Right: right answers of 100 on sealed lists, before and now](round29/stored-and-shown.png)

## 1. What could have been said

For each sentence there are at the most ten things worth saying: the six stored questions that lie nearest, be they of the bank or of her notes, her own first three notes, and what she
showed. A teacher read each of them beside the sentence, twice, in another order the second time, with a strict request
([`GRADE_CLASS`](round29/teacher_requests.py)): 2 if the wanted thing is in it, 1 if it is about the right thing and the wanted thing is not in it, 0 if it is about something else.

| Of 100 sentences | |
|---|---:|
| Something that is stored has the wanted thing in it | 89 |
| What she showed has it | 44 |
| What she showed is about something else | 9 |
| The two readings of the teacher agree on the best one | 60 |

So neither more answers nor a better search would have helped a class. The last line says how far this can be measured at all: whoever asks a strict reader twice gets the same best answer
six times of ten.

## 2. A judge that has seen the case

The judge is a cross-encoder of six layers that runs on the laptop ([study 32](32-what-people-ask.md)). It was taught in Rounds 21 and 22, on questions of a few words and on her own notes.

| Judge | Taught on | Class projects it never saw, area | Typed questions kept out, area |
|---|---|---:|---:|
| Of Round 22 | short questions and notes | 0.727 | |
| 16 | and 54,069 pairs of a class sentence and a stored answer | 0.831 | |
| 17 | and 154,709 pairs, class and typed | 0.861 | 0.898 |

Soft targets, one round, a small part of the loss for the order within a question ([RankNet](https://doi.org/10.1145/1102351.1102363)). The larger lesson took 2 hours and 45 minutes on a graphics card of
a laptop.

One small net then says how probable it is that a candidate answers. It has 40 signs, most of them on how the words of two questions agree, the word of the judge, how far that is ahead of
the others, and eight units: [`choose.py`](round29/choose.py), `training/sentences.json`. The likeliest is said from 0.6 on, shown as a guess from 0.4 on, and stands on a row from 0.25 on.
Those numbers mean what they say: of what lies between 0.6 and 0.7 two in three fit, of what lies above 0.8 nineteen in twenty.

What is more than words stays out of the choice: programs, wirings, tables, the plan of a project somebody wished for, and small talk.

## 3. What was forgotten

The guard set holds 1,476 questions that were once answered well. With judge 17 it lost some fifty of the first 640, and the wrong ones were nearly all about the window of Liyab: make it
quiet, dark mode, comment out a line, report a bug. Her own net still had the right note, at 0.7 to 0.85. The judge, which since Round 22 had read no question of a student, threw it out.

This is known. Neural rankers forget the last field when they are taught a new one ([Lovón-Melgarejo and others 2021](https://arxiv.org/abs/2101.06984)), and mixing in some of the old
prevents it ([Bai and others 2025](https://aclanthology.org/2025.findings-naacl.138.pdf)). So judge 18 got 7,000 questions of students, half of them about the window, and 2,100 of the
last lesson. The middle of the weights of 17 and 18 is what is used, after the model soups of [Wortsman and others 2022](https://arxiv.org/abs/2203.05482).

| Area, her own notes only | Judge 17 | The middle | Judge 18 |
|---|---:|---:|---:|
| Class | 0.746 | 0.743 | 0.734 |
| Typed | 0.766 | 0.761 | 0.744 |
| Students | 0.901 | 0.917 | 0.921 |
| Students, about the window | 0.895 | 0.919 | 0.920 |

## 4. Two that know different things

Her own net knows the graded questions near by. The judge knows language, and nothing of other questions. A straight line had weighed the two, the same for every question. But at questions
of students the net alone is the better one (0.94 and 0.92), and at a class it is the judge (0.64 and 0.74). A small net sees now how near a graded question lies, and gives each its
weight ([`line.py`](round29/line.py)). It is as good as the better of the two everywhere. The gain over two numbers alone is small.

**A bar belongs to a scale.** The talk of Round 25 and the window have some twenty bars that were set by hand on the numbers of the old line. With the new net the order was better and the
talks were worse, for 0.6 now meant what 0.76 had meant. The new numbers were held against the old ones at 800 questions, and are put on the old scale. Half of the losses in talks went
with that alone.

## 5. The sealed lists

Four lists were opened after the program was frozen. The two answers to a question were read in an order drawn by chance, and which program gave which was looked up after the last grade.

| List | Hers | Right before | Right now | Offered | Half | Wrong |
|---|---:|---:|---:|---:|---:|---:|
| Class ten | 100 | 53 | 68 | 19 to 6 | 8 to 11 | 20 to 15 |
| Class eleven | 100 | 56 | 69 | 16 to 4 | 9 to 15 | 19 to 12 |
| Search words ten | 92 | 67 | 69 | 1 to 1 | 14 to 13 | 10 to 9 |
| Search words fifteen | 92 | 55 | 67 | 6 to 1 | 9 to 9 | 22 to 15 |

"Before" is the program at the end of [study 42](42-a-sentence-and-the-question-in-it.md). On class sentences 36 answers became right and 8 are right no longer, which is no matter of chance. "Half" is
new in these tables: about the right thing, and the wanted thing is not in it. It is not counted as right.

A larger count, without a sealed list: at 914 class sentences about projects that no net had seen, what she shows has the wanted thing in it at 61 of 100, where it was 48, and something that is
stored has it at 89. Nothing is shown at 4, where it was 21. It is beside the question at 13, where it was 12. So 28 of 100 are still left to the choice.

At search words the 16 questions that are none of hers got an answer seven times, before three times: "arduino nano fiyat", the price in Turkish, gets how to begin with a Nano. That is
the price of daring more, and the next thing to work on.

## 6. Sure of what

The tables above count what she says at once and what she shows as her best guess together. That hides something, and the contracts of the older rounds found it after the lists had been
read. They hold 628 questions out of two forums, each answer graded by reading:

| | Before this round | With the choice alone | With two voices |
|---|---:|---:|---:|
| Said for sure, and helpful | 153 | 212 | 144 |
| Said for sure, and beside the question | 14 | 105 | 22 |
| Asked, stopped, or shown as a guess | 461 | 311 | 462 |

The numbers of the choice are honest on questions like those it learned from. Of what it holds for 60 to 70 probable, 66 of 100 fit at a class, and in the forums 47. A class asks about its own
project in plain words, and a forum about the odd case.

Two older voices know something the choice does not: her own net has the graded questions near by, and the judge of short questions compares two of them word by word. Neither is as good at
choosing. But where they agree with the choice, it is right:

| Fits, of 100 | The choice alone is sure | Both are sure |
|---|---:|---:|
| Notes: class, typed, students, forums | 62, 64, 54, 33 | 78, 70, 87, 87 |
| Lines of the bank: typed, forums | 68, 55 | 81, 100 |

So she says for sure what both agree on, and shows the rest with the words that it is her best guess and with the others below it. A line fitted through the two numbers did no better than this.
What she shows is the same as in section 5, and only what she calls it has changed. It was changed after the sealed lists had been read.

## 7. What did not work, and what is not known

- **A line fitted on the wrong mixture.** With class and typed questions only it trusted the judge everywhere, and the guard set told.
- **To let the choice see what her own net says of a note:** nothing changed on questions that were kept out. The mended judge knows it already. The same for two margins that were made
  for short questions. All of it was taken out again.
- **A guess below 0.4.** Of those 29 of 100 fit at a class and 58 are about something else.
- **The words of a judge on its own lessons are too good:** 0.87 on what it was taught, 0.83 on the rest. A net that is taught on them trusts it too much.
- **The guard set is no measure.** Notes were mended in 28 rounds until nothing was lost there, so every change loses some. With the new judge it was 94 of 1,476. For 51 questions the new
  answer is as good or better and is accepted now, each read beside its question. 53 are declared by the right note, most of them with a second way to ask.
- **The teacher stopped.** 122 of 188 calls for a third set of grades came back with "search call not allowed". The service was not meant for this, so nothing was sent again. 495 of the
  1,500 questions had been read by then. More distillation of this kind needs a teacher that may be used for it.
- **One reader.** All grades are those of a language model and of an AI assistant. A person has read none of them yet.

## 8. For another assistant

What to take from this for one that is built the same way:

1. Before writing more, take a few hundred real questions and grade all that could be said to them, not only what was said. The distance between the two numbers says whether to write or to
   choose.
2. Teach the judge on the questions it will hear, in their length and their manner, with the answers it will weigh.
3. Mix in some of every older lesson, and average the weights before and after.
4. Weigh all candidates by one net whose number is a probability, and keep its scale when it is taught anew.
5. Seal a list before you begin, and do not look which program an answer is from while you grade.
6. Test the bar for "sure" on questions of another kind than those it was fitted on, and count what is said for sure apart from what is guessed.
7. Know what your design can reach at best. This one picks from what is written. It does not put an answer together, so it ends where the writing ends.
