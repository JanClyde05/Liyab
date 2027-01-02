# 44. What was asked for, and what she gave

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 30, 1 and 2 January 2027

[Handbook](README.md) | [The files of the round](round30/README.md) | [Study 43](43-what-is-stored-and-what-is-chosen.md) | [How it is built](../DESIGN.md)

On 1 January 2027 the owner wrote: "I also tried asking lia how to make some codes like OLED or servo motor using the Liyab library and sometimes she doesn't give the answer I want". The
rounds before had measured how often she answers a question rightly. Nobody had measured how often somebody who wants a program gets the program he wants. This study does.

## In short

- **Two reasons, and neither was her knowledge.** She read "using the Liyab library" as a question about the library. And she heard the part in a request and lost the rest: of "servo to 90 when the
  button is pressed and back to 0 when it is released" she heard "servo", and told how a servo works.
- **The lists I wrote myself were at 100 of 100 by the evening, and that was not the truth.** A sealed list of 36 titles that people had written in forums stood at 11.
- **Nor was the next number.** She was taught on 240 titles of strangers, and there the programs of her own rose from 27 to 109. On sealed titles of the same people fitting programs rose from 29 to 38 of 113.
- **So the gaps were looked for by tables, and not by more titles.** Four tables hold 5,264 requests that are put together from things, causes, deeds and times. In all four of them most holes are closed now, and two of the
  tables showed programs that were wrong and had looked right.
- **Building every one of their programs showed eight that did not build, and had been counted as right.** Going on from there, an eighth of 2,537 further programs had lost a number of the request, and the title had kept it. She reads
  her own program now before she gives it, and says what is missing (section 8).
- **Three sealed lists of strangers, each opened once after the program was frozen: 68 of 301 had a program that fits before this round, and 95 have one now.** That is 32 of 100 in place of 23. Another half get the right part
  or a piece of the task, and one in six gets nothing that helps.
- **The third pass brought nearly nothing on strangers** (13 to 14 of 63). It made safe what she could do already. What is missing now is the variety of what people build.
- **Each of her 3,375 programs builds on ten boards without a warning,** and each is held against the real pins of each board.
- **No part was wired.** The programs build, and none of those with parts has run with its part.

![Of 100 requests, how many got a fitting program in three sealed lists: before the round and now](round30/asked-and-given.png)

## 1. "Using the Liyab library"

Somebody who writes this wants a program, and says what it is to be written with. She took the word "library" for the thing he asks about, and showed the words of that library, or a note on what a
library is. By the way it was asked, of the parts that have a program:

| Way to ask | Before | Now |
|---|---:|---:|
| how do i write a program for X with the liyab libraries | 7 of 46 | 44 |
| paano mag code ng X gamit ang liyab library | 24 of 46 | 46 |
| how to make X work using liyab library | 21 of 32 | 32 |
| how to use X with the liyab library | 23 of 35 | 35 |
| how to make a code for X using the liyab library | 38 of 55 | 55 |
| X code using liyab library | 38 of 55 | 55 |
| liyab library X example | 37 of 53 | 53 |
| how do i code a X using the liyab library | 22 of 29 | 29 |
| example program of X using the liyab library | 30 of 38 | 38 |
| pano gamitin ang X sa liyab | 28 of 32 | 32 |
| 14 more ways without the word library, as "write a code that uses X" | 570 of 572 | 570 |

The ones that are left ask for an ESP8266, and she says rightly that Liyab does not build for it. These words are taken off now before the question is read (`tutor/with_the_library.rs`), and whoever
asks for the library itself is left alone: "which library for the OLED", "what is in the Liyab library", "can I upload Arduino code with Liyab".

What he looked for was also in the wrong place: below the wires, out of sight on a laptop. A program that was asked for stands first now.

Four ways had been kept sealed ("teach me how to code a X with liyab's library", "can i get a code of X that works", "create a sketch for X with the liyab libraries", "i have a X and i want to program
it using liyab"), with others, 331 questions. The program before the round gave the code to 244 of them, the one that knew only the open ways to 303, and the last one to 330. Many ways to ask for
the code of one part are read as one way now.

## 2. A request with details

"sweep servo 3 times then stop", "show hello in the center of the oled", "relay on when temperature is above 35 and off when below 30", "turn servo to 45 then wait 2 seconds then go back to 0". 185 of
these were written for this round, each with a few rules for what its program has to have: the part, the numbers, the cause. A fitting program had been given to 60 of them, and is given to
all of them now.

What such sentences ask for fits into a few kinds, and each has a file of its own under `tutor/wishes/`:

| Kind | File |
|---|---|
| What a servo does: how far, how slowly, how often, at each press, while a button is held, by an angle that is typed | `turns.rs` |
| One step after another, with waits, and again from the beginning | `in_order.rs` |
| What a display shows: a text and its place, large, blinking, running, a count, a stopwatch, a bar, a drawing | `screens.rs` |
| A display beside everything else, several parts in one sentence, one limit to begin and another to end | `shown_too.rs` |
| A row of colors, a figure on a matrix of lights | `colors.rs`, `matrix.rs` |
| A stepper: to and fro, at a press, between two switches, up to a switch, for an hour, by a knob, by what is typed; the small one and one behind a driver | `steppers.rs` |
| A motor behind its driver: each way, faster and slower, between two switches | `motors.rs` |
| Two servos, two knobs, a joystick, a button for each text or angle, a count up and down | `by_hand.rs` |
| What is told from the computer: on and off, a number, a color | `typed.rs` |
| Two keys for one thing: on and off, more and less, any of several; buttons, touch sensors, a remote | `two_keys.rs` |
| Morse, one color into another, lights at paces of their own, a sweep without waiting, two relays for a motor, a keypad on a display, a fraction | `more_ways.rs` |

Each word of the sentence has to be known to one of them, or there is no program from there. A program that leaves out half of the request looks like an answer, and costs an evening.

For the drawings the library had to grow: `Picture` is a picture of 128 by 64 dots in the memory of the board, with lines, circles, letters, and a logo from a converter, and `show` of the `Oled` puts it
on the screen at once. `invert`, `brightness`, `off` and `on` came with it.

## 3. What strangers wrote

The 185 requests with details were mine, and I knew which words the rules know. With the program that gave all of them, a sealed list was opened: 36 titles that people had written in forums. **11 of 36**
had a program that does what the title says. "Press the button and the relay turns on for 2 seconds and then shuts off" had got a light and five seconds.

The public interface of Stack Exchange gives the titles of questions, 100 at a time. With 63 words (servo, relay, every, press, ...) 8,839 different titles came from the Arduino site, from Stack Overflow and
from Electronics. A fixed rule, written before any was read, kept 1,401 that name a thing that acts and say what it shall do, and have no word of trouble. A digit of the hash of each title put it into the
open half (768) or the sealed one (633). Of the open ones 240 want a program that the library can do:

| About | Asked | A program of their own, before the evening | After it |
|---|---:|---:|---:|
| a light | 76 | 7 | 31 |
| a display | 44 | 7 | 14 |
| a servo | 39 | 5 | 18 |
| a stepper | 35 | 1 | 26 |
| a motor, a fan or a pump | 27 | 5 | 14 |
| a relay | 12 | 2 | 5 |
| a buzzer and others | 7 | 0 | 1 |

Where there is none of their own, many get the lines of a note, as "how to blink an LED" does. The row of the steppers says most: one in seven titles is about them, and she had nearly nothing. What the notes are
about and what people build are two lists, and nobody had laid one over the other.

## 4. Three sealed lists, and what they said

The sealed half was cut in two by chance. A third list was fetched on 2 January from later pages of the same search, and the same fixed rule kept 175 of 2,587 new titles. In each list the titles that want a program were picked
before any answer was seen. Then the program was frozen, several versions answered, the different answers to each title were laid side by side in chance order without the name of the program, and were graded by reading: it fits, it
has the right part or a real piece of the task, or it is no answer.

| | First, 113 titles | Second, 125 titles | Third, 63 titles |
|---|---:|---:|---:|
| Fits, before the round | 29 | 30 | 9 |
| Fits, frozen on 1 January at 23:42 | 38 | 36 | |
| Fits, frozen on 2 January at 05:03 | | 43 | 13 |
| Fits, frozen on 2 January at 16:04 | | | 14 |
| A piece of it, before and last | 62, 60 | 65, 60 | 41, 36 |
| No answer, before and last | 22, 15 | 30, 22 | 13, 13 |

Each list was asked only of the versions that did not know it. What a list showed was learned from afterwards, so no number here may be added to for a later version.

After the first list, nine more of 113 in a whole evening. On the open half the programs of her own had gone from 27 to 109. So I had taught her titles. Seven of the 113 ask for a part to be told from the serial monitor, and one of
the seven got its program, for the one open title about it had been about a servo. Two buttons for one light, "after a given time", "based on input", a limit switch that stops a stepper: each missing for the same reason.

On the second list 13 titles got a fitting program that had none before the round, and none lost one. On the third it is 7 against 2, which may be chance.

Some answers were worse than none. "Using a limit switch to stop a stepper motor" got a program that **starts** the motor when the switch is reached. In the second list a water sensor was left out of its own program, a servo that
shall press a button waited for a button, and "button push turning on an OLED" wrote these words on the display. In the third "smooth motion with a servo" got a motion sensor. Such ones were mended first each time.

After the third list two things changed, and no number above counts them. "Smooth motion" is no motion sensor any more. And where she has words alone on a part that somebody wants to do something with ("Rotating a motor with L293D"), the wires and the
first lines of that part stand below the words now, and she says that they are those of its card. 9 of the 188 titles of the last two lists get another answer by that.

## 5. Tables in place of more titles

A list of titles shows the gaps that somebody fell into. To find the others, what such requests are made of was written down and every combination was asked. The rules alone answer, without the network, so thousands take a minute
(`liyab-check ask-each FILE --by-request`).

| Table | Requests | At first | Now |
|---|---:|---:|---:|
| A thing and what sets it off: 14 things, 27 inputs, 10 ways to say it | 3,780 | 2,724 | 3,648 |
| A deed and its cause: 15 deeds, 20 causes, 3 ways | 900 | 673 | 852 |
| Two things for the same time: 56 pairs, 4 ways | 224 | 21 | 224 |
| A cause that has to last: 8 deeds, 15 causes, 3 ways | 360 | 0 | 360 |

The first table had gaps in whole rows and columns, and no title had shown them as such:

- **An RGB LED had no program with any of the 27.** Now every wish for a colored light can go to the three pins of an LED of one's own.
- **A timer and a clock module** set off nothing. "Water pump with a timer" gets a program now, and she says which times she put in.
- **A plain switch** was known for a light, and for no display and no strip.
- **A fan was called a motor** in the title and in the lines, for it is one in the list of the parts.

What is left is mostly a stepper and a keypad together, which want twelve pins, and sentences that nobody would write ("LCD based on timer").

**The third and the fourth table were worse, for they showed programs that looked right.** "Turn on the pump and the valve for 10 seconds" switched the valve off again and left the pump running. "If the door is open for more than
a minute, sound the buzzer" beeped for a minute, without a door. Nobody would have seen that from the title of the answer.

**And the second table had been counted wrongly.** It looked for the lines a program has to have, and not for their order. "Open a servo and close it after 3 seconds" stood at 60 of 60, and every one of the 60 waited three seconds
first and opened the servo then. With stricter marks the version of 05:03 had 751 of 900 and not 811. Since then one program of each sort is read by eye before a table is believed.

## 6. One plain sentence

"Each word has to be known" had kept her from saying a wrong thing, and from saying a right one. People tell what it is for: a doggy door, the horn, my sun shade. So where the strict reading gives nothing, a
looser one looks for three things, wherever they stand, and puts them into one plain sentence. The strict reading writes the program for that one (`tutor/wishes/heard.rs`):

| What was written | What she makes of it |
|---|---|
| press the button and the relay turns on for 2 seconds and then shuts off | turn on the relay for 2 seconds when the button is pressed |
| activate a relay from a reed switch for a few seconds and then deactivate | turn on the relay for 5 seconds when the reed switch is closed |
| feed the fish once a day for 3 seconds with a servo | turn the servo to 90 degrees for 3 seconds every 24 hours |
| Digital flame sensor with servo, LED, and buzzer | turn the servo to 90 degrees and sound the buzzer and turn on the led when there is a flame |
| Move a servo slowly between 2 positions based on input | move the servo slowly to 90 degrees when i press the button and back when i press again |

So there is still one place that writes programs, and the title says what she understood. Up to three words may be strange to her, and she says which ones she left out. What nobody has said she puts in, and says so:
"For how long you did not say: 5 seconds stand here", "What sets it off you did not say: a button stands in for it."

What stays strict are the words that change the wish. A phone, a web page, a "not", an "interrupt", a part that is named and would not be in the program: then she does not guess. Of 44,388 collected questions 49 got a program
from the new readings at first, and about 13 of those wanted none: "define morse code", "traffic light using cardboard", "diaphragm pump flow range". Those are closed.

## 7. What only reading showed

The rules of a list look for the part and the numbers. They said "fits" to programs that did not fit, and only reading showed it, and building, and a table of pins:

- **The stepper turned half as far as it said.** The library counts 4,096 half steps for a turn of the small motor, and one program of the evening counted 2,048. Another said "slowly" in its title and turned at the
  usual pace. Nobody would have seen either without a motor or the library open beside it.
- "Turn the stepper half a turn" turned it **all the way round**: the word "turn" stood first as the verb, and there nothing said "half". "Turn it when it is dark" turned it again and again until the morning.
- "The LED blinks faster when getting closer" had a program in which it blinked **slower**. The line had been so since Round 24 for the knob as well, and its test held it as it was.
- "Stop the servo when the button is pressed" **turned** it. "One button brighter and the other darker" had one button.
- "Press the sensor, then wait 5 seconds, turn on the LED" turned it on **for** 5 seconds.
- "When the temperature is above 30 degrees, open the servo" opened it **to 30 degrees**.
- **`if !degrees > 30` compiles**, and means something else: Rust turns the bits of the number round first. It had been put together out of two pieces that are right by themselves.
- "The relay when the knob is above half" switched at a **twentieth** of the way, for 50 stood there on a scale that goes to 1000.
- "Random number on the 4 digit display" did not compile: two kinds of whole numbers. Building every program for a board showed it, before anybody asked for it.
- The key of a keypad over a serial port had two wires on one pin of the ESP32-C3 Super Mini. All programs had been checked with the names of the pins, and two names of a small board are one pin. They are
  checked with the pins of each of the ten boards now.

## 8. What only building all of them showed

On the evening of 2 January the program had been called finished, and every table stood at its count. Then every different program of the tables was built for a board, 1,030 of them, and not only the ones on a list of
recipes. **Eight did not build.** "Print a message if the soil is dry for more than 20 seconds" used the name `since`, and no line had made it. The table had counted them as right, for the mark it looked for was that
very name.

A thousand programs are built in half a minute. So 4,800 more requests were put together from the same deeds and causes, with what people add to them: for 5 seconds, 3 times, every 10 seconds, "wait 5 seconds and then". 2,537 had a
program. **303 of these had lost a number on the way, and many a title promised it:** "the stepper turns 5 times", and it turned once. Of 139 of the plainest requests there are, a thing and a number, 95 were right. "Print
hello 5 times" printed it once.

Three things came of it:

- Counts, waits and lengths stand in the lines now, and not in the title alone. Of the 139 all are right.
- **She reads her own program before she gives it** (`tutor/wishes/read_again.rs`). What the request says with a number and a unit, as "10 seconds", "5 times", "45 degrees" or "60 percent", is looked for in the lines, also where
  it is shared out ("every 30 minutes for 5" is 5 and 25) or comes out of a loop. Where it is missing she says so: "Not in these lines yet: 3 times." At the 4,800 requests she says it 137 times now, and no number is
  lost without a word. At the requests whose programs had been read as right she says nothing.
- Each full verification builds every program that she gives to the requests and to the tables, for a board of each family (`tools/verify.py`, `given_programs`), and the 139 are a fifth table.

A check that reads a program can be passed by a program that does not build. And one that builds may still do something else: that is for the next tool, which runs them.

## 9. What the guard set saw

Every change was held against 1,476 questions that had been answered well. It found nine that had come out worse, most of them second questions of a talk. "With a button", said after "blink an LED", names
a part and wants no card of it: it is the rest of a sentence. "Add a button for people", said after "make a traffic light", is no light of the board. All are mended, and the last run lost none. The three questions
of daily life that had been left failing since Round 28 ("When will the rain stop?") get a plain "I have no note on that" now.

The requests themselves are a guard from now on: 704 of them are asked in each verification, and one that loses its program fails it (`tools/lia_asked_for.py`). So do the 5,403 of the five tables, which may not fall below what they reach today (`tools/lia_tables.py`).

## 10. What this does not say

- The titles are of people, and not of a class. A hobbyist abroad asks for more steppers and fewer OLEDs than a class of ECE students may.
- The AI assistant that develops Liyab chose which titles want a program, and graded what she gave by reading the programs. No person did. Which of the programs an answer was from it did not see while it graded, but
  the newer ones word some lines in their own way, and a reader who knows them can guess.
- A fitting program is one that does what the sentence says. Whether the servo in somebody's hand turns is not in it.
- Both halves of a request in a program is less than a fitting program. The table finds holes, and grades nothing.
- Questions that want words and no program are not in these lists. For them [study 43](43-what-is-stored-and-what-is-chosen.md) holds: 69 of 100 sentences of a class.

## 11. What comes next

- **Her chats are kept now,** on the student's own computer, with "It helped" and "Not this". Whoever wants to help saves a copy and hands it over, and `tools/from_chats.py` makes a list of it, those first that she
  has to learn from. It would be the first list in all these rounds that a class wrote.
- **The variety of what people build.** The third list asks for a light show, four strips at once, turn signals for a car, four LEDs dimmed by a joystick, two sensors and three pumps, a motor that speeds up like a wave. No rule puts
  such a thing together, and no table that I can write will name them all. This is what a language model might add, and nothing else would.
- **Programs that are run and not only built.** A small machine that plays a button, a knob and a clock to each program, and writes down what goes on and off and when, would have found the pump and the servo in a minute. The
  debugger of the app steps through a sketch already. Building them all found eight, and reading the numbers 303: running them is the next check to build.
- **Counting the turns of a motor.** Three titles of 125 ask for it, and there is a note on the sensor and no program.
- **A card reader.** RFID with an RC522 stands in many titles, and the library has none for it yet.
- **A small language model as an optional download.** The owner allowed the test on 1 January 2027. It is measured before anything is built: one or two models with a free license, offline on this
  laptop, on sealed lists, against what she gives today. It goes in only if it is clearly better and less often wrong when it sounds sure.
