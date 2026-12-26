# 32. What people ask

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 21, 25 and 26 December 2026

[Handbook](README.md) | [The files of the round](round21/README.md) | [Study 31](31-lia-weighs-the-signs.md) |
[How it is built](../DESIGN.md)

![What Lia does with a question nobody had read](../pictures/lia-round21.png)

## In short

- **People and not lessons were asked what they would type.** A language model wrote as eighty-eight people, and then as two hundred more.
  One question in four had no good note, and 176 notes were written for those.
- **A second network reads the question and the note together** before Lia speaks. It learned from half a million grades of a large language
  model, and is 23 MB in the program. Nothing of the large model is.
- **On 1,944 questions nobody had read** she says a note to 34 of 100 at once. The released program did to 4, the program of the day before to
  13. Every one of those notes was read by hand, and 75 of 100 give the thing asked, as many as before. So 25 of 100 questions get their
  answer at once, and it was 3. For another 32 the answer is among the notes she asks about.
- **The large model says 90 where the hand says 75.** The pupil had learned its teacher's weakness: it picks the very notes the teacher is too
  kind to. The numbers of sections 3, 4 and 6 are the teacher's, and flatter in the same way. ("By hand" is read one at a time, by the AI
  assistant that develops Liyab with its author. It is [no person](README.md#who-graded-by-hand).)
- **What a machine can look up, she looks up:** a pin of the board that is chosen, the error that is open. She reads Bisaya now, and stops at
  what the app is not for.
- **None of the three goals is met:** 34 at once and not 40, 75 % of these helping and not 90, and 48 of the rest one press away and not 50.
  [Study 33](33-who-teaches-the-teacher.md) goes on from the reason.

## 1. Where Round 20 had left her

On 2,069 questions of people who never took part, Lia had answered 25 of 100 at once, and 87 % of those answers helped
([study 31](31-lia-weighs-the-signs.md)). Two things stood out in what she did not answer. The questions that start from people were
harder than those that start from the titles of lessons, and nearly everything she had learned from started from titles. And eleven
people had written "my code shows an error on line 12" and got the words of the debugger: a rule that catches a question before the
notes do is seen by no measure of notes.

## 2. What is known

- **Questions written in the voice of many different people are more varied** than questions from one prompt
  ([Ge et al. 2024](https://arxiv.org/abs/2406.20094)), and still less varied than what people write
  ([Kambhatla et al. 2025](https://arxiv.org/abs/2505.17390)). So they widen a set, and they do not replace real users.
- **An assistant is asked things it is not for,** and its test has to hold them ([Larson et al.
  2019](https://arxiv.org/abs/1909.02027)).
- **A bar chosen on one kind of questions does not hold on another.** Chosen on a mixture of both, it holds better
  ([Kamath, Jia and Liang 2020](https://arxiv.org/abs/2006.09462)).
- **A network that reads question and answer together** judges better than one that reads them apart, and costs a reading for every
  answer ([Nogueira and Cho 2019](https://arxiv.org/abs/1901.04085)). A large model can teach a small one of this kind
  ([Sun et al. 2023](https://arxiv.org/abs/2304.09542), [Schlatt et al. 2025](https://arxiv.org/abs/2405.07920)).
- **Eight bits for a weight** are enough for such networks ([Zafrir et al. 2019](https://arxiv.org/abs/1910.06188)).

## 3. Eighty-eight people, and two hundred more

A language model wrote as forty people in twenty-eight situations: a farmer with a fish pond, a girl of eleven, a retired seaman, an
engineer who comes from C, somebody who is annoyed. That gave 20,161 questions. For one in four, 4,978, none of the first four notes
was a good answer. Laid together by nearness they made 160 groups, and the largest said what was missing: which pin to take,
something at a time of day, a grey button, registers, a flat line in the plotter, pumps and fans.

**118 notes** were written for them, then the same was done with forty-eight other people in thirty other situations. Again one
question in four had no good note, and they were others: setting a clock, time zones, learning without a board, which kit to buy, a
door lock, a fingerprint sensor, smoke. **58 more notes**, 811 in all. The need does not end, it gets rarer: of the newest questions
one in seven stands word for word among the older ones.

**What a new question lies beside is worth more than any training.** Six of the forty-eight were kept out of everything, 2,118
questions, each pair of a question and a note graded twice by the large model:

| In the bank | At once with 90 % helping | with 88 % | with 85 % |
|---|---|---|---|
| nothing of that gathering | 27.4 % | 32.7 % | 41.5 % |
| the other 42 people, in other situations | 31.8 % | 37.8 % | 48.6 % |
| the other 42 people, in the same situations | 38.8 % | 47.8 % | 59.0 % |

A net four times as large brought nothing. So two hundred more people were asked in a hundred and eighty situations that the model
thought of itself. Of their 53,099 questions 13,840 went into the bank, which held 79,217 then. The
other 39,259 were studied and graded like them and brought nothing: at 90 % helping 53.0 and 52.7 of 100 for the strangers, 45.9 and
45.9 for the second set, with the judge of section 4 at work. **At some eighty thousand questions the bank is full.** They taught the
judge instead, and stay out of the program. Two numbers share a byte now, so a question takes 196 bytes in the program and not
388, and no answer got worse by it.

## 4. A second reader

The signs of study 31 see that a note is about the same thing. They do not see that it leaves out what was asked. So a second network
reads the question together with each of the first four notes, ms-marco-MiniLM-L6-v2 with 22.7 million weights, taught on the
teacher's grades. A line weighs what the net says, what the judge says, and how far each puts a note ahead of the others.

| At once with 90 % helping, by the teacher | Six strangers | Second sealed set, opened |
|---|---|---|
| the net alone | 46 | 38 |
| with the judge, after 246,000 grades | 53 | 46 |
| with the judge, after 500,000 grades | 54 | 46 |

The line was fitted on some of the people and measured on the others. **Whoever reads "90 % helping" here has to read section 7 as well: by
hand it is some fifteen points less.** The last quarter of a million grades brought little, and neither did
the average of two judges, nor a net taught on questions outside the bank: networks of this size have learned what these grades can teach.

**Older questions can do harm.** Of the 140,000 grades that came next, 100,000 belonged to questions that start from the titles of lessons.
After those the judge was hardly better for the strangers and worse for the second set (AUC on the graded first notes 0.755 and 0.714,
before 0.751 and 0.729). After the 113,000 of the two hundred people it was the best of all (0.758 and 0.737).

- **It learned on the graphics card of the laptop,** a GeForce MX110 from 2017 with 2 GB. Nobody had looked whether there was one
  for three days of training on the processor. It is five times as quick, and the processor was free for other work.
- **Teaching it the order of the notes** as well (RankNet) brought nothing: 0.7428 against 0.7485.
- **It takes 23 MB** with one byte for a weight. Its answers move by 0.05 at the most, on a scale that goes from -5 to 5.
- **A reading takes a seventh of a second** on this laptop, on one thread. Four threads for one note were ten times slower as soon
  as the computer had other work, because they waited for each other. So each note has a thread, and the window goes on moving.

## 5. What no note can say

- **Pins.** One question in 25 is about a pin: "what is pin 5", "where is ground", "which pin for the button". The answer is read off
  the board that is chosen, and its map stands in the answer with the pin lit.
- **Errors by their line.** "Error on line 12" gets the error that is open, or the advice to press Verify first.
- **Bisaya.** Students in Mindanao and the Visayas text in Bisaya. 1,344 of their questions, written with the meaning beside them, gave 980
  words that are read as English now, as Tagalog has been since study 31.
- **Languages she does not read.** A question in Spanish or Indonesian went through as if it were English, and "calor" was read as
  "color". She says now that she does not read it, and offers what the names in it lead to.
- **Four things the serial monitor lacked,** which some 140 questions asked for: hold it, the time of a line, a file, clear it.

## 6. Questions that have lost their way

She was asked who invented the resistor, and offered three notes on LEDs and resistors to choose from. The sealed sets hold too few of such
questions to show it, and nearly everything she had learned from was asked in earnest. So 2,095 questions were written on purpose
([after Larson et al. 2019](https://arxiv.org/abs/1909.02027), who put questions without an answer into the test of an assistant), of twelve
kinds: rust on a car and a crate of mangoes, prices and parcels, broken phones, school essays, love, poems, a board that is only named in
passing. 680 were kept out of everything.

**The teacher is fooled by a word.** It called 366 of 9,958 pairs helping. All of these were read by hand, and 288 were wrong: "can I store my
mangoes in this crate" had been given the note on crates, "will I get a notification when it ships" the one on Bluetooth notifications
([the list](round21/astray-by-hand.tsv)). Within the subject it had agreed with a reader in 87 of 100. Outside of it a grade that says yes is
wrong three times in four. It was the first sign of what section 7 found.

| Of the 680 | she says a note | asks which is meant | stops |
|---|---|---|---|
| before she had seen any | 2 % | 28 % | 70 % |
| with 1,415 others in the bank, the net, the judge and the line | 1 % | 18 % | 81 % |

It costs nothing elsewhere: the numbers of section 4 are the same with and without them.

## 7. The third sealed set, and what the hand says

2,304 questions of other people in other situations had been gathered on the morning of 25 December and read by nobody. On 26 December the
program was frozen, and what it would be asked, how it would be judged and what was expected of it stood in the
[ledger](round20/ledger.json). 73 were doubles, and 287 stood word for word in what she had been taught. The other 1,944 were put to three
programs, once ([the set with every answer](round21/sealed-3.tsv)).

| Of 1,944 questions | Released | 25 December | 26 December | Goal |
|---|---|---|---|---|
| says a note at once | 3.7 % | 13.4 % | **33.7 %** (31.6 to 35.9) | 40 % |
| of these give the thing asked, by hand | 75 % (64 to 85) | 77 % (72 to 82) | **75 %** (72 to 78) | 90 % |
| the same, by the large model | 86 % | 88 % | 90 % | |
| **right at once, of all questions** | **2.8 %** | **10.3 %** | **25.3 %** (23.3 to 27.2) | |
| asks which is meant | 0 | 59.0 % | 53.4 % | |
| one of those notes is the right one, by hand | | | 59 % (53 to 65) | |
| stops | 94.7 % | 25.0 % | 10.6 % | |

First 120 of the 656 notes were read, blind, before the large model had graded one. 86 give the thing asked, which is 72 %; the large model gave the
same 120 a mean of 0.92. On the second set the two had been 0.02 apart. So everything that any of the three programs said was read, 742 notes in all,
and four notes each for 259 of the questions she asked back about.

**The pupil learned the teacher's weakness.** The judge learned from half a million of its grades and then chooses among the notes. So it chooses
the notes the teacher is too kind to, and what it chooses is no fair sample of what it was measured on. The rule is an old one: a measure that
becomes a target stops being a good measure. Two kinds make up most of the 165 notes that miss:

- **The question points at something nobody can see from here:** "it wont turn on now", "is this line turning the led on", "will this work with
  3.3v". A note on the subject looks like help, and is a guess.
- **A word is shared and the matter is not:** "why are the lines red in the editor" got the note on rust-analyzer in another editor, "how to get
  the average of my sensor readings" the one on weighing, "what is a float" the one on floating pins.

**She knows how sure she is.** Cut into eight parts by her own word, the notes she said are right in 94, 82, 79, 76, 78, 68, 62 and 60 of 100. A bar
that keeps nine in ten would let her speak to 7 questions of 100. There is something to win by judging better, and nothing by moving the bar.

Of the 38 replies that are neither a note nor a choice nor a stop (pins, sums, thanks, "press Verify first") four are plainly wrong when read.

## 8. What this does not show

- The questions are still a language model's. The people are its idea of people.
- One reader graded by hand, and wrote some of the notes: the AI assistant that develops Liyab with its author, and no person. Read again on
  another day some of the grades between "gives the thing" and "same subject" would fall the other way.
- What is right among the notes she asks about was read for 259 questions of the newest program, and for none of the older ones.
- Nobody who speaks Bisaya has read what is made of it yet.

## 9. For another project

1. Ask as many different people as you can think of, and then let the model think of others. Keep a few out of everything: they
   choose the bars.
2. Before you train longer, put more graded questions beside a new one, and measure both.
3. Look what is in the computer. An old graphics card is worth more than a new idea.
4. What a machine can look up, it should look up. No amount of notes knows which pin is free.
5. **Whoever is chosen by a grade has to be graded by somebody else.** Let a person read what the pupil picks, before a bar is set and before a number
   is written down.
