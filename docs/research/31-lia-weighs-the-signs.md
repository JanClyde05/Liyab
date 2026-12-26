# 31. Lia weighs the signs, asks back, and knows her lessons

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 20, 22 to 25 December 2026

[Handbook](README.md) | [The files of the round](round20/README.md) | [Study
30](30-what-goes-wrong-and-how-it-is-said.md) | [How it is built](../DESIGN.md)

![What Lia does with a question nobody had read](../pictures/lia-round20.png)

## In short

- After nineteen rounds Lia was right when she spoke, and she hardly spoke: on questions about the course she answered
  about one in six and stopped at the rest, although for two thirds of those she had a note that would have helped.
- **The teacher.** A large language model read a question and a note together and said whether the note gives the
  thing asked. It graded 125,315 pairs. Its grades were set against 628 graded by hand, so that a grade stands for a
  share that helps. None of this model is in the program: what runs on the student's computer learned from its grades
  (knowledge distillation). "By hand" is [said more exactly in the handbook](README.md#who-graded-by-hand): one at a time,
  by the AI assistant that develops Liyab with its author, and not by a person.
- **The pupil** is a sentence encoder that was taught on the grades, 25,904 graded questions that lie beside a new one
  as neighbors, and a net of 2,961 numbers that weighs 35 signs. It gives the probability that a note helps.
- **Three replies in place of two:** she says the note, she asks which of up to three is meant, or she says that she
  has none and names what is nearest. A lesson that speaks of the thing stands beside them.
- **On 2,208 questions of people who never took part, sealed until the program was frozen:** 25 of 100 get a note that
  helps at once, against 12 before, and 59 to 71 of 100 get one at once or with one press, against 39 to 49. **The
  goal set beforehand was not met:** 29 answered at once and not 40, 85 % of them helping and not 90.
- That set was then opened and learned from. On a second one, 2,069 questions that start from people and not from
  lessons, 25 of 100 are answered at once, 87 % of those help, and **68 to 81 of 100 have help at once or one press
  away**, against 40 to 56 before.

## 1. What was asked

The owner asked for Lia to be made better by distillation, with the research that is public, and for what is wrong in
her answers to be found. [Study 29](29-lia-notes-that-say.md) had left her with 97 % right among the answers she gives
and 17 answers to 100 questions. This study is about the other 83.

## 2. What is known

- **A small model can learn from a large one** ([Hinton, Vinyals and Dean 2015](https://arxiv.org/abs/1503.02531)).
  For searching, the large one labels or writes the pairs and a small encoder learns from them: GPL ([Wang et al.
  2022](https://arxiv.org/abs/2112.07577)), InPars ([Bonifacio et al. 2022](https://arxiv.org/abs/2202.05144)),
  Augmented SBERT ([Thakur et al. 2021](https://arxiv.org/abs/2010.08240)).
- **Question to question finds more than question to answer** when a help desk is searched ([Sakata et al.
  2019](https://arxiv.org/abs/1905.02851)). Lia's notes declare the questions they answer for that reason.
- **A language model as a judge** agrees with people often, and has habits of its own ([Zheng et al.
  2023](https://arxiv.org/abs/2306.05685)). So its grades need people beside them. With a small part graded by hand,
  the mean of all its grades can be put right and given an honest interval: prediction-powered inference
  ([Angelopoulos et al. 2023](https://arxiv.org/abs/2301.09633)).
- **Asking back works when there is something to press.** On a search page people used a clarifying question with
  answers to choose from ([Zamani et al. 2020](https://arxiv.org/abs/2006.00166)).
- **Which pairs are graded matters:** those the pupil is unsure of teach most ([Settles
  2009](https://minds.wisconsin.edu/handle/1793/60660)).

## 3. The teacher

One call holds one note, word for word as a student sees it, and up to twelve questions. Grade 2: the note gives the
thing that was asked. Grade 1: the same subject, without it. Grade 0: something else, or it would mislead. With 39
questions in a call it lost its place and 25 grades; with twelve none is missing. Against 628 grades by hand:

| Sum of two passes | 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| Share that helps, by hand | 3 % | 18 % | 47 % | 88 % | 97 % |

It agrees with itself in 88.5 % and with the hand in 86.8 % (kappa 0.65), and it is the stricter of the two. The pupil
learned from these shares and not from yes and no.

**The questions** were written by the same model in the words of students of eighteen kinds, one kind in Taglish,
round the lessons and round the notes. **They are not questions of real students,** and every number below rests on
that. 2,382 questions that people really posted were kept beside them as a warning: on those everything is worse.

## 4. The pupil

**The encoder.** The one the program had was taught on the graded questions (900 steps, under two hours on a processor
without a graphics card). The note's own text then puts a note that helps first for 62 of 100 questions, 47 before.
What changed is stored as a difference of 4.9 MB (`training/encoder.delta`).

**The neighbors.** A new question is held against all graded ones. Those it helped speak for a note, those it did not
speak against it, each for less the further it is away. This is where most of the gain came from:

| Graded questions beside a new one | 0 | 1,629 | 3,259 | 6,519 | 13,038 | 22,572 |
|---|---|---|---|---|---|---|
| AUC on 1,008 questions kept out | 0.831 | 0.854 | 0.865 | 0.877 | 0.895 | 0.897 |

**The net.** 35 signs: how near the nearest question the note declares is and how far ahead of the next note, what the
note itself says, the neighbors, the words, and what the rules of earlier rounds hold against it. A straight line
through them reached 0.8728, five small nets side by side 0.8801. The line was the bottleneck and not the signs.

**Tried and left out:**

- **A second training of the encoder** on 14,944 questions, two hours: worse (0.8564 against 0.8663). Its way of
  teaching had not been held against the first one on the same data before the hours went into it. Averaging the two
  sets of weights ([Wortsman et al. 2022](https://arxiv.org/abs/2203.05482)): 0.8654.
- **Comparing word by word** without training ([Khattab and Zaharia 2020](https://arxiv.org/abs/2004.12832)): 0.002
  more. A small judge on the pieces the encoder has read already (after [Humeau et al.
  2020](https://arxiv.org/abs/1905.01969)): 0.8848 against 0.8801.
- **A second network that reads question and note together** (a cross-encoder, trained on 12,355 pairs in an evening):
  with the other signs 44 instead of 38 of 100 answered at 90 % helping, on questions kept out. It costs 23 to 45 MB
  and a night of training on all pairs, so it waited. [Study 32](32-what-people-ask.md) takes it up.

## 5. Three replies

From 0.74 on she says the note. From 0.45 on she asks: "Which of these do you mean?", with up to three notes to press
and "None of these". Below that she says that she has no note, and shows what is nearest. A question the note declares
itself, or "what is a servo" for the note that goes by that name, is said without weighing. What she is asked in
Taglish is read as English first, and a word is only put right when it is a slip of the keys: "unable" had been read
as "enable" and "could" as "cold", in one of ten questions that people posted. The nearest word that is used more
wins, as in [Kernighan, Church and Gale 1990](https://aclanthology.org/C90-2036/).

**What nobody had a note for.** Of 10,500 gathered questions 26 of 100 had none that helps. They were laid together by
nearness, and what came up again and again was written by hand: 103 notes on the first day, and 18 of 100 were left.

## 6. The first sealed set

2,208 questions of ten people and a prompt that had not been used, saved unread, 430 more left out because they stand
word for word in what was taught. The program, its bars and the way of judging were written down first, with their
SHA-256 ([ledger](round20/ledger.json)). 120 of the notes she said were graded by hand, blind, before the teacher saw
any.

| | Released | This program | Goal |
|---|---|---|---|
| Answered at once | 15.8 % | 29.4 % (27.6 to 31.3) | 40 % |
| Of these give the thing asked | 78.7 % | 84.9 % (77.9 to 91.8) | 90 % |
| A note that helps at once, of all questions | 12.4 % | 25.0 % (22.5 to 27.7) | |
| Asks which is meant | | 42.9 %; one helps in 62 to 77 % | |
| Stops | 82.2 % | 25.7 % | |
| At once or one press away | 39 to 49 % | 59 to 71 % | |

By hand 99 of the 120 give the thing asked, 18 are on the subject without it, and 3 are about something else. The
pairs of numbers are the two passes of the teacher: both say yes, or one of them.

**Why 85 and not 90.** The questions that had been kept out until then came from the same prompts as the taught ones,
and on them the bar of 0.74 gave 90 %. Other people ask other things in other words. **A test set from the source of
the training set flatters, even when no question is in both.** This is the one thing to take from this study into
another project.

## 7. The lessons know what the notes do not

The stops of that set were read. What is a reed switch, how do I use the plotter, what happens when I push to a full
Vec: no note, and a lesson that says it in one step. So the 2,453 steps of the 405 lessons were put into the numbers
of the encoder, and the teacher graded the nearest ones for the 1,514 questions that had not been answered at once.

| | A note that is shown helps | With the first lesson beside it |
|---|---|---|
| She asks which is meant | 62 to 77 % | 80 to 88 % |
| She stops | 30 to 51 % | 55 to 68 % |

- **The nearest step, read out as an answer, gives the thing in 28 of 100; the lesson it stands in teaches it in 50.**
  A step is a piece of a demonstration. Rounds 14 and 16 had read steps out and found 2 of 12 and 10 of 20 helping.
  Now the lesson is offered, and opens at the step.
- **How sure she is** comes from a line through eight measurements, fitted on 12,035 graded pairs: how near the step
  is, how far ahead of other lessons, how many of the telling words of the question the lesson uses, how good the best
  note is. AUC 0.75. From 0.4 on she says that a lesson speaks of it (right in 73 of 100 stops); from 0.3 on it stands
  among what she offers.
- **Questions written for every step** (7,183, after [Nogueira and Lin 2019](https://arxiv.org/abs/1904.08375); those
  the step does not answer thrown out, after [Gospodinov et al. 2023](https://arxiv.org/abs/2301.03266)) brought 0.001
  of AUC. A learned turn of the question's numbers was worse on lessons that were kept out (0.62 against 0.66 first).
  Both are left out: the step's own words are enough.

41 more notes were written for what the set had asked in vain, from the plotter to the night before a project defense.

## 8. The second sealed set

What came after the first set, a bar of 0.35 for asking back, the lessons, 61 notes, 4,000 more graded questions, was
chosen on that set and proves nothing there. So a second one had been collected the same night: ten other people in
fourteen situations, no titles of lessons in the prompt. 2,203 questions, saved unread, 134 of them left out because
they stand word for word in what was taught. The program was frozen, what was expected was written down, and three
programs were asked the same 2,069 questions.

| | Released | 24 December | This program | Goal |
|---|---|---|---|---|
| Answered at once | 9.4 % | 22.7 % | 25.1 % (23.2 to 27.0) | 40 % |
| Of these give the thing asked | 82 % | 88 % | 87 % (81.5 to 93) | 90 % |
| Asks which is meant | 0 | 46.7 % | 59.9 %; one row helps in 70 to 86 % | |
| Stops | 89.5 % | 29.2 % | 13.6 % | |
| At once or one press away | 40 to 56 % | 64 to 76 % | **68 to 81 %** | |
| Of what is not said at once, one press away | | | **62 to 79 %** | 50 % |

By hand, blind and before the teacher: 105 of 120 give the thing asked, 13 are on the subject without it, 2 are about
something else. Expected were 25 to 30 at once, 83 to 87 % of them helping, and 65 to 75 at once or one press away.

- **One of the three goals is met:** half of the rest one press away. 40 at once is not (25), and 90 % helping is not
  shown.
- **Questions that start from people are harder than questions that start from lessons,** for every program: the
  released one falls from 15.8 to 9.4 at once, this one from 29 to 25.
- **The lesson earns its row.** Without it the rows of a choice help in 60 to 82 %, with it in 70 to 86 %.
- **Thirty replies were neither a note nor a choice, and seventeen of those were plainly wrong.** Eleven people wrote
  "my code shows an error on line 12" and got the words of the debugger about a line the run had not come to. The
  released program does the same. No measure of notes sees such a rule, only questions of strangers do. They are
  mended in [study 32](32-what-people-ask.md), which begins with this set.

## 9. What this does not show

- The questions are a language model's. How often real students ask what is in the notes is not known. The app keeps
  the questions she had no note for on the student's own computer, and whoever sends them helps most.
- One reader graded by hand, and wrote the notes too: the AI assistant that develops Liyab with its author, a language
  model itself, though not the one that teaches. No person has graded a sample yet. (Until 26 December 2026 this line
  said "one person". That was wrong.) The teacher and the writer of the questions are one model, and may share a taste.
- "Helps" means that the note gives the thing that was asked, or its main part. Whether a student learns more from it
  was not measured.
- The notes on boards other than the ESP32 rest on datasheets. The lines of every note build for an ESP32-C3, a Pico
  and a Blue Pill, and were not run on the last two.

## 10. For another project

1. Grade pairs, not questions: "does this answer give the thing asked" is a question a large model judges well, twelve
   at a time, and 200 graded by hand show how far to trust it.
2. Grade what the pupil is unsure of, and keep the graded questions in the program as neighbors. They were worth more
   than a longer training.
3. Take the test set from other people, another prompt, another list of subjects. Freeze first, by hash. Grade a part
   by hand before the machine does.
4. Give the pupil a third reply. Asking which of three is meant turned more stops into help than any training did.
5. Look at what it stops at before training again. Here the answer was in the lessons all along.
