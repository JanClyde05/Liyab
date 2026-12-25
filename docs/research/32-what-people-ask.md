# 32. What people ask

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 21, 25 December 2026

[Handbook](README.md) | [The files of the round](round21/README.md) | [Study 31](31-lia-weighs-the-signs.md) |
[How it is built](../DESIGN.md)

## In short

- Nearly everything Lia had learned from were questions that start from the titles of lessons. So a language model was asked to type as eighty-eight
  people would, a farmer with a fish pond and an engineer who comes from C, and one question in four had no good note. **176 notes** were
  written for those. She has 811.
- **A second network reads the question and the note together.** It is a file of 23 MB, was taught on half a million of the teacher's grades,
  and learned on a graphics card from 2017. Of six people who were kept out of everything 54 questions in 100 get a note at once with 90 % of
  these notes helping, and 46 of the second sealed set, which is open. Without it they are 46 and 38.
- **The bank of graded questions is full** at about eighty thousand. Another 39,259 brought nothing.
- **What the program knows it looks up:** which pin is free, where ground is, which error is on line 12. No note can say that.
- **She stops at what she is not for.** To questions about mangoes, parcels and broken phones she offered three notes in 28 of 100 cases,
  and now in 18.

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
questions, each pair of a question and a note graded twice:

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

| At once with 90 % helping | Six strangers | Second sealed set, opened |
|---|---|---|
| the net alone | 46 | 38 |
| with the judge, after 246,000 grades | 53 | 46 |
| with the judge, after 500,000 grades | 54 | 46 |

The line was fitted on some of the people and measured on the others. The last quarter of a million grades brought little, and neither did
the average of two judges, nor a net taught on questions outside the bank: networks of this size have learned what these grades can teach.
What is left to win is large all the same. An all-knowing reader of the first note would say it to 77 and 80 of 100 with 90 % helping,
and one that may pick among the first four to 92 and 98.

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
([the list](round21/astray-by-hand.tsv)). Within the subject it agrees with a reader in 87 of 100. Outside of it a grade that says yes is
wrong three times in four.

| Of the 680 | she says a note | asks which is meant | stops |
|---|---|---|---|
| before she had seen any | 2 % | 28 % | 70 % |
| with 1,415 others in the bank, the net, the judge and the line | 1 % | 18 % | 81 % |

It costs nothing elsewhere: the numbers of section 4 are the same with and without them.

## 7. The third sealed set

This text was written before that set was opened. The program, its bars, the way of judging and what is expected are written down first
([ledger](round20/ledger.json)), as for the two sets before it. What came out is added here afterwards.

## 8. What this does not show

- The questions are still a language model's, and so are the grades. The people are its idea of people.
- The six strangers were asked in situations that the bank knew. The sealed set was not.
- Nobody who speaks Bisaya has read what is made of it yet.

## 9. For another project

1. Ask as many different people as you can think of, and then let the model think of others. Keep a few out of everything: they
   choose the bars.
2. Before you train longer, put more graded questions beside a new one, and measure both.
3. Look what is in the computer. An old graphics card is worth more than a new idea.
4. What a machine can look up, it should look up. No amount of notes knows which pin is free.
