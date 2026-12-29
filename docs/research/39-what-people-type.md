# 39. What people really type

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 26, 29 December 2026

[Handbook](README.md) | [The files of the round](round26/README.md) | [Study 38](38-the-first-hour.md) |
[How it is built](../DESIGN.md)

## In short

- **The lists of the last rounds came from one head.** An AI assistant wrote them, mended the program and graded the answers. So this time nobody wrote the questions: a search box was asked what it suggests to a fixed list of beginnings, and that is what many people have typed before.
- **3,922 different questions,** dealt by a hash into three sealed lists of 100 and a rest to learn from.
- **On the first of them, before anything was mended for them, Lia was right at once in 52 of 100.** That is what the fourth list of the first hour had said, and not what the kind lists of a lab class had promised.
- **On the two lists that stayed sealed until the program was frozen she came from 54 to 73 of 100 right at once,** and from 24 to 17 wrong. Both were asked once.
- **People name a subject and stop.** "esp32 uart code", "raspberry pi pico timer", "what is pwm in arduino". Lia asked back which note was meant. A part that is named alone had its card since Round 22, and a subject had nothing.
- **What helped was the order of work:** read what is unsure, sort it by kind, write a rule or a table for the kind, and ask again only what was unsure.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

## 1. Where the questions come from

`round26/search_box.py` has 48 parts, 40 subjects and 50 words of Rust. It puts them into beginnings such as "why is my ... ", "how to connect ... to esp32", "rust ownership ", and asks the search box of a large search engine, set to English and the
Philippines, what it suggests: 674 beginnings, one a second, 4,458 suggestions. What is left out was written into the script before anything was fetched: shops and prices, files to download, other languages for the chip, and sites by
name. Suggestions that say the same words in another order count once.

Two well known collections were made the same way. WebQuestions took its questions from the suggestions of a search box
([Berant and others, 2013](https://aclanthology.org/D13-1160/)), and GooAQ gathered some five million of them for the same reason: they are short, plain and written by people who want to know
([Khashabi and others, 2021](https://aclanthology.org/2021.findings-emnlp.38/)).

The rest was ordered by a hash. Each list has 50 questions about parts, 30 about subjects and 20 about Rust, and at most three about one thing. The first digits of the SHA-256 of each list were written down before it was asked.

**What such a list is not.** It is no class. It holds the questions of people all over the world, half of them for an Arduino, and some that are none of Lia's business: a skillet of cast iron, a phone that does not know a finger, hair loss
(DHT is a hormone as well). Those stand in the lists, because nobody was to pick. They are counted apart.

## 2. What she said

| List | Read with | hers | right at once | offered | wrong | not hers: stopped, spoke |
|---|---|---|---|---|---|---|
| One, before the round | 88b | 90 | 52 of 100 | 23 | 24 | 6, 4 |
| Two, the program of Round 25 | 87p | 92 | 51 | 24 | 25 | 6, 2 |
| Two, sealed until 88i was frozen | 88i | 92 | **75** | 10 | 15 | 6, 2 |
| Three, the program of Round 25 | 87p | 88 | 57 | 20 | 23 | 12, 0 |
| Three, sealed until 88k was frozen | 88k | 88 | **72** | 9 | 19 | 10, 2 |

*Right at once* holds her best guesses too, where the guess is right. *Offered* means that she asks which of two or three is meant, and the right one is among them. Every grade stands beside its question and both answers in
[the files of the round](round26/README.md). Three questions of these two lists were answered worse than before, and each of the three shows a fault of the round: a row on a transistor that does **not** switch was given to "esp32 transistor
switch", and a new name of a part took "water level indicator" away from its project.

On whole sentences nothing much moved: of the 1,324 plain questions of study 38, 16 answers changed with the program that read list two, and two of them for the worse.

## 3. What people type, by kind

Of 3,622 questions of the rest, the program of Round 25 with the first change of this round said one thing to 1,690, had a guess for 337 and asked back at 1,595. All that was unsure was read and sorted. With the last program of the round the numbers
are 2,485, 264 and 873, and many of those 873 are about phones, cars and games.

| Kind | Example | What there was | What there is now |
|---|---|---|---|
| A subject and nothing more | "esp32 web server tutorial", "raspberry pi pico interrupt pins" | a choice of three notes | `answers/subjects.toml`: 153 subjects with 800 names. Each has the note that says what it is, one that shows how it is used, and others for "pins", "not working", "range", "speed" |
| What is it, what does it do | "what is a rgb led", "what does mpu6050 measure" | the words of its library, or a choice | the entry of the part, with a table |
| How does it do its work | "how does a dc motor rotate", "how does a 5v relay module work" | a choice, for the words beside the part | the same entry |
| What does it look like | "what does a flame sensor look like" | nothing | a line in that table, for 111 parts |
| The board beside a fault | "dht11 not working with esp32" | a choice | the board is left out before the question is compared |
| Without a board | "can ultrasonic sensor work without arduino" | nothing | rows for every kind of part |
| The pins of a bus | "esp32 uart pinout" | a choice; I2C alone was known | read off the board that is chosen, for SPI and the serial port as well |
| A word of Rust and one more | "rust hashmap get or default", "rust u8 to enum" | nothing near | 32 new words, 19 of them with lines, more names for the old ones, and for the rest the known word as a best guess |
| Things nobody had written on | FreeRTOS, a Google sheet, an e-mail, a game controller, the NO and NC of a relay, a hall sensor and metal | nothing | 14 notes, 70 rows, two parts, 183 more names for the parts |

## 4. Why a search by meaning is weak here

A question without its sentence is another question to a search by meaning. Penha and others changed the wording of the questions of two test sets and left their sense, and the systems found about a fifth less
([ECIR 2022](https://arxiv.org/abs/2111.13057)); questions with the small words left out are one of their kinds. Study 38 had met the same with the plainest questions about a named thing. So a rule reads what is a name and a few words of asking, and the
search by meaning reads whole sentences.

The search by meaning got one new job. The rows of "what is asked next" stand under the name of a part, and were found only by that name. Now each is spelled out with the names of its things, 14,700 short sentences, and searched by what it
means: "how do i convert gas reading to ppm" finds the row on MQ sensors. Where such a row came within 0.84 of a question, it was the right one in 14 of 16 cases, so it is shown as her best guess; between 0.76 and 0.84 in 13 of 23, so it only
stands among the choices.

## 5. What did not work

- **A guess that went before a card.** For some hours "esp32 servo motor" got a row on the power of a servo in the place of its wires. What is known by a rule goes before what is only near.
- **More names, more thefts.** Each new name of a part or a subject may take a question away from a note that was written for it. Of the first version, 14 notes were no longer found by their own first question. Now a subject gives way to a note that declares the very question, and a test
  looks at every note.
- **A known word of Rust is no answer to everything beside it.** As a guess it was right about every second time. It is not used any more for words that are too wide, such as crate, trait or string.
- **Numbers made in two places.** The sentences for the search are numbered by a script and read by the program, and for one build the two did not agree, because a part had got new names. A test caught it.

## 6. What is left

- She is right at once in about three of four such questions, and offers the right one in one of ten. That is not nine in ten.
- The lists are used up. The next measure needs other beginnings, and best of all a real class.
- What list three showed was mended after it was read. How much that helps nobody has measured.
- Questions that are none of her business get a choice of near notes, and seldom a plain "this is not about boards".
