# 33. Who teaches the teacher

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 22, 26 December 2026

[Handbook](README.md) | [The files of the round](round22/README.md) | [Study 32](32-what-people-ask.md) |
[How it is built](../DESIGN.md)

![What Lia does with a question nobody had read: four programs](../pictures/lia-round22.png)

## In short

- **The judge had learned from half a million grades of a large language model, and picked the notes that model is too kind to.** It said that 90 of
  100 help; read by hand it was 75. So the teacher had to be asked in another way, and its word had to be fitted to what is read by hand.
- **Asked to be strict, the large model agreed with the hand no better than a coin. Asked to answer the question itself first and then to
  compare four notes, it reached an AUC of 0.71,** and a line over all signs, fitted on 2,652 pairs that were read, 0.92.
- **More of the same labels taught the judge nothing after the first 27,000.** What helped then was to look at what it can choose from: 48 plain notes that nobody had
  missed, because the kind grades hid the gap, and one sentence more in 18 others.
- **What a first course needs stands in no bank of questions that a model wrote.** Asked line by line, she knew 32 of 112 parts of the usual kits, 6 of 99
  words of Python and 31 of 170 facts of the boards. She knows all of those now, from tables, and works out twenty kinds of calculation.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).
- **Asked 1,991 questions that nobody had read, she answers 40 of 100 at once, and 90 of 100 of these answers give the thing that was asked.** The program
  of the same morning: 37 and 80. Where she asks back instead, one of her notes helps in 77 of 100 (section 10).

## 1. Why the pupil was worse than its marks

[Study 32](32-what-people-ask.md) ended with two numbers for the same thing. Of the notes Lia said to strangers, 90 in 100 helped by the
word of the large language model that had taught her, and 75 in 100 by the word of a reader who went through all 656 of them. On the set before, the
two had been two points apart. ("By hand" means here: read one at a time by the AI assistant that develops Liyab with its author, another language
model than the teacher. [No person has graded yet](README.md#who-graded-by-hand).)

In between the judge had come: the small network that reads a question and a note together. It had learned from half a million grades of the
large model, and then it chose among the notes. **So it chose the notes the large model is too kind to.** What a pupil picks is no fair sample
of what its teacher was measured on. Two kinds made up most of the wrong ones: a note that shares a word with the question and not the matter,
and a question that points at something nobody can see from here ("it wont turn on now"), where any note on the subject looks like help.

A bar cannot mend that. Cut into eight parts by her own word, the notes she said were right in 94, 82, 79, 76, 78, 68, 62 and 60 of 100. A bar
that keeps nine in ten would have let her speak to 7 questions of 100. She had to judge better, and for that somebody had to teach the teacher.

## 2. What is known

- **What is optimized against a stand-in for the truth leaves the truth behind.** The stand-in goes on rising while the real thing turns down
  ([Gao, Schulman and Hilton 2023](https://arxiv.org/abs/2210.10760)).
- **Language models that grade relevance are taken in by shared words** ([Alaofi et al. 2024](https://arxiv.org/abs/2501.17969)). Whether they
  may stand in for people at all is argued about: they put whole systems into the right order
  ([Upadhyay et al. 2024](https://arxiv.org/abs/2411.08275)), and a system that was built with such grades is flattered by them
  ([Clarke and Dietz 2024](https://arxiv.org/abs/2412.17156)).
- **Comparing is easier for them than grading** ([Qin et al. 2024](https://arxiv.org/abs/2306.17563),
  [Liusie, Manakul and Gales 2024](https://arxiv.org/abs/2307.07889)).
- **A person need not read everything.** A few hundred grades by hand in the right places mend a large number of cheap ones
  ([Takehi et al. 2025](https://arxiv.org/abs/2411.06877), [Egami et al. 2023](https://arxiv.org/abs/2306.04746)).

## 3. Ways to ask the teacher

The 656 notes that had been read by hand made a test for the teacher itself: which way of asking the large model tells the right ones from the
wrong ones? AUC is the chance that a right one gets the better grade. Tossing a coin gives 0.50.

| How the large model is asked | AUC against the hand |
|---|---|
| as before: a note, and a list of questions to grade | 0.56 |
| the same twice, the mean | 0.58 |
| it has to copy the words of the note that answer | 0.57 |
| it is told to be strict, with ten examples | 0.51 |
| one question and one note, five lines of thought first | 0.63 |
| the four notes together, and it picks the best | 0.65 |
| **it answers the question itself, then grades each of the four notes and names the best** | **0.71** |
| the same, together with how sure Lia was | 0.79 |

**Asking it to be strict changed nothing, and letting it compare did.** Alone with a note it finds something to like in it. With four notes
beside each other, and its own answer in mind, it sees which one says what was asked. One call serves four notes, so it is cheaper as well.

## 4. Labels fitted on what was read by hand

Even the best way of asking is wrong too often to learn from as it is. So its word became one sign among others: a line weighs what Lia's two
networks say, what the comparison says of the note and of the three beside it, and gives the chance that the note helps. The line was fitted
on 663 questions, 2,652 pairs, that were read by hand, and measured on others:

| Against the hand | AUC |
|---|---|
| the grade of the large model | 0.66 |
| Lia's judge alone | 0.83 |
| the line over all of them, on notes that were written later and that it had never seen | 0.92 to 0.93 |

On 1,010 pairs read afterwards, what the line called more than 0.8 was right in 96 of 100, and what it called less than 0.2 in 13. **36,910
questions were compared like that, most of them twice, in 73,000 calls.** Nobody can read a hundredth of that by hand. But it was two hours of
reading, and the line fitted on them, that made the calls worth something.

## 5. A reader taught in stages

The judge of Round 21 was taught on with those labels, an hour at a time on the graphics card of the laptop. Each stage was measured on the
same 528 questions of the third set, four notes each, all of them read by hand:

| | AUC | At once with 90 % helping | with 85 % |
|---|---|---|---|
| the program that was frozen for the third set | 0.802 | 7 % | 17 % |
| judge taught on 11,241 comparisons | 0.842 | 16 % | 21 % |
| and on the second wording of them | 0.861 | 17 % | 27 % |
| and the net learned from the same labels | 0.879 | 30 % | 40 % |
| and thirteen new notes (section 6) | 0.885 | 37 % | 43 % |
| and 9,625 comparisons more | 0.885 | 34 % | 44 % |
| and thirty-five notes more | 0.891 | 42 % | 50 % |
| and the net learned anew from a bank that the pupil had labelled (section 7) | 0.882 | 43 % | 51 % |
| and one sentence more in 18 notes (section 6) | 0.889 | 51 % | 62 % |
| and a judge taught on once more, with those sentences | 0.885 | not taken | |

The third set was open by then, so these numbers flatter, more so from the fifth row on: notes were written, and sentences were added, with its
failures in view. The fourth set of section 10 decides. (These 528 questions stand for 1,695 of the 1,944. For the rest something else than a note
answers, or nothing. Of all questions the share that is answered at once is about a sixth lower.)

**The sixth row is the one to learn from: more comparisons of the same notes taught the judge nothing.** What came next was not a longer
training. It was the question what she has to choose from.

## 6. The notes that kind grades had hidden

Of the 528 questions the first note helped in 58 %, and one of the first four in 74 %. For one question in four there was nothing good to
choose, and no judge mends that. The kind grades had never said so: by them nearly every question had its note.

By the strict labels 3,654 of 24,825 questions had none. Laid together by nearness they made groups, and the largest were not about anything
rare. They were the plainest sentences there are:

| What people had written, in many ways | How often |
|---|---|
| my upload failed | over 220 |
| which pin for the sensor | over 150 |
| why did my program crash | over 130 |
| is 5 volts too much | over 100 |
| how do I read a sensor | over 100 |
| a red line under my code (after section 7 of study 32) | over 370 |

Each had got a note that was near and beside the point, and the teacher had called it help. **48 notes were written for them.** They are built
and checked like the others, and 4,050 questions beside them were read by hand. With them the first note helped in 64 % and one of four in 80 %.

**After the missing notes came the missing sentences.** Of 16,325 notes that the net was sure of, 1,000 were clearly wrong, spread over many
notes. In many of them it was the right note, and it lacked one sentence: whether it is the wires or the code, what value a pull-up has, that some
boards have no BOOT button. 18 notes got theirs, and none may be longer than 460 letters. The large model had judged 1,269 pairs with those notes
before. It said "helps" of 592 of them then, and of 731 now.

## 7. The bank labelled by the pupil

What a new question lies beside weighs as much as any network ([study 32](32-what-people-ask.md), section 3). 52,074 of the 83,158 questions
in the program still carried the kind grades, and those had called 56 of 100 notes helping. Now the pupil labelled them: judge and net give each
note a number, and a line fitted on what had been read by hand of other questions makes a chance of it. That says 37 of 100. It is the old idea of
a pupil that becomes the teacher of the next one ([Xie et al. 2020](https://arxiv.org/abs/1911.04252)), with a reader in between who says what
its numbers are worth.

With the net as it was, the honest bank changed nothing. With a net learned anew from it (300,276 pairs, six minutes) the first note helped a
little more often, and the net without the judge gained most: 47 questions of 100 at once instead of 39, with 85 % helping.

A trap on the way: 6,892 questions had been compared, and yet their other notes, which nobody had compared, still had the kind grades. It was a
sixth of all the labels that said "helps". What found it was a list of every label that stood in none of the new label files.

**What did not help,** each tried on the same 528 questions:

- reading eight notes instead of four: another note came first in 12 of 528 questions,
- the average of two or three judges ([Wortsman et al. 2022](https://arxiv.org/abs/2203.05482)): AUC 0.885 and 0.884, and 0.885 without,
- a sign for "a teacher would have to ask back first", learned from 32,823 replies of the large model: the line gained nothing from it,
- more notes: the 11,787 questions that have none now are scattered. The largest group holds 92, and the 110 largest hold fewer than a
  quarter of them.

## 8. The rules that were older than the notes

Before a note is weighed, some fixed rules may answer: what a pin of the board can do, a sum, and the coach of the first rounds, who writes a
small program with the values out of the question. They were written when there were few notes, and nobody had looked at them since. A new
command sends questions through the rules alone, and it takes 29 seconds for the 125,057 questions of the bank (`liyab-check ask-each FILE
--by-rule`). They caught 1,689, and every one of those was read.

The pins were nearly all right. **Of the 605 that the coach caught, three in four had asked for no program and for no value.** "Can I enable
flash encryption after flashing once" got a lamp that flashes once. Now a question belongs to the coach only when something is to be done and the
values for it are there. An order without a value is asked back, unless a note answers it at once. Of the 605 he keeps 86.

**A rule that answers also hides the gap behind it.** 39 questions had asked what Vref is. There was no note on it, and no count had ever shown
that, because the coach had caught all of them and asked for a raw reading. It was the same with two lamps that blink at once (33 questions), and
with a lamp that goes on when it gets dark (20). The notes are written now. With those of the later search there are 890.

## 9. What no bank of questions shows

The bank is what a large language model thinks students ask. It writes people who sit at a table with a board. Among its 125,000 questions there
are 30 that ask what letters stand for, 4 about the words of Python, and hardly one that pastes an error. So it was turned round: **write
down what stands in a first course, on the shelf of parts, in the reference of Arduino, in the menus of the window and in the compiler, and ask
each of them in the plainest words there are.** Every list was asked first and mended afterwards.

| The list | Things | Known before | Known now |
|---|---|---|---|
| parts of the usual kits: how each is connected | 112 | 32 | 112 |
| and the code for each | 112 | 30 | 112 |
| things to make ("how do I make a line follower") | 190 | 23 | 185 |
| words of a first course | 204 | 156 | 203 |
| two things beside each other ("I2C or SPI") | 89 | 47 | 86 |
| words of the Arduino IDE | 74 | 25 | 74 |
| forms of Rust | 121 | 66 | 120 |
| words of C++ | 105 | 43 | 99 |
| words of Python | 99 | 6 | 99 |
| words of MicroPython | 47 | 2 | 47 |
| words of the usual libraries | 113 | 18 | 111 |
| Liyab's own window | 170 | 77 | 167 |
| lines pasted from the compiler, from cargo and from the boards | 118 | 68 | 118 |
| facts of the boards ("how much RAM does the ESP32-C3 have") | 170 | 31 | 170 |
| things to work out ("what resistor for a red LED at 5 V") | 52 | 3 | 51 |

The lists and the answers have one author, so the last column says only that nothing on the list is missing. It does not say how a stranger fares.
But the column before it was a surprise: she had learned from half a million graded pairs, and did not know "keyboard shortcuts".

**Many things of one kind want a table and not notes.** 121 parts with every leg on the pins of the board that is chosen, 95 projects, 257 words of
other languages, 80 things in the window, 25 facts of 15 chips from their datasheets, and twenty kinds of calculation that show each step. A table
is read by a rule, and a rule is right for all of its rows or for none.

**A list from the maker of a thing is better than one a teacher makes up.** The compiler explains 518 numbers of its own (`rustc --explain`). For 214
of them there are plain words now. The other 304 are told in the words of the makers of Rust, with an example that builds.

**Short words are greedy.** Each new rule was asked all 85,798 questions of the bank before it stayed, and what it took was read. "The program is
doing nothing" had got the empty block of Rust, and "my board will not flash" the size of the flash. In the end a rule takes a question only when
every word of it belongs to that rule, and it gives way to a note that names this very question as its own.

**The 600 commonest questions** are a guard now. A greedy cover of the 116,354 questions, by nearness of meaning, leaves 600 that stand for 21,581.
All her replies to them were read. 570 are answered at once and 27 asked back. For two she has no note, and one gets a lesson. `tools/verify.py` stops when a later
change loses one.

## 10. The fourth sealed set

1,991 questions of twelve other people in twelve other situations, collected on the morning of 26 December and read by nobody. The program was frozen at 19:20
that evening; what it is asked, how it is judged and what is expected of it stand in the [ledger](round20/ledger.json) (35 to 42 of 100 at once, 85 to 90 of 100 of
these helping), and the way of judging in [`judge_sealed_4.py`](round22/judge_sealed_4.py).

When this was committed for the first time, the four programs were still answering, and nobody had read a reply. Then everything that any of them had
said at once was laid on one heap: 1,386 pairs of a question and an answer, sorted by the answer, without a word about who had given it. All of them
were read, marked, and saved before the names were put back.

| Of the 1,991 questions | Released program | 25 December | 26 December, morning | **Round 22** |
|---|---|---|---|---|
| answered at once | 5.9 % | 14.3 % | 36.8 % | **39.9 %** (36.5 to 44.0) |
| of these, the answer gives the thing asked | 74 % | 80 % | 80.5 % (78.5 to 82.3) | **89.8 %** (87.8 to 91.9) |
| of these, it is about something else, or wrong | 13 % | 9 % | 5.6 % | **1.4 %** |
| right at once, of all questions | 4.4 % | 11.4 % | 29.6 % | **35.9 %** |

The numbers in brackets hold 95 of 100 draws in which not single questions but whole people were drawn anew, since twelve people asked all of them.
Against the program of the morning, question by question, the answers give the thing asked 9.3 points more often (7.2 to 11.7). The goals had been 40 and
90. Both numbers lie at the goal and neither lies safely above it.

**Where she asks back, the note is there.** Of the 847 questions Round 22 answered with "Which of these do you mean?", 200 were drawn and read: in 77 of
100 one of the two or three notes she offers gives the thing asked (71.5 to 82.5). 55 to 62 had been expected. So of 100 strangers 36 have their answer at once,
33 have it one press away, and 4 are told something that is not what they asked. For 16 she says that she has no note, and names what is nearest. Of
those, 100 were looked at afterwards, by the titles of the notes only, and 39 had a helping note under them.

**What missed.** Of 795 answers 81 did not give the thing asked:

- **the right note, and a sentence is missing** (36). "It says a semicolon is expected and I put one": the note tells what a semicolon does, and not
  that the missing one belongs to the line above. "Can I use else if for that", with a note that shows only else. "What is a baud rate", with a note
  that uses the word and never says what it is.
- **a word that stands for something else** (26). "How do I just force it to move" got the ownership of a pin. "I want it to stop if the number is too
  big" got the overflow of a number.
- **a question that points at something nobody can see from here** (19). "Why did it turn red."

The next round begins with these. The set is open now and measures nothing any more.

**A second reader is wanted.** One reader has graded all of this, and it is no person. [`second-reader.html`](round22/second-reader.html) is a page that shows sixty of
the answers, asks for one of three buttons, and says at the end how well the two readers agree (Cohen's kappa). It takes about fifteen minutes and sends
nothing anywhere. Until somebody has done it, these numbers are one reader's.

## 11. What this does not show

- **The hand is an AI assistant's**, the one that develops Liyab with its author, and the same that wrote the notes
  ([who graded](README.md#who-graded-by-hand)). It was blind to which program had answered, and not to its own style. A person who has never seen
  the notes would be stricter in some places and kinder in others. A sheet for that lies ready (section 10).
- **The strangers are written by a large language model** in the words of forty kinds of people. It is the best stand-in there is without users,
  and it is one. What real beginners ask is known when there are some.
- **The labels of the bank are half the pupil's own.** A pupil that labels its own bank can confirm itself in its mistakes. The line fitted by
  hand and the fourth set stand against that, and no more than one round of it was made.
- The bars were chosen on the opened third set. That is why the fourth set was kept closed until the program was frozen.
- Questions in Taglish are few in all these sets, and those in Bisaya fewer. Somebody who speaks them has not read the replies yet.

## 12. For another project

What to take along, for Rami, Vibi or a counter of cars, in the order in which it paid off here:

1. **Whoever is chosen by a grade has to be graded by somebody else.** As soon as a model learns from a teacher, that teacher's marks for it say
   nothing any more. Read 500 of its answers by hand.
2. **Let the large model compare, and let it answer first.** The same model on the same cases went from 0.56 to 0.71. Being told to be strict
   changed nothing.
3. **Fit a line between the teacher and the hand.** 2,652 pairs read by hand turned 73,000 cheap calls into labels one can learn from.
4. **When the reader stops getting better, look at what it has to choose from.** Here 48 notes and 18 sentences brought more than the last
   25,000 comparisons.
5. **Look for gaps with the strict grades**, never with the kind ones, and send every question past the old rules too.
6. **Hold the finished program against the laboratory** before anything else. Here it had silently put the judge aside, because one number in a
   file named another file. 31 instead of 39 in 100 was the only trace.
7. **Make the lists a teacher would make**, and ask the pupil every line of them: the parts on the shelf, the words of the course, the menus of the
   window, the errors of the compiler. A bank that a model wrote does not show what is missing there. Take a list from the maker of the thing where
   there is one.
8. **Ask every new rule all the questions you have**, and read what it takes. Then ask it the questions that the notes call their own.
9. Copy a figure from where it was written down when it was measured. Four figures of the table in section 9 were first written from memory, and
   all four were wrong.
10. Keep one set closed for the end, and write down what you expect before you open it.

