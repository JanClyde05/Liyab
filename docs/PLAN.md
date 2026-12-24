# The plan: what is done, and what comes next, in order

What Liyab is asked to be is large: every kind of microcontroller, and a course from nothing to
mastery. This is the order it is being built in. A phase is done when what it names was built and
run, and `docs/TESTS.md` says how. Nothing under "What comes next" is in the application.

## What is done

### The ground (12 December 2026)

- The research, logged: `docs/RESEARCH.md`. What Rust can program and what it cannot, the crates
  and their versions, how the Arduino IDE makes it easy, which interface library, what makes a
  tool easy for a beginner, the books to draw the lessons from.
- `liyab-core`: the boards, finding the compilers that are installed, writing the hidden project
  around a sketch, building, reading the compiler's errors, explaining them, the ports, the upload
  command, the serial monitor, the lessons.
- `liyab-check`: the same work from a terminal. It builds every example and every program of
  every lesson before any of them counts as written.
- `liyab-app`: the window.
- The ESP32 family, building: the C3 (two boards), the C6, the ESP32, the S2 and the S3. Every
  example and every program of every lesson, for each of the six boards.
- 13 lessons, and the titles of the whole course, 337 in all: `docs/CURRICULUM.md`.
- A script can work the window, save pictures of it, and say what it expects to read in it.

### Lia, her voice, and a window that shows more than it tells (12 and 13 December 2026)

This is what the owner asked for after he saw the first window. His words are in `CONTEXT.md`.

| He asked for | What was built |
|---|---|
| A cute Lia with the crab of Rust in her hair | Lia, drawn in the code, to his word through many drawings: a black sailor uniform, hair to the shoulder, a fringe that reaches her eyes, the crab of Rust on it. On 13 December he chose her at the pixel size of Kisla and Rami, 26 rows tall and 12 wide, and she was drawn into the application that way, with her 23 poses and what she holds. |
| A corner like Rami's | Her room, 156 by 80 pixels, which answers to clicks: the monitor starts Step through, the breadboard switches its light, the crab runs, the corner brings her close. |
| Idle animations, and animations that do not loop | She breathes, blinks and looks at the editor now and then. For each of six things that happen she has four or five poses and up to three lines, taken from a bag, never the same twice running. |
| A voice, younger and livelier | 119 recordings, 19 minutes: every step of every lesson, her greeting, and what she says when a check or an upload starts, ends or fails. |
| Verify and Upload that move | A ring turns on the button while it works. A green edge and a small bounce say that it went well. |
| A card from Lia with a catchy line | A card with her face and a line, such as "Rust up! Sending your sketch." It shows for a little over three seconds. |
| A cool opening, about programming | Five and a half seconds: Lia types a blink on her laptop, has the idea for the rest, Verify builds it, she sends it with a bolt, what was typed becomes the mark, and the mark blinks as the program says. |
| A better logo | The mark he chose from the candidates: the letter L in Morse code, with a caret. |
| Libraries as in the Arduino IDE | The Libraries list: the 31 Liyab libraries, which one line at the top of a sketch brings in, each with its lines and its example, and 9 crates. Choosing a crate writes a line into the program, and Liyab gives Cargo the crate. |
| A debugger, to see where the code goes | Step through: a simulator that walks the program a line at a time, with the names and their values and the pin of the light. It needs no board. |
| A local assistant, offline | Ask: 18 written notes, and answers read off what is in the window. |
| Less text, more voice and pictures | A step is shown in pieces with a caption under Lia, and she reads it aloud. Icons were drawn for the rail, the tabs and the buttons. |

Added by the session, without being asked: Reduce motion and Skip intro in Tools, and that the
window opens as large as the screen.

The scripts grew with it: ten of them now, run at four sizes of window. A script waits for the
picture it asked for, and a start with no script was tried.

### Build 8: his third and fourth messages (13 December 2026)

He asked for her voice to be mended and her names said right, a whole screen with buttons of its
own, an editor whose text can be made larger and smaller, many more animations, at least 100
lessons, and every sensor listed. Then: his RP2040-Zero, other Raspberry Pi boards, the STM32,
and libraries that make Rust as short as an Arduino sketch.

- Her voice: the player was written again and is measured on the real device. Lia and Liyab are
  given to the voice as sounds.
- The window: the whole screen, three buttons of its own, a closing. The editor: zoom, fit, and
  borders that can be dragged. Lia: 57 poses.
- 131 lessons with 1,154 steps, all spoken. 134 examples.
- `docs/SENSORS.md`: 53 kinds of part, each with its wiring, its cautions and its samples.
- **The Liyab kit**: short words that are the same on every chip, with 25 parts in it. 43
  examples are written with it and build unchanged for all ten boards.
- **Four more boards build**: the RP2040-Zero and the Pico (uploaded as a UF2 file that Liyab
  makes), the Blue Pill and the Black Pill (no upload yet: Verify leaves a `.elf` and a `.bin`
  for the tool that drives an ST-Link).
- `docs/CHIPS.md`: which chips Rust can program, which it cannot, and what "make one" costs.

### What of his second message is done only in part

Said here so that it is not taken for done.

1. **"a local coding asistant ... knows everything a typical Senior Dev knows about Embedded
   Rust".** Ask knows its written notes and what is in the window. It is not a language model and was not
   trained. Whether to pack a small model with Liyab, or to write many more notes, is a question
   for him (`CONTEXT.md`, section 8).
2. **"debugger tool".** Step through follows a small program that does one thing after another.
   It does not run on the chip, and it does not follow the radio or tasks.
3. **"more icons, graphics, animations".** There are more. Whether there are enough, he has to
   say when he sees the window.
4. **Lia moving freely, from every side.** The larger Lia that could was set aside by him until
   she can be kept the same from one movement to the next. The drawn Lia looks to the side and
   holds an arm out. She does not turn round.

### Build 9: a board for real, lessons that point, the window taught (13 and 14 December 2026)

- **A board has run it.** A program of the Liyab libraries on a Waveshare RP2040-Zero: it
  prints over USB, reads its button, and is uploaded in under two seconds with no finger on a
  button, from MicroPython and from a program of Liyab's. Three faults of the upload were found
  on the board and mended. `docs/HARDWARE.md`.
- **Everything begins with the Liyab libraries**: a new sketch, the Start shelf, the list of
  examples, and the opening, in which Lia types the first example of them. The line with
  the name is "Liyab IDE: Embedded Rust, made simple".
- **A lesson points.** A box of light on the part it speaks of, the rest stepped back, a
  pointer from Lia, the key beside it. What a step does itself, the pointer presses first.
- **A lesson for every part of the window**: 13, the simulator among them, which now says each
  operation in plain words. Three steps are the student's to do, and Liyab sees them done.
- **The Liyab libraries explained**: 13 lessons, the words of each library on its card, Ask,
  and `docs/LIBRARIES.md`, all read from the source of the libraries. The bus is the 32nd.
- **The opening and the closing have a camera and are heard.** Layers at three depths, and 18
  sounds made by arithmetic. Nobody who made the sounds could hear them.
- **A port can be locked**, for a board that must not be disturbed.
- **It is on GitHub**: https://github.com/JanClyde05/Liyab.

### Build 9, the morning after: the Upload button on real boards (14 December 2026)

The owner said "go ahead", and plugged in an ESP32-C3 Super Mini.

- **An ESP32 has run it**: the ESP32-C3 Super Mini, with a sketch of the Liyab libraries and
  with one written the long way, uploaded in about two seconds and heard over its own USB.
- **The Upload button and the serial monitor of the real window were worked on both boards**,
  by scripts, nine and ten times. The monitor that was open is open again after an upload.
- **Eleven faults that only a real board could show were found and mended**: the port going
  to the other board, the monitor holding the port an upload needs, two wrong explanations
  and one that was missing, a line of Lia's that sent the student to an empty tab, the noise
  of the tool, the chip's own start-up lines, a card that ran off the window, the folder
  windows Windows opened. `docs/HARDWARE.md` has each.
- **The chip that is there is named.** A program for another chip of the ESP32 family is
  refused by the tool before it writes, and Lia says which chip is on the port and which
  boards have it.
- **The window of a script never has the keyboard.** It did, twice in two days.
- **A program is not sent to a port that is known to be another board**, and the port that is
  chosen follows the board that is chosen.
- `liyab-check upload` and `liyab-check listen`: the Upload button and the monitor from a
  terminal, each with its port named.
- **The licence**: PolyForm Noncommercial 1.0.0, as Kislap has. `LICENSE`.

### Build 10: whose a program is, and the chip under the libraries (14 December 2026, the afternoon)

The owner answered three questions: he would try the upload himself, yes to a freer licence
for the libraries, and the third was left to whoever builds.

- **What a student builds is theirs.** The Liyab libraries, the examples and the programs
  that the lessons show are under the MIT License. The application stays as it was: free,
  and not to be sold. `docs/DESIGN.md` says where the words are.
- **The shelf "How a microcontroller works" has its first five lessons**: what is inside
  the chip, the memory map, a register as a row of switches, one bit at a time, and a blink
  that writes to the address itself. Each still starts the chip with the libraries, so each
  shows one new thing. The addresses in them are those of the chip of the board that is
  chosen.
- **All five ran on the real ESP32-C3 Super Mini**, as the lessons give them, and what the
  lessons say that chip prints is what it printed. They build for the other boards and ran
  on none of them.
- **Ask knows the shelf**: a register, writing to an address, one bit at a time.
- `liyab-check program LESSON` writes out a program as a lesson gives it for a board, and
  `tools/hardware/lesson.ps1` puts it on a real board of Espressif's and listens.
- **The owner uploaded to the RP2040-Zero from his own window, and no folder window
  opened.** What was only half known since the morning is seen.

### Build 11: her voice in Ask, looking inside a word, and a board that listens (14 December 2026, the evening)

The owner had used build 10. His words are in `CONTEXT.md`: a slower opening, a box of Ask
that only he types in, Lia's voice and movement for her answers, a stronger light on what a
lesson is about, looking inside a word as an editor for programmers does, placeholders for
the name and the password of a network, and to go on with the libraries.

| He asked for | What was built |
|---|---|
| "the intro was too fast. slow it down" | The opening takes 10.6 seconds in place of 5.5: every moment of it is there, played at a pace of its own, slowest where there is something to read. A click, Esc or Space still ends it |
| "this part should be a placeholder" | The box of Ask is empty, and what it says while empty is a hint. Nothing is typed into it for the student, and it is cleared after a question |
| "give Lia her voice here ... with custom animations" | She thinks for a moment, then speaks every answer of Ask. The picture draws back to show her hands, her mouth follows her voice, and she holds herself by what the answer is about: counting, pointing at code, warning, a clock, a wire |
| "Lia should also answer all programming questions" | 221 notes on Rust, on electronics, on networks, on Liyab and on programming at large, each with a lesson to go on to. Every library and every word of one, every board, every error by its number. When she has no note she says so, offers what is nearest, and the question is kept |
| "the highlight ... still not enough" | The lines a step is about stand on an ember ground with a bar at their left and their numbers in ember, the very words Lia says are marked in them and in her caption, and the rest of the program is dimmed |
| "the ability to peek a function ... step into, go to" | Looking inside a word: a panel under the line with where the word is written, for a word of the sketch or of the libraries. F12 goes there and Alt with the left arrow comes back. Ctrl and a click, a menu on the right button, and a note when the pointer rests. In the simulator: step over, step out, and Look inside |
| "just put place holder here" | The eight sketches that join a network say `YOUR_WIFI_NAME` and `YOUR_WIFI_PASSWORD`, with a note on each line. Upload does not send a sketch that still holds one: it says which lines to fill in |
| "continue improving it, specially the Liyab Library" | Two new libraries. `Every`: two things at once, with no waiting. Typed lines: `heard` gives a sketch what is typed in the serial monitor, a line at a time, and a `Line` is compared with a word or read as a number. An RP2040 now keeps its newest lines for a monitor that is opened late. Both ran on the real boards |

- **The board that listens ran on both real boards**, as its lesson gives it: seven lines
  were typed to each as the Send box sends them, and each was answered. On the RP2040-Zero
  the real window did it too, through its own Send box.
- **The five lessons on the chip ran on the real RP2040-Zero**, as the lessons give them.
  What the lessons say of an RP2040 is what it printed.
- A script can work the pointer of the mouse, and type a line to a board through the
  serial monitor.

### Build 12: a File button (15 December 2026, after midnight)

"create also a file button for saving a code, opening, etc".

- **File**, the first button of the bar at the top: New sketch, Open, Save, Save as, the
  five sketches of last time, and the folder of the sketch in File Explorer. Ctrl+N,
  Ctrl+O, Ctrl+S, Ctrl+Shift+S.
- **Open takes a sketch from anywhere on the computer and Save as keeps one anywhere**, in
  the window Windows itself shows for choosing a file. A sketch from elsewhere stays where
  it is, and Liyab opens it again at the next start.
- The Sketches list has Open beside New sketch, and says where a sketch from elsewhere
  lies.
- What the bar at the top says in words follows the width of the window, so that the
  longest name of a board still fits beside one button more.
- The lessons on the bar at the top, on sketches and on the keys each have a step for it,
  the first of them opens the menu itself, and Ask knows it.
- The window of Windows was shown and answered by a tool, alone and from the real window:
  `tools/files-window.ps1`.

### Build 13: the menus, words that are offered, and lines for an answer (15 December 2026, the early morning)

Six messages after he had used the twelfth build. `CONTEXT.md` has them word for word.

| He asked for | What was built |
|---|---|
| "Something like this tools section", "a proper tutorial for these" | The menus of the Arduino IDE: File, Edit, Sketch, Tools and Help. Tools has Auto format, Archive the sketch, Manage libraries, Serial monitor, Serial plotter, Board, Port, Get board info, and what is installed. A lesson on the menus, and one on Tools line by line |
| "When you right click it, it will show these things, specially when you are in debug mode", "a proper tutorial on how to use debug mode" | The menu of the right button for one word, with the lines that work the simulator first while it shows. A line can be marked to stop at, Play stops there, and Ctrl+F10 runs to a line. A lesson on the right button, and one on debug mode from opening it to a mended mistake |
| "An optimized version of these", of the Edit menu | Undo and redo, cut, copy, paste, Copy for a forum, Go to line, comment, indent, Auto format with rustfmt, find and replace, larger and smaller text. A lesson |
| "A right click option here, to rename, delete", in the Sketches list | Open, Rename, Duplicate, Show in its folder, Delete to the Recycle Bin. The plus offers what a new sketch begins as: the frame, a blink, a sketch that prints |
| "Style these", of the Boards and Examples lists, and "this applies to anything similar" | The lists at the left drawn anew: an entry with a picture, groups with their counts, marks for what a thing needs. The card of a library, the answers of Ask and the Tools list in the same manner |
| "An option to exit these lessons" | A door beside Back and Next. What was in the editor before the lesson is put back |
| "Code suggestions for syntax", "the colour(), I mistaken it as color()" | Words offered as they are typed, with their sentences. A word written another way is offered as the word that was meant. What the compiler proposes is put in with one press. A lesson |
| "Teach Lia a lot about programming here, so I can ask anything" | 60 notes more, 281 in all. 42 are recipes: lines that do a thing, built for three families of chip, with a button that puts them into the sketch |
| "Popups if we want to save our code" | A window that asks before changes are lost: Save, Do not save, Cancel |
| "A basic placeholder at the start of the sketch like how Arduino IDE does it. No real code yet" | A new sketch is the bare frame |

What of these messages is not built is in "Phase 1f", below.

### Build 14: plain words in the libraries (15 December 2026, the afternoon)

One message after he had read about the thirteenth build.

| He asked for | What was built |
|---|---|
| "I like color instead of colour" | `color` and `has_color` are the words of the light. Lia, the lessons, the notes and the window write the American way: color, meter, center, behavior |
| "That millilis... cant we change it to maybe milsec for milliseconds?" | `milsec()` and `micsec()`. A step of the simulator knows them, and the old and the new are stepped alike |
| "Plain english and just have some readable and understandable shortcut for the name, like python did on else if, the elif" | `per_thousand` for `per_mille`, `as_decimal` for `as_f32`, `milliamps` for `milliamperes`, and zero where Lia said nought. Every old word still builds, hidden from the cards and the lists. Typed, it is offered the new one, and so are `millis`, `micros` and `delay` of the Arduino IDE |

What of it is left is in "Phase 1g", below.

### Build 15: calculator keys and sensor units (15 December 2026)

| In a sketch | What it means |
|---|---|
| `microsec()` | Microseconds since the board started. The simulator keeps short waits too. |
| `knob.kilo()` | The pin on a scale of 0 to 1000, not a voltage. |
| `dec(n)`, `hex(n)`, `bin(n)`, `oct(n)` | Show a number in the four bases, with no heap. The same lines run in Debug. |
| `value.dec()` | A reading kept in tenths as a decimal number for math. |
| `meter.milAmps()`, `meter.microAmps()` | Read the signed current in either unit. Keep small readings before rounding. |
| `milVolts`, `microVolts` | The voltage on a pin, an INA219 or an ADS1115. |

Old spellings remain valid. The cards, suggestions, Ask and the lessons use the new ones.

## What comes next

### Phase 1: the ESP32 on a real board

Begun on 14 December with the owner's ESP32-C3 Super Mini. The ESP32-S3 of his thesis is
never the board for this.

Done: an upload and what the board says after it, from a terminal and from the window. The
wrong port, a port another program holds, and a program for another chip, each made to
happen and explained. The monitor opening again by itself. What Lia does when a real upload
ends.

Left:

1. **The monitor shows whole lines of now, and no old ones.** Done for the RP2040 in
   build 11: while nobody listens it keeps its newest whole lines, up to 1,024 letters,
   and a monitor that is opened late is shown those and then what it says now. Still open
   for the ESP32: opened late, its monitor first shows 64 letters the chip itself kept
   from its start, and what a sketch said while nobody listened is lost.
2. Done on 14 December: whether Windows leaves the drive of an RP2040 alone when Liyab's
   window is in front. The owner uploaded from his own window and no folder window opened.
   A run by a script or from a terminal is not the window in front, so Windows still opens
   one for those, and the tools close what their runs leave.
3. A chip that is not in download mode, made to happen once: it needs a hand on the board.
4. WiFi on a real ESP32: joining, and the first of the internet lessons, read on the monitor.
5. The other examples on the chip. Two programs ran on the ESP32-C3.
6. A drawing of where BOOT and RESET are on each board, shown when an upload times out.
7. A USB device that is seen but has no port (no driver) is said to be that.
8. The pins a sketch uses are lit on the pin map.
9. The serial plot against real numbers from a sensor.
10. A part wired to a board: the first of the 25, with its lesson.

### Phase 1b: what build 9 left open

1. Done on 14 December: the owner looked at the light of the RP2040-Zero. It shows what
   the program names: red, green, blue, dark.
2. More steps in the lessons on the window that are the student's to do. A check exists for a
   list opened, a tab brought forward, the simulator stepped and a question asked
   (`did:` in a lesson file). Zooming, saving a copy and listening to a board want one too.
3. A drawing of the wiring for each part of the libraries. The guide says it in words.
4. The simulator knows the light, the button, waiting and printing. A sketch with a sensor
   stops at the first word it does not know. Parts with made-up readings would let those be
   stepped too.
5. The sounds, once somebody has heard them: louder, softer, or other sounds.
6. The recogniser's model of all languages is not on this PC any more. The two names can only
   be heard as Tagalog with it.
7. Done on 14 December: an upload to the RP2040-Zero from beginning to end in the new
   order, and the Upload button of the window pressed with the board there, nine times.
8. Everything for every board again, from a home that holds nothing: `tools\check-all.cmd`
   with `LIYAB_HOME` set to a new folder. After the fault of the two boards was mended, the
   libraries and the lessons were built that way for all ten boards, and the examples for
   the four that are not of the ESP32 family. Most examples of the ESP32 boards were last
   built for build 8. `docs/TESTS.md` has the table.
9. A second sketch for a board compiles the kit once more, because its copy of the kit is
   newer than the last build. Keeping one copy of the kit for a board, beside its sketches
   and not inside each, would save those seconds. It changes where a lesson says the kit is.

### Phase 1c: what build 10 left open

1. Done in build 11: the five lessons on the chip ran on the real RP2040-Zero, as the
   lessons give them. The lesson that writes to the rows drives pin A there (GP2), so the
   row is read back on the monitor and nothing is seen on the board.
2. **The next lessons of the shelf**, in the order of `docs/CURRICULUM.md`: why volatile, the
   crate that gives the registers names, the same blink at three levels. Each is run on the
   ESP32-C3 as the lesson gives it before it counts.
3. **A pin made an output by its registers alone.** The two lessons that use the rows let
   the libraries make the pin an output. Doing that by hand is other registers on every
   chip, and belongs with the lesson on the crate that names them.
4. **The ports of an STM32.** It keeps its pins sixteen to a port, so the two lessons on the
   rows are not for it. A lesson of its own is not written, and no STM32 is here to try it.
5. **The lines of older lessons.** 22 lessons have a program of their own with a line longer
   than the 76 letters the editor shows at 1280 points wide. Where such a line is lit by a
   step, its end is cut off. The examples were not counted.
6. **A note of Ask's names one lesson.** When that lesson is not for the board that is
   chosen, the button still leads to it.
7. **With the drawer under the editor at its lowest, the last line of the output is cut
   off**, and that is the line that says whether it built. The list is told its rows are
   two points lower than they are.
8. Done in build 11: the real window uploaded to the RP2040-Zero again, with the program
   of that build.
9. **A drawing or a picture of a student's own may show the number of their board.** After
   an upload to an ESP32 the Output tab shows its MAC address. That is right on their own
   screen. A sentence in the lesson on uploading could say what the number is, and that it
   is theirs to share or not.

### Phase 1d: what build 11 left open

1. **Wi-Fi in the libraries.** The eight sketches that join a network are written the long
   way, with the crates of the chip, and are a page long. A trial on the real ESP32-C3
   showed the way to a short one: the network on a thread of its own, beside a sketch with
   no async in it, which asks it and hears from it. It heard the networks around it and
   was told that the placeholder is no network. Joining one, and talking over it, could not
   be run: no name and password of a network are known to whoever builds, and none was
   looked for. With a network to try it on, this is the next library: join, the address,
   a page fetched, a page served.
2. **What an ESP32 says while nobody listens.** It is lost, but for 64 letters of the
   chip's own notes. The libraries could keep the newest lines there as they now do on an
   RP2040. It means writing to the chip's USB without the crate that does it now.
3. **Typed lines on the boards that do not hear yet**: the ESP32-S2 Mini, whose USB is of a
   kind the libraries do not speak, and an ESP32-C3-DevKitM-1 through its socket. And on
   the boards where it was built and not run: the ESP32 DevKit V1 through its serial
   adapter, the ESP32-C6, the ESP32-S3, the Pico, and an STM32 on pin A10.
4. **The simulator and the two new libraries.** It stops at `Every` and at `heard`: it
   knows the light, the button, waiting and printing. A clock that moves as the loop goes
   round, and a box to type a line into, would let both examples be stepped.
5. **The rest of looking inside a word by the mouse.** A script works the pointer now: the
   note of a word, its menu, and Ctrl with a click were seen. Choosing a line of the menu,
   a click on a word inside the panel, and the buttons of the panel were not worked by a
   script or by a hand.
6. **Ask, heard by a person.** Every answer has a recording, and a recogniser heard each.
   Nobody has listened to her. And the 159 questions that were put to her are a start: the
   file `unanswered.txt` in Liyab's home keeps what she could not answer, for the next
   notes.
7. **A voice for what she reads off the sketch.** The numbers of a sketch, a pin, a wait
   of so many milliseconds, are shown under her answer and not spoken: her voice is
   recorded, and there is no recording of a number that is only known when it is asked.
8. **Lines of light in colour.** The light of the RP2040-Zero is a coloured one, and the
   coloured lights of three ESP32 boards are not driven yet. A strip of such lights on a
   pin is the library students ask for most after the servo.

### Phase 1e: what build 12 left open

1. **The File menu by a hand.** A script presses File and reads what the menu holds, and
   a tool answered the window of Windows. No pointer chose a line of the menu, and no
   hand typed a name into the window of Windows.
2. **A sketch of more than one file.** A sketch is one file. A second file beside it, a
   module of the student's own, is not opened with it and not built with it.
3. **Rename and delete, from the Sketches list.** Save as makes a second file and leaves
   the first. File Explorer does the rest, and File opens it at the sketch. *Done in build
   13.*
4. **The folders that fill up.** Every example that was changed and left is kept as a
   sketch, `blink-2`, `blink-3`. After a month of lessons the Sketches list is long.
   It wants a way to say which were only tries.
5. **What a frame with a long program costs, measured so that it can be compared.**
   3.4 ms in build 10, 4.5 in build 11, 3.9 in build 12 with nothing done to the editor
   in between: one reading an evening says more of the evening than of the program. It
   wants several readings, and the program before it measured beside it. Sixty frames a
   second leave 16.7 ms, so nothing is seen of it yet.

### Phase 1f: what build 13 left open

1. **A data folder for a sketch.** He asked for "an easy option to generate a data folder
   for that specific project", for the pages a board serves. In Rust a file is put into the
   program when it is built, with `include_str!`, so nothing has to be uploaded beside the
   program. What it takes: a folder beside the sketch, a line of the Sketch menu that makes
   it and a first file in it, the project writer copying it beside the sketch as `data`, and
   the Sketches list, Archive, rename and delete carrying it along. *Done on 24 December:
   `docs/DESIGN.md`, "Files beside a sketch".*
2. **The Wi-Fi lessons he named.** A portal that opens when a phone joins the board's own
   network, lists the networks around and takes the password of the one that is chosen. A
   web server whose page is kept in the program. WebSocket. They are titles on the shelf of
   the ESP32. Each needs a board that is free and something that joins it, a phone or a
   laptop, to be run before it counts. He will try Wi-Fi himself, so they can be written to
   build, and be said to have been built and not run. *Written on 24 December, each with files
   beside the sketch: a page of its own, a live page, a setup page. They build for the six
   boards with Wi-Fi. What they say on the network was tried on this computer. None has run
   on a board.*
3. **The PICkit 3 and a USB to serial adapter.** Neither was plugged in. Rust has no
   compiler for the 8-bit PICs or for the PIC24 and dsPIC, so a PICkit 3 can serve Liyab
   only for a PIC32, with the tools of Microchip, which are on this computer. An adapter
   would serve the STM32 Blue Pill through the loader in its ROM, which Liyab does not
   speak yet. His decision: PIC in C, as an honest exception, or the PIC32 in Rust.
4. **The menus by a hand.** Scripts choose their lines by name, and lessons open them. No
   pointer was moved down a menu, and no key was pressed on a keyboard for any of it.
5. **Build 13 was put on a board once.** His own Liyab was open for most of the morning
   and held both ports. At the end the real window uploaded to the RP2040-Zero. The other
   seven scripts of the real window, and everything on the ESP32-C3, were last run with
   the twelfth build.
6. **The words that are offered know the libraries and the sketch, and no more.** The type
   of a name is worked out for the board and its parts. For everything else there is
   `rust-analyzer`, which is still in Phase 8.
7. **Whether the frame is the right beginning.** The research had asked for a new sketch
   that does something. He asked for one that does nothing yet. It is as he asked, and the
   blink is one press away. Worth asking him again once students have used it.

### Phase 1g: what build 15 left open

1. Keep `wait_ms`, `wait_us`, `pulse_us`, `echo_us` and `Every::ms` as they are for now.
   Changing all of them affects many lessons and was not requested with the clock change.
2. Check the new readings against physical meters when the owner has the parts. Compiling for
   a board is not a bench test of an INA219 or an ADS1115.

### Phase 2: the ESP32 lessons

"ESP32 should have tons of lessons, since we can do IoT there." The titles are planned. Each is
written as a file and compiled for a board before it counts, and each step is recorded in Lia's
voice. In this order, because each needs the one before:

1. The rest of *Start here* and *Rust, on a chip* (the language, taught on a board).
2. Pins: PWM, the ADC, timers, interrupts and debouncing.
3. Buses: UART, I2C, SPI, each with one real part (an OLED, a temperature sensor, an SD card).
4. Async with Embassy: tasks, channels, signals, timeouts.
5. Wi-Fi: joining, an access point, an HTTP client, **a web server**, **WebSocket**, MQTT,
   time from the network, OTA.
6. **ESP-NOW**: one to one, one to many, a remote control, a mesh of sensors.
7. Bluetooth LE with TrouBLE: advertising, a service, notifications.
8. Low power: sleep, wake sources, measuring the current.
9. **Bare metal**: registers without a HAL, the memory map, the start-up code, the linker script,
   writing a small HAL. Begun in build 10 with five lessons, on the shelf "How a
   microcontroller works".
10. Writing a driver from a datasheet.

### Phase 3: AVR, with the Uno, the Nano and the ATtiny85

What is known is in `docs/RESEARCH.md`, section 3. What it takes:

- A nightly Rust of a pinned date with `rust-src`, installed by Liyab into its own folder
  (`RUSTUP_HOME` inside Liyab's home), so that the Rust a person has is not changed.
- `avr-gcc` to link. The Arduino IDE's own is found already when the IDE is installed
  (`toolchain.rs`). Otherwise it is downloaded.
- The project recipe: `avr-none`, `-C target-cpu=...`, `build-std = ["core"]`, `arduino-hal` at a
  pinned commit, `panic-halt`.
- Upload with `avrdude` (found) or `ravedude` (to install). For a bare ATtiny85, a USBasp or an
  Arduino as ISP. For a Digispark, micronucleus.
- Examples and the first lessons again for AVR: the same lessons, the board's own programs.

### Phase 4: Pico, STM32, nRF

Partly done on 13 December. The RP2040-Zero and the Pico build and have an upload. The Blue Pill
and the Black Pill build.

1. Done on 13 and 14 December: uploads to a real RP2040-Zero, from MicroPython and from a
   program of Liyab's, with no finger on a button. The Pico itself was not tried.
2. **A pin map for the RP2040-Zero**, once a second source agrees on the order of its edges.
3. **An upload for the STM32**: `probe-rs` with an ST-Link, and DFU over USB for the Black Pill.
   Verify already leaves the `.elf` and the `.bin` that such a tool takes.
4. **Text over USB for the Black Pill**, as the RP2040 has, so that no adapter is needed.
5. **The Pico W**: its radio chip wants a driver and two files of its own.
6. **The Pico 2** (RP2350): a second set of versions and its own kind of UF2 file.
7. **The micro:bit v2 and the nRF52840**: a file of the kit, and the probe on the board.
8. Lessons for each: the kit lessons are offered now. The lessons of the chip itself (timers,
   the clock tree, PIO, DMA) are titles.

### Phase 5: PIC

- **PIC32MX** can be programmed in Rust (nightly, `mipsel-unknown-none`, the crates of kiffie's
  `pic32-rs`). A recipe, an example, a HEX file. Upload needs a PICkit or `pic32prog`.
- **PIC16 and PIC18 cannot**: no Rust compiler makes code for them, and none is being built.
  Liyab lists them and says so. If the owner wants them in the same window, Liyab could build C
  for them with XC8 or SDCC, as an honest exception: that would be a C lesson, not a Rust one.
  Kislap already simulates the PIC16F877A and the PIC16F84A.

### Phase 6: a board on the screen, and a debugger on the chip

Step through reads the program as it is written. The next step is to run what the compiler made.

1. Kislap's own chips (`kislap-avr`, `kislap-pic`, `kislap-esp`) run a compiled program and show
   its pins. They are the owner's, in Rust, and already tested.
2. Espressif's `esp-emulator` runs firmware made with `esp-hal`. Whether it runs on Windows was
   not checked.
3. A debugger on the real chip: `probe-rs` with a probe, or the USB of the C3, C6 and S3. Not
   looked into yet.

### Phase 7: more ways to teach

- Ask that knows more: more notes, or a small model on the PC. His choice first.
- Lessons to watch.
- A prediction before a run. Lines to put in order. A question again some days later.
- A glossary: every word Lia uses that a beginner may not know, one sentence each.

### Phase 8: the editor

- Completion and the type of a thing on hover, from `rust-analyzer`. Build 13 offers the
  words of the Liyab libraries and the names of the sketch by itself.
- An editor of our own that draws only the lines in view, when lessons reach long files.
- Several sketches open at once. Find and replace, and rename and delete a sketch, came
  with build 13.

### Phase 9: handing it out

- The first build without the internet: the crates of a set packed with Liyab.
- Liyab installs what a PC lacks, into its own folder, with one button: Rust, the targets,
  `espflash`, the `esp` toolchain.
- An installer, and a page to download it from. The licence of Liyab is chosen (PolyForm
  Noncommercial 1.0.0), and so is that of what goes into a student's program: the Liyab
  libraries, the examples and the programs of the lessons are under the MIT License since
  14 December. The licences of the 375 packages and of the Kokoro voice are still to be
  read through.
- egui 0.38.
- Linux and macOS: nothing in the code is tied to Windows except how a process is started
  quietly and where the Arduino IDE keeps its tools, but neither was tried.

### The larger Lia, as a project of its own

"lets do that on a separate project soon." What was made of her is parked (`CONTEXT.md`,
section 6). She comes back into Liyab when every movement of hers is the same girl.

## Small things that are known and left

1. **A script can hold the opening still.** `opening SECONDS` shows it as it is at that
   moment, so a stall of the laptop no longer moves its pictures. Script 8 still plays it by
   the clock on the wall for one picture, and so does the end of script 9, to see that it
   plays to its end by itself.
2. **The pictures of a run are too many to open one by one.** `tools/sheets.py` puts them on
   sheets of small ones, a size at a time, which shows that none is empty or broken. It does
   not show what a picture says, so the ones that matter are still opened at their full size.
3. **A script cannot show what appears when the pointer rests on something.** Those sentences
   are checked by reading them in the code.
4. At a window 720 points high, the step of a lesson that shows a right answer needs a little
   scrolling.
5. In a window narrower than about 1,030 points, Debug and Focus lose their word.
6. The test that every pose has its colours lists the poses by hand. It should take the list
   from the code.
7. The seven tests of the film Lia stay in Liyab until the project of the larger Lia takes them.
8. **Lia's room is finer than she is.** She is drawn at the pixel size of Kisla and Rami now, and
   each pixel of hers is four of the room's. If the owner wants one size, the room is drawn again
   on 78 by 40 pixels of her size, and the crab on the floor with it.
9. **No test holds that a part of her that moves stays joined to her.** When she was drawn again
   her waving hand left her arm on two beats. It was seen on a sheet and mended, not tested.
10. **Not every pose of hers is seen in the window.** The scripts reach about fifteen of the 57. A
    script that plays each pose in turn and saves a picture would show them all in the program.
11. Mended on 14 December: a window run aside was the window in front once on the 13th and
    once on the 14th. Windows gives the keyboard to the next window when the one in front is
    closed. The window of a script now carries the mark that keeps it from that (`aside.rs`),
    and `tools/who-is-in-front.ps1` watches a run.
12. **Her voice is 86.6 MB, and it is inside the program**, which is 103 MB with it. It could
    be recorded at a lower rate, or kept as a file beside the program. Making all of it again
    takes four hours of this laptop, and checking it two.
13. **The path of a built program is longer than the output is wide.** Its end is reached by
    scrolling sideways. A button that opens the folder would be kinder.
14. **At 960 by 540 Lia's card about a build covers the lower lines of a step** for the seconds
    it stays, when a lesson is opened straight after a build.
15. **The pin map has two rows.** The RP2040-Zero has pins on three edges, so it has no map yet
    even where the sources agree.
