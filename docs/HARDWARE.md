# Liyab on real boards

What was tried on a board that is really there, and what it showed. Everything else in Liyab
is built by the compiler and run in the simulator. This page is the list of what a chip has
actually done.

Two boards have run programs that Liyab built and sent: a Waveshare RP2040-Zero, since
13 December 2026, and an ESP32-C3 Super Mini, since 14 December 2026. Both took them from
the command line and from the real window, with its Upload button and its serial monitor.
On the afternoon of the 14th the owner uploaded to the first from his own window, and the
second ran the programs of five lessons as the lessons give them. That evening the first
ran those five lessons too, and both did what was typed to them in the serial monitor.
After midnight the real window was worked on both once more, with the program of build 12.

## The rule for anything that touches a board

- A tool for a board of the Pico family opens a port only when the USB maker number of the
  device on it is Raspberry Pi's (2E8A), and only when exactly one such board is plugged in.
- An ESP32-C3 and an ESP32-S3 show the same two USB numbers (303A:1001), so the kind of
  such a board cannot be told from them. The number of the one board can: its address, six
  pairs of letters and figures. Every tool that touches a board of Espressif's first asks
  `tools/hardware/port-of.ps1 -Serial NUMBER`, which names a port only when exactly one
  board of Espressif's is plugged in and its number is the one that was asked for. Reading
  that number opens nothing.
- `scratch/never-touch.txt`, a list kept on this computer and not in the repository, holds
  the numbers of boards that are busy with other work. A board on it is never opened and
  never written to, and while one is plugged in no board of Espressif's is touched at all.
  The ESP32-S3 of the owner's thesis is on it.
- A board that holds somebody's program is copied before it is written to: its whole
  flash, into a file. When the work is over the copy is put back, and the chip is asked for
  the sum of what it holds.
- The application itself opens a port in two places: Upload, and the serial monitor. Both
  refuse a port that is locked (the padlock in the list of ports at the top). A locked port
  is never chosen by itself either. The lock is kept under the device's own numbers, so it
  holds when the device is plugged into another socket and gets another port name.
- Upload refuses a port that is known to be another board than the one chosen at the top:
  "COM8 is a Raspberry Pi Pico running a program, and that is not the ESP32-C3 Super Mini.
  Nothing was sent." The port that is chosen follows the board that is chosen, and is never
  one that is known to be another board.
- A script works the Upload button or the serial monitor only when whoever started the run
  named the port for it: `LIYAB_SCRIPT_MAY_USE=COM9`. Without that the run ends at once
  with exit code 3. No script of `tools/scripts/` uses either, and a test holds that. The
  scripts of `tools/hardware/` do, and are started by `tools/hardware/window.ps1`, which
  first makes sure which board is on the port.
- Listing the ports opens nothing. It reads what the computer already knows.

## 13 December 2026: Waveshare RP2040-Zero

The first time anything Liyab built ran on a chip. The board came with MicroPython 1.19.1 and
its maker's test program. What was plugged in, read from the computer's list with nothing
opened: the RP2040-Zero (2E8A:0005, COM7), and an ESP32-S3 of the owner's thesis
(303A:1001, COM6), which was never opened and never written to.

| Step | What was done | What happened |
|---|---|---|
| 1 | `tools/hardware/look-at-micropython.ps1` asked the board what it is | MicroPython 1.19.1 of 18 June 2022, one file, `main.py`, 1,870 bytes: the maker's test, red, green and blue on GP16. A copy was kept. Nothing was written |
| 2 | Upload as build 8 did it, with COM7 named | It did not ask the board, waited 20 s and said to hold BOOT. **Fault 1: a board that runs MicroPython was not asked for its loader** |
| 3 | The sign at 1200 baud, by hand | No drive in 12 s. MicroPython 1.19.1 does not answer that sign |
| 4 | MicroPython asked in its own words: `machine.bootloader()` | A drive after 1.2 s: E:, "RPI-RP2", "Board-ID: RPI-RP2" |
| 5 | `liyab.exe --uf2` with the first-light sketch | 172 blocks, 43 kB, copied in 1.2 s. The board came back as 2E8A:000A, serial "LIYAB", COM8 |
| 6 | `tools/hardware/listen.ps1` on COM8 | "round 1 on the Waveshare RP2040-Zero: red", green, blue, dark, a line every 1.5 s. Its own clock agrees: 6,001 ms a round |
| 7 | A second and a third upload with COM8 named | The board is asked at 1200 baud, restarts as a drive, the file is copied: 1.8 s and 1.7 s, no finger on a button. **Fault 2: it also said the port could not be opened**, because the board had restarted before the opening was done |
| 8 | Both faults mended, and three more uploads | 1.9 s from MicroPython, 1.3 s and 1.2 s from a Liyab program, and no false message |

## 14 December 2026, before dawn: the same board, a third fault, and the lock

The board was the only one plugged in: 2E8A:000A, serial "LIYAB", COM8.

| Step | What was done | What happened |
|---|---|---|
| 1 | 02:51, `liyab --uf2` with COM8 named, and the name of the program wrong by one underscore | The board was asked to restart as a drive, and did. Only then was the program looked for, and it was not there. **Fault 3: the board was asked before the file was read.** It stayed a drive, E:, and Windows opened a folder window for it on the owner's screen while he was working |
| 2 | 02:52, `liyab --uf2` with the right name | The board was still waiting as a drive. 172 blocks, 43 kB of program, copied. It restarted and ran |
| 3 | `tools/hardware/listen.ps1` on COM8, for 8 seconds | Red, green, blue, dark, round after round. Its own clock: 4,503 ms at the end of the first round and 10,504 ms at the end of the second, so 6,001 ms a round, as on the 13th |
| 4 | Fault 3 mended: the file for the board is made before the board is asked for anything | Run with a name that does not exist: exit code 1, "The board was not asked for anything, and runs what it ran", and the board went on running |
| 5 | The lock, by a script that opens nothing: COM8 locked, the list of ports opened, COM8 unlocked | Locked, COM8 is no longer the chosen port and the bar says that Liyab will not open it or send to it. Unlocked, it is chosen again |

A whole upload in the new order was not run then: it would have put a drive, and a folder
window, on the owner's screen again, so it waited for his word.

## 14 December 2026, the morning: both boards, with the owner's word

At about 08:55 the owner answered what he had been asked. The light of the RP2040-Zero shows
what the program names: red, green, blue, dark. Uploading to it: go ahead. He had unplugged
the ESP32-S3 of his thesis himself. And he plugged in an ESP32-C3 Super Mini.

What was plugged in from then on, read with nothing opened: the RP2040-Zero (2E8A:000A,
serial "LIYAB", COM8) and the ESP32-C3 Super Mini (303A:1001, COM9), which the tools know
by its own number.

### The RP2040-Zero

| When | What was done | What happened |
|---|---|---|
| 08:59 | A whole upload from a running board, in the order fault 3 left: `liyab --uf2` with COM8 named | The file was made, the board asked at 1200 baud, the drive E: found, 172 blocks and 43 kB copied: 1.7 s. Heard after it: red, green, blue, dark, 4,503 ms and 10,504 ms on its own clock |
| 09:37 | The real window: monitor open, Upload pressed | The upload went well, and then the monitor listened to the other board. **Fault 4**, below |
| 09:43 | The same, with fault 4 mended | It ended well. By luck, as the next run showed |
| 10:01 | The same, with the program of 09:53 | "COM8 could not be opened: Access is denied." **Fault 6**, below |
| 10:12 to 11:44 | The same script nine times with the faults mended, three of them one straight after the other, the last time at 11:43 with the program as it is handed over | Nine of nine ended well: the port follows the board, the monitor listens, the program is built and copied, the board restarts, and the monitor is open again by itself and shows the first round of the new program |

### The ESP32-C3 Super Mini: the first ESP32

| When | What was done | What happened |
|---|---|---|
| 09:06 | `espflash board-info`, on the port the number of the board gave | ESP32-C3, revision v0.4, 40 MHz crystal, 4 MB of flash, WiFi and BLE. Secure boot and flash encryption are off, so the board can be written to and read from |
| 09:07 | Liyab's monitor, for 4 seconds, before anything was written | The board held a program of the owner's, for another project of his, and it was running |
| 09:07 to 09:13 | A copy of the whole flash with `espflash read-flash` | 4,194,304 bytes in a file in `scratch/hardware/`, sha256 `f07f7fa9628aacb734a414cc403dee1977ad8f56a4b3690a93f680f0284000c0`. It took six minutes |
| 09:13 | `liyab-check upload` with the first-light sketch of the Liyab libraries: the command the Upload button runs, `espflash flash --chip esp32c3 --port COM9 --non-interactive --skip-update-check` | Built with 0 warnings, 61 kB. "Flashing has completed!" after 2.4 s. **The first program of Liyab's on an ESP32** |
| 09:15 | `liyab-check listen`, which opens the port as the window's monitor does | "round 2 on the ESP32-C3 Super Mini: red", green, blue, dark, a line every 1.5 s, with no adapter: the chip's own USB. Its clock: 4,652 ms at the end of the first round |
| 09:48 | The port held open by another program while the upload ran | The tool said "Failed to open serial port COM9" and "Error while connecting to device", and Lia explained the second. **Fault 5**, below |
| 09:49 | A sketch written the long way, against the library of the chip (`examples-for-boards/esp/hello.rs`) | On the board in 2.0 s. "Hello from the ESP32-C3. I have said this 1 times." and so on, a line a second |
| 09:49 | `liyab-check upload` for the ESP32-C3 with the port of the RP2040-Zero named | "COM8 is a Raspberry Pi Pico running a program, and that is not the ESP32-C3 Super Mini. Nothing was sent." |
| 09:35 to 11:44 | The real window eleven times: monitor open, Upload pressed, the last time at 11:44 with the program as it is handed over | Eleven of eleven ended well. The upload takes a second or two, the monitor is open again without a click, and the first line of the new program is whole |
| 11:34 | A program built for the ESP32-C6-DevKitC-1, sent to this board: the likeliest mistake, because the two show the computer the same USB numbers | The tool refused before it wrote: "Chip provided with `-c/--chip` (esp32c6) does not match the detected chip (esp32c3)". The sum of the whole flash was the same after as before. And Lia had nothing to say. **Fault 14**, below |
| 11:48 | The copy put back with `espflash write-bin` at address 0, for the second and last time | Written in 29 s. The chip was then asked for the sum of its whole flash (`espflash checksum-md5`): `1dd1040701c655bc1609236e030ca692`, the same as the sum of the copy. Heard: the owner's program, saying what it said at 09:07. **The board holds what it held before** |

### The real window, worked by scripts

`tools/hardware/window.ps1` finds the board, names its port in the script and in
`LIYAB_SCRIPT_MAY_USE`, and runs the real program off the screen and silent, as every run by
a script is. Six scripts, each run at 11:43 to 11:46 with the program as it is handed over
(114,619,392 bytes, linked at 11:42:07, sha256 `fecde96d...a6a0`). The first five had run
several times before it, and the last was run twice more after it:

| Script | What it shows | Ended well |
|---|---|---|
| `tools/hardware/rp2040-zero.script` | Monitor, Upload, monitor again, on the RP2040-Zero | 10 times |
| `tools/hardware/esp32-c3.script` | The same on the ESP32-C3 Super Mini, and the chip's start-up note as a line of its own | 11 times |
| `tools/hardware/wrong-board.script` | The ESP32-C3 chosen, the port of the RP2040-Zero named, Upload pressed: refused, in plain words, in the Output tab and on Lia's card | 7 times |
| `tools/hardware/port-held-zero.script` | Another program holds the port of the RP2040-Zero: Lia names the port as the cause, before the button | 6 times |
| `tools/hardware/port-held-c3.script` | Another program holds the port of the ESP32-C3: "Another program is holding the port" | 6 times |
| `tools/hardware/wrong-chip.script` | The ESP32-C6-DevKitC-1 chosen with the ESP32-C3 plugged in: the tool refuses, and Lia says which chip is there and which boards have it | 3 times |

![The real window after an upload to the RP2040-Zero: asked, found as a drive, copied](pictures/real-zero-uploaded.png)

![The serial monitor on the ESP32-C3, open again by itself after an upload](pictures/real-c3-monitor.png)

![A program for another chip: Lia names the chip that is there](pictures/real-wrong-chip.png)

The two scripts with a held port and the one with the wrong board send nothing to a board.
The one with the wrong chip restarts the ESP32-C3 and writes nothing: the sum of its flash
was taken before and after each run, and was the same.

The same was done from a terminal at 11:46 to 11:48 with the `liyab-check` of the program
that is handed over: two uploads to the ESP32-C3 and what is heard after each, and the
program for another chip.

### What the real boards showed that nothing else had

Eleven faults. Not one of them could have been found by the compiler, the simulator or the
64 runs of the window that touch no board. Each is mended, and each has a test or a script
that holds it.

| # | What was seen | What it was | What was done |
|---|---|---|---|
| 4 | After an upload to the RP2040-Zero the monitor listened to the ESP32-C3 | The board is gone from the list of ports for a moment while it restarts. The port that was chosen was gone, so "the likely port" was taken, and that was the other board | `ports::likely_for`: the one free port that can be the board that is chosen. Never a port known to be another board. None when two could be it |
| 5 | A held port was explained as "The chip did not answer" | The tool says both things in one breath, and the second was asked first | "Failed to open serial port" is asked first, and means "Another program is holding the port" |
| 6 | "COM8 could not be opened: Access is denied", from Liyab's own monitor | The monitor was only told to stop, and let go of the port up to 40 ms later. The upload began at once. Two runs before it had been lucky | Closing the monitor now waits until the port is free, and it is closed before the tool is started. A port that is there and does not open is tried four times |
| 7 | The tool's lines began with a date and a level, warned about "Monitor options" whatever was given, and announced a newer version of itself | Noise of espflash 4.4.0 | `upload::tidy` takes the stamps off and leaves the two lines out. What is left is what happened |
| 8 | The first line of the program came glued to `I (100) esp_image: segment 3: paddr=... size` | The chip keeps the first 64 letters it could not send while nobody listened, and hands them over first | That piece gets a line of its own, marked "(the chip, while starting)". Every line the chip writes while it starts is shown in a quieter color, and its numbers are not plotted |
| 9 | A refusal by Liyab itself was answered on Lia's card with "I have no plain words for this one yet. What the compiler says..." | The card knew only the tools' words, and blamed the compiler for an upload | Liyab's own sentence is the words of the card. A script can now read the card: `expect card` |
| 10 | After a failed upload Lia said "We have a clue. Take a look at Problems." | Her lines for a failed build were used. The Problems tab was empty: the program had built | Five lines of her own for an upload that fails, recorded and heard by the recognizer, with their own poses. None speaks of an error in the program |
| 11 | A card with a long lesson title ran out past the edge of the window | A button is as wide as its words | A button that wraps, for the title of a lesson |
| 12 | Three windows of File Explorer were left on the owner's screen after a morning of uploads to the RP2040-Zero | Windows opens the drive a board becomes, as it opens a memory stick (AutoPlay, set to open folders on this computer) | Liyab's window now answers the question Windows asks the window in front before it does that, with yes while a program is copied onto such a board. The three windows were closed. `tools/hardware/window.ps1` closes what a run by a script leaves |
| 13 | A port remembered from the last run was taken at the start even when it had become another board's | The name of a port can go to another device between two runs | Not taken when it is known to be another board |
| 14 | A program for an ESP32-C6 was sent to the ESP32-C3, the tool refused, and Lia had nothing to say | Her explanation knew this failure by words written from memory. The real tool says "does not match the detected chip", and names the chip on the next line | The real words are known now, every letter of them in a test. Her card says which chip is on the port, that nothing was written, and which boards have that chip: "Boards with an ESP32-C3: the ESP32-C3 Super Mini and the ESP32-C3-DevKitM-1" |

The numbers go on from the three faults of the days before.

### What works, seen on the boards

- A program of the Liyab libraries built for the RP2040-Zero and for the ESP32-C3 Super Mini
  starts, and runs for as long as it was watched. On the ESP32-C3 so does a sketch written
  the long way.
- `println!` arrives over USB with no adapter on both. `wait_ms` and `millis` (called `milsec` since build 14) agree with
  each other to a thousandth on both: a round of four waits of 1,500 ms, with four lines
  written and the light set four times between them, takes 6,001 ms on the RP2040-Zero and
  6,006 ms on the ESP32-C3 by the board's own clock.
- The light of the RP2040-Zero shows the colors the program names. The owner looked.
- Upload with no finger on a button: from MicroPython and from a Liyab program on the
  RP2040-Zero, and on the ESP32-C3 through its own USB.
- From the window: the port follows the board, Upload builds and sends, the monitor that was
  open is open again after it, and a port that is another board's is refused.
- A program for another chip of the ESP32 family is refused by the tool before anything is
  written, and Lia names the chip that is there.
- A program is copied only onto a drive of the chip it is for.

### What is not known, and what is not right yet

- **Whether Windows leaves the drive alone when Liyab's window is in front.** The window
  was asked the question by hand while a script ran it: it answered 0 before the upload, 1
  during it and for five seconds after, and 0 again. That Windows then opens nothing had
  not been seen that morning, because a run by a script is never in front. **The owner saw
  it that afternoon**: he uploaded to the RP2040-Zero from his own window, and no window of
  File Explorer opened. See the afternoon, below.
- **A monitor that is opened late shows old lines first.** The Liyab libraries on the
  RP2040 keep the first 1,024 letters a program wrote while nobody listened, and hand them
  over when somebody does: lines from the first seconds, then a line that is cut, then the
  lines of now. The ESP32-C3 keeps 64 letters, which is one cut piece. It reads badly, and
  a student cannot know which lines are old. The mending belongs in the libraries on the
  chip (`docs/PLAN.md`).
- What the light of the ESP32-C3 Super Mini did. It is one plain blue light, so the program
  can only switch it on and off. Nobody was asked to look.
- Whether a part wired to a board works. No part was wired. `board.button` was read as
  "not held" on both boards, and nobody pressed it.
- Every other example on a chip. Two programs ran on the ESP32-C3 and one on the
  RP2040-Zero. WiFi was not switched on.

## 14 December 2026, the afternoon: the owner's own upload, and five lessons on the chip itself

### The first upload by a person

At about 12:43 the owner uploaded the first example of the Liyab libraries to the
RP2040-Zero from his own Liyab: the window in front, as a person has it, and a mouse on the
Upload button. He wrote: "i tried uploading it, and no folder". So the answer Liyab gives
Windows does what it is for, and what was only half known since the morning is seen.

It is also the first time a person, and not a script, pressed Upload with a board there.
The RP2040-Zero was not written to again that day. It runs what he put on it.

### Five lessons, as they are given

The shelf "How a microcontroller works" got its first five lessons that afternoon, and each
says something about what a real chip prints. So each was run on the ESP32-C3 Super Mini:
first as a file of its own, at 13:02, to find out what the chip says, and then twice with
the text exactly as the lesson gives it for that board, at 13:40 and, after the notes in
two of the programs were shortened, at 13:49. `liyab-check program` writes that text out,
and `tools/hardware/lesson.ps1` sends it with the command the Upload button runs and
listens as the serial monitor does. The log is
`docs/runs/14-december-afternoon-esp32-c3-five-lessons.log`.

| Lesson | What the chip said | What the lesson says of it |
|---|---|---|
| What is inside the chip | `This is the ESP32-C3 Super Mini.` `Its processor works with 32 bits at a time.` `In a tenth of a second it counted to 59302.` | "A real ESP32-C3 got to fifty-nine thousand." Nine rounds were heard in the three runs: 59,159 at the least and 59,697 at the most |
| The memory map | `the function double is at 0x42010184` `the text GREETING is at   0x3c000120` `the number ROUNDS is at   0x3fc81204` `the name local is at      0x3fcce384` | The function at an address that begins with 42, the text at one that begins with 3C, and the two that change at two that begin with 3FC. The same four addresses in every round and in all three runs |
| A register is a row of switches | `pin 5 high: 0b00000000000000000000000100100000` `pin 5 low:  0b00000000000000000000000100000000` | "The row is all noughts but for two ones. One of them, at place five, comes and goes: that is pin A. The other, at place eight, stays: that is the pin of the light on that board, which is dark while its pin is high." The row is the one at 0x6000_4004 |
| Setting, clearing and toggling one bit | `to begin with   0b01000001` `bit 3 set       0b01001001` `bit 6 cleared   0b00001001` `bit 0 flipped   0b00001000` `is bit 3 set?   true` | "They end with true" |
| Blink with no HAL | `high: 0b00000000000000000000000100000000` `low:  0b00000000000000000000000000000000`, turn about every half second, 18 lines in 9 s | "On a real ESP32-C3 Super Mini the two lines differ at place eight, the pin of its light." The program wrote a 1 at that place to 0x6000_4008 and then to 0x6000_400C, and read the row at 0x6000_4004 after each |

What that shows:

- The three addresses the lessons write in for an ESP32-C3 are right on the chip. They were
  read from the crate that names its registers (`docs/RESEARCH.md`, section 15). A write to
  the row that sets showed in the row that is read at once, and a write to the row that
  clears took it away.
- A register can be read and written by its address from a sketch that the libraries
  started, with nothing else done first.
- The light of that board is lit when its pin is low, so by the row it was lit for half of
  every second while the last lesson ran. Nobody looked at the board.
- The monitor heard the first lines of a program late twice in the second run, three and
  four seconds in, with the cut piece the chip had kept in front of them. That is the
  fault of the morning that is still open: a monitor that is opened late.

Each program took 60 kB of the flash, was built in one to three seconds once the libraries
were built for the board, and was on the board 2.0 to 2.4 seconds after the tool began.

After each of the two runs the copy of what the board held before was written back, at
13:42 and at 13:50. Both times the chip worked out the sum of its whole flash and it was
the sum of the copy, and the owner's program was heard again, saying that it is ready.

Not done that afternoon: the five lessons on the RP2040-Zero. They build for it. An upload
from a terminal is not from the window in front, so Windows would have opened a folder
window on the owner's screen while he worked, and the tools would have had to close it.
Nothing of the new lessons was run on any other board.

### The real window again, with the program of that afternoon

From 15:09 to 15:11 five of the six scripts of `tools/hardware` worked the real window with
the program that is handed over, and each ended well: the upload to the ESP32-C3 with the
monitor open, a port that is another board's, a port another program holds, on each of the
two boards, and a program for another chip, around which the chip's sum of its flash was
the same before and after. The sixth, the upload to the RP2040-Zero, was left out for the
same reason as the lessons. The upload to the ESP32-C3 was made twice more, at 15:14 and
15:22, for its picture. The board got back what it held before after each, with the same
sum, five times in all that afternoon.

### A fifteenth fault: the own number of a board in a picture

| | What happened | Why | What was done |
|---|---|---|---|
| 15 | The picture of the upload to the ESP32-C3 that the README shows had the own number of the owner's board in it, and had been in the repository since noon | After an upload the Output tab shows what the tool wrote, and one line is "MAC address:" with the number. The logs of the boards had been kept without it from the first. A picture is not read as a log is | `tools/readme_pictures.py` finds that line by its label in every picture of the window on a real board, paints over what follows, writes "(not shown here)", and says that it did. The picture of noon is in the history of the repository still: its owner was told |

It is a fault of the record and not of the program: on a student's own screen the number of
the student's own board is where it belongs, and the lesson on ESP-NOW has a use for it.

## 14 December 2026, the evening: a board that listens, and a second board for the lessons on the chip

### The five lessons on the chip, on the RP2040-Zero

The owner had said that a script may upload to the RP2040-Zero while he works. From 19:24
to 19:28 `tools/hardware/lesson-pico.ps1` put the five lessons of the shelf "How a
microcontroller works" on it, one after another, each as its lesson gives it for that
board, and heard each for nine seconds (`14-december-evening-rp2040-zero-five-lessons.log`).

| Lesson | What the RP2040-Zero printed | What the lesson says of it |
|---|---|---|
| What is inside the chip | Its name, "32 bits at a time", and that in a tenth of a second it counted to 37,924, then 33,993, 33,383 and 32,902 | The step now says: "A real ESP32-C3 got to fifty-nine thousand, and a real RP2040 to thirty-three thousand" |
| The memory map | The function at 0x100002ed, the text at 0x10008af4, the number at 0x20000000, the name in main at 0x20041fd8 | "An RP2040 keeps its flash from one zero and its RAM from two zero" |
| A register is a row of switches | The row read as `...0100` and `...0000` in turn: bit 2, pin A of that board | One switch in the row comes and goes |
| One bit at a time | 0b01000001, bit 3 set, bit 6 cleared, bit 0 flipped, "is bit 3 set? true" | The same five lines as on the ESP32-C3 |
| Blink with no HAL | The row read back high and low, twice a second | The pin is driven by writes to the three addresses of the RP2040 |

After them the blink its owner had put on the board was put back, from the file his own
Liyab had built, and the board was heard for four seconds: it says nothing, as before.

Half an hour later the part of the libraries that speaks over the USB of an RP2040 was
changed, for typed lines. One of the five ran again at 20:10. All five ran again from
23:26 to 23:31, with the program that is handed over
(`14-december-evening-rp2040-zero-five-lessons-again.log`). They printed what they had
printed, but for two numbers that are measured: the chip counted to 37,899, then 33,993,
33,391 and 32,920, and the text lies at 0x100090d4, because the program around it grew.
What the lessons say of an RP2040 holds for both runs. The first count is the highest
each time: it is made before the serial monitor is back, and a monitor that listens costs
the chip a little of every round.

### Typed lines, on both boards

A sketch could print to the serial monitor from the first build, and the monitor has had a
box to send a line from. The libraries had nothing to hear it with. `heard()` is that, and
it was run on both boards the evening it was written, with the sketch of its lesson exactly
as the lesson gives it, and with lines typed to the board by `liyab-check listen --say`,
which sends them as the Send box of the window does.

| Typed | The RP2040-Zero answered, 21:08 | The ESP32-C3 Super Mini answered, 21:10 |
|---|---|---|
| `on` | "the light is on", 0.05 s later | "the light is on", 0.04 s later |
| `off` | "the light is off" | "the light is off" |
| `blink 200` | "blinking every 200 ms" | "blinking every 200 ms" |
| `3` | "flashed 3 times", 0.94 s later: three flashes take that long | "flashed 3 times", 0.96 s later |
| `hello` | "I do not know 'hello'. Try on or blink 200." | the same |
| `ON` | "the light is on" | "the light is on" |
| `-2` | "flashed 0 times" | "flashed 0 times" |

`14-december-evening-rp2040-zero-typed-lines.log` and
`14-december-evening-esp32-c3-typed-lines.log` have both runs of each board: the sketch was
changed once in between, and was sent again to both.

**The real window did it too**, on the RP2040-Zero: `tools/hardware/listen-zero.script`
uploads the sketch with the Upload button, and types `on`, `blink 200`, `3`, `hello` and
`off` through the Send box of the serial monitor. Each answer was read off the monitor,
at 20:21 with the program of that moment and at 22:51 with the one that is handed over.

**A monitor that is opened late.** A sketch that counts aloud ten times a second was put on
the RP2040-Zero and left alone for 20 seconds with no monitor open. The monitor then showed
lines 167 to 214 at once, and went on with line 215 as it was said. Before that evening it
would have shown lines 1 to 48 and then jumped. While nobody listens, the oldest line of
what a sketch printed now makes room for the newest.

### The ESP32-C3 held a program of its owner's

At 17:05 the board had been given back the program it had held all day, and the sum of its
flash was the sum of the copy. At 19:37 the sum was another. The parts of the flash were
summed one by one, by the chip itself, and held against the copy: the loader, the table and
the first program had changed, and the settings, the second program, the files and the
dump had not. So its owner had uploaded a program from his own Liyab in between. It prints
nothing.

The rule above was followed for what the board held now, not for what it had held before.
At 20:59 its whole flash was copied into a file, which took six minutes, and the sum of the
file was the sum the chip gave. The sketch that listens was sent, typed to and heard. The
copy was written back, and the chip gave the same sum as before it: the board holds what
it held. The copy of the morning was not put back. At 21:10 the same was done once more,
without reading the copy again, because the chip still gave the sum of the copy.

### The real window again, with the program of that evening

From 22:47 to 22:53 `tools/hardware/window.ps1` worked the real window on both boards with
the program that is handed over, by all eight scripts of `tools/hardware`
(`14-december-evening-the-window-on-real-boards.log`). The eight hold 61 things the window
must say, and every one of them was said.

| Script | Board | What the window did |
|---|---|---|
| `esp32-c3.script` | ESP32-C3 Super Mini | Monitor, Upload, the monitor again by itself, the first lines of the program |
| `placeholder.script` | ESP32-C3 Super Mini | Upload pressed for a sketch that joins a network with its placeholders still in. Nothing was built, the port was not opened, and the card names the two lines |
| `port-held-c3.script`, `port-held-zero.script` | Both | A second program holds the port. Lia says so, and says what to close |
| `wrong-chip.script` | ESP32-C3 Super Mini | A program for an ESP32-C6. The tool that sends it refuses, and the card says which chip is on the port |
| `wrong-board.script` | RP2040-Zero | The port of the RP2040-Zero with the ESP32-C3 chosen at the top. Nothing is sent |
| `rp2040-zero.script` | RP2040-Zero | Monitor, Upload with no finger on a button, the monitor again |
| `listen-zero.script` | RP2040-Zero | Upload, then five lines through the Send box, each answered |

Before the first of them the chip's own sum of the flash of the ESP32-C3 was held against
the copy of 21:05: the same. After them `lesson.ps1` and `lesson-pico.ps1` put two
lessons of the libraries on each board. Two things at once said "up for 5 s" at 5.00 s
and "up for 10 s" at 10.00 s on the ESP32-C3. The board that listens answered the seven
lines of the table above on both. Then the copy was written back to the ESP32-C3, and the
chip gave the sum of the copy, and the RP2040-Zero got its blink back.

A watcher asked Windows through all of it which program had the window in front
(`14-december-evening-who-was-in-front.log`). It was never a window of Liyab's. Five
times it was a folder window, for a second or two: once for each upload to the
RP2040-Zero, which Windows answers by opening the drive the board becomes, until the tool
closes it. The owner was at the laptop and will have seen each. An upload from the window
in front does not do that: see the owner's own upload of that afternoon, above, and fault
17, below.

### Faults of that evening

| | What happened | Why | What was done |
|---|---|---|---|
| 16 | On the ESP32-C3 the first line of the sketch that listens, "Type on, off ...", was never seen. On the RP2040-Zero it was | An ESP32 loses what a sketch prints while nobody listens, but for 64 letters of the chip's own notes. The libraries keep it on an RP2040 | The sketch says what it knows every three seconds until the first line is typed to it. It was sent to both boards again |
| 17 | After a run of `lesson-pico.ps1`, a folder window for the drive of the RP2040-Zero stood open in front of what the owner was doing | Windows opens that window a moment after the drive appears. The tool had looked for it and found none, and then Windows opened it, when the drive was already gone | The window was closed. The tool looks once more three seconds later, and closes only a window that was not there before the run and shows the top of a drive that is gone or can be pulled out |
| 18 | One test of the libraries failed once on the busy laptop: something due every 20 ms was due six times in 110 ms | The test read the clock after it made the thing, and the laptop had turned to other work in between | The clock is read first. Five times is then the most there can be |

16 is a fault of an example, 17 of a tool, 18 of a test. None of them is in what a board
runs, but 16 would have met every student with an ESP32.

## 15 December 2026, after midnight: the same pass with the program of build 12, and a nineteenth fault

Build 12 is a File button: nothing in it sends a program or listens to a board. The pass of
the evening before was made once more all the same, from 01:17 to 01:22, so that the
program that is handed over is one that was seen to upload, and so that the pictures of
the window on real boards are of the window as it is
(`15-december-the-window-on-real-boards.log`). The chip's own sum of the flash of the
ESP32-C3 was held against the copy first: the same. All eight scripts ended well. Two
things at once said "up for 5 s" at 5.00 s on the ESP32-C3, the board that listens answered
the seven lines on both boards, and five more through the Send box of the real window on
the RP2040-Zero. The copy was written back to the ESP32-C3, the chip gave the sum of the
copy, and it says nothing, as before. The RP2040-Zero got its blink back.

| | What happened | Why | What was done |
|---|---|---|---|
| 19 | After that pass three folder windows stood on the owner's screen, in front of everything, each showing the Desktop. They stood from 01:21:04 to 01:23:50, when they were closed by hand | When a script uploads to the RP2040-Zero, Windows opens a folder window for the drive the board becomes. Most times it closes by itself when the drive goes, as all five did the evening before. When the drive goes while the window is still opening, Windows leaves it standing and shows the Desktop in it. The two tools knew the window that is theirs to close by the drive it shows, and this one shows no drive any more | `window.ps1` and `lesson-pico.ps1` close a window that was not there before the run when it shows the top of a drive that is gone or can be pulled out, the Desktop, or This PC. It was tried with a window that showed the Desktop: it was closed, and the folder window the owner had open was left. Both tools then ran once more as they are, with an upload to the RP2040-Zero among it, and after them no window was left that had not been there |

19 is a fault of two tools, as 17 was, and of the same kind: what Windows does with a
window for a drive that lasts a second is not one thing, and each tool was written for the
one it had seen. An upload from Liyab's own window in front makes no such window at all.

## 15 December 2026, the morning: build 13 on the RP2040-Zero, once

Build 13 was made while the owner's own Liyab, the program of build 12, was open and held
both ports. Nothing was put on a board for hours. When his Liyab was closed, at some time
before 08:08, the real window was worked on the RP2040-Zero once with the program of build
13 (`docs/runs/15-december-build-13-the-window-on-the-rp2040-zero.log`).

| | |
|---|---|
| `rp2040-zero.script`, at 08:29 | The port follows the board, the monitor listens, a sketch of the Liyab libraries is built, the board becomes a drive, the program is copied, and the monitor listens again: "on the Waveshare RP2040-Zero: red". Nine things the window must say, and it said them. 25 seconds |
| The blink its owner had | Put back at 08:29 by `tools/hardware/lesson-pico.ps1 -Back`. It prints nothing, and 0 lines were heard in 4 seconds |
| Folder windows afterwards | One, the owner's own: the folder he starts Liyab from. None of a drive |

The ESP32-C3 was not touched. It holds a program its owner uploaded himself, and he has
asked what copying it before a run and putting it back after means: until he has answered,
no script uses that board. So seven of the eight scripts of the real window, the lock on a
real port, and Get board info with a board that answers, were not run with build 13.

## The tools

| File | What it does |
|---|---|
| `tools/hardware/port-of.ps1` | Says which port the one board of Espressif's with a given number is on, and refuses when anything is unclear. Opens nothing |
| `tools/hardware/window.ps1` | Works the real window on a real board with a script. `-Serial NUMBER` for a board of Espressif's, none for the one board of the Pico family. `-Hold` has a second program hold the port meanwhile |
| `tools/hardware/rp2040-zero.script`, `tools/hardware/esp32-c3.script` | Monitor, Upload, monitor again |
| `tools/hardware/wrong-board.script`, `tools/hardware/port-held-zero.script`, `tools/hardware/port-held-c3.script`, `tools/hardware/wrong-chip.script` | What is refused and what is explained. Nothing is written to a board |
| `liyab-check upload FILE --board ID --port PORT` | Builds one file and sends it with the command the Upload button runs, for a board that is sent to over its port. The port has to be named |
| `liyab-check listen --port PORT [--say LINE]...` | Opens a port as the serial monitor does and prints what the board says, each line with its moment. Each `--say` is a line typed to the board and sent as the Send box of the monitor sends it |
| `liyab-check program LESSON [NAME] --board ID [--to FILE]` | Writes out a program that a lesson shows, as Liyab gives it for that board: the pins and the addresses of the board put in. Touches no board |
| `tools/hardware/lesson.ps1 -Serial NUMBER -Lessons A,B [-Say LINES]` | For each lesson: that text, built and sent to the one board of Espressif's with that number, and what the board then says. With `-Say`, lines are typed to it meanwhile. An upload replaces what the board was running |
| `tools/hardware/lesson-pico.ps1 -Lessons A,B [-Files F] [-Say LINES] [-Late N] [-Back PROGRAM]` | The same for the one board of the Pico family that is plugged in, which takes its program as a file. `-Late` leaves the board alone for so many seconds before it is heard, to see what a monitor that is opened late is shown. `-Back` puts a program back at the end. It closes the folder window Windows opens for the drive of the board |
| `tools/hardware/listen-zero.script` | The real window uploads the sketch that listens to the RP2040-Zero and types to it through the Send box of the serial monitor |
| `tools/hardware/placeholder.script` | Upload pressed in the real window, with a real board on the port, for a sketch that still holds a placeholder. Nothing is sent |
| `tools/hardware/look-at-micropython.ps1` | Asks a Pico-family board that runs MicroPython what it is and what files it holds. Writes nothing |
| `tools/hardware/ask-for-the-loader.ps1` | Gives a running Pico-family board the sign to restart as a drive |
| `tools/hardware/listen.ps1` | Opens the port of a Pico-family board and prints what it says, for so many seconds |

Each of them stops with a sentence when the board it is for is not there, when there is more
than one, or when a board that is never touched is plugged in.

## Not tried on a board yet

- Any STM32. A Blue Pill or a Black Pill has no loader of its own over USB that Liyab can
  use: a program is put on it through a small USB programmer called an ST-Link, wired to
  four pins of the board. None is here. Liyab builds for both boards and says on their
  Board tab what puts the program on them.
- Any other ESP32 than the ESP32-C3 Super Mini: the ESP32-C6, the ESP32-S3, the ESP32 on a
  DevKit with an adapter chip. The ESP32-S3 that is here is the owner's thesis and is never
  touched.
- The second chip of the Pico family, the RP2350, and the Pico W.
- Every part of the 25: sensors, displays, motors. They follow their data sheets and are
  tested on the computer with a stand-in for the pins.
- The five lessons of the shelf "How a microcontroller works" on any board but the
  ESP32-C3 Super Mini and the RP2040-Zero. The addresses of the other four chips were read
  from their crates and never from a chip.
- Typed lines (`heard`) on any board but those two: an ESP32 DevKit V1 through its serial
  adapter, an ESP32-C6 and an ESP32-S3 over their own USB, the Pico, an STM32 on pin A10.
- Joining a network. A trial of Wi-Fi from a sketch with no async in it ran on the
  ESP32-C3: it heard the networks around it, and was told that the placeholder is no
  network. No name and password of a real one were known to whoever ran it.
