# 34. When this happens, do that

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 23, 27 December 2026

[Handbook](README.md) | [The files of the round](round23/README.md) | [Study 33](33-who-teaches-the-teacher.md) |
[How it is built](../DESIGN.md)

![What Lia does with a wish nobody had read: two programs](../pictures/lia-round23.png)

## In short

- **Somebody who is new does not ask, he wishes.** "Beep when somebody comes near." "Turn on the pump for 10 seconds when the soil is dry." A note
  explains a thing. A wish wants a program, with this sensor, that motor and those ten seconds.
- **Nobody can write a note for every pair of a sensor and a thing to be switched.** So Lia puts the program together from pieces that were checked: 36 things
  that set something off, 25 that can be read, 5 places to show them, and what can be switched, sounded, moved and set.
- **She does it only where every word of the wish is known.** One word more, and it is another wish: then she shows her notes, as before.
- **Asked 388 wishes that nobody had read, the programs she puts together were the whole wish in 110 of 114.** Of all wishes 44 of 100 get the whole thing at
  once. It was 16 before.
- **That is less than was expected,** and the reason is not the programs. Where a note answers a wish, it is the whole wish only in 53 of 100: the note is right,
  and the pin, the color or the moment that was named is not in it.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

## 1. What was missing

The fourth sealed set of [study 33](33-who-teaches-the-teacher.md) held questions: "why does my sensor jump", "what is a pull-up". She answered 40 of 100 at once, and 90 of 100
of these gave the thing asked. Then 155 lines were written down that somebody types in the first week and that are no questions: "beep three times", "relay on when it is
dark", "show the temperature on the oled". She answered 61 of them, asked back for 71 and had nothing for 23.

What she asked back was often the wrong thing to ask. "Blink pin 5" was asked which output it meant, and "blink 3 times when I press the button" how long a flash is. The pin was named, and for
the length of a flash any number will do to begin with. **A harmless value can be taken and said beside the program. Only what changes the program has to be asked.**

## 2. What is known

- **Rules of the kind "if this, then that" are what people without any programming can write.** 67,169 of them had been shared on one web page when somebody counted them, 226 people learned
  to write them in a short test, and most wishes for a house need no more: 77.9 % of those that people wrote down have one trigger and one action, 22.1 % want more than one of either
  ([Ur et al. 2014](https://doi.org/10.1145/2556288.2557420)).
- **A trigger is a moment or a state, and people mix the two up.** "When the door opens" is a moment, "while the door is open" lasts. Some deeds are over at once, some go on until somebody
  ends them. The same rule is read in different ways, and errors follow from it ([Huang and Cakmak 2015](https://doi.org/10.1145/2750858.2805830)).
- **From a sentence to such a rule** there have been learned translators since 2015, on 114,408 rules with the titles their authors gave them
  ([Quirk, Mooney and Galley 2015](https://aclanthology.org/P15-1085/), [Dong and Lapata 2016](https://aclanthology.org/P16-1004/)). A network that looks for the important words first
  made 28.57 % fewer errors than the best before it ([Chen et al. 2016](https://arxiv.org/abs/1611.01867)).
- **Where a sentence leaves something open, a conversation closes it** ([Huang et al. 2019](https://arxiv.org/abs/1909.05725)).

There is no such collection for a board on a table, and a network that is right in most cases would write programs that build and do something else. So the way
taken here is the other one: a small grammar that knows few words, and says nothing when it meets one it does not know.

## 3. Pieces, and three kinds of moments

Each piece stands once in [`answers/wishes.toml`](../../crates/liyab-core/answers/wishes.toml): how it is said, the lines that make it, the lines that read it, its wires, and what was taken for granted.
`tutor/wishes.rs` takes the wish apart, puts the lines together and draws the wires for the board that is chosen.

| Kind of cause | For example | What the program does |
|---|---|---|
| a moment | a press, a clap, a shake, a key of the remote | the deed is done once, each time |
| a state | the door is open, somebody moves | what is on goes off again when the state ends; a beep is repeated as long as it lasts |
| a level | dark, hot, the tank is low | two limits a little apart, or a light flickers at dusk |

Beside these there is what follows something (a knob sets how bright a light is), what is counted ("count the people that walk past and show it on the OLED"), what is set once ("the servo at
90 degrees"), a pin or a board that was named, a time ("for 10 seconds", "every hour", "after 5 seconds"), and a word for what was not said: "Below 300 of 1000 counts as dark here. Print
the number at your place, and set it."

`liyab-check recipes` builds 688 such programs, each cause with one deed of every kind, each reading at every place, each input with each output, beside the 402 of the notes, the parts, the projects and the
words. They build for ten boards without a warning. **They have not been run with the parts.**

## 4. The wishes of other people teach the words

What one has written oneself, one's own rules can read. So a language model wrote 2,520 wishes in the voice of ten people on eighteen subjects
([the prompts](round23/wishes_23.py)), 2,479 of them different. What the composer could not read in them showed which words and which kinds were missing:

| | Wishes put together, of 2,479 |
|---|---|
| after the first pass over them | 675 |
| after the second | 750 |
| after note and program were set against each other (section 6) | 753 |
| frozen | 772 |

For the others a note has to help. 1,664 wishes that no rule answered at that time were read one by one with the notes that came nearest: for 1,258 there is a note that settles it. Seven
notes were written for what was missing.

**31 of 100 of these wishes get a program, and 29 of 100 of the sealed ones** that came later. The grammar learned the language and not the list.

## 5. Ask a new rule everything

Every version was asked 125,000 collected questions as well, which are none of its business for the most part. What it took was read, all of it:

- At first 479 got a program, and nine of these were wrong or doubtful.
- With the words of the 2,479 wishes there were about thirty wrong ones of new kinds. A complaint was taken for a wish ("the servo only turns when i touch the wire"), the number of a pin for a limit,
  and "how do i reset the board if it freezes" for a cold day.
- Then eight kinds more. The last version takes 991, and they have all been read.

**Words with two meanings** needed a list of their own, 140 sentences: "flash the code when i press the button", "light up the ring when the button is pressed", a current sensor, "beep when the
temperature rises by 2 degrees", "blink faster every time i press the button". These go to the notes. Two older faults came to light in the same way: "wait 5 seconds, then turn on the light" had become a light for 5 seconds, and "beep if the door is open for 10 seconds" had lost its 10 seconds.

**And a rhythm has to be counted.** "Blink every second" took 1.4 seconds, because the light was on for 200 milliseconds, off for 200, and then waited a whole second. A reading "every hour" gave its
first number after an hour. Neither is an error to a compiler, and nobody had asked how long one round takes.

## 6. The note or the program

Both may have something to say. At first the note was heard whenever the net was sure of it. The whole program was asked the 753 learning wishes that can be put together: **169 got a note instead, and 76
of these notes were on the subject only.** "If it is dark turn on led" got "An LED that stays dark". "Turn the water pump on when the sensor is wet" got the note about dry soil.

So the program comes first now, and the note stands first below it. One case is left to the note: when the program for one of the note's own questions is the same program, then the note was written
for this very wish and says it in better words ("A fan that starts when it is hot").

**An answer has to survive the button below it.** "Put it in" sets a program into the sketch that is open. It had set a program with a loop of its own into the loop of the sketch, and Liyab then warned of
its own answer: this pin is in use already. It is taken apart now: what makes the parts goes before the loop, what is done goes into it.

## 7. The sealed wishes

432 wishes in the voice of twelve other people, in four situations, collected on the evening of 26 December and read by nobody. How they would be marked was written before the program was frozen
([`judge_sealed_wishes.py`](round23/judge_sealed_wishes.py)):

- **2: the whole wish.** The program does what was wished, at that moment, with the parts, the numbers and the pins that were named, and nothing beside it that would surprise. Or a note, a card or a
  table that says just how it is done, so that nothing has to be found out.
- **1: a part of it.** One half of the wish, the right part with another deed, or a note on the same subject.
- **0: something else,** or a program that cannot work. Doubt goes down.

**A slip has to be told.** Shortly before the freeze a line that was to count the replies printed how six of them begin. The first wish of each of these six is left out. 20 stood there twice and 18 word for
word in what she had learned from. 388 are left.

Expected were, in writing, 35 to 45 of 100 at once for the program of Round 22, 55 to 70 of 100 of these the whole wish, and for Round 23 60 to 70 and 80 to 90. All 282 different replies were read:

| Of 388 wishes | Round 22 | **Round 23** |
|---|---|---|
| something is said at once | 33.0 % (28.5 to 37.5) | **58.3 %** (53.5 to 62.8) |
| of these, the whole wish | 48.4 % (41.1 to 55.6) | **74.8 %** (69.5 to 79.7) |
| the whole wish at once, of all | 16.0 % (12.4 to 19.9) | **43.6 %** (38.5 to 48.3) |
| of these answers, something else | 16 of 128 | 6 of 226 |
| she asks back | 47 % | 30 % |
| she has no note | 20 % | 12 % |

Wish by wish, 108 more get the whole thing at once and one no longer does: 27.6 points more often (22.9 to 32.5). The numbers in brackets hold 95 of 100 draws in which whole replies of the collector were
drawn anew. **Neither number of Round 23 is as high as was expected.** Where that comes from shows when the answers are parted by who gives them:

| Round 23 says at once | Answers | The whole wish |
|---|---|---|
| a program she puts together | 114 | **96.5 %** (92.8 to 99.2) |
| a note | 100 | 53.0 % (44.6 to 61.4) |
| a table or an older rule | 12 | 50 % (10 to 80) |

**A note answers a question. It answers a wish by luck.** What missed, 57 answers:

| What is not in the answer | How often |
|---|---|
| the pin that was named ("read analog value from pin a0"), and nothing is said of it | 10 |
| the light that was named: a red one, one outside, a strip, one with colors. The lines switch the one on the board | 9 |
| the rhythm: "every second", and one blink takes two | 6 |
| the moment: "fade the light when it gets dark" gets a light that fades for ever | 6 |
| lines: the note says what it is, and not how | 5 |
| a program that was put together, and is not the wish | 4 |
| anything: she asks for one detail, which the count takes for an answer | 3 |
| the part that was named: a DHT11, and the lines are for a DHT22 | 2 |
| anything: a plan for a project where a program was wished | 2 |
| other things, one of a kind | 10 |

The four programs: "hello world" on the display became "Hello". "Toggle the relay when pin 5 high" follows the pin, and may have meant each rise. "Detect when the switch is open" speaks of a door. And "sound a
beep when the door opens" beeps as long as the door stands open: **"opens" is a moment and "is open" is a state,** which is just what section 2 warns of.

**Where she asks back,** 100 of the 116 were read with the notes she offers. One press gives the whole wish in 36 of 100 (27 to 45), and a part of it in 97. Most of the others are of one kind: the wish joins two things,
and she offers a note for each ("print hello world when button is pressed": how to print, how a button is read). For questions the same count had been 77 of 100 in Round 22. So of 100 wishes 44 are met at once and 11 one press
away.

## 8. What this does not show

- **The hand is an AI assistant's,** the one that develops Liyab with its author and wrote the rules it judged here. The replies had no name on them, but a program that was put together can be told by its look. A person has
  graded none of this.
- **The strangers are written by a language model.** What real beginners type is known when there are some.
- **Built is not run.** Every program builds for ten boards. None of them has switched a pump.
- The marks are strict on purpose. "Blink every second" with one second on and one second off got a 1, and many would call it right.
- 388 wishes are few. A kind that comes up once in 200 is seen here once or not at all.
- The set is open now. What is mended after it is measured by another.

## 9. For another project

What to take along, for Rami, Vibi or a counter of cars:

1. **Look at what people type, and ask whether it is a question at all.** A helper that explains well may still leave everybody without what he came for.
2. **Where there are many of a kind times many of another, store the pieces and not the pairs.** 36 causes with a dozen deeds are 48 pieces to check and 432 pairs to write.
3. **Take a wish only when every word of it is understood.** That one rule is the reason for 110 of 114. The price is that 7 wishes in 10 go another way.
4. **Part events from states from levels before the first line is written.** Each wants another loop.
5. **Take a harmless value for granted and say so. Ask only for what changes the result.**
6. **Ask a new rule everything you have that is none of its business,** and read what it takes.
7. **Measure the parts of an answer apart.** One number for the whole would have said "75, and not the 80 to 90 that were expected". Parted, it says where the work is: not at the programs.
8. Try the button below the answer, and not only the answer.
9. Write down what you expect. Here it was too much, and it is good to know that.
