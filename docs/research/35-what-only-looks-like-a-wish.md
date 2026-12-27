# 35. What only looks like a wish, and small programs that were run

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 24, 27 December 2026

[Handbook](README.md) | [The files of the round](round24/README.md) | [Study 34](34-when-this-happens-do-that.md) |
[How it is built](../DESIGN.md)

![What Lia does with a line nobody had read: two programs](../pictures/lia-round24.png)

## In short

- **Asked 268 wishes for a board that nobody had read, Lia gives the whole wish at once in 57 of 100.** The program of Round 23 gave it in 41 of the same 100.
  42 wishes were won and none was lost.
- **Small programs are new:** a sum, a loop, a function, a check. She has 153 of them now, and every one was compiled and run on a computer before it counted.
  Of 123 requests nobody had read she gives the whole thing at once in 37 of 100. It was 24, and more was expected.
- **A rule that learns words has to be asked what is none of its business.** 803 of 125,000 collected questions had become wishes in this round. Read one by one, 142 of
  them were none: "my led wont blink", "how do i read a speed sensor", "power supply for the motor".
- **A measure must not see its own answers.** With the grades of the very questions she was tested on in her memory, Lia looked far too modest. Without them she
  is honest, and nothing had to be changed.
- **By hand means here: by an AI assistant,** not by a person ([who graded](README.md#who-graded-by-hand)).

## 1. What was missing

[Study 34](34-when-this-happens-do-that.md) ended with a list. A program that Lia puts together was the whole wish in 110 of 114, and a note only in 53 of 100. So the way was clear: more wishes have to end
in a program. The sealed set was open and could teach, beside the 2,479 wishes to learn from.

New kinds: at an hour of the day, with a clock; two things that must both be so; until something happens; several lights; a word that is typed; what stays at an angle or a color; what has no lines of its own
("log every visitor"). New ways to say the same: "keep the room cool" is a fan that runs when it is warm. And slips of the keys, looked for only among the few words that wishes are made of.

| By rule alone | Round 23 | Round 24 |
|---|---|---|
| of 2,479 wishes to learn from | 899 | 1,383 |
| of the 388 of study 34, now open | 164 | 323 |
| of 125,000 collected questions | 5,639 | 6,471 |

The first two lines say that she learned what she was shown, and nothing more.

## 2. Is she too modest?

A net gives each note a number: how surely it helps. If "0.7" means that 70 of 100 such notes help, the number is honest. On the graded wishes it was not: of the notes at 0.6 to 0.7 about 90 of 100 helped. The way out
seemed plain: lower the bars, and she says more at once.

**But the grades of these very wishes were in her memory.** She looks up what she was taught about questions that are near, and the nearest one was the question itself. A switch leaves it out now
(`liyab-check study --itself-left-out`), and 1,158 graded wishes were measured again:

| She says | It helps, of 100 |
|---|---|
| 0.5 | 58 |
| 0.6 | 64 |
| 0.7 | 69 |
| 0.8 | 81 |
| 0.9 | 88 |

That is as honest as one can wish. For questions of every kind, their own grade left out as well, 95.7 of 100 notes said at once were right for orders (352) and 97.4 for questions (308). **So the bars stayed where they were.**
A rule that was meant to help, "what was graded word for word is as sure as the grade", was taken out again for the same reason: near twins can mean different things ("where do I put the wifi password", "where do I store my wifi
password").

## 3. What only looks like a wish

A wish is taken only when every word of it is known. The more words a rule learns, the weaker that guard gets. The wishes to learn from cannot show it, for nearly all of them are wishes.

125,000 collected questions can. After the new words 803 more of them got a program at once. All 803 were read. **142 were none, and 12 got the wrong one:**

| What was read as a wish | Why |
|---|---|
| "help my led wont blink" | "wont" was taken for a slip of "want" |
| "how do i read a speed sensor" | the sensor should set the speed of a motor |
| "how to get esp32 to send data very far" | "far" is a distance |
| "do i need to hold the button to flash it" | a question about uploading |
| "save the data to a file on the board" | she writes the file on the computer |
| "i need it to stop after 5 beep" | five o'clock |
| "red light on board blinking" | somebody tells what there is |

What they have in common stands in a table of its own now (`tutor/wishes/no_wish.rs`), and the causes were mended where they were. The same pass was made for the small programs of the next section: 567 questions were
taken at first, and 177 of them were left after the reading. "Data for class" had become a struct, and "add it to the project" a sum.

**Then it was seen that nothing right had been lost:** each version was set against the one before it, on the same questions.

## 4. Small programs, and each one was run

Of 1,300 wishes that got no program, one in seven asked for no part at all: "find the lowest number in the array", "write a function that adds two numbers", "count down from ten". She had 23 recipes for that.

[`answers/pieces.toml`](../../crates/liyab-core/answers/pieces.toml) has 153 now: rows of numbers, loops, functions, checks, texts, units, a little arithmetic, chance, a struct, an enum, a match. The numbers of the request are put in:
"count from 5 to 25" gives `5..=25`. **Each piece says what it prints.** These need no board, so a script compiles all of them for the computer, runs them, and compares
([`tools/lia_pieces.py`](../../tools/lia_pieces.py)): 153 of 153 print what the file says.

What had to be learned about their words:

- **Order is meaning.** "Celsius to fahrenheit" and "fahrenheit to celsius" have the same words. So a piece can say which of two has to come first. "From small to big" had sorted downward.
- **A word that forbids must not be a common one.** "Up to ten" was to keep a piece away, and the "to" of "write a program to check if a number is even" kept it away as well.
- **A word that opens has to stand at its place.** A struct may be for anything, a book or a robot. But only behind the word "struct" and one that leads there, or every question with a "class" in it is a struct.

## 5. The programs were checked in ways a compiler does not

- A test puts each program into a sketch and follows it through its second round. It found two that take a pin twice: a place from a GPS sent over the one serial port that the GPS needs, and a gas sensor whose warm-up stood between two of
  its lines.
- Reading showed a third of that kind before it had happened: a fifth part would have got the pin of the fourth. Such a wish is refused now.
- 2,086 programs build for each of ten boards without a warning, but only with the usual numbers. **"Check if the value is over ten" did not compile:** its second limit was ten less fifty, and a reading is never below zero. It came out only in the sealed set.
- A note told how to make a door bell ring when the door opens, and the part it named would have rung when it shuts. Such a thing only reading finds.

## 6. The sealed set

Twelve other people, three situations with a board and one without: 288 wishes and 144 small programs were asked for in the afternoon of 27 December, and read by nobody. 22 stood word for word in what she had learned from,
6 stood there twice, some replies were shorter. 391 are left: 268 for a board and 123 small programs. How they would be marked was written before ([`judge_sealed_24.py`](round24/judge_sealed_24.py)), and so was what was expected.
All 275 different replies were read without knowing which program had given them:

| Wishes for a board, of 268 | Round 23 | **Round 24** | expected |
|---|---|---|---|
| something is said at once | 55.6 % (48.2 to 63.1) | **67.2 %** (58.6 to 75.6) | 65 to 72 |
| of these, the whole wish | 73.8 % (65.2 to 81.4) | **84.4 %** (77.8 to 90.0) | 80 to 86 |
| the whole wish at once, of all | 41.0 % (33.0 to 49.2) | **56.7 %** (47.1 to 66.3) | |

| Small programs, of 123 | Round 23 | **Round 24** | expected |
|---|---|---|---|
| something is said at once | 36.6 % (28.5 to 44.4) | **49.6 %** (40.7 to 58.1) | 65 to 75 |
| of these, the whole thing | 66.7 % (58.1 to 75.0) | **73.8 %** (67.2 to 80.7) | 85 to 92 |
| the whole thing at once, of all | 24.4 % (18.9 to 29.4) | **36.6 %** (30.1 to 42.6) | |

Line by line, 42 wishes for a board were won and none lost, 15.7 points more (10.6 to 21.1), and 15 small programs won and none lost, 12.2 points more (9.9 to 14.5). The numbers in brackets hold 95 of 100 draws in which whole replies of
the writer were drawn anew.

**For the board it is what was expected. For the small programs it is not.** She has the programs, and half of the time she does not know the words: "sum list of ints return total", "filter values above cutoff", "make a list of three fruit names". The
words of 805 lines by ten people do not cover those of twelve others. That was the finding of study 34 as well, and it will be one again.

| Round 24 says at once | Answers | The whole wish |
|---|---|---|
| a program she puts together | 142 | **88.0 %** (83.2 to 92.5) |
| a note | 82 | 75.6 % (65.9 to 84.6) |
| a table or an older rule | 17 | 58.8 % (33.3 to 80.0) |

**The programs she writes are less often whole than in Round 23** (then 96.5 %), and that has a reason that can be named. What missed, 44 answers:

| What is not in the answer | How often |
|---|---|
| a note on the subject, without the lines for just this | 20 |
| half of the wish: she does not know what tells that "the job ends", says so, and puts a button in its place | 7 |
| a limit below fifty: the program tells once and never again, or does not compile | 4 |
| another program than the one that was asked for | 4 |
| something else altogether | 3 |
| the way to a phone: it tells the computer, and says so | 2 |
| a page about a library in the place of a wire at a pin | 2 |
| she asks for a detail, which the count takes for an answer | 2 |

**Where she asks back,** 80 of the 92 were read with the notes she offers: one press gives the whole wish in 36 of 100 (26 to 47), and a part of it in 95. The same as in Round 23.

After the set was opened, what it showed was mended: the small limits, lines in the shorthand of people who have written many programs ("button press toggle relay output"), names such as D5 for a pin, and the words of the small programs. That is not
measured here. It is open now, and measures nothing any more.

**Two more things no set had shown.** With one board chosen and another one named ("make the led of the pico blink every 500 ms") she said "Check the board" and gave no line. That was a rule from the time when a wrong board could only be
refused. The lines are the same on every board Liyab builds for, so now they come for the board that is named, with a word on what to choose first. And "can I use my Arduino Uno?" is among the first things somebody asks who has one on
the desk: she asked back which of three notes was meant. The list of boards knows it, and answers with a yes or a no, what is missing, and what to take instead. Both were found by trying her, and neither is in the figures above.

## 7. What this does not show

- **The hand is an AI assistant's,** the one that develops Liyab with its author and wrote the rules it judged here. A person has graded none of this.
- **The strangers are written by a language model.** What real beginners type is known when there are some.
- **Run is not everywhere run.** The small programs ran on a computer and build for the boards. The programs with parts build for the boards, and none of them has switched a pump.
- Two sealed sets in two days, by the same writer and the same reader, resemble each other. That the program of Round 23 got 55.6 and 73.8 here, after 58.3 and 74.8 there, says that the measure is steady. It does not say that it is right.

## 8. For another project

1. **Before a number is trusted, ask whether the thing that is measured has seen the answer.** It is easy to miss when the memory is a file among others.
2. **Every time a rule gets new words, ask it a large pile of real questions, and read all that is new.** Not a sample: the kinds that matter come up three times in a thousand.
3. **Compare with the version before, and look at three lists:** what is new, what is lost, what is said differently.
4. **Where a program can be run, run it,** and let the file say what it prints. It costs one line for each.
5. **Build with odd numbers too.** The usual ones hide what breaks.
6. **Words are learned from people, and other people have others.** Plan for that: write down what was not understood, and learn from it.
7. An order of two words, a common word in a list of forbidden ones, a word that opens a door: these three made most of the mistakes.
