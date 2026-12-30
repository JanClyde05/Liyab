# 41. Why she misses

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 28, 30 and 31 December 2026

[Handbook](README.md) | [The files of the round](round28/README.md) | [Study 40](40-a-harder-search-box.md) |
[How it is built](../DESIGN.md)

The owner asked: "Identify why Lia's scores are failing, maybe the mathematical model had problems? The training method was incompetent? Dig
deeper why we can't get the score we want." This study is the answer.

## In short

- **Half of what she missed had never been written.** 142 misses on six sealed lists were read one by one. For 72 of them no note, card or table
  held an answer. In 38 the right one stood among the choices and she only asked back. In 21 another one was picked or none was found. In 11 a
  table or a rule took the question. With perfect finding she would have ended at 87 of 100.
- **There was a fault in the mathematics.** The net that decides had only seen notes that were graded many times. That no graded question lies near
  speaks against such a note, and says nothing about one that was written yesterday. Where an old note helps the net says 0.61, and where a new one
  helped it said 0.04. So the harder the work on new notes, the less she could use them. A second net, taught with grades hidden, says 0.62.
- **There was a fault in the method.** The teacher had only taught her to judge notes, and every answer was written by hand: 1,044 in 28 rounds. Now
  the teacher writes answers too, reads each one twice more with a strict eye, and what passes is stored: 57,509 answers, asked in 91,880 ways.
- **A question that somebody typed is worth five that a model makes up.** 13,500 typed questions reached further into a pool nobody had read than
  65,000 made to a list of subjects.
- **On whole sentences she knows and does not dare.** At 62 whole sentences of a class she asked back, and in half of them the first of her choices was the answer. Now she shows it, as
  her best guess, with the others below.
- **What it brought.** On sealed lists, right at once or as her best guess, of 100: search words 47 to 57, whole questions people typed 40 to 67, such
  questions with beginnings and things that were all new 22 to 41, sentences of a class 41 to 63. That is much, and it is not ninety.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

![Left: why she missed 142 questions. Right: right answers of 100 on sealed lists, before and now](round28/why-she-misses.png)

## 1. Reading the misses

Six sealed lists of the search box ([study 40](40-a-harder-search-box.md)), 551 questions that are hers, 409 right at once. The others, sorted by
what went wrong ([the table](round28/why-she-misses.tsv)):

| Cause | Misses | Points of 100 |
|---|---:|---:|
| Nothing was written that answers it | 72 | 13.1 |
| The right one stood among the choices, she only asked back | 38 | 6.9 |
| Written, but another was picked or none found | 21 | 3.8 |
| A table or a rule took the question | 11 | 2.0 |

So most of the gap is no matter of finding. And a round of work on one pool of questions had carried over to the next only where it was a table and not
a note: 53.9 on first contact with the first pool, 53.9 with the second, 67.5 with the third.

Where she speaks she is nearly there. Of 600 graded replies the notes that the judge picked were right 89.5 times of 100, tables and rules 88.3, best
guesses 59. Her certainty is honest. She has too little to be certain of.

## 2. A new note is cold

The net that decides ([study 31](31-lia-weighs-the-signs.md)) weighs 35 signs, and many of them say how near the graded questions lie which this note
helped, or did not help. It learned from 300,276 pairs of a question and a note. **In every one of them the note had graded questions beside it,** for
the graded questions are how the pairs were made. 46 of the 1,044 notes had never been graded and 156 had helped fewer than five questions: all of them
new. For these the net had one lesson only, that no neighbor means no.

This is the cold start of recommender systems, and the mend is known: hide what is known of an item in a part of the training, so that the net learns
to judge by what is left ([Volkovs, Yu and Poutanen 2017](https://proceedings.neurips.cc/paper_files/paper/2017/hash/dbd22ba3bd0df8f385bdac3e9f8be207-Abstract.html)).
180,372 pairs were added in which one note had lost its grades. On questions that were kept out:

| | First net | Taught with hidden grades |
|---|---:|---:|
| New notes: area under the curve | 0.802 | 0.918 |
| New notes: what it says where the note helps | 0.04 | 0.62 |
| New notes that pass the bar where they help, of 100 | 0 | 58 |
| Graded notes: area under the curve | 0.974 | 0.974 |

Put in the place of the first net it lost seven of 1,476 known questions, by chance as it seems, for the area is the same. So each has its own notes now:
a note with a history keeps the first net, a new one gets the second. Nothing was lost.

## 3. What the large model knows, stored

A note takes a quarter of an hour. The tail of questions is endless. The large language model knows most of that tail, and the program has to work without
a network and stay light. So its knowledge is written down beforehand. The pattern is PAQ ([Lewis and others 2021](https://direct.mit.edu/tacl/article/doi/10.1162/tacl_a_00415/107615/PAQ-65-Million-Probably-Asked-Questions-and-What)):
probable questions with their answers, looked up by likeness. It is small and quick, and it knows when it does not know.

The whole recipe, with every request to the teacher word for word, is [`round28/bank.py`](round28/bank.py). It needs no certain subject and no certain
model, so it can be used for another assistant as it stands.

| Step | What came of it |
|---|---|
| Answers written by the teacher | 48,700 |
| Right in both strict readings at once | 72 to 78 of 100 |
| Corrected by a reader, and right in two more | another 10 to 13 of 100 |
| Beside the question (yes or no, with examples) | 8 to 20 of 100 of the typed ones. Half of them were written better |
| Small Rust programs | compiled and run here. Kept when they print what the teacher said: some 1,900 |
| Read by me | 200 to subjects: 198 right. 100 to typed questions before the question of focus: 95. 86 at the end: 84 |

**What goes wrong with a strict reader.** One reading catches 20 of 28 planted errors, and what it lets through are mostly answers that contradict
themselves. A reader who gives grades from one to five gave 2,533 fives in 2,572. Asked "does this give what was typed for, yes or no", with six
examples, the same reader found exactly the weak ones. It also answered a Spanish question in Turkish, so a filter for tongues came after it.

**A second way of asking may ask for something else.** The teacher had been asked for another short way to type the same question. For "why is my ground wire sparking" it gave
"check ground", and for "how to set up esp32 on arduino ide" it gave "use board manager", which is an answer. 3,266 of 95,142 forms had lost the thing that the first one is about, or
were none. A rule takes them out ([`known_bank.py tidy`](round28/known_bank.py)).

**Which stored question is meant.** Of the nearest ones that lie at 0.95 and more, 86 of 100 ask for the same, and of those at 0.85 half. A small net
with 35 signs learned the rest from 29,106 pairs that the teacher had read twice. On questions of a pool that nobody had touched, what it says with 0.8
or more is right 90 times of 100, as it promises.

**Who speaks.** How often each kind of answer of hers was right was counted on 456 questions ([the table](round28/how-far-to-trust.tsv)). Cards with wires:
98 of 100. Sure notes: 89. Guesses: 60. The short sheets: half. So the bank may speak where she asks back, stops, guesses, or answers with one of the
weak kinds, and nowhere else.

## 4. How far a bank reaches

3,509 questions of the fourth pool, before anything of that pool was in the bank. The share that finds a stored question at 0.9 or nearer:

| The bank | Ways of asking | Reach |
|---|---:|---:|
| Questions to subjects, made up by the teacher | 64,924 | 10.1 |
| Questions as people typed them, pools one to three | 13,482 | 12.3 |
| Both | 78,406 | 19.1 |
| And a bulk pool of 3,300 other beginnings | 94,508 | 27.2 |

Each doubling adds six to eight points. So the way on is known, and so is its price: about three megabytes for ten thousand questions.

## 5. Whole sentences: she knows and does not dare

All this was measured on the words that people type into a search box. A student who talks to Lia writes sentences. So a list of 100 was made of them:
twelve made-up students with a project each, from the first idea to the last mistake. With the bank in place she came from 43 to 45 right at once, and
33 times she asked back with the right one among the choices.

Those asks were read again. **On two lists she asked "which of these do you mean" at 62 whole sentences. 31 times the first of her choices was the
answer, 7 times half of it, and most of the others had the right one below.** "How do I connect an LED to my ESP32 without frying it?" has the note on
an LED first, and she asked. Her certainty could not tell the two apart, for no question she remembers lies near a sentence with so much round it.
On 160 questions of made-up people it could: what she says with 0.78 and more was right in 40 of 48, and half right in 7.

Three things were changed.

1. **A long question is read once more by its heart** ([`tutor/heart.rs`](../../crates/liyab-core/src/tutor/heart.rs)). "What is the best way to handle
   errors instead of just panicking?" is "how to handle errors". The words that lead up to it go, and the clauses that only say why, when or for whom,
   and never what names the thing. Of 159 sentences she had asked back on, that made her sure of 13, and ten of these were right.
2. **At a whole sentence the first choice is shown, as her best guess,** with the words that it is one and with the others below it. Who writes a whole
   sentence has said what he means, and "which of these do you mean" is no answer to that. Two or three words still get the choice.
3. **What is stored must lie near a sentence** (0.8), for "how do I calculate the power budget to keep this running on a LiPo battery" had come to the
   energy density of such a battery.

A guess at "what are the steps for sewing a button onto a shirt" would be a note on a push button. So a line over the numbers of the encoder says whether
a sentence is of her world at all. It learned from 14,530 questions of students, makers and forums and from 5,429 of daily life. Of 120 sentences of daily
life, half of them with words like *board*, *pin* and *rust* in them, it lets 14 through, and it turns away 9 of 200 that are hers. Where a word stands in the sentence that is in none
of the stored questions, or in one, it has to be surer ("how do I connect my bell pod").

## 6. Made-up students are easy to please

The way on seemed clear: let the teacher write some ten thousand more sentences of students, with their answers. Before that was done it was measured what
they reach. The table shows how many of the asked questions find a stored one at 0.9 or nearer.

| Asked | Stored | How many | Reach |
|---|---|---:|---:|
| 210 sentences of made-up students | sentences of other made-up students | 4,947 | 6.7 |
| the same, both by their hearts | the same | 4,947 | 18.1 |
| 2,761 titles that people wrote in forums | the same, by their hearts | 4,947 | 0.5 |
| the same titles | the bank as it was | 78,913 | 2.6 |
| 1,500 whole questions that people typed | sentences of made-up students, by their hearts | 4,947 | 2.3 |
| the same | the bank as it was | 78,913 | 27.3 |
| the same | **other whole questions that people typed** | **1,321** | **26.5** |

**So a score on made-up students can be bought with more made-up students, and nobody outside would notice.** And 1,321 questions that people typed are worth
as much to others who type as the 78,913 ways of asking that the bank had, most of them made up or typed as names of things. The teacher is good at
answers. It is not good at questions, for it writes what a student ought to ask.

That turned the plan round. A search box was asked what it suggests behind the beginnings of whole questions ("how do I connect", "why is my", "can I use",
"is it safe to") before the names of some two hundred things ([`search_box_seven.py`](round28/search_box_seven.py)). They brought 23,173 new questions,
and 14,515 of them were hers. The teacher wrote 12,967 answers. 10,832 passed two strict readings, the question of focus and a third reading, and stand in the bank. Of 62 of
them, drawn by chance before that third reading, I found 56 right, 3 half right and 3 wrong ([the table](round28/bank-sample-two-graded.tsv)). With the first 7,866 of them, the share of
200 sealed whole questions that find a stored one at 0.9 rose from 21.5 to 48.5.

## 7. What it brought

Every list was sealed and unread until the program was frozen, and both programs were asked the same questions. The first four rows are of the programs with the first bank (93s and 93u),
lists 18 and 20 and the classes of 93y, and lists 19 and 21 of 94a, whose bank had been read a third time.

| List | Hers | Right at once, before | after | Offered, before | after | Wrong, before | after |
|---|---:|---:|---:|---:|---:|---:|---:|
| 12 and 13, search box, first contact with a pool | 180 | 91 | 103 | 19 | 15 | 70 | 62 |
| 14, the same pool, after the bulk pool went into the bank | 92 | 44 | 60 | 12 | 5 | 36 | 27 |
| 16, another pool, 40 of 100 none of hers | 60 | 20 | 26 | 12 | 11 | 28 | 23 |
| Class seven, whole sentences | 100 | 43 | 61 | 37 | 19 | 20 | 20 |
| Class eight, whole sentences | 100 | 41 | 63 | 39 | 20 | 20 | 17 |
| 18 and 19, whole questions people typed, the rest of the pool is in the bank | 126 | 50 | 84 | 13 | 8 | 63 | 34 |
| 20 and 21, whole questions people typed, new beginnings and new things | 101 | 22 | 41 | 20 | 9 | 59 | 51 |

"Right" counts what is said at once and what is shown as her best guess. On whole sentences most of the gain are guesses: she guessed at 93 of 200, and 60
of these guesses were right, 20 had the right one below, and 13 had nothing.
Class seven had been read for this very change, so class eight is the honest one of the two.

**What it costs.** She speaks more often at what is none of hers. On lists 18 to 21 there were 173 such questions, about headphones, diapers and a game that is called Rust. Before she answered
15 of them, and now 40, most of these as a guess. The search box is full of such questions, and the box in Liyab hardly will be. A sentence with a word in it that she has never read now has
to be surer, which took three guesses of 120 away and cost three right ones of 200.

## 8. What did not help

- **Ready made readers.** Two small models that were taught to say whether a text answers a question, one of 87 MB and one of 151, were held against
  207 graded pairs. Of two answers the first one puts the better in front 63 times of 100, and what Lia has now does so 80 times. A pair took it a second,
  and the larger one more than five on this computer, so it was stopped.
- **The mean of two readings,** the whole sentence and its heart: no better than the first alone (0.685 and 0.682).
- **Asking the teacher whether a note answers.** Even with seven examples, four of them a strict no, it said yes 72 times of 100 at the first four notes under a
  sentence, and at the fourth still 60. It can write an answer, and find a wrong number in one. Whether something on the same subject gives what was
  asked, it is too kind to say.
- **More notes by hand** move one pool and not the next (section 1).

## 9. How far it is to ninety

- With perfect finding the search box lists would stand at 87. What is missing for the rest is knowledge, and the bank grows with what people type.
- On whole sentences she stands at some 60, and in 20 more the right one is on the screen. A fifth is wrong or not there at all.
- What is known to work: questions that people typed, with answers that were read twice. Each doubling has brought six to eight points of reach.
- What is not known: whether a small language model of 400 MB and more would read a sentence better than her judge. Two of them had not in
  [Round 14](24-lia-declared-points.md), with the notes of that time. It would nearly double the program, so it is a question for its owner.
- **All grades are those of an AI assistant.** Before one of these numbers is used outside, a person has to read a part of them again
  ([a page for that](round22/second-reader.html), a quarter of an hour).

## 10. For Rami, Vibi and VIBE

1. **Read the misses before mending anything,** all of them, and sort them by cause. Half a day of reading said that the work of weeks had gone to the
   smallest of the four.
2. **Look what a new thing gets from an old model.** A model that learned from things with a history says no to everything new. It holds for a new note, a new
   kind of vehicle and a new camera alike. Hide the history in a part of the training.
3. **Measure the reach of your training questions into questions of real people** before you make ten thousand more. It costs an encoder and ten minutes.
4. **Let the large model write answers, and never the test.**
5. **Say how sure you are, and still show something.** A guess that is called one is worth more than a question back, once somebody has said all he has to say.
6. **Keep every function that made a file beside that file.** An evening went into writing three of them again ([`known_bank.py`](round28/known_bank.py)).

## Files

[The folder of the round](round28/README.md) has every list with its grades and what she said before and after, the scripts, the requests to the teacher word
for word, and how to run them again.
