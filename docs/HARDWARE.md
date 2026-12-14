# Liyab on real boards

What was tried on a board that is really there, and what it showed. Everything else in Liyab
is built by the compiler and run in the simulator. This page is the short list of what a chip
has actually done.

## The rule for anything that touches a board

- A tool here opens a port only when the USB maker number of the device on it is Raspberry
  Pi's (2E8A), and only when exactly one such board is plugged in. An ESP32, an Arduino or an
  adapter is never opened by them.
- The application itself opens a port in two places: Upload, and the serial monitor. Both
  refuse a port that is locked (the padlock in the list of ports at the top). A locked port
  is never chosen by itself either. The lock is kept under the device's own numbers, so it
  holds when the device is plugged into another socket and gets another port name.
- Listing the ports opens nothing. It reads what the computer already knows.
- No script of `tools/scripts/` opens a port or writes to a board.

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

### What works, seen on the board

- A program of the Liyab libraries built for the RP2040-Zero starts, and runs for as long as
  it was watched.
- `println!` arrives over USB with no adapter. `wait_ms` and `millis` agree with each other
  to a thousandth. The BOOT button is read (`board.button`), though it is not on a pin.
- Upload with no finger on a button, from MicroPython and from a Liyab program.
- A program is copied only onto a drive of the chip it is for.

### What is not known

- **What the light shows.** The program names red, green and blue as it sets them, and
  nobody at this end can see the board. The maker's own test sends green in the first byte
  and red in the second, as the Liyab libraries do. The owner was asked to look.
- Whether a part wired to the board works. No part was wired.

## 14 December 2026: the same board, a third fault, and the lock

The board was the only one plugged in: 2E8A:000A, serial "LIYAB", COM8. The ESP32-S3 of the
thesis was not there.

| Step | What was done | What happened |
|---|---|---|
| 1 | 02:51, `liyab --uf2` with COM8 named, and the name of the program wrong by one underscore | The board was asked to restart as a drive, and did. Only then was the program looked for, and it was not there. **Fault 3: the board was asked before the file was read.** It stayed a drive, E:, and Windows opened a folder window for it on the owner's screen while he was working |
| 2 | 02:52, `liyab --uf2` with the right name | The board was still waiting as a drive. 172 blocks, 43 kB of program, copied. It restarted and ran |
| 3 | `tools/hardware/listen.ps1` on COM8, for 8 seconds | "round 1 on the Waveshare RP2040-Zero: red", green, blue, dark, round after round. Its own clock: 4,503 ms at the end of the first round and 10,504 ms at the end of the second, so 6,001 ms a round, as on the 13th |
| 4 | Fault 3 mended: the file for the board is made before the board is asked for anything | Run with a name that does not exist: exit code 1, "The board was not asked for anything, and runs what it ran", and the board went on running |
| 5 | The lock, by a script that opens nothing: COM8 locked, the list of ports opened, COM8 unlocked | Locked, COM8 is no longer the chosen port and the bar says that Liyab will not open it or send to it. Unlocked, it is chosen again. Run at 02:52, and at 06:56 with the program that is handed over |

**Not run since fault 3 was mended: a whole upload that begins with a running board.** The
order is now: make the file, ask the board, wait for its drive, copy. The asking, the waiting
and the copying are the code that put a program on a running board five times on the 13th,
and that ran once each in steps 1 and 2 above. In their new order they were run only as far
as a file that is not there. A whole upload would put a
drive, and perhaps a folder window, on the owner's screen again, so it waits for his word.

The window says what this board has done. Its Board tab has the tag "Ran on a real board"
and a sentence with the two dates, and the lists of boards say it under its name. No other
board says so, and a test holds that.

## The tools

| File | What it does |
|---|---|
| `tools/hardware/look-at-micropython.ps1` | Asks a Pico-family board that runs MicroPython what it is and what files it holds. Writes nothing |
| `tools/hardware/ask-for-the-loader.ps1` | Gives a running Pico-family board the sign to restart as a drive |
| `tools/hardware/listen.ps1` | Opens the port of a Pico-family board and prints what it says, for so many seconds |

Each of them stops with a sentence when no board of Raspberry Pi's is there, or when there is
more than one.

## Not tried on a board yet

- Any ESP32. An ESP32-C3 is at hand. It waits until the board of the thesis is locked in
  Liyab or unplugged.
- Any STM32. Putting a program on one needs an ST-Link, which is not here.
- The second chip of the Pico family, the RP2350.
- Every part of the 25: sensors, displays, motors. They follow their data sheets and are
  tested on the computer with a stand-in for the pins.
