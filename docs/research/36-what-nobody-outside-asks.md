# 36. What nobody outside asks: questions about the program itself

Liyab IDE | Created by Jan Clyde T. Talosig | Study at the end of Round 24, 28 December 2026

[Handbook](README.md) | [The files of the round](round24/README.md) | [Study 35](35-what-only-looks-like-a-wish.md) |
[How it is built](../DESIGN.md)

## In short

- **Whoever has just opened a program asks about the program.** "What is Liyab?", "how do I bring my Arduino sketch over?", "the animations are annoying". Asked 90 such questions that had
  not been seen, Lia answered 22 at once, 18 of them rightly. "What is Liyab" got a card about its libraries.
- **No collection of questions shows that gap.** Nobody outside asks about a program that is new. Of the 86,000 questions she had learned from, 14 were about who she is.
- **What helped was a small judge for this one subject:** 100 straight lines through the numbers that her encoder already gives for a question, 43 KB in all, learned from 1,711 questions written for it.
  With it she answers 55 of the same 90 at once, 49 of them rightly. Of 2,600 questions about other things it changed 39.
- **More questions in her memory alone did not do it.** With 638 new ones the right note came first in about 30 of 40 and was said in 12. The judges that decide what is sure enough had never read about a window.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)). It wrote these questions and it read the replies. Questions of real beginners will be harder.

## 1. How it was found

By a mistake. Among 125,000 collected questions, one rule had begun to answer "how do I move this code from Arduino to Rust" with the card about ownership, because `move` is a word of Rust. The mend took
a minute. But there was no note at all on how to bring an Arduino sketch over, and that is the first thing somebody asks who comes from the Arduino IDE.

So 90 plain questions of a newcomer were written down and asked. 62 were answered at once. The others said what was missing:

| Asked | What she did |
|---|---|
| What is Liyab? | a card about the Liyab libraries |
| What is the difference between Liyab and the Arduino IDE? | no note |
| Can I still use my board with Arduino after this? | asked back between three wrong notes |
| Can you write the whole program for me? | a note that said she does not, from before Round 21, when she did not |
| How do I make the panel bigger? | asked back about a program that does not fit into the flash |
| Is Liyab a replacement for Arduino? | the `for` loop |

The last one came from a rule: `for` is a word of Rust, "Arduino" named a language, and every other word was one that people ask with. The same rule had answered "can I use Rust for this" with the loop, too.

## 2. Why no measure had shown it

Lia had been measured with other people's questions, and that is right: 1,991 of them in [study 32](32-what-people-ask.md), and two sealed sets of wishes. But those people ask about boards, parts and Rust. The questions
in her memory come from a language model that was told to be a student with a board on the table. So the notes about the window have next to nothing in it:

| Note | Questions in her memory that point to it |
|---|---|
| Ports | 930 |
| The speed of the serial monitor | 782 |
| Who I am | 14 |
| Light or dark | 4 |
| Leaving a lesson | 3 |

And 29 things in the window had a sentence of their own in a list of words, and no note. The search by meaning looks through notes, so it could not find them.

> A set of questions from outside says how good an assistant is at what everybody asks. What only its own users ask has to be written by somebody who sits down in front of it.

## 3. What was done, and what each step brought

A set of 40 new questions was written before each step was looked at. They are not the same sets, so the lines are not to be compared to a hair.

| Step | Set | At once | Right |
|---|---|---|---|
| 7 new notes, and word patterns for them | 1 | 17 of 40 | 16 |
| word patterns for 48 things of the window | 2 | 20 of 40 | 15 |
| the 29 things made notes, 638 questions taught to her memory | 3 | 12 of 40 | 12 |
| the small judge | 4 | 26 of 40 | 23 |
| 230 questions more, most of them for notes that had none | 5 | 29 of 50 | 26 |

**Sets 4 and 5 were also given to the program of that morning: 22 of 90 at once, 18 right. Now it is 55 of 90, 49 right.**

What the steps say:

- **Word patterns are right and see little.** Of 829 questions written later they knew 119, and 105 of those rightly. They stay as a net below the judge.
- **The memory finds the note, and dares not say it.** With 638 new questions the right note stood first in about 30 of 40. But a net and a judge decide whether the first is sure enough
  ([study 31](31-lia-weighs-the-signs.md)), and both had learned from questions about electronics. When these are asked about a window, they are modest and wrong at once: of 173 they were sure of, 123 were right.
- **A judge that knows one subject only is enough.** The encoder gives 384 numbers for a question. For each of 99 notes one line through those numbers is learned, one more line for "none of these", and a softmax
  over all hundred.

## 4. The small judge

| | |
|---|---|
| Learns from | 1,711 questions written for it, 2,052 older ones about the window, 2,068 that the notes declare, and 16,000 about other things for "none" |
| Learns from its mistakes | 1,698 of 44,342 further questions about other things were taken for the window by the first line, and are taught as "none" |
| Size | 42,893 bytes, a number in one byte |
| Time to learn | about two minutes on a laptop, without a graphics card |

Left out in turn, a fifth at a time, the 1,711 questions come out so:

| It speaks from | It speaks to | of those right | questions about other things it speaks to, of 15,000 |
|---|---|---|---|
| 0.30 | 64 of 100 | 85 of 100 | 91 |
| **0.45** | **53 of 100** | **90 of 100** | **70** |
| 0.60 | 39 of 100 | 95 of 100 | 33 |
| 0.70 | 30 of 100 | 96 of 100 | 16 |

It is heard after the net and the judge of Rounds 20 and 21, and it speaks only when its note is more likely than "none of these". Where they are not sure, 0.45 is enough, and 0.3 where they put the same note first. A note they were fairly
sure of has to give way to 0.6, and one they were very sure of does not give way at all. That last rule came from the 600 common questions: "need the csv" and "help why serial monitor print nothing" had been lost to it for an hour.

The way is not new. SetFit [1] puts such a line on the numbers of a sentence encoder and gets far with eight examples for each subject. It also trains the encoder on them, which was not done here, because every other
answer of Lia hangs on that encoder. And a class for "none of these" with too few examples is known to be the weak point: with 250 of them the best system in [2] found 66 of 100 questions that were none of its business. Lia had
86,000 of them lying about, from every other subject she knows. That was the easy half.

## 5. What else was found on the way

- A note said "a whole project I do not write for you", three rounds after she had begun to write programs. **When something is learned, the texts that say it cannot be done have to be looked for.**
- She said of herself "so I never guess". She is wrong in about one of ten answers. It says now that she has notes, says when she has none, and asks when she is not sure.
- The crate that everybody names for the pins of a Raspberry Pi, `rppal`, was retired by its author on 1 July 2025. The note names `rpi-pal`, which goes on from it.

## 6. What this does not say

- The questions were written, and the replies read, by the assistant that wrote the notes. People who have never seen Liyab will use other words, and more of them will be about what goes wrong.
- Four in ten of these questions she still does not answer at once. In most of them the right note is among the ones she offers.
- Of 628 questions from forums, those of Rounds 9 to 13, the small judge spoke to five, and three of those were not its business ("What are the other IDEs for Arduino?"). It was taught those three subjects, in other words, and to hold its tongue where "none" is more likely.
- The sets are open now. `crates/liyab-core/evaluation/about-liyab.tsv` holds the 210 blind questions and the 90 of the newcomer with the notes that are accepted for each. Every verification asks them, and
  they guard only: what was taught after set 5 was taught with them in sight. She answers 251 of the 300 at once today, offers the right note for 47, and has nothing for 2.

## 7. For whoever repeats it with another assistant

Rami, Vibi and VIBE have windows of their own, and the same hole.

1. Sit down as somebody who has just installed the program, and write 40 questions in ten minutes. Ask them before you change anything.
2. Give every button and every panel a note. A list of words is not found by meaning.
3. Write 15 to 20 questions for each, in fragments, in long sentences, in the English of a second language.
4. Learn one line for each note on the numbers of the encoder you have, with everything else the assistant knows as "none of these". Let it learn a second time from what it took by mistake.
5. Write another 40 questions before you look, and only then say how good it is.

`python docs/research/round24/in_window.py CHECKER` does step 4 and prints the table above.

## Sources

1. L. Tunstall, N. Reimers, U. E. S. Jo, L. Bates, D. Korat, M. Wasserblat, O. Pereg: *Efficient Few-Shot Learning Without Prompts*. 2022. [arXiv:2209.11055](https://arxiv.org/abs/2209.11055)
2. S. Larson, A. Mahendran, J. J. Peper, C. Clarke, A. Lee, P. Hill, J. K. Kummerfeld, K. Leach, M. A. Laurenzano, L. Tang, J. Mars: *An Evaluation Dataset for Intent Classification and Out-of-Scope Prediction*.
   EMNLP 2019. [arXiv:1909.02027](https://arxiv.org/abs/1909.02027)
