# Liyab IDE: Embedded Rust, made simple

Liyab IDE is where you write Rust for a microcontroller, build it and put it on the board, with
a teacher beside the editor. It is laid out like the Arduino IDE: Verify, Upload, a board, a
port. It is written in Rust itself. These pages call it Liyab for short.

It is for someone who has never written a line of Rust, and for someone who is writing their own
driver. Created by Jan Clyde T. Talosig.

*Liyab* is Tagalog for a blaze, said li-YAB. The teacher in it is Lia, said LEE-ya.

![The window as it opens](docs/pictures/window.png)

## Where it stands

**2 January 2027: on its way to the Microsoft Store, and not in it yet.** On 1 January the owner decided that 0.1.0 goes there as it is, with a listing that says what Lia is and what she is not. Since the package
of 22 December eleven rounds have changed the program: a bank of answers, a judge that was taught anew, words for an error, programs for a request with its details, chats that are kept, lights on a strip, drawings on an
OLED. [docs/RELEASE-0.1.0.md](docs/RELEASE-0.1.0.md) says where each gate stands for this program, and [docs/TESTS.md](docs/TESTS.md) what was run.

**What was said on 22 December 2026: verified again after a deep check, packaged for the Microsoft Store, tested on
a clean Windows, and not in it yet.** On 21 December the owner asked for a deep check for bugs and
visual bugs before anything is released. It found 26 faults, among them a sketch nested deep that
ended the program and a serial monitor that hid the newest line in a low window, and the tests on a
clean Windows found two more: on a Windows set to light, as Windows comes, the menus were pale grey
with white words, and with no network Get ready quoted curl's warning instead of its error. All 28
are mended, each with a test where a test can hold it ([docs/TESTS.md](docs/TESTS.md)). The full
verification then passed every stage on the mended source (run `20261222-081852`, with 124 runs of the window
at four sizes and 2,904 firmware builds for ten boards among them), a clean checkout of it builds,
and the Store package was made from the very program that run worked, with the nine pictures of the
listing taken again. On a clean Windows that package passed Microsoft's certification kit, was
installed, started and used for two boards, and with no network said why it stopped. What is left
is the owner's: the account, the name and Submit. [docs/RELEASE-0.1.0.md](docs/RELEASE-0.1.0.md)
says where each gate stands and what was not run.

16 December 2026, version 0.1.0, course and coaching preview (based on build 15).

[Course, research and improvement procedure](docs/COURSE-AND-LIA.md). The course now
covers 408 topics. A workshop is a short worked case, quiz and exercise,
not a claim that an unsupported chip can be flashed. The voice icon means a recording
is present. Read means the step is available as text. The local training preview now has all 5,798
recordings. The bank is not committed to Git.

**Ask Lia, then start a separate sketch.** Try “Read the knob at 20 Hz, smooth it using a
5 sample moving average and blink the LED every 900 ms.” Lia separates the two clocks and
can open her proposed program in a fresh file. Check it and press Verify before using hardware.
When **Sensor plan** is visible, try “Set the heartbeat to 2 Hz instead” and then
“Report every second.” Lia revises the proposal, not the open editor. **Start fresh**
forgets the proposal. [Follow a worked conversation](docs/COURSE-AND-LIA.md#round-4-revising-a-sensor-plan).

| | |
|---|---|
| Builds programs for | 10 boards: 6 of the ESP32 family, the Waveshare RP2040-Zero, the Raspberry Pi Pico, the STM32 Blue Pill and the STM32 Black Pill |
| Can put a program on | The 6 ESP32 boards, with espflash, and the two RP2040 boards, as a UF2 file copied to the drive the board shows. For the two STM32 boards it leaves a `.elf` and a `.bin` file for an ST-Link |
| Knows of, and says what each still needs | 10 more boards: Arduino Uno, Nano and Mega, ATtiny85, Digispark, Pico W, Pico 2, micro:bit v2, nRF52840 DK, PIC32MX |
| Says Rust cannot program | 4: three 8-bit PICs and the ESP8266 |
| Course | 408 topics, 2,489 steps, 391 quizzes. Includes 234 workshops and 62 new executable Rust models. |
| Examples | 148: 89 for the ESP32, 56 written with the Liyab libraries, which build for every board, 2 for the RP2040 and 1 for the STM32. The list begins with the ones of the libraries. One of them is the bare frame a new sketch begins as |
| The Liyab libraries | 39, on the Libraries list: 11 for the board itself and 28 parts by name. One line at the top of a sketch brings them all in, as an include does in the Arduino IDE: `use liyab::prelude::*;`. Every word of them is explained, on the card of each library and in `docs/LIBRARIES.md`, and can be looked into from the editor |
| What Lia answers in Ask | 1,046 notes on Rust, electronics, networks, Liyab and programming, 517 questions that are usually asked next about a part or a word ("how many can I connect", "it shakes"), what 111 parts are, how they work and what they look like, 231 subjects for who types one and nothing more ("esp32 uart code"), a list of 1,173 things with what each is and mostly when to take it ("relay or MOSFET", "Rc vs Arc", "what is torque"), what measures 47 things, what two parts do together ("rfid and servo code"), and every library, word, board, pin and numbered error. Behind them stands a bank of some 91,000 short answers for what no note says, written by a large language model and read again by it before they went in. One small net weighs all that could be said to a question, notes and bank alike, and the likeliest is said. A second question may leave out the name: she knows what the first one was about. When no note is sure she asks which is meant, or names the lesson that teaches it. 128 of the notes say how a thing is done, with lines of a program that a button puts into the sketch. "Beep when the door opens" is a wish: she puts that program together, with its wires. Details are kept: "turn the servo to 45, wait 2 seconds and go back to 0", "turn on a fan above 30 degrees and show the temperature on the OLED" ([study 44](docs/research/44-what-was-asked-for-and-what-she-gave.md)). Every question is kept with its answer on the student's own computer, under History, until it is deleted there. And she has 153 small programs without parts, each of them run. She speaks each answer, and says so when she has none |
| Parts looked up and listed | 53 kinds of sensor, display and module, in `docs/SENSORS.md` |
| Crates from crates.io on the same list | 9 |
| Put on a real board | **Two: the Waveshare RP2040-Zero and the ESP32-C3 Super Mini**, on 13 and 14 December 2026. On both a program of the Liyab libraries runs and prints over USB, and is uploaded with no finger on a button: from a terminal, and with the Upload button of the window. The light of the RP2040-Zero shows the colors the program names: its owner looked, and he has uploaded to it from his own window. Both ran the programs of five lessons on the chip exactly as the lessons give them, and both did what was typed to them in the serial monitor |
| What you build with it | Is yours, to use, to share and to sell: the Liyab libraries, the examples and the programs of the lessons are under the MIT License. The application itself is free and may not be sold |

Two boards have run what Liyab builds: `docs/HARDWARE.md` is the record, with the fourteen
faults the boards found in the program, one in the record of it, three of the eleventh
build, in an example, in a tool and in a test, and one of the twelfth, in two tools. No
STM32 has, and no part was wired.
Everything else that is said here was run on the computer. `docs/TESTS.md` says how, and
lists what was not run.

The tenth build is of the afternoon of 14 December: what a student builds became theirs, and
the shelf "How a microcontroller works" got its first five lessons, each run on the real
ESP32-C3.

The eleventh build is of that evening, after the owner had used the tenth. The opening is
slower. The box of Ask is the student's own, and Lia speaks her answers and moves for them.
What a lesson is about is marked to the very word. A word of a sketch or of the libraries
can be looked into, gone to and come back from, and the simulator steps over and out. A
sketch that still holds a placeholder for the name of a network is not sent. And the
libraries have two more: a rhythm for each thing a sketch does, and a board that hears
what is typed to it, which ran on both real boards.

The twelfth build is of the night after, and is one thing: a File button at the top, with
a new sketch, Open, which takes a sketch from anywhere on the computer, Save and Save as.

The thirteenth build is of the early morning of 15 December, after the owner had used the
twelfth and written six messages. The window has the menus of the Arduino IDE now: File,
Edit, Sketch, Tools and Help, and the right mouse button opens a menu for the word it is
pressed on. The editor finds and replaces, comments lines out, tidies a sketch with
rustfmt, renames a name everywhere, and offers the words that fit as they are typed. A line
can be marked for the simulator to stop at. Lia answers a question about how a thing is done
with lines of a program, and a button puts them into the sketch. A new sketch is the bare
frame, with no program in it. Changes are asked about before another program takes the
editor. The lists at the left were drawn anew, a lesson can be left at any step, and six
lessons teach all of it. The owner's own Liyab was open for most of that morning and held
both ports, so this build was put on a board only once, at its end: the RP2040-Zero.

Build 14 introduced `color` and `milsec()`. Build 15 adds `microsec()`, the four calculator
keys, a knob scale called `kilo()` and readings such as `meter.microAmps()`. Older sketches
still build. The editor and Lia show the new names. Debug now keeps the part of each wait
that is shorter than a millisecond, so short waits add up as they do on the chip.

## What it does

**It opens with Lia writing a program.** She waves, takes out her laptop, and the editor comes
out of it. What she types goes across to the caret: the blink of the Liyab libraries, the
first example on the list, beginning with the one line that brings them in. She stops, has
the idea for the rest, and types it faster. Verify builds it. She sends it over with a bolt from her hand, what
was typed becomes the mark of Liyab, and the mark blinks as the program says. Then the name
comes, Liyab IDE, and she shows it. It takes a little over ten seconds, slowest where there is
something to read, and a click, Esc or Space ends it sooner. Clicking the mark at the top left of the window plays it again.

A camera goes through it. It begins close on Lia, draws back as the editor opens, goes in on
the code as she types the rest, draws back for the bolt and is jolted by it, goes in on the
mark as it comes whole, and draws back to the name. The board of pads behind her moves less
than she does and a few sparks in front move more, so the scene has depth. And it is heard:
her keys, the air of the editor opening, the two notes of the compiler's yes, the bolt, the
thud of the mark, the tick of its light, five notes for the name. No sound is a recording:
each is made by arithmetic, in `sound.rs`. The speaker button turns them off with her voice.

![The camera of the opening at four moments](docs/pictures/opening-camera.png)

![The opening as it is heard: pitch over time](docs/pictures/opening-sound.png)

![The opening: Lia types, has the idea, sends the program, and the mark blinks](docs/pictures/intro.png)

**It fills the screen, and has its own three buttons.** At the top right are the buttons that
put the window away, make it a window or the whole screen again, and close it. Closing takes
two seconds, in which Lia waves, and any key ends it sooner. F11 goes between the whole screen
and a window.

![The closing](docs/pictures/closing.png)

**Lia codes beside you.** Keep typing in the editor with the **Lia** tab open. She walks
left, sits at her keyboard and starts typing. Slow down and she looks up. Stop for a few
seconds and she walks back. The colored lines on her monitor follow editing activity, not
the contents of your sketch.

- **Pick a window.** Click a colored dot below the workbench, or click the view name to cycle
  through Ember bay, Cherry hill, Jellyfish cove, Rainy pines, Snow lanterns and Moon station.
  Ask and the close camera share the view. Liyab remembers your choice.
- **Play a story.** Look for the sparkle at the top right when Lia is free. The crab brings a
  letter, a flower grows, bubbles rise, or Lia nods off for a nap. She draws from 12 little
  stories without repeating one until she has used them all. You can also wait for one.
  The stories stay out of lessons, debugging and error explanations.
- **Explore the bench.** Click Lia for a gesture, drag sideways to turn her, or try catching
  the crab. The bottom left button switches cameras. The monitor starts the simulator.
  The breadboard switches a virtual light, or advances the trace when it controls that light.
  None of these clicks writes to a board.
- **Look for feedback.** A lock means to look at borrowing or mutability. Mismatched shapes,
  a magnifier and brackets point to different problems. Read the compiler message for the
  actual fix. Ordinary clicks cannot turn a failed build into a celebration.
- **Prefer a still view?** Select **Tools > Reduce motion**. The changing light in a trace
  still reports what the simulated program does.

![Lia sits down to code, helps fix a build and plays with the crab in six views](docs/pictures/lia-workshop.gif)

The animation above is a silent preview drawn by the Rust renderer. The app draws each frame
itself, not from this recording. In **Ask**, try a starter question or type your own. Nothing
is prefilled. Short quiz layouts keep Lia in the tab to leave room for all the choices.

![Lia in the close view](docs/pictures/lia-close-view.png)

**A lesson is a few minutes with Lia and a program you run.** The lines a step is about
stand on an ember ground, with a bar at their left and their numbers in ember, and the rest
of the program dims. In those lines the very words Lia says are marked, and the same words
are in ember in her caption, so the eye goes from her sentence to the word. Lia says the
step aloud. When a step asks you to do something, Liyab sees when you have done it. A
door beside Back and Next leaves the lesson at any step, and puts back what was in the
editor before it.

![A lesson, with the lines it is about lit](docs/pictures/lesson.png)

![The words a step is about, marked in the lit lines and in what Lia says](docs/pictures/lesson-marked.png)

**A lesson points at what it speaks of.** When Lia speaks of a part of the window, a box of
light goes to that part, the rest of the window steps back by a third, and a pointer travels
there from her. The key that does the same thing is shown beside it. When a step opens a list
or steps the simulator itself, the pointer goes to the control and presses it first, so
nothing changes without your seeing what was pressed. With the setting that reduces motion
everything is simply where it belongs.

![The light on Verify, with its key](docs/pictures/lesson-light.png)

**There is a lesson for every part of the window.** The shelf "The window, part by part" has
20: the bar at the top, the six lists, the editor, what a build says, the serial monitor,
stepping through, finding a mistake by stepping, Lia and Ask, the Board tab, the Libraries
list, your sketches, tools and keys, putting a program on a board, and looking inside a word.
Six came with the thirteenth build: the menus, Tools line by line, the Edit menu, the right
mouse button, debug mode from opening it to a mended mistake, and the words that are
offered. In them Lia opens each menu herself and presses the right button on a word, and
then it is your turn. 21 steps of the shelf are yours: "open the Examples yourself", "press
Play and wait until it stops at line 27", "click on rest, press F2, type gap". Liyab sees
when you have done it.

![A step that is the student's: stepping the simulator](docs/pictures/your-turn.png)

![A lesson on the Ask tab: its words and its buttons come along](docs/pictures/lesson-on-ask.png)

**Under the libraries is the chip, and five lessons open it up.** The shelf "How a
microcontroller works" begins with what is inside the chip and where everything in it has
its address. Then a register: a row of switches at one address. One lesson reads the row
that says what every pin is driven to, and watches one switch follow a pin. The next writes
to the rows itself, and the light blinks with no library switching it. The address in the
program is the one of the chip of the board that is chosen: 0x6000_4004 on an ESP32-C3,
0xD000_0010 on an RP2040. What those lessons say a real chip prints was read off a real
ESP32-C3 Super Mini, with the program exactly as the lesson gives it.

![Three registers by their addresses, for the ESP32-C3](docs/pictures/lesson-on-the-chip.png)

![The same lesson for the RP2040-Zero: other addresses, and another pin](docs/pictures/lesson-another-chip.png)

**The short way: the Liyab libraries.** A program can be written in the words of the board, as
in the Arduino IDE. One line at the top brings them all in: `use liyab::prelude::*;`. Then
`Board::start()` gives the light, the button and the pins of the board that is chosen, and
`board.led.toggle()` blinks it, on an ESP32, an RP2040 or an STM32 alike. 25 parts have a
name: a DHT22, a BME280, an OLED screen, a servo, a load cell and others. Together they are
the kit: Rust that Liyab writes beside your program, and a lesson opens it up and shows what
is under it. A new sketch begins with them, and so do the lessons and the list of examples.

They are explained in three places, all read from the sentences written over the functions of
the libraries themselves, so that none can fall behind the code: the shelf of 15 lessons
called "The Liyab libraries", the card of each library, which lists its every word, and
`docs/LIBRARIES.md`, a guide of a thousand lines with the pins of every board.

**The words are plain English.** A word is made short only where the short form can still be
read, as `elif` can in Python. Where a word of the libraries was hard to read, it was given a
plainer one on 15 December 2026, and the old one still builds:

| Now | Before | What it is |
|---|---|---|
| `board.led.color(r, g, b)` | `colour` | the color of the light |
| `board.led.has_color()` | `has_colour` | whether the light can show colors |
| `milsec()` | `millis()` | milliseconds since the board started |
| `microsec()` | `micsec()`, `micros()` | microseconds since the board started |
| `knob.kilo()` | `per_thousand`, `per_mille` | position from 0 to 1000, with 500 halfway |
| `temperature.dec()` | `as_decimal`, `as_f32` | a reading kept in tenths, as a decimal number for math |
| `meter.milAmps()` | `milliamps`, `milliamperes` | whole milliamps on an INA219 |
| `meter.microAmps()` | new | microamps, including fractions of a milliamp |
| `knob.milVolts()` | `millivolts` | millivolts on a pin, an INA219 or an ADS1115 |
| `knob.microVolts()` | new | microvolts on the same three parts |

The capital `A` in `milAmps` and the capital `V` in `milVolts` matter. With a 0.1 ohm
shunt, the INA219 measures in steps of 100 microamps. A reading of 700 microamps is
zero **whole** milliamps. Read `meter.microAmps()` directly to keep the smaller steps.
Both methods can also give `None`: the meter did not answer. That is not zero.

**Four calculator keys.** In a sketch with `use liyab::prelude::*;`, put these lines inside
`main` after the board starts:

```rust
let n = 42_u8;
println!("{} {} {} {}", dec(n), hex(n), bin(n), oct(n));
// 42 2A 101010 52
```

The number does not change. Only the way it prints does. Try `15` instead, or ask Lia
"How do I print all four bases?" The lesson **Time and printing** also runs this example
in Debug without a board. To calculate with a sensor reading, `temperature.dec()` is a
separate method that returns an `f32`.

![Debug shows the number 42 in decimal, hexadecimal, binary and octal](docs/pictures/calculator-keys.png)

**Two things at once, and a board that listens.** `Every` gives each thing a sketch does a
rhythm of its own: the loop asks whether it is time yet and waits nowhere, so a light can
blink while a button is watched. And `heard()` gives a sketch what is typed in the Send box
of the serial monitor, a whole line at a time: `line.is("on")` compares it with a word, and
`line.number_after("blink")` reads a number behind one. The example that listens ran on a
real RP2040-Zero and a real ESP32-C3 Super Mini, with lines typed to each as the Send box
sends them. An RP2040 also keeps the newest lines a sketch printed while nobody listened,
so a monitor that is opened late shows what the board said last.

![The card of the typed lines, with its words, and the sketch that listens](docs/pictures/typed-lines.png)

![The real window, typing to a real RP2040-Zero through the Send box](docs/pictures/real-zero-listens.png)

![A blink in the words of the kit, and the examples written with it](docs/pictures/kit.png)

**Verify is one button.** You write one file. Liyab writes the Cargo project behind it, with
the crates that file names and no others, builds it, and says how much of the chip's flash the
program takes.

![A build that passed](docs/pictures/built.png)

**The first build for a board says that it will take minutes.** Every crate the board needs
is built once, into a folder that is that board's alone, and after it a build takes seconds.
On this laptop the first build took two and a half minutes for the ESP32-C3 Super Mini with
nothing else at work. No two boards share that folder, not even two with the same chip: when they did, a
program built for one could be handed over as the program of the other.

![The first build for a board](docs/pictures/first-build.png)

**An error is shown before it is read.** The line is tinted and the word underlined. Lia says
what it means and what to try, in words a beginner knows. 44 of the compiler's error numbers
have such an explanation.

![An error, explained](docs/pictures/error-explained.png)

**Ask answers without the internet, and aloud.** Three small supervised classifiers,
reviewed notes and bounded Rust generators are used instead of a general language model.
The box is empty until you type in it. Lia thinks for a moment, and then she
says the answer: the picture of her draws back to show her hands, her mouth follows her
voice, and she holds herself by what the answer is about, counting on her fingers, pointing
at code, warning. What only a screen can carry, a few lines of a program, is shown under
what she says, with the lesson that goes further and what to ask next.

She answers from 1,046 notes that were written for her: Rust from a variable to a lifetime,
electronics from a resistor to a watchdog, networks, Liyab itself, and programming at
large. Or she reads the answer off what is in the window: the pin of the light, what pin 5
is on the board that is chosen, the waits in your program, the error, a step of a lesson.
Ask her "servo", or "what does turn_to do", and she answers from the source of the Liyab
libraries: the wiring, the lines, and each word. A slip of the keys is mended, and a
question in Tagalog, Taglish or Bisaya is read as English. When two things may be meant she
asks which. When she has no note she says so, offers what is nearest when something is, and
the question is kept in a file on your own computer for whoever writes her notes next.

![Ask: the question over the answer she speaks, and the lines that are only shown](docs/pictures/ask-answer.png)

![Ask, when she has no note: she says so](docs/pictures/ask-no-note.png)

![Ask, with the pin of the light](docs/pictures/ask.png)

![Ask about a library: what it is, how it is wired, its lines and its words](docs/pictures/ask-library.png)

![Ask about one bit: the four lines, and the lesson](docs/pictures/ask-the-shelf.png)

**How a thing is done is answered with lines of a program.** "How do I blink the led 3
times", "how do I read a knob", "how do I make a traffic light": 128 of her notes are
recipes, written with the Liyab libraries, and every one was built for each of the ten
boards before she was given it. The lines stand in the colors of the editor, and a
button puts them into the sketch under the line of the cursor, as far in as that line
stands. A word written another way is put right in the answer: ask about
`board.led.colour(255, 0, 0)` or `millis`, and she says that the word is `color` or `milsec`.

**She knows her own window.** What Liyab is, how to bring an Arduino sketch over, where a lost sketch may be, how to make
the text larger or her voice quiet: every button and every panel has a note, and a small judge of its own finds it when
it is asked for in other words (`docs/research/36-what-nobody-outside-asks.md`).

**She keeps the thread.** After "how do I use a servo" you can ask "how many can I connect", "it shakes" or "what can I build with it", and need not say
the name again. "Shorter", "line by line", "give me the whole sketch", "use a relay instead" and "can I do that on the Pico" are worked out from the answer before.
Over the answer stands what it goes on from (`docs/research/37-a-question-goes-on.md`).

**She knows what a class asks.** "How does a servo work", "which sensor detects smoke", "rfid and servo code", "my stepper is not working", "which pins for the RFID": each of these
kinds has a table of its own. When she is nearly sure she shows the answer as "My best guess", with the others below it. On six lists of a lab class, each read once with the
program frozen, she was right at once in 49, 51 and 58 of 100, and with the tables in 72, 84 and 63. An AI assistant wrote and graded them (`docs/research/38-the-first-hour.md`).

**She knows what people type.** Nobody writes a sentence into a search box: "esp32 web server tutorial", "dht11 not working with esp32", "rust u8 to enum". Two lists of 100 such questions, taken from the suggestions of a search
box and dealt by a hash, stayed sealed until the program was frozen. Of those that are about her subjects she was right at once in 73 of 100, and 54 before; for another 9 the right answer stands among those she offers. An AI
assistant graded them (`docs/research/39-what-people-type.md`).

**And what they type about other things.** A second pool of such questions, asked with other beginnings, showed how much of that had only been learned by heart: she fell back from 69 to 49 of 100. So the kinds got tables. "bme280 vs dht22" puts the two side by side with
when to take which, "how to test a relay" says how to find out, "can arduino run on 9v" is read off the board, and "rust vec remove by value" shows the lines. On four more sealed lists, 371 questions that are hers, she was right at once in 75 of 100, and 54 before
(`docs/research/40-a-harder-search-box.md`).

**She was asked why she misses.** 142 misses were read one by one. For half of them no answer had ever been written. New notes were weighed by a rule that had only seen old ones, so they were hardly used. And at a whole sentence she often
knew the answer and only asked back. So there is a bank of answers now, a second rule for what is new, and at a whole sentence she shows her best guess, says that it is one, and keeps the others below it. On sealed lists she came from 47 to 57 of 100
right with search words, from 40 to 67 with whole questions that people typed, from 22 to 41 with such questions that were all new to her, and from 41 to 63 with the sentences of a class. That is much, and it is not ninety. An AI assistant graded them
(`docs/research/41-why-she-misses.md`).

**What is stored and what is chosen.** For 4,800 sentences of a class all that could have been said was graded. Something that is stored answered 89 of 100, and what she showed answered 44. So the choosing was weak and not the knowledge: the network that
judges an answer had never been asked about a whole sentence. It was taught on them, and one choice over everything took the place of a row of gates. On two sealed lists of class sentences she came from 55 to 69 of 100 right, and on two of search words
from 66 to 74, graded without knowing which program an answer was from. An AI assistant graded them (`docs/research/43-what-is-stored-and-what-is-chosen.md`).

![Left: of 914 class sentences something that is stored answers 89 of 100, she showed it at 48, and shows it at 61 now. Right: right answers of 100 on sealed lists, before and now](docs/research/round29/stored-and-shown.png)

![Ask: the lines of an answer, put into the sketch under the line of the cursor](docs/pictures/ask-lines.png)

**A wish gets its program.** "When it gets dark turn the lamp on", "turn the motor when button
pressed", "count the presses and show them on the screen": nobody can write a note for every
pair of a sensor and a thing to be switched. So she takes the wish apart, looks up each part in
it, and puts a program together from pieces that were checked, with the wires of every part. What
she took for granted is said under it: which pins, how dark is dark, how often it looks. She does
so only where every word of the wish is known to her. With one word she does not know she shows a
note, or asks which is meant. Small programs that need no part are there too, "sort a list of
numbers", "is 17 a prime number": 153 of them, and each was compiled and run on a computer, and
what it prints was compared with what it should print. The programs with parts are built for every
board. They have not been run with the parts wired to one.

**And a request keeps its details.** "Turn the servo to 45, wait 2 seconds and go back to 0", "turn on the pump for 10 seconds every 6 hours", "show hello in the center of the OLED", "start the stepper with one switch and
stop it with another": what sets it off, what is done, how long and in which order are read by rules, and the title of the answer says what she understood. What nobody said she puts in, and names it. On three sealed
lists, 301 requests that strangers had written in forums, 32 of 100 get a program that does what they ask, and 23 did before. Another half get the right part or a piece of the task, and one in six gets nothing that
helps. An AI assistant graded them (`docs/research/44-what-was-asked-for-and-what-she-gave.md`).

![A request with two angles and a wait: its program stands first, below it what she says](docs/pictures/ask-a-request.png)

![Of 100 requests of strangers, how many got a program that fits: before this round and now](docs/research/round30/asked-and-given.png)

**What was said is kept.** Every question stands with its answer under History, by the day, on the student's own computer and nowhere else. It is opened again as it was, searched, deleted one at a time or all at
once, and a switch stops the keeping. Under an answer stand "It helped" and "Not this". Whoever wants to help saves a copy and hands it over, and `tools/from_chats.py` makes a list of what she has to learn from it.

![History: the questions of today, each with a way to delete it, and the switch that keeps them](docs/pictures/ask-history.png)

**Step through walks the program with no board.** A simulator reads the program as it is written
and shows the line it is on, the names and their values, and the pin of the light going high and
low. It says each operation in words, with a test in the words of the sketch: "wait > 100 is
true: the block runs". It can go back a step. It stops at what it cannot follow and says so. It
does not guess. Over takes a function that is called as one step, Out runs to the end of the
one the program is in, and Look inside opens where the word on that line is written. A
click beside the number of a line, or F9, marks the line with a red dot: Play then runs
quickly and stops by itself when the program comes to it. Ctrl+F10 runs to the line of the
cursor once, and leaves no mark. Three lessons teach it: stepping, finding a mistake by
choosing one value and watching it, and stopping where you choose.

![Play stopped at the line that was marked](docs/pictures/debug-stop.png)

![Stepping through a blink](docs/pictures/debug.png)

![A step over a function that is called](docs/pictures/step-over.png)

**A word can be looked into, as in the editors programmers use.** Alt+F12 on a word opens
where it is written, in a panel under the line: its sentence and its lines, for a word of
your sketch and for a word of the Liyab libraries alike. Whose word it is, is worked out:
`board.led.toggle()` is the `toggle` of a light. F12 goes to where a word of the sketch is
written, and Alt with the left arrow comes back. The mouse does the same: Ctrl and a click
goes there, the right button has a menu, and a pointer that rests on a word is told what
the word is. A lesson teaches it.

![Looking inside toggle: the lines of the library, under the line that names it](docs/pictures/peek.png)

![What the pointer is told of a word it rests on](docs/pictures/peek-told.png)

![The menu of a word](docs/pictures/peek-menu.png)

**Libraries are a list, as in the Arduino IDE.** It has three parts. **Liyab** has the 34
Liyab libraries: 9 for the board itself and 25 parts. A row opens to the few lines that use it,
a button that opens its example, one that copies the lines, and under them every word of the
library with what it does. A search finds a part by what
it is sold as: `hc-sr04` finds Ultrasonic, `74hc595` finds ShiftRegister. **Crates** has 9
crates from crates.io. Choosing one writes a line into your program, Liyab reads that line and
gives Cargo the crate and its version, and removing it takes that line and nothing else of
yours. **In use** has what the sketch that is open uses, of both.

![The Liyab libraries, with the card of the servo open](docs/pictures/libraries-liyab.png)

![A sketch that uses three of them, built](docs/pictures/libraries-in-use.png)

![The crates](docs/pictures/libraries.png)

**A board comes with its pins,** and with what to know before you wire it. A pin map is drawn
only where two sources agree on every pin. Four boards have one so far.

![The pin map of the ESP32-C3 Super Mini](docs/pictures/board-pin-map.png)

**The RP2040-Zero and the Pico take a program as a file.** Liyab makes the UF2 file itself, and
copies it to the drive the board shows when it is plugged in with BOOT held. A board that is
already running a program of Liyab's, or MicroPython, is asked to become that drive by itself:
an upload then takes under two seconds, with no finger on a button. This was done on a real
RP2040-Zero.

**It has run on real boards.** Two so far: a Waveshare RP2040-Zero and an ESP32-C3 Super
Mini. Upload builds the program and sends it, in a second or two. A serial monitor that was
open is closed for the upload and opens again by itself when the board is back, so the first
thing the new program says is on the screen. What the chip says of itself while it starts is
shown in a quieter color, so that the lines of the program stand out.

![The real window after an upload to a real ESP32-C3 Super Mini](docs/pictures/real-c3-uploaded.png)

![The serial monitor, open again by itself after the upload](docs/pictures/real-c3-monitor.png)

![The same on a real RP2040-Zero, on the morning of 14 December, when the course was five lessons shorter](docs/pictures/real-zero-monitor.png)

**A program goes only to its own board.** The port that is chosen follows the board that is
chosen. With two boards on the desk, Liyab does not send the program of one to the other: a
port that is known to be another board is refused, in plain words. Two boards of the ESP32
family cannot be told apart by the computer, so there the tool that sends the program finds
out, before it writes anything, and Lia says which chip is on the port and which boards have
that chip.

![A port that is another board's: nothing is sent](docs/pictures/real-wrong-board.png)

![A chip that is not the one of the board that is chosen](docs/pictures/real-wrong-chip.png)

**A sketch that still holds a placeholder is not sent.** The sketches that join a network
say `YOUR_WIFI_NAME` and `YOUR_WIFI_PASSWORD` where yours belong, with a note on each line.
Verify builds them as they are. Upload does not send one that still holds a placeholder,
because it could never join: a card says which lines to fill in, and takes you to the
first. Nothing is built for it and no port is opened.

![The placeholders in a sketch that joins a network](docs/pictures/placeholders.png)

![Upload pressed with the placeholders still in, and a real board on the port: nothing is sent](docs/pictures/real-placeholder.png)

**When an upload fails, Lia says why.** A port another program holds, a board that could not
be asked to take a program, a port that is gone, a chip that does not answer: each has its
explanation and what to try. She has her own words for it too, and does not send you to the
Problems tab for a program that built.

![A port another program holds, on a real RP2040-Zero](docs/pictures/real-port-held.png)

**A port can be locked.** Beside each port in the list at the top is a padlock. A locked port
is never opened, never sent to, and never chosen by Liyab itself. It is for a board that is
busy with other work. The lock is kept under the device's own numbers, so it holds when the
device is plugged into another socket.

![The list of ports, with one locked](docs/pictures/port-lock.png)

![The Waveshare RP2040-Zero, with what to know before wiring it](docs/pictures/board-rp2040-zero.png)

**An STM32 builds, and Liyab says plainly what it cannot do yet.** It cannot put the program on
a Blue Pill or a Black Pill: that wants an ST-Link. Verify leaves two files beside the program
for the tool that drives one: a `.elf`, which STM32CubeProgrammer and probe-rs open, and the
same program as one flat piece, a `.bin`, which belongs at address 0x08000000.

![A blink built for the Blue Pill, and the two files](docs/pictures/board-bluepill-built.png)

**A board that is not ready says so.** A planned board says what it still needs. A chip that
Rust cannot program at all, such as an 8-bit PIC, says that, and why. `docs/CHIPS.md` has the
whole of it: what Rust can program, what it cannot, and what it would cost to add a family.

![A planned board](docs/pictures/board-planned.png)

![A chip Rust cannot program](docs/pictures/rust-cannot.png)

**The serial monitor draws the numbers a board prints,** each line of the plot with its name.
In this picture the lines were fed by a script, not by a board. While the monitor is open,
a box beside its button sends a line to the board, and a sketch takes it with `heard()`.

![The serial monitor](docs/pictures/serial-plot.png)

**Tools says what is on the PC** and what each board needs of it.

![The Tools list](docs/pictures/tools.png)

**The menus are those of the Arduino IDE.** Above the bar with Verify and Upload stand
File, Edit, Sketch, Tools and Help. Every line has a small picture, its name and the keys
that do the same, and a line that cannot be done just now is dim. Tools is the workbench:
Auto format, Archive the sketch, which packs the sketch and the project around it into one
ZIP file, the libraries, the serial monitor and the serial plotter, the board and the port,
each with its list beside the menu, Get board info, which says what Windows knows of the
board without opening its port, and what is installed. Help has the lessons, and the one
that goes through these menus line by line.

![The Tools menu, with the list of boards beside it](docs/pictures/menu-tools.png)

**Edit works on the text.** Undo and redo, cut, copy and paste, and Copy for a forum, which
puts the sketch between two fences that say it is Rust. Ctrl+/ makes a comment of the lines
that are selected and takes it off again, Tab and Shift+Tab move them in and out, and Ctrl+L
goes to a line by its number. Ctrl+F finds a text and marks every place it stands, with a
count, and Ctrl+H writes another in its place, one place at a time or all at once. Ctrl+T
has rustfmt tidy the whole sketch, and F2 gives a name another name in every place it
stands as a word of the program.

![Finding and replacing](docs/pictures/find-replace.png)

**The right mouse button opens a menu for one word.** Go to definition, Peek, Go to a part
of the sketch, Rename, Change all occurrences, Auto format, Format the selection, Comment,
undo and redo, cut, copy and paste, and Ask Lia about it. While the simulator shows, two
lines come first, Run to this line and Break at this line, and beside the name at the top
of the menu stands what the name holds at that step.

![The menu of the right button while the simulator shows](docs/pictures/right-button.png)

**Words are offered as they are typed.** After a dot the list holds what the part before it
can do, each with the sentence its source has over it: after `board.led.` it has on, off,
toggle, color and the rest. A text, a list, a number and an `Option` have the words of Rust
there: `trim`, `sort_unstable`, `clamp`, `unwrap_or`. On a line of its own it holds the names of the sketch, the
words of the libraries, and whole shapes: a loop or an if with its brackets. Tab or Enter
puts the chosen word in, and Ctrl+Space asks for the list. A word that is nearly right is
offered too: type `colour`, as Britain writes it, or `millis`, as the Arduino IDE has it, and
`color` or `milsec` is offered as the word that was meant. And when a slip gets as far as
Verify, the card about the error shows the line that mends it, with what changes in color and
who proposes it, the compiler or Lia. A button puts it in.

![The words a light has, offered after a dot](docs/pictures/words-offered.png)

![What the compiler proposes, with the button that puts it in](docs/pictures/did-you-mean.png)

**A new sketch is the bare frame.** The lines every program needs, a place for what runs
once when the board starts, and a loop for what runs again and again, with no program in it
yet: what the Arduino IDE gives as an empty setup and loop. The plus of the Sketches list
offers two more beginnings, a blink and a sketch that prints. In that list the right mouse
button on a sketch, or the three dots of its row, renames it, makes a copy, shows it in its
folder or deletes it, and what is deleted goes to the Recycle Bin of Windows.

![A new sketch: the frame, and no program yet](docs/pictures/new-sketch.png)

**Changes are asked about before they are lost.** A dot beside the name says that the sketch
has changes that are not saved. When another sketch, an example or a new sketch is about to
take the editor, or Liyab is closed, a small window asks first: Save, Do not save, or
Cancel.

![The window that asks before changes are lost](docs/pictures/save-your-changes.png)

**File is where a sketch begins and where it is kept.** The File menu has what the Arduino
IDE has under File, for the one file that a sketch is: a new
sketch, Open, Save, and Save as. Open takes a sketch from anywhere on the computer, a memory
stick or the folder of a class, in the window Windows itself shows for choosing a file. Save
as keeps what is in the editor under another name or in another folder, and Windows asks
before a file that is there is written over. Under them are the sketches of last time. A
sketch from elsewhere stays where it is, and Ctrl+S saves it there. Liyab opens files of
Rust only, and says so of anything else.

![The File menu, with the sketches of last time](docs/pictures/file-menu.png)

**The text of the editor can be made larger and smaller,** from 60 to 300 percent, or fitted
to the width of the editor, and Liyab keeps the size. The borders of the list, of Lia's panel
and of the output can be dragged, and a double click puts one back.

![The editor at twice its size](docs/pictures/zoom.png)

**It fits a small screen.** The window can be as small as 960 by 540.

![The smallest window](docs/pictures/small-window.png)

## Run it

You need Windows. Only Windows 10 was tried.

If this folder already holds `target\release\liyab.exe`, start that. It is 448 MB
(447,592,960 bytes on 26 December). It opens filling the screen, plays the opening, and then Lia says hello
aloud. The speaker at the top right turns her voice and the sounds off. `liyab.exe --windowed`
opens it as a window.

Her recordings, 327 MB, are built into the program and are not in the repository. A program
built from the repository alone has everything but her voice, and `liyab --version` says so.
With the file `lia.bank` beside it, she speaks.

To build it yourself you need Rust 1.95 or newer, installed with [rustup](https://rustup.rs):

```
cd liyab
cargo build --release
target\release\liyab.exe
```

A first build compiles 375 packages. It took 16 minutes on this laptop on 12 December,
when there were 330, and was not timed again. After it, a change builds in about four and a
half minutes.

To build for a board the PC needs a little more, and Liyab fetches it. When something is
missing, the Tools list in the window shows a card, Get ready, that says what it will fetch,
from where and about how much, and does nothing until it is pressed. It puts rustup and Rust
1.95.0, the chip's part of Rust and the board's crates into Liyab's own folder
(`%LOCALAPPDATA%\Liyab`), and never changes a Rust you already have. For the ESP32, S2 and
S3 it also unpacks Espressif's Rust and the Xtensa linker (about 485 MB), and when Microsoft's
C++ Build Tools are missing it starts Microsoft's own installer for them. About 180 MB comes
from the internet for a board of the stable channel, and 2 GB is used on the disk.
`liyab-check setup --board ID --yes` does the same from a terminal.

The crates come in the versions every example was built with: each set of crates has a lock
file of its own in `crates/liyab-core/locks`, which Liyab puts into a project before its first
build. Get ready fetches the crates a board's kit uses, so later sketches build without the
internet; a sketch that names a crate not yet on the computer fetches it the first time.

If you keep your own Rust, Liyab uses it when it has what the board needs:

| For | What | How |
|---|---|---|
| ESP32-C3, ESP32-C6 | the part of Rust for the chip | `rustup target add riscv32imc-unknown-none-elf riscv32imac-unknown-none-elf` |
| ESP32, ESP32-S2, ESP32-S3 | the `esp` toolchain | `cargo install espup`, then `espup install` |
| RP2040-Zero, Pico | the part of Rust for the chip | `rustup target add thumbv6m-none-eabi` |
| STM32 Blue Pill | the part of Rust for the chip | `rustup target add thumbv7m-none-eabi` |
| STM32 Black Pill | the part of Rust for the chip | `rustup target add thumbv7em-none-eabihf` |
| Upload, to an ESP32 | `espflash` | `cargo install espflash` |
| Upload, to an RP2040 | nothing | Liyab makes the UF2 file and copies it |
| Upload, to an STM32 | an ST-Link, and STM32CubeProgrammer or probe-rs | Liyab does not drive them. It leaves the files they open |

Get ready, and the first sketch that names a new crate, need the internet. The rest works
without it.

## Use it

- **Verify** (Ctrl+R) builds the program in the editor. It does not touch the board.
- **Upload** (Ctrl+U) builds it, then puts it on the board. It replaces what the board was
  running. A serial monitor that is open is closed for it and opens again after it. For a
  board Liyab cannot upload to, Upload builds and says where the program is.
- **Debug** (F10) starts the walk through the program in the simulator. F10 again goes one
  step on, into whatever is called. F8 takes what is called as one step, Shift+F8 runs to
  the end of the function the program is in, Shift+F10 goes one step back, and F5 plays
  and pauses.
- **Alt+F12** looks inside the word the cursor is on, and Esc puts the panel away. **F12**
  goes to where a word of the sketch is written, and **Alt** with the left arrow comes
  back. Ctrl and a click does what F12 does, and the right button has a menu.
- **Ask**, at the right, has a box to type a question into. Enter asks it, and Lia says the
  answer.
- **File**, at the top left, is for the sketch itself: **Ctrl+N** starts a new one,
  **Ctrl+O** opens one from anywhere on the computer, **Ctrl+S** saves, and **Ctrl+Shift+S**
  saves it under another name or in another folder.
- **Edit** has the keys of the text: **Ctrl+/** for a comment, **Tab** and **Shift+Tab** to
  move lines in and out, **Ctrl+L** for a line by its number, **Ctrl+F** to find, **F3** and
  **Shift+F3** for the next place and the one before, **Ctrl+H** to replace, **Ctrl+T** to
  tidy the sketch with rustfmt, and **Ctrl+Shift+C** to copy it for a forum.
- **F2** renames the name under the cursor, and **Ctrl+F2** changes a word everywhere.
  **Ctrl+Space** asks for the words that can be written at the cursor, and **Tab** or
  **Enter** takes the chosen one.
- **F9** marks the line of the cursor for the simulator to stop at, and **Ctrl+F10** runs to
  it once. A click beside the number of a line marks it too.
- **Ctrl+Shift+M** opens the serial monitor, **Ctrl+Shift+I** the libraries, and
  **Ctrl+Shift+O** the parts of the sketch, to go to one.
- An example, or the program of a lesson, that you save becomes a sketch of yours. When
  something else is about to take the editor and you have changes that are not saved, Liyab
  asks what becomes of them.
- **Ctrl+Plus** and **Ctrl+Minus** make the text of the editor larger and smaller, and so does
  Ctrl with the wheel of the mouse. **Ctrl+0** puts it back, and **Ctrl+9** fits it to the
  width of the editor.
- **Ctrl+J** opens and closes the drawer under the editor. **F11** goes between the whole
  screen and a window. **Shift+F11**, or Focus at the top right, leaves only the editor.
- The bar at the bottom says the one thing to do next.
- The speaker at the top right turns Lia's voice off and on.
- At the left: Lessons, Examples, Libraries, Sketches, Boards, Tools. At the right: Lia, Ask,
  and the board with its pins. Under the editor: what the compiler said, the problems as a
  list, the serial monitor, and the steps of the simulator.
- Tools has **Reduce motion**, which quiets Lia's movements and leaves the opening out, and
  **Skip intro**.

Where Liyab keeps things:

| | |
|---|---|
| Your sketches | `Documents\Liyab`, one `.rs` file each, unless you save one somewhere else with File, Save as. The folder is made the first time a sketch is saved. |
| The hidden projects, what the compiler leaves, the settings | `%LOCALAPPDATA%\Liyab`. After a first blink for one chip that folder held 782 MB. |
| What a fault said, if the window ever vanishes | `last-fault.txt` in that folder |
| All of it somewhere else | Set `LIYAB_HOME` to a folder. The tests do. |

## The boards

| Board | State |
|---|---|
| ESP32-C3 Super Mini | Builds, and has run on a real board. Uploads with espflash. Has a pin map. |
| ESP32-C3-DevKitM-1 | Builds. Uploads with espflash. |
| ESP32-C6-DevKitC-1 | Builds. Uploads with espflash. Has a pin map. |
| ESP32 DevKit V1 (WROOM-32) | Builds. Uploads with espflash. No pin map: two sources gave two orders for its pins. |
| ESP32-S3-DevKitC-1 | Builds. Uploads with espflash. Has a pin map. |
| ESP32-S2 Mini (Lolin) | Builds. Uploads with espflash. |
| Waveshare RP2040-Zero | Builds, with the kit, and has run on a real board. Takes a UF2 file, and a board that runs a program of Liyab's takes it with no finger on a button. No pin map yet. |
| Raspberry Pi Pico | Builds, with the kit. Takes a UF2 file. Has a pin map. |
| STM32 Blue Pill (STM32F103C8) | Builds, with the kit. Liyab cannot upload to it: it leaves a `.elf` and a `.bin`. |
| STM32 Black Pill (STM32F411CE) | Builds, with the kit. Liyab cannot upload to it: it leaves a `.elf` and a `.bin`. |
| Arduino Uno, Nano, Mega 2560 | Planned. |
| ATtiny85, Digispark | Planned. |
| Raspberry Pi Pico W, Pico 2 | Planned. |
| BBC micro:bit v2, nRF52840 DK | Planned. |
| PIC32MX | Planned. |
| PIC16F877A, PIC16F84A, PIC18F4550 | Rust cannot program these: there is no Rust compiler for an 8-bit PIC. |
| ESP8266 NodeMCU | Rust cannot program this one either. |

"Builds" means that the examples for that board were built for it on this PC. The last time
all of them were built for all ten was the evening of 13 December, and 0 that should build
did not. What the ninth build changed was built again on 14 December, what the tenth
changed that afternoon, and what the eleventh changed that evening: `docs/TESTS.md` says
for which boards. "Builds" does not mean a light was seen to blink. Two boards have run a
program, the RP2040-Zero and the ESP32-C3 Super Mini, and their Board tabs say so:
`docs/HARDWARE.md`. "Planned" means
the board is in the list with what it needs, and nothing was built for it. What each family
needs is in `docs/RESEARCH.md` and `docs/CHIPS.md`, and the order they come in is in
`docs/PLAN.md`.

## The lessons

405 are written, with 2,458 steps. `docs/CURRICULUM.md` distinguishes lessons, workshops and Rust models.

| Shelf | Topics | Steps | Quizzes |
|---|---:|---:|---:|
| Start here | 10 | 61 | 10 |
| The window, part by part | 22 | 203 | 10 |
| The Liyab libraries | 18 | 135 | 13 |
| Rust from nothing, on a chip | 35 | 307 | 35 |
| How a microcontroller works | 30 | 145 | 30 |
| Pins, buses and parts, one by one | 71 | 510 | 71 |
| The ESP32 and the internet of things | 88 | 495 | 88 |
| Async and Embassy | 25 | 145 | 25 |
| Board by board | 43 | 205 | 43 |
| Tools, and finding what is wrong | 22 | 88 | 22 |
| Writing drivers and libraries | 15 | 60 | 15 |
| Mastery | 26 | 104 | 26 |

The course begins with the Liyab libraries: a blink in six lines, the error made on purpose,
the chip talking back. The same light written the long way, against the library of the chip,
comes after. 157 lessons can be taken on an ESP32, 46 on an RP2040 and 41 on an STM32: those
are the ones written with the libraries, the ones about the window, and the ones about the
board itself.

761 steps light lines of a program, and 275 light a part of the window. 115 open or press
something themselves, and 227 ask the student to do something that Liyab can see was done.
154 end in a question, and so does each of the 234 workshops.

A lesson is a TOML file in `crates/liyab-core/lessons/`. It counts as written when every
program in it builds, the ones that are wrong on purpose fail with exactly the error the
lesson is about, and the tests of the lessons pass.

## The parts

`docs/SENSORS.md` lists 53 kinds of part: how each is wired, its address where it has one,
what to be careful of, and which example and which lesson use it. 25 of them are Liyab
libraries, so that a program reads `Dht::dht22(board.pin(PIN_A))` and then `sensor.read()`. The numbers in
the drivers are from the data sheets. No part was wired, and none was read.

## Lia

Lia is drawn in the code, letter by letter. There is no picture file of her in the application.
She has 62 poses. She wears a black sailor uniform and a red crab in her hair, the crab of Rust.

She is drawn at the pixel size of Kisla and Rami, her sisters in Kislap and RAMS: 26 rows tall
and 12 wide, with eyes of two pixels by two. The owner chose this drawing on 13 December 2026
from three that were set beside the two of them. Each pixel of hers is handed to the window as
four, so her picture is 40 pixels wide and 64 high.

![Lia before, and Lia at the pixel size of Kisla and Rami](docs/pictures/lia-before-and-now.png)

![Her 62 poses, as her crate draws them](docs/pictures/lia-poses.png)

The room is a 156 by 80 pixel scene. `crates/liyab-mascot/src/atelier.rs` draws the sky,
desk, chair, crab, seated movement and props around her existing sprite. In the IDE,
`crates/liyab-app/src/studio/life.rs` chooses the response, the camera backdrop and the
route to the chair. It reuses one nearest-neighbor room texture. Scene time advances at
12 ticks per second, independent of editor repaint speed. Related controls share gestures:
a save and a copy need different signals, not a new video for every menu entry.

The original steps and coaching clips are recorded locally with Kokoro. The 936 new
workshop captions have been rendered. A full pack contains 5,798 clips,
including 3,245 Ask lines and 44 short reactions, nearly 19 hours in all. Text remains readable even where a
recording is not yet available. `tools/make_lia.py` produces the bank and
`tools/check_voice.py` checks recording-specific evidence. No speaker playback is
required for the automated checks.

Round 14 gave Lia a small sentence encoder, all-MiniLM-L6-v2 (Apache-2.0), which measures how near a question
comes to the questions each of her notes declares it answers
([study 24](docs/research/24-lia-declared-points.md)). It runs in Rust inside Liyab, offline, and is one file
of 45 MB, `assets/lia-sense.bin`, which is not in the repository: `python tools/make_sense.py` downloads the
pinned source and writes it (numpy needed).
`liyab-check declared crates\liyab-core\answers\declared.bin` works out the numbers of the declared
questions again after a note or `answers/asked.tsv` changes; a test says when that is due.

Since Round 16 she answers by it ([study 26](docs/research/26-lia-two-signals.md)): a note she finds by the
words of a question is said only when the question comes near a question that note declares and is of the same
kind; otherwise she says that she has no note on that yet and offers the note as a button. On 7,371 sealed
questions of other people that took her answers that do not help from about 1,300 to 34. On questions from the
course that another assistant wrote, about seven of eight answers she gave helped in Rounds 17 and 18 (95 of
106, then 56 of 64 on a new set), and she answered one question in ten
([study 27](docs/research/27-lia-course-questions.md),
[study 28](docs/research/28-lia-mends-and-a-second-set.md)). What she says of the open sketch passes the same
gate since Round 18. Round 19 read every note, mended 31 and wrote 38, and gave a note a second list, `find`,
for the ways that bring it up without claiming that it answers them. On 2,528 new questions she then gives 419
answers, one question in six, and 311 of the 320 that were graded help: 97% by one grader, who also wrote the
notes, and 92.5% when half of that grader's close calls are counted against her
([study 29](docs/research/29-lia-notes-that-say.md)). The switch is `ANSWER_GATE` in
`crates/liyab-core/src/tutor.rs`, and it needs the encoder: Liyab still builds without the file, but then she
answers as before Round 16. `liyab-check gate` and `liyab --version` say which it is, and verification and
packaging refuse a build without it.

Round 20 put a net over 35 signs in the place of that one bar, and gave her a third reply: she says a note, asks
which of up to three is meant, or stops. It learned from the grades that a large language model gave to pairs of a
question and a note ([study 31](docs/research/31-lia-weighs-the-signs.md)); no such model is in the program.
Round 21 put a second reader behind it, ms-marco-MiniLM-L6-v2 (Apache-2.0), which reads the question together with
each of the first four notes ([study 32](docs/research/32-what-people-ask.md)). It is one more file that is not in
the repository, `assets/lia-check.bin`, 23 MB with one byte for a weight, and the same command writes it. What both
networks were taught is in the repository, as the difference from the published weights
(`crates/liyab-core/training/encoder.delta` and `judge.delta`).

Round 22 asked who teaches the teacher: the judge had learned from a large model, and picked the notes that model
is too kind to. Comparing four notes with an answer of its own, 48 plain notes, and lists of what a course is made
of brought more than further training. On 1,991 new questions she answers 39.9 of 100 at once, and 89.8 of 100 of
those answers are right ([study 33](docs/research/33-who-teaches-the-teacher.md)). Rounds 23 and 24 taught her to
put programs together. On 268 new wishes for a board, which a language model wrote in the voice of twelve made-up
people, she answers 67 of 100 at once, and 84 of 100 of those answers are the whole wish. On 123 requests for
small programs it is 50 and 74 of 100 ([study 34](docs/research/34-when-this-happens-do-that.md),
[study 35](docs/research/35-what-only-looks-like-a-wish.md)). The grades of these three rounds were given by the
AI assistant that develops Liyab, and by no person.

A judge of this kind had been tried in Round 15 and was not adopted then: 2,296 questions written from the notes were
too few and too easy ([study 25](docs/research/25-lia-note-checker.md)). The scripts of that round are in
`docs/research/round15/`.

Whether she sounds right has to be judged by a person. The agent that built this cannot hear.
`tools/check_voice.py` listens to every recording with a speech recognizer and compares what
it hears with what was to be said: of 5,364 recordings the likeness is 0.996
on average, from nothing to one. Two were too unlike their text and were looked at one by one (`assets/lia-by-ear.json`): a sentence of numbers, which
the recognizer wrote as figures where the text spells them out, and one of two sentences, of which it wrote the second only when it was given that part alone. Every word of both was heard. Set
to Tagalog, the recognizer wrote her two names as Leah and Leab. The 194 recordings of the
ninth build, the 45 of the tenth, the 550 of the eleventh and the 20 of the twelfth were
heard by the model for English alone, because the one for all languages was not found on
the PC on those days:
what was heard says which model heard it.

The sounds of the opening and the closing cannot be judged that way at all. They are held to
what arithmetic can hold them to, and `liyab --sounds FOLDER` writes them out as files to
listen to. Whether they are good is for an ear to say.

A larger Lia, drawn in many more pixels and moving like a film, was tried on 12 and 13 December
and set aside by the owner until she can be kept the same from one movement to the next. What
was made of her is in `assets/lia/` and `docs/Lia-handoff.zip`, and is not in the application.

## How it is made

| Crate | What it is | Lines of Rust |
|---|---|---|
| `crates/liyab-core` | Boards, the hidden project, running cargo, reading the compiler, explaining errors, lessons, libraries, the tutor behind Ask and her notes, looking inside a word, the placeholders of a sketch, the simulator, ports, upload, the UF2 file. No window. Also `liyab-check`, the same work from a terminal, with `upload` and `listen` for a real board, and `program`, which writes out the program of a lesson as it is given for a board. | 15,106 |
| `crates/liyab-core/kit` | The Liyab kit: the words of a board and of 25 parts, what is due every so often, and the lines that are typed to a board, written once for the ESP32, the RP2040 and the STM32. Liyab writes it beside a program that uses it. | 3,863 |
| `crates/liyab-app` | The window: egui 0.31.1 through eframe, drawn with Direct3D 12. `files.rs` asks Windows for its own window to choose a file in. | 21,315 |
| `crates/liyab-mascot` | Lia and her room. | 1,174 |

The crates for the chips are pinned to versions that were built here with Rust 1.95: for the
ESP32 `esp-hal` 1.2.3, `esp-rtos` 0.4.0 and `esp-radio` 1.0.0-beta.1, for the RP2040
`embassy-rp`, for the STM32 `embassy-stm32` 0.6.0. Why each one is in `docs/RESEARCH.md`.

## Check it

**One command for a release.** On a prepared Windows machine, double-click
[Verify Liyab.cmd](Verify%20Liyab.cmd). It runs offline, does not program a board, and
prints the location of a local HTML report and machine-readable evidence. The firmware
matrix can take several hours. Use Python 3.11 or newer and a local copy of the voice bank.
See [Verification](docs/VERIFICATION.md) for prerequisites, parameters, limits, sources,
pausing and resuming. A desktop pass is not a hardware pass.

```powershell
python tools/check_locks.py --fetch   # once, with the internet, after the lock files change
python tools/verify.py --profile quick
python tools/verify.py --profile desktop
python tools/verify.py --profile full
python tools/verify.py --status
```

**Individual developer checks**, including when the optional voice bank is missing:

From this folder. Each of these sets `LIYAB_HOME` to `scratch\home`, so nothing lands in your
own Liyab.

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1 -Window
powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1 -Boards
```

The first builds Liyab and runs its tests. `-Window` also works the window through every
script at four sizes. `-Boards` also builds every example, every program of every lesson and
every library for the boards, which takes hours. It ends with a table of what passed.

Four more, for after a change:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\two-boards.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File tools\files-window.ps1 -InTheWindow
python tools\readme_pictures.py
cargo run --release -p liyab-mascot --example poses -- scratch\poses.bin
python tools\lia_poses.py scratch\poses.bin
```

The first builds one sketch for two boards of one chip, turn about, and reads the name of the
board out of each program: run it when anything about the hidden project changes. The second
shows the window of Windows that File, Open and File, Save as show, and answers it without
a hand: it reads the name of the window, the kinds of file it offers and where it begins,
types the name of a file and presses its button, alone and then from the real window. That
window is on the screen for a moment, so run it when nobody is typing. The third takes the
pictures of this page again from the last run of the scripts and says which of them show
something other than before. It has twice called a picture the same that was not, so the
first picture of this page is looked at after it, whatever it says. The last two draw the
sheet of Lia's poses from her own crate.

And on a real board, which the checks above never touch:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\window.ps1 -Script tools\hardware\rp2040-zero.script
powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\window.ps1 -Script tools\hardware\esp32-c3.script -Serial AA:BB:CC:DD:EE:FF
powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\lesson.ps1 -Serial AA:BB:CC:DD:EE:FF -Lessons the-memory-map,blink-with-no-hal
target\release\liyab-check program the-memory-map --board esp32-c3-supermini
target\release\liyab-check upload FILE --board esp32-c3-supermini --port COM9
target\release\liyab-check listen --port COM9
target\release\liyab-check listen --port COM9 --say on --say "blink 200"
powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\lesson-pico.ps1 -Lessons the-board-listens -Say "on,blink 200,off"
```

The first two work the real window on a real board: the monitor, Upload, the monitor again.
An upload replaces what the board was running. `-Serial` is the own number of the one board
of the ESP32 family that may be used, its address, which Windows shows as the last part of
the device's path. The tool refuses any other board. The third puts the program of a
lesson on that board exactly as the lesson gives it, and prints what the board then says:
it is how a sentence of a lesson about a real chip is held against a real chip. The fourth
only prints such a program. The next two are the Upload button and the serial monitor from
a terminal, each with its port named. With `--say` the monitor also types lines to the
board, as its Send box sends them. The last is the third for the one board of the Pico
family that is plugged in, which takes its program as a file. `docs/HARDWARE.md` has the
rules for anything that touches a board.

| | Last result |
|---|---|
| Course preview | 336 workspace tests passed, plus 29 library tests and 17 verifier self-checks. [Latest checks and limits](docs/TESTS.md) |
| Course preview, desktop | 31 scenarios at four sizes. All 124 runs passed. 1,756 assertions and 888 checked images. No physical uploads. |
| Calculator and units, build 15 | 80 cross-builds, 0 warnings. The Ask and Debug script checked 26 expectations at each of four window sizes. No device was programmed. [Test record](docs/runs/15-december-build-15.log) |
| The window, 29 scripts at 4 sizes in build 14 | 116 runs, 0 that did not end well. Those scripts checked 356 things the window had to say and saved 201 pictures at each size |
| The window of Windows that chooses a file | Shown and answered with no hand on it, by `tools\files-window.ps1`: a file opened, the window closed with nothing chosen, a sketch saved under a name typed without `.rs`, a save over a file that is there, which Windows asks about first, and then File, Open and File, Save as from the real window. 0 wrong |
| The real window on two real boards, worked by 8 scripts | With the program of the twelfth build, all eight, after midnight on 15 December, as with the eleventh the evening before: an upload with the monitor open on each board, five lines typed through the Send box of the monitor, a sketch with its placeholders that is not sent, a port that is another board's, a port another program holds on each board, a chip that is another. Each ended as it should. They hold 61 things the window must say. Six of the eight ran many times over with the ninth and tenth builds: `docs/TESTS.md`. With the thirteenth build only the first of the eight was run, an upload to the RP2040-Zero with the monitor open: the owner's own Liyab held both ports until the end of that morning, and his ESP32-C3 was left alone |
| One sketch built turn about for two boards of one chip | The program of each board is its own, 8 times of 8 (`tools\two-boards.ps1`), with the eleventh build as with the ninth and the tenth. Until 14 December it was not: 4 of 8 were the program of the other board. `docs/TESTS.md` says what that means for the checks before it |
| The lines of the 34 Liyab libraries, for the ten boards | 0 that did not build, 0 warnings, each board in a folder of its own. For the six ESP32 boards the nine crates as well. Built for all ten with the eleventh build, which has two libraries more |
| Every program of every lesson, for the ten boards | 0 that should build did not. With the ninth build, each of the six ESP32 boards: 137 build, and 26 fail on purpose as their lessons say. Each of the two RP2040 boards: 25 and 2. Each of the two STM32 boards: 21 and 2. With the tenth build: the five new lessons for all ten boards. With the eleventh: the three new lessons for all ten boards, 30 programs, and every program of every lesson again for the two boards that are here, 145 and 26 for the ESP32-C3 Super Mini, 33 and 2 for the RP2040-Zero. With the thirteenth: the six programs of the new lessons on the window, for all ten boards |
| The examples | With the eleventh build: all 134 for the ESP32-C3 Super Mini and all 50 for the RP2040-Zero, the two new ones for all ten boards, and the eight that join a network, with their placeholders, for the six ESP32 boards. For the eight boards that are not here the others were last built for the eighth and ninth builds. What changed since in how they are built went through the lines of the libraries, for all ten. With the thirteenth build: the frame a new sketch begins as, for all ten |
| Voice pack | 5,798 clips checked for decoding, matching captions and stored recognition evidence. No speaker playback in automated checks. |
| The lines Lia offers to put into a sketch | Round 27: the lines of 127 notes, of what is asked next about a part, of the words of Rust, and of the programs she puts together from the wishes that are written down, 2,340 in all, for each of the ten boards: each builds, with 0 warnings (`liyab-check recipes`). The lines of 216 words of Rust that need no board ran on a computer as well, and 167 comments beside them say what was printed (`tools/run_words.py`). All 153 small programs without parts ran on a computer and print what they should (`tools/lia_pieces.py`) |
| Older sketches | A sketch mixing earlier names, including `micsec`, `per_thousand`, `as_decimal`, `milliamps` and `millivolts`, with the current names builds for all ten profiles with 0 warnings |
| The Recycle Bin of Windows | A file was put in it as deleting a sketch does, found there, and taken back out, by `tools\recycle-bin.ps1` |
| On real boards | Two, the Waveshare RP2040-Zero and the ESP32-C3 Super Mini: uploaded to with no finger on a button and heard over USB, from a terminal and from the window, from 13 to 15 December. The programs of the five lessons on the chip itself ran on both as the lessons give them, and what the lessons say each chip prints is what it printed. Both did what was typed to them in the serial monitor. `docs/HARDWARE.md` |

The checks of the boards were made in a home that held nothing, so that every program was
compiled for its board and none was taken from an earlier build. Those of the ninth build
were made with the program of 05:30 on 14 December, those of the tenth with the program of
13:58 that afternoon, and those of the eleventh with the tools of 19:18, 20:48 and 21:07
that evening, all with the network off. `docs/TESTS.md` says what each of them built, and
what changed after the last: one test of the libraries.

The scripts work the window by calling what a click would call. Since the eleventh build a
script can also send an in-app click to a word or a visible control. The 31 scripts of
`tools/scripts` never upload and never open a port: a script can do either only when whoever
starts the run names the port for it, and only `tools/hardware/window.ps1` does. Nor do
they show the window of Windows that chooses a file: a script names its files itself.

The pictures of the window on real boards are not quite as the program drew them. After an
upload to an ESP32 the Output tab shows a line with the own number of the board, its MAC
address. The board in the pictures is the owner's, so `tools/readme_pictures.py` paints
over the number and writes "(not shown here)" in its place. The program itself shows it.

The Tools list says where the tools of the PC were found, which is inside the folder of
whoever uses the PC, and that folder carries their name. Until the twelfth build the list
showed the whole of it, and the tool painted it over in the picture. Since the thirteenth
the list itself says "your user folder" where that folder begins, which is shorter to read,
and the whole path is in the note that opens when the pointer rests on the line. The
picture of the Tools list showed the folder from 13 to 15 December, and it is still so in
the history of the repository.

## Limits to know about

- Two boards have run programs of Liyab's: an RP2040-Zero and an ESP32-C3 Super Mini. No
  STM32 has been uploaded to, none of the other five ESP32 boards, and not the Pico. The
  radio of the ESP32-C3 was switched on once, in a trial that heard the networks around
  it. No board has joined a network.
- The libraries have no Wi-Fi yet. The sketches that join a network are written the long
  way, with the crates of the chip, and their lessons take that page apart.
- The five lessons on the chip itself ran on the ESP32-C3 Super Mini and on the
  RP2040-Zero. The addresses they write in for the other four chips were read from the
  crates of those chips, never from a chip. On an STM32 the two lessons that read and
  write the rows of the pins are not offered: it keeps its pins another way.
- Typed lines ran on those two boards. For the others they were built and not run, and
  two boards do not hear yet: the ESP32-S2 Mini, and an ESP32-C3-DevKitM-1 through its
  socket, which is a serial adapter and not the USB of the chip.
- When Liyab's window is in front, it asks Windows not to open the drive an RP2040 becomes
  for a second at every upload. The owner uploaded so and no folder window opened. An
  upload from a terminal or by a script is not from the window in front, and Windows opens
  one for those. The tools close it. Twice they did not: one evening one was left standing
  for a moment, and one night three for nearly three minutes.
- On an RP2040, a serial monitor that is opened late is shown the newest lines the board
  said while nobody listened, up to a thousand letters, and then what it says now. On an
  ESP32 it is shown one cut piece of the chip's own notes, and what a sketch said
  meanwhile is lost. A monitor that is open before the board starts, as it is after an
  upload from the window, shows what the program says from its first line.
- The sounds of the opening and the closing were never heard by whoever made them.
- The opening and the closing were seen as pictures of their moments, never as movement. How
  the camera goes from one to the next, and whether the opening is now slow enough, is for
  a person to see.
- Liyab cannot upload to an STM32. AVR, the Pico W, the Pico 2, nRF and PIC32 are planned.
- All original course titles are authored. Workshops focus on concepts; a taught subject
  does not imply that hardware has been tested or that its own driver is included.
- The lessons on the window mostly show. 21 of their original 182 steps ask the student to do the
  thing and see that it was done, 13 of them in the six lessons of the thirteenth build.
- No part was wired. The drivers of the kit follow the data sheets.
- Almost nothing was pressed with a mouse or typed on a keyboard: the owner pressed Upload
  once, and said what he saw. The scripts call the functions behind the buttons, so the
  lists that drop down, scrolling and typing were not tried. The sentences that show when
  the pointer rests on a button were never seen on screen. For looking inside a word a
  script now works the pointer itself: the note of a word, its menu, and Ctrl with a
  click were seen that way. Choosing a line of that menu, and a click inside the panel,
  were not.
- The File menu was pressed by a script, and the window of Windows that Open and Save as
  show was answered by a tool. No hand chose a line of the menu or typed a name into that
  window, and it was not seen in front of a Liyab that fills the screen.
- The menus, the bar that finds, the words that are offered and the window that asks about
  changes were all worked by scripts, by the names of their lines, and by the lessons. A
  script types by putting letters where the cursor is, and takes an offered word by its
  name. No finger pressed Tab, Ctrl+Space, F2 or F9 on a keyboard, and no pointer was moved
  down a menu.
- The thirteenth build was put on a board once: an upload to the RP2040-Zero with the
  monitor open. The owner's own Liyab held both ports for most of that morning, and his
  ESP32-C3 holds a program of his own. So the other seven scripts of the real window, Get
  board info with a board that answers, and everything on the ESP32-C3 were not repeated
  with this program.
- The words that are offered are those of the Liyab libraries and of the sketch. It is not
  `rust-analyzer`: it does not know the type of everything, and for a part it cannot work
  out it offers nothing.
- Auto format needs rustfmt, which comes with Rust. On a computer without it the line says
  how to get it and changes nothing.
- A sketch is one file of Rust. The pages, texts and pictures in its data folder go into the
  program, but a second file of Rust there is not compiled with it.
- The setup page that opens by itself, the page kept in the program and the live page over
  WebSocket have their lessons and examples, and they build for the ESP32 boards. None of
  them has run on a board: no board has joined a network.
- The start that fills the screen was seen once, on 21 December, as four pictures of a clean
  Windows in Windows Sandbox whose screen was 1076 by 525: the opening, then the window. No person has
  watched it, and on this computer the scripts still run the window at a size, off to the side.
- The drawn Lia has no back and no side view. Pulled sideways she looks and reaches that way.
  She does not turn round.
- Lia's voice was checked by a speech recognizer, not by an ear. That holds for every answer
  of Ask too: nobody has listened to her.
- Step through is a teaching simulator, not the chip. It follows a small program that does one
  thing after another: pins, delays, loops, simple functions. It does not run the radio or
  tasks, and it stops at the two newest libraries, `Every` and `heard`.
- Ask answers from 1,046 written notes and the bank behind them, from the source of the libraries, from what is in the
  window, and with the programs it puts together from checked pieces. It is not a chat and not
  a language model. Asked what it has no note for, it says so. A number it reads off your sketch is shown under its answer and not spoken: her
  voice is recorded, and nothing recorded knows your number.
- One PC, Windows 10, and a clean Windows 10 in Windows Sandbox: there, on 19 and again on 21
  December, the Store package's Get ready and Verify worked for the RP2040-Zero and the ESP32-C3. The
  ESP32, S2 and S3 were not tried on a clean PC: Microsoft's installer needs a person to press
  Install.
- With a Windows user folder whose name has a letter beyond A to Z in it, such as ñ, the ESP32, S2
  and S3 do not build: the linker of those chips reads the list the compiler hands it in another
  alphabet. Liyab says so in plain words, and how to give it a folder with plain letters
  (`LIYAB_HOME`). The other boards build there.
- Letters of Chinese, Japanese, Korean, Hebrew and Arabic show as boxes in the editor and in the
  serial monitor: the fonts that come with Liyab do not hold them. The serial plotter draws the
  first four numbers of a line.
- It is not in the Microsoft Store yet. Its package is made by `packaging\make-msix.ps1` from the
  program a full verification worked. On 22 December the package of the program the deep check
  mended passed Microsoft's certification kit in Windows Sandbox (`packaging\sandbox-wack.ps1`) and
  was installed, started from the Start menu and used there, with a network and with none
  (`packaging\sandbox-test.ps1`). What is left is the owner's, in `docs/STORE-SUBMISSION.md`, and
  where each gate stands is in `docs/RELEASE-0.1.0.md`.
- It is not for Windows in S mode, which runs no program the Store did not bring: the compilers Get
  ready fetches would not start. That is read from Microsoft's pages and from its certification kit,
  not tried. And no screen reader can read its window.

## Where things are written down

| File | What it holds |
|---|---|
| `CONTEXT.md` | What the owner asked for, what was decided, and what is still open. Kept beside the repository, not in it. |
| `docs/RESEARCH.md` | What was looked up, with sources: toolchains, crates, boards, books, how others teach. |
| `docs/CHIPS.md` | Which chips Liyab builds for, which Rust can program, which it cannot, and what adding a family costs. |
| `docs/SENSORS.md` | 53 kinds of part: wiring, address, cautions, the example and the lesson of each. |
| `docs/LIBRARIES.md` | The guide to the Liyab libraries: every word of them, with the pins of every board. Written by a program from their source. |
| `docs/HARDWARE.md` | What was tried on a board that is really there, and what it showed. |
| `docs/DESIGN.md` | The window and the rules it is built to, and the kit. |
| `docs/CURRICULUM.md` | Every lesson, written and planned. |
| `docs/PLAN.md` | What comes next, in order. |
| `docs/TESTS.md` | What was run, and what was not. |
| `docs/VERIFICATION.md` | The automated verification: how to run it, what it checks, and what a pass never means. |
| `docs/COURSE-AND-LIA.md` | The course as a student meets it, and what each round of Lia's training changed. |
| `docs/RELEASE-0.1.0.md` | The gates between this program and the Microsoft Store, and where each stands. |
| `docs/STORE-LISTING.md`, `docs/STORE-SUBMISSION.md`, `docs/PRIVACY.md` | The texts and pictures of the Store listing, the owner's list of what to click, and the privacy policy. |
| `docs/LEARNED.md` | What went wrong, and the rule each thing left behind. |
| `docs/SKILLS.md` | The skills that were looked for. |
| `docs/research/` | The studies, each with its sources: the thirteen questions of the ninth and tenth builds (01 to 13), then how Lia is trained and measured, round by round (14 to 35). `README.md` there is the handbook. |
| `docs/runs/` | The logs of the runs. |
| `docs/pictures/` | The pictures in these documents. All of the window are the program's own. |

## Credit and licences

Created by Jan Clyde T. Talosig.

The source is at https://github.com/JanClyde05/Liyab. Liyab is under the PolyForm
Noncommercial License 1.0.0, as Kislap is: `LICENSE` has its words. In short: anyone may use
it, read how it is made, change it and hand it on, for any purpose that earns no money.
Schools, universities and other public bodies may use it however they are funded. Selling
Liyab, a changed copy of it, or another application made from it, is not allowed without
the word of its creator.

**What a person builds with Liyab is their own**, to use, to share and to sell. So that it
can be, three parts of Liyab are under the MIT License and not under the licence of the
application: the Liyab libraries, which Liyab compiles into the program of a sketch that
uses them, the examples, and the programs that the lessons show. `LICENSE-MIT` has the
words. The same words lie in the folder of the libraries and in the folder of the examples,
and Liyab writes them beside every sketch, with the libraries. The owner decided this on
14 December 2026. What Lia says in a lesson is part of the application.

The two typefaces are in `assets/fonts/` with their licences: Plus Jakarta Sans and JetBrains
Mono, both under the SIL Open Font License 1.1.

Lia's voice was made with Kokoro, the voice `af_heart`: a speech model under the Apache License
2.0. What ships is the recordings, not the model. Her sentence encoder is all-MiniLM-L6-v2 of
the sentence-transformers project, under the Apache License 2.0, trained from Microsoft's
MiniLM (MIT License). Its weights are inside the program.

`Cargo.lock` names 387 packages. 194 of them are built into `liyab.exe` for Windows, each under
its own licence. `packaging/notices.py` writes them out from Cargo's own list, each with the
text of its licence, and after them the fonts, the encoder and the voice model. That file,
`THIRD-PARTY-NOTICES.txt`, goes into the Store package beside the program, and the packaging
script refuses to go on when one of them is not named in it. Nobody trained in law has read the
list.
