# 37. A question goes on: what the second question means

Liyab IDE | Created by Jan Clyde T. Talosig | Study at the end of Round 25, 28 December 2026

[Handbook](README.md) | [The files of the round](round25/README.md) | [Study 36](36-what-nobody-outside-asks.md) |
[How it is built](../DESIGN.md)

## In short

- **Nobody says the name twice.** "How do I use a servo?" "Can I use two?" "Why does it shake?" "Give me the full code." Until Round 25 Lia saw the answer before and not the question before, and every second one of
  these was lost.
- **Two things are asked for, and they want two ways.** Something of what was just said (more of it, shorter, the whole program, the wires): a small judge knows 27 such wishes. And something new of the same thing: the
  question is read by itself and behind the one before it, and the surer reading is taken.
- **What a thing is asked next is nearly always the same.** How many can I connect, how far does it reach, does it need its own power, it does nothing. So the usual ones stand in a table under their thing, and a question
  is compared only with the dozen of its own thing and not with a thousand notes. This brought more than everything else.
- **On 120 second questions in the words of students,** which nobody had read before the program was frozen, Lia was right at once in 30 before the round and in 74 with it. She was wrong in 36, and is in 14.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)). It made the program, chose the rules that drew the test questions, and graded the replies.

## 1. How it was found

By talking to her for longer than one question. Ten short talks were typed in on 27 December. "How do I use a servo" was answered well. "Can I use two" got a note on two boards at the same time. "Tell me more" got
a program that asks whether a number is above 75, because `more` is a word of comparing.

All tests before had single questions in them. So had the tests of others that were read for this project: they are made of questions that stand by themselves, because those are easier to collect.

## 2. What others found out

| Source | What it says | What was taken from it |
|---|---|---|
| Voskarides and others, [Query resolution for conversational search with limited supervision](https://arxiv.org/abs/2005.11723), SIGIR 2020 | A question that goes on is best completed with single words of the talk before it, and a classifier can choose them | The name of the thing goes in the place of "it" |
| Lin and others, [Multi-stage conversational passage retrieval](https://arxiv.org/abs/2005.02230), TOIS 2021 | Words of the talk help when the question alone finds little, and how well it finds can be measured first | Both readings are asked, and the surer one is taken |
| Mo and others, [Learning to relate to previous turns in conversational search](https://arxiv.org/abs/2306.02553), KDD 2023 | Not every turn before belongs to a question. Adding one that does not belong does harm | A question that stands by itself is left alone |
| Qu and others, [Analyzing and characterizing user intent](https://arxiv.org/abs/1804.08759), SIGIR 2018 | What people want next falls into few kinds, and after "that did not help" they give more details | A judge for the wishes, and a second guess after "that is wrong" |

They rewrite the question with a language model. Lia has none, and needs none here: she has the question before, in the words of the student, and a list of the things she knows.

Of the million talks in WildChat 41 of 100 go on after the first answer. What people type next was counted in two collections of real talks. In OpenAssistant (Apache-2.0) there are 18,515 second and later questions in English. 9,490 of them are short, and 739 different short ones name nothing at
all: "keep going", "shorter please", "and in simple words". WildChat (ODC-BY) added some hundred. StudyChat, talks of students of computing, would have fitted best, but may only be read on request, so it was not used.

## 3. What was made

1. **What was asked stays with the answer** (`tutor/conversation.rs`). Each answer knows its question, what it went on from, and which notes were said. Under "You asked" the window shows "goes on from ...", so nobody has to guess what
   she took it for.
2. **A small judge for 27 wishes** (`answers/goes-on.bin`, 12 KB): more, simpler, shorter, an example, the whole code, each line, why, the wires, the parts, another pin, faster, slower, and others. It is made like the judge of
   [study 36](36-what-nobody-outside-asks.md), from 1,721 phrases. Each wish has an answer that is worked out and not looked up: the lines with longer waits, the pins of the other board, what each line does.
3. **Two readings.** "Can I use two" is asked by itself, and as "how do I use a servo, can I use two". How sure each is comes from the same scale. A question that names nothing counts little by itself.
4. **The table of what is asked next** (`answers/next.toml`, `tutor/next.rs`): 374 usual questions about 83 parts and 29 topics when this was measured (426, 100 and 31 at the end of the round), each in two to twelve ways. 220 of them have words of their own, and the others lead to a note that was
   there. The same table answers a question that names the thing: "how far does a PIR sensor see" becomes "how far does it see".

### Why the table works where the notes did not

The notes were searched for "how far does it see, PIR sensor". Among a thousand notes there is one on how far ESP-NOW reaches, one on LoRa, one on Wi-Fi, and each is near. Among the dozen questions of a motion sensor there is one on
how far, and nothing else that is near it. The numbers of the encoder say so clearly: the right one mostly comes to 0.7 and more, and a wrong one mostly stays below 0.65.

> When the subject is known, compare only within the subject. It costs nothing, it needs no training, and it turns a question that was hard for a search into an easy choice.

## 4. What it brought

Every set was asked with the program frozen, and read after that. The first three were written for the round, and the last two were drawn by a rule from what others wrote.

| Set | | right at once | offered | on the subject | wrong |
|---|---|---|---|---|---|
| 80 pairs, first set | before | 19 | 20 | 6 | 35 |
| | with the judge and the two readings | 39 | 16 | 6 | 19 |
| 80 pairs, second set | before | 20 | 18 | 8 | 34 |
| | the same program, after it had learned from the first set | 35 | 15 | 8 | 22 |
| 120 that name nothing, from real talks | before | 28 | 3 | 15 | 74 |
| | with it | 73 | 1 | 20 | 26 |
| 100 titles of a forum, with "it" for the name | before | 8 | 26 | 7 | 59 |
| | with the table | 27 | 15 | 23 | 35 |
| 120 in the words of students, with "it" for the name | before | 30 | 29 | 25 | 36 |
| | with the table | 74 | 17 | 15 | 14 |

The titles of the forum are the hardest: they are no sentences ("it module stops working when blinking"), and most are about one library of Arduino.

A question that has nothing to do with the one before must not be dragged along. 420 single questions were asked once alone and once behind another one: 10 came out differently, two of them for the worse, and the table changed seven more, one of
them for the worse.

## 5. What went wrong on the way

- **A word inside a word.** "Ilang" is how many in Tagalog. It also stands inside "kailangan", which is need. "Kailangan ba ng resistor" was read as a number, and the 600 common questions noticed it. Phrases are now only found as whole words.
- **A wish and a trouble are near each other.** "Make it move" and "it does not move" share their words, and the encoder puts them side by side. A wish no longer gets the answer to a trouble.
- **A thank you was heard as "it does not work"** in "That works! Thanks!". Thanks are now heard anywhere in a sentence, when nothing is asked besides.
- **A sealed file had numbers where the first questions should have been.** It was noticed when the replies made no sense. The first questions were drawn again, with the program still frozen.
- **The one who writes the questions knows the answers.** The first two sets were written by the assistant that wrote the program. On the set that was drawn from others the gain is as large, but only because the table had
  been filled in between. Whoever repeats this should draw the test questions by a rule from the start.

## 6. For another assistant

Rami, Vibi or any helper that answers from notes can take this over as it is:

1. Keep the question with the answer.
2. Collect what is wanted of an answer, and train the small judge on it (`round25/goes_on.py`). The phrases in `round25/acts.tsv` name no subject, so they fit any.
3. Write down for each thing what is asked next. Fifty lines for the ten commonest things are a good start.
4. Draw the test from what others wrote, freeze, and read.

What is still weak: a third question that goes back two steps, two things in one talk ("and the other one?"), and a question with a slip of the pen in the only word that counts.
