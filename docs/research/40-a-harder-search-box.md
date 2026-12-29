# 40. A harder search box

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 27, 29 December 2026

[Handbook](README.md) | [The files of the round](round27/README.md) | [Study 39](39-what-people-type.md) |
[How it is built](../DESIGN.md)

## In short

- **A pool of questions flatters whoever has learned from it.** Study 39 asked a search box for the suggestions to 674 beginnings, and at its end Lia said one answer to 69 of 100 of them. So the box was asked again with 1,166 other beginnings. Of those questions the same program said one answer to 49 of 100. Before Study 39 it had been 48.
- **What was missing were kinds, and a kind wants a table and not a note.** "A vs B", "how do I test it", "it does not work", "can my board do this". Four tables and some rules answer them.
- **On four sealed lists she came from 53.9 to 74.7 of 100 right at once.** They hold 371 questions that are hers. 77 of them were not right at once before and are now, and none went the other way.
- **A word that she does not know makes it a guess.** Where a question names a part and has a word or two beside it that she has nothing on, she shows what she knows of the part and says that it is her best guess.
- **What nobody asks a search box can still be asked of her.** 660 phrases were made by rule out of the types and the deeds of Rust. She was sure of 67 of 100, and 77 new words closed the rest. On the sealed lists that did not show, because people hardly type such questions there.
- **A comment in an example is a promise, and now it is kept.** The lines of 216 words run on this computer in each verification, and what a comment says is held against what is printed.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

## 1. The same box, asked for other things

`round27/search_box_two.py` has 62 parts that the first script had not, other forms for the parts it had ("how to test ... with", "what is ... used for in"), subjects of a first course ("dma", "state machine", "boolean"), how things are done in Rust ("rust how to sort", "rust convert string"), and bare beginnings such as "can esp32" and "why is my arduino". The rule for what is no question for a programming tool was again written before anything was fetched. It got more words, because the first pool had shown what else goes by these names: telephones, cars, lavatories, games, films and medicine.

1,166 beginnings gave 5,334 questions that were not in the first pool. A hash dealt them into four sealed lists of 100 and a rest of 4,934 to learn from.

## 2. The first pool had flattered

What she *does* with a question can be counted without reading: she says one answer, she says her best guess, she asks which of two or three is meant, or she says that she has no note. Of 100 questions:

| Pool | Program | Questions | One answer | Best guess | Asks back | No note |
|---|---|---:|---:|---:|---:|---:|
| First | before Study 39 | 3,622 | 48 | 9 | 25 | 18 |
| First | after it had learned from that pool | 3,622 | 69 | 7 | 12 | 11 |
| **Second** | **the end of Study 39** | 2,487 | **49** | 9 | 20 | 22 |
| Second | after it had learned from this one | 4,934 | 79 | 8 | 7 | 7 |

The third row is the honest one. A whole round of work had raised the first number by 21 of 100, and a pool with other beginnings took nearly all of it away again. What had been learned were the questions of that pool, and only a little of what is behind them. The last row is as flattering as the second and stands here for the same reason: to show how far apart such a number is from the sealed lists below.

By the kind of question, the second pool with the program of Study 39:

| Kind | One answer of 100 | No note of 100 |
|---|---:|---:|
| Two things against each other: "a vs b" | 7 | 59 |
| How something works | 35 | 48 |
| How to test something | 36 | 13 |
| Something does not work | 37 | 26 |
| Everything else | 65 | 15 |

## 3. A kind wants a table

| Kind | Example | What there is now |
|---|---|---|
| Two things against each other | "bme280 vs dht22", "difference between relay and mosfet" | `answers/beside.toml`: 282 things, each with what it is and when to take it. `tutor/beside.rs` puts two or three of them under each other |
| Does it work at all | "how to test a relay with a multimeter", "keypad not working" | a line for 136 parts on how to find out. It is also her best guess where somebody says "not working" and nothing more |
| How a part works | "how does a capacitor work" | 139 entries, it was 111 |
| What a board can bear | "can arduino run on 9v", "how long can esp32 run on 18650" | `tutor/boards_asked.rs`: 19 more facts for each chip, 23 forms of question, and tables for the Uno R4, the Uno Q, the ESP32-CAM, the Raspberry Pi, the 8051, the PIC and a microcontroller as such |
| A word of Rust | "rust add item to vector", "how to append to a vector in rust" | 418 words, it was 289, and a plain form in which both of these say the same: "vec add" |
| A subject | "esp32 modbus rtu", "arduino traffic light circuit" | 231 subjects, it was 153 |
| A word of a first course | "what is a bus in a microcontroller" | 104 words and 78 pairs, it was 83 and 74, also where a board stands beside the word |
| A word that is not known | "how do surface emg sensors work" | the card or the entry of the part, as a guess |
| Another Rust | "how to clone hemp in rust", "can rust be removed from metal" | she says that she only knows the language |

**Why no notes.** 282 things make \(282 \cdot 281 / 2 = 39{,}621\) pairs. A note for each is out of the question, and a line for each thing is an evening's work. Of 50,000 questions that people asked a search engine in a year, 2.8 of 100 compared two things, and more than 65 of 100 of those want a reason and an opinion and no single fact ([Bondarenko and others, WSDM 2020](https://doi.org/10.1145/3336191.3371848)). So each line says what the thing is, and then when to take it. They also found that rules written by hand, with a classifier behind them, can know such a question without a single false alarm, if they may miss four in ten. That is the trade here as well: both sides have to be names, or the question goes on to the notes.

## 4. What she knows and what she does not

A question names a part, and beside it stands a word that no list has: *optical*, *ideaspark*, *in a dishwasher*. Until now such a question was compared by its meaning with a thousand notes, and mostly she had none. But what she knows of the part is still true. So where the part is certain, no note is near, and one or two words are not known, she shows the card or the entry of the part, says that it is her best guess, and puts what else came near below it.

The rule is narrow on purpose. It does not speak where a second part is named, where something is asked that the card does not say (a price, a case to print, a library), or where the unknown word makes another thing of the part: a piezoelectric sensor works otherwise than one of two films.

## 5. The forms of Rust, one by one

A search box only gives back what many people type. A student with a compiler in front of him asks for what he needs, and that may be `retain`, or the last value of an iterator. So a table was made by rule: the types of Rust (text, list, array, Option, Result, enum, struct, closure, trait, iterator and so on) times the deeds that belong to each. That gives 660 phrases such as "rust vector remove by value". Nobody had asked them, and nobody had learned from them.

| Before the new words | Of 660 phrases |
|---|---:|
| One answer | 67 of 100 |
| Best guess, mostly the note on the type as a whole | 25 |
| Asks back | 5 |
| No note | 3 |

A guess that shows the note on Option to somebody who asks for `get_or_insert` is not wrong, and it does not help either. 77 words were written, each with a few sentences and with lines that build, and some 470 more names went to words that were there. After that she was sure of 657 of the 660. That is no measure of her, since the words were written for this very table. It is a list that has been worked off.

## 6. What a comment promises

An example ends its lines with what they print:

```rust
println!("{:?}", levels.binary_search(&50));  // Err(3): it would stand there
```

The checker builds such lines for ten boards, and a wrong number behind the slashes builds as well. A student believes it. So `tools/run_words.py` puts the lines of every word that needs no board into one program, runs it on this computer, and compares 167 comments with what is printed. It is part of the first stage of the verification. On its first run it found one example that did not even build where it stands: inside `main`, the word `super` means the file and never the function.

## 7. What went wrong on the way

- **Names steal.** Every new name may take a question from a note that answered it well. The guard set of 1,476 questions with known answers found twenty such thefts in one evening. "What does the verify button do" was answered with how to test a button.
- **Two letters nearly answered everybody.** "ok" and "err" were on the list of names for Result for an hour. Whoever typed a plain "ok" would have been told about error handling.
- **"One I do not know" was said of plain words.** "Active vs passive buzzer" got "Buzzer, and one I do not know". A word that is English is no name of a part.
- **A small word is a big one.** "What is an Arduino used for" was answered with the `for` of Rust, "where is Arduino used" with its `where`, and "rust analyzer not running" with a new word called `not`. The last one was only seen on a sealed list.
- **A limit that is met by a hair.** A row that came within 0.841 of a question came within 0.840 when its numbers were worked out by the program and no longer by a script. The limit was 0.84.
- **The verifier would have stopped at its first stage.** Two answers had been read again, and one of them was counted among the programs. The self-test of the verifier still had the old sum in it. It is run by hand after each change of the tools now, and not only by the long run. And the count itself was wrong, which was seen a night later: lines that stand beside a network are shown, and they are no whole program. One of 210 numeric checks had failed all the while, and only the 25 changed field answers had been looked at.

## 8. On sealed lists

Lists four and five were asked when the tables of section 3 were done, lists six and seven at the end. Each time the new program was frozen first and its hash written down, and the program of Study 39 answered the same questions. Right means that she said it at once, or as her best guess. Offered means that it stood among the choices when she asked back. Of 100 questions that are hers:

| List | Hers | Right before | Right now | Offered before | Offered now | Wrong before | Wrong now |
|---|---:|---:|---:|---:|---:|---:|---:|
| Four | 93 | 52.7 | 72.0 | 20.4 | 7.5 | 26.9 | 20.4 |
| Five | 94 | 59.6 | 77.7 | 19.1 | 8.5 | 21.3 | 13.8 |
| Six | 92 | 57.6 | 78.3 | 5.4 | 2.2 | 37.0 | 19.6 |
| Seven | 92 | 45.7 | 70.7 | 15.2 | 4.3 | 39.1 | 25.0 |
| **All** | **371** | **53.9** | **74.7** | 15.1 | 5.7 | 31.0 | 19.7 |

The interval of 95 percent reaches from 70.0 to 78.8, before it was 48.8 to 58.9. 77 questions became right, none stopped being right. Of the 29 that are no matter of hers, such as "what is the bell used for in stethoscope", she left 26 alone and answered 3.

Lists six and seven came after the work on the forms of Rust, and they are no better than four and five. What was added in between is good for whoever writes Rust, and people who type into a search box ask for parts and boards.

What the lists showed was mended after they had been graded, some fifty things in all. So they are used up, and the next number needs another pool.

The list of things grew after that as well, from 282 to 1,173. Two kinds were added: 207 words of a program that stand only beside each other ("Rc vs Arc", "u8 vs i8", "mod vs use"), and parts, boards, tools, buses and terms of the trade out of what shops, lessons and textbooks name. It was tried in the plainest ways there are:

| Asked, after the measurement | Questions | Sure before | Sure now |
|---|---:|---:|---:|
| "A vs B", pairs that came to mind while the list was written | 346 | 216 | 339 |
| "What is a ...", for each of the 884 things that stood on the list of pairs by then | 884 | 577 | 884 |
| "What is ...", for 675 terms from *voltage* to *infill*, written from memory | 675 | 423 | 666 |

The second row held the surprise. Of the 577 answers 116 spoke of another thing. "What is a MAX31865", a chip for a PT100, came to a light matrix with a MAX7219, and "what is a BMP280" to a card on three sensors in one, with the humidity that a BMP280 does not measure. A sentence encoder finds names alike that are spelled alike, and nothing told it that the name is the whole question. So there is a rule for it now: where somebody asks what a thing is, and its name stands neither in the answer nor among the questions that the note calls its own, the line from the list is said and the answer stands below it.

These are lists that were worked off and no measure, and none of it is in the numbers above.

## 9. The same question behind another one

One of the new answers was wrong in the window and right in every list. "What is a MAX31865" was the eleventh question of a new scene, and it got the light matrix again. The rule that an answer has to name what was asked stood on the road of a first question. In a talk every question but the first has one before it, and the lists had asked single questions only.

So 2,210 questions were asked twice: alone, and behind another one that has nothing to do with them. Each says all of it itself: 346 are pairs, 968 ask what a thing is, and 896 are the plain questions of the guard set, such as a class types. **Where a question needs no other, its two answers have to be the same, and nobody has to know which answer is right to see that they are not.** Elsewhere this is called an invariance test ([CheckList](https://aclanthology.org/2020.acl-main.442/), Ribeiro and others, 2020). It costs no grading, and it finds what a list of right answers does not have in it.

| 2,210 questions, alone and behind another one | Answered otherwise |
|---|---:|
| before | 56 |
| now | 33 |

What had gone wrong, and stands now:

- **A row that comes near.** After a word on an LED, "is board broken" came near to "is it broken", and "why the lamp flickers" to "it goes on by itself". A note was surer of each, and the row says nothing of a board or a lamp. Where that is so the note is said.
- **A word with two meanings.** "Fix the short" was taken for a wish to be told in short, and "how do I repeat a lesson" for a wish to hear the last answer again.
- **"This" does not always point back.** "What is this software about", "I don't know what to do in this step" and "this wire is hot" point at the window and at the table, and not at the servo that was spoken of. And the "that" in "how do I know that my upload worked" points at nothing.
- **"A lesson speaks of that"** is what she says where no note is sure, and it was counted as surer than a note.
- **Two boards side by side** stayed in the question: "pinout of my board" behind them got the two boards again.

What is still answered otherwise is mostly right to be: "is 5V enough", after a word on a display, is asked of the display. Every eleventh of the questions, 201 in all, is asked twice in every verification now (`tools/behind_another.py`).

## 10. What is left

- One in five is still wrong or has no note. Most of these want something that is in no table: a part she has never heard of, a project that joins three things, a board that Liyab does not know.
- "One of the two I do not know" is honest and counts as wrong. The list of things has to grow with the shops.
- She answers "arduino uno" questions with the words of Rust. That is what she is for, and somebody who only wants the Arduino answer will not be glad of it.
- The grades are those of an AI assistant. A second reader is asked for in [round 22](round22/second-reader.html), and nobody has read there yet.
