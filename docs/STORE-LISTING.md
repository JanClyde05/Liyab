# The Microsoft Store listing of Liyab IDE 0.1.0

What to paste into Partner Center, field by field. What to click, and in which order, is in
[STORE-SUBMISSION.md](STORE-SUBMISSION.md). Every number here comes from the code or from a run
recorded in `docs/TESTS.md`; change one only with what it was measured by. Each text stands in a
block of its own so that it can be copied whole, with no mark of this document in it.

Drafted on 19 December 2026 (what Lia is: 20 December, after Round 16). Made ready to paste on 21
December: the search terms no longer hold the title of another product, the description says that
Liyab is independent, the notes for certification and the reason for `runFullTrust` are written, and
the nine pictures are taken.
The rules it follows are Microsoft Store Policies 7.20: 10.1.1 (an accurate description, with its
limits), 10.1.3 (search terms), 10.2.4 (dependencies stated first), 10.5.1 (a privacy policy), 10.6
(capabilities) and 11.16 (live generative AI).

## Product name

```text
Liyab IDE
```

It is the name to reserve, and `DisplayName` in `packaging/AppxManifest.xml` says the same.

## Category

Developer tools, subcategory Development kits. Secondary category: Education.

## Description

Limit 10,000 characters; this is 2,455. The first paragraph is the dependencies, as 10.2.4 asks,
the one limit that keeps Liyab from working at all: Windows in S mode runs only programs from the Store,
so the compilers Get ready downloads do not start there (Microsoft says so of packaged desktop programs that
start other programs; it was not tried on such a computer), and the one that keeps three boards from
building for some people: a user folder named with a letter beyond A to Z ([TESTS.md](TESTS.md), the deep
check of 21 December 2026).

```text
Needs an internet connection the first time you use a board, to download free tools: Rust from rust-lang.org and the board's crates from crates.io. That is about 180 MB, using about 2 GB of disk, for the Raspberry Pi Pico, RP2040-Zero, ESP32-C3, ESP32-C6 and STM32 boards. The ESP32, ESP32-S2 and ESP32-S3 also need Espressif's Rust (about 490 MB more, 1.7 GB on disk) and, when they are not installed, Microsoft's free C++ Build Tools (about 2 GB, 6 GB on disk), which Liyab installs through Microsoft's own installer. After that, sketches build without the internet, except the first time one names a crate that is not on the computer yet. Not for Windows in S mode, which does not run the compilers that Liyab downloads. The ESP32, ESP32-S2 and ESP32-S3 do not build when the name of your Windows user folder has a letter beyond A to Z in it, such as ñ: Liyab says so, and how to give it a folder with plain letters instead.

Liyab IDE: Embedded Rust, made simple. Liyab is a place to learn and write Rust for microcontrollers, made for students. It works the way the Arduino IDE does: write a sketch, press Verify to build it, press Upload to put it on the board. Lia, a pixel-art teacher beside the editor, walks you through the lessons, says what the compiler means in plain words, and answers questions about Rust and your board.

What Lia is: Lia does not use a generative AI model, and nothing you ask her leaves your computer. Her answers come from notes written for Liyab and from the source of its libraries. When she has no note that fits your question she says so, and offers the nearest notes to choose from. She can still be wrong, or answer another question than the one you meant. Check what she says against the lessons, and press Report under an answer to tell us. Her voice was recorded beforehand: nothing is generated while you use Liyab.

Boards that build: ESP32 DevKit, ESP32-S2 Mini, ESP32-S3 DevKitC, ESP32-C3 DevKitM and SuperMini, ESP32-C6 DevKitC, Raspberry Pi Pico, Waveshare RP2040-Zero, STM32 Blue Pill and Black Pill. Upload: ESP32 boards over USB, RP2040 boards as a drive. STM32 boards build; putting the program on them needs an ST-Link and STM32CubeProgrammer.

Liyab is free and noncommercial (PolyForm Noncommercial 1.0.0). What you build with it is yours. It does not work with a screen reader yet. Liyab is an independent project. It is not affiliated with Arduino, Espressif, Raspberry Pi or STMicroelectronics.
```

## Product features

Up to 20, of 200 characters each. One a line:

```text
A simple way of working: write a sketch, press Verify, press Upload.
Get ready installs Rust and each board's tools with one button, in Liyab's own folder.
401 lessons, every step in Lia's voice, from a first blink to Wi-Fi, web servers and ESP-NOW.
The Liyab libraries: short words for lights, buttons, sensors and displays.
Compiler errors explained in plain words.
Upload to ESP32 boards over USB and to RP2040 boards as a drive.
Step through a program in a simulator and watch what it does.
A serial monitor for what the board says.
Examples for 53 kinds of sensors and parts.
Lia answers questions on your computer, without the internet.
```

## What's new in this version

```text
The first release.
```

## Search terms

At most seven, of 40 characters each and 21 words in all, and none may be the title of another
product (10.1.3). "Arduino" was among them in the draft and was taken out for that rule. "Rust" is
the language. It is also the first word of a game in the Store, "Rust Console Edition": if
certification objects to it, write "Rust programming" in its place.

```text
Rust
embedded Rust
ESP32
Raspberry Pi Pico
STM32
microcontroller
IoT
```

## Copyright and trademark info

```text
© 2026 Jan Clyde T. Talosig
```

## Additional licence terms

```text
Liyab IDE is licensed under the PolyForm Noncommercial License 1.0.0: https://github.com/JanClyde05/Liyab/blob/main/LICENSE
The Liyab libraries, the examples and the programs of the lessons, which go into what you build, are under the MIT License: https://github.com/JanClyde05/Liyab/blob/main/LICENSE-MIT
The notices of the open-source work inside Liyab come with it, in THIRD-PARTY-NOTICES.txt.
```

## Developed by

```text
Jan Clyde T. Talosig
```

## Privacy policy, website and support (the Properties page)

The privacy policy has its address once `docs/PRIVACY.md` is on GitHub in the branch `main`. A
packaged desktop program must always give one (10.5.1), also when it collects nothing.

```text
Privacy policy URL: https://github.com/JanClyde05/Liyab/blob/main/docs/PRIVACY.md
Website: https://github.com/JanClyde05/Liyab
Support contact info: https://github.com/JanClyde05/Liyab/issues
```

## System requirements (the Properties page)

| | Minimum | Recommended |
|---|---|---|
| Keyboard | required | |
| Mouse | required | |
| Memory | 4 GB | 8 GB |
| Processor | x64 | |

Leave the rest unset. What the Store page says of Windows comes from the package: Windows 10 version
1809 or later, 64-bit. The disk a board needs is in the first paragraph of the description.

## Product declarations (the Properties page)

Leave the two that are ticked by default as they are (install to other drives; backups to OneDrive).
Do not tick "This product has been tested to meet accessibility guidelines": Liyab has not been
tested with a screen reader. Do not tick "This product incorporates generative AI features": Lia's
answers are written notes and programs put together by rules, and her voice is recordings.

## Age rating (the IARC questionnaire)

Choose the kind of product that fits a tool for learning and work, not a game and not a social or
communication product. Then every answer is no: no violence, no fear, no sexual content, no bad
language, no drugs, alcohol or tobacco, no gambling, no purchases, no chat or exchange with other
people, no sharing of the person's information or location, and no browser. Liyab downloads tools
from fixed addresses when asked, and opens links in the person's own browser. Expected rating:
suitable for everyone.

## Pictures

Nine screenshots, each 1366 x 768 pixels, the smallest size the Store takes (PNG, at most 50 MB each, at
most ten, a caption of at most 200 characters). They are the program's own pictures: a script works the
window and the program writes what it drew (`packaging/store-pictures.ps1`, with the scenes in
`packaging/store-scenes`), taken on 21 December 2026 by the program the full verification worked.
Nothing in them was drawn or changed afterwards. The files are in `docs/pictures/store/`. Upload them in
this order, each with its caption.

**1. `1-start.png`**

![The window as it opens](pictures/store/1-start.png)

```text
The window as it opens: your sketch in the middle, Verify and Upload at the top, the lessons at the left, and Lia, your teacher, at the right.
```

**2. `2-lesson.png`**

![A lesson with the line it is about lit](pictures/store/2-lesson.png)

```text
A lesson lights the very line it is about, and Lia reads each step aloud. 401 lessons go from a first blink to Wi-Fi and web servers.
```

**3. `3-error.png`**

![A compiler error, explained by Lia](pictures/store/3-error.png)

```text
When the compiler says no, Lia says what it means in plain words, on the line where it went wrong.
```

**4. `4-library.png`**

![A servo from the Liyab libraries, built](pictures/store/4-library.png)

```text
The Liyab libraries give parts short names, such as Servo::new and turn_to. Every word is explained beside the sketch, and Verify says how much of the chip's flash the program takes.
```

**5. `5-ask.png`**

![Lia answers with lines of a program](pictures/store/5-ask.png)

```text
Ask Lia how a thing is done. She answers from written notes on your own computer, with lines of a program that one button puts into your sketch.
```

**6. `6-debug.png`**

![Debug mode, stopped at a marked line](pictures/store/6-debug.png)

```text
Debug mode steps through your sketch in a simulator: mark a line to stop at, press Play, and see what a name holds. No board is needed.
```

**7. `7-serial.png`**

![The serial monitor and its plot](pictures/store/7-serial.png)

```text
The serial monitor shows what the board says, and draws the numbers it sends as a plot.
```

The lines in the monitor were given to it by the script. No board was read for this picture.

**8. `8-boards.png`**

![The boards, and a pin map](pictures/store/8-boards.png)

```text
Ten boards build today: six of the ESP32 family, two with the RP2040 and two STM32. Each card says what to know before you wire the board, with a pin map where one is drawn.
```

**9. `9-ready.png`**

![Get ready, on a computer with no Rust](pictures/store/9-ready.png)

```text
Get ready installs Rust and what your board needs with one button, into Liyab's own folder. It says first how much it will fetch and how long it takes.
```

Taken with an empty Liyab home and the developer's own Rust hidden. Nothing was pressed.

The app tile icon (1:1, 300 x 300 pixels) is `docs/pictures/store/tile-300.png`, the package's own logo at
that size. Poster art and box art are not made: without them the Store shows the logos of the package.

## Notes for certification (the Submission options page)

Limit 2,000 characters; this is 1,905. Put the date of the day you submit in its first line.

```text
Thank you for testing Liyab IDE. It needs no account and no sign-in. These notes were written on 21 December 2026.

Liyab is an IDE for learning and writing Rust for microcontroller boards. Most of it can be tested with no board:

1. Start. A short intro plays; a click, Space or Esc skips it. The window opens with a starter sketch, and Lia, the teacher, at the right.
2. Lessons (list at the left): open a lesson and press Next. Each step is read aloud from a recording.
3. Ask (tab beside Lia): type "what is borrowing" and press Enter. She answers from a written note. A question she has no note for gets "I have no note on that yet".
4. Debug (button at the top) steps through the open sketch in a simulator. No board is used.
5. Building: choose "Raspberry Pi Pico" in the board list at the top. Tools (list at the left) then shows "Get this computer ready". Press Get ready: Liyab downloads Rust from rust-lang.org and crates from crates.io into its own folder (about 180 MB, about 8 minutes). Then press Verify (Ctrl+R): the Output says "It builds".
6. Upload (Ctrl+U) needs a real board on USB. With none it says "Nothing is plugged in that a program could be sent to".

The internet is needed only for step 5. For the ESP32, ESP32-S2 and ESP32-S3 boards, Get ready also offers Microsoft's C++ Build Tools through Microsoft's own installer. The other boards need no administrator. Liyab installs no driver and no service: a board with a USB-to-serial chip uses the driver Windows has for it.

Lia is not generative AI. Her answers are fixed notes and programs put together by rules inside the app, and her voice is a set of recordings made beforehand. Nothing typed leaves the computer. "Report" under an answer opens the browser on a GitHub issue form; the app itself sends nothing.

Uninstalling removes everything, with the tools Get ready installed: they are kept in the package's own folder.
```

## Restricted capabilities: runFullTrust (the Submission options page)

```text
Liyab IDE is a desktop development tool, a packaged Win32 program written in Rust. It needs runFullTrust because its main functions cannot run in an app container:

1. It starts compilers as child processes. cargo and rustc, which Liyab installs into its own package folder when the user presses Get ready, build the user's program for a microcontroller.
2. It opens serial (COM) ports, to send the built program to an ESP32 board with the bundled espflash.exe and to show what the board prints in the serial monitor.
3. It copies the built program onto a Raspberry Pi Pico, which appears as a USB drive.
4. It opens and saves the user's sketches as ordinary files, in Documents\Liyab or where the user chooses.

It installs no driver and no service, changes no Windows setting, and writes only inside its package folder and where the user saves sketches. Testers can see it with the steps in Notes for certification: Verify uses 1, and Upload and the serial monitor use 2 and 3 and need a board.
```

## Before submitting

The package is the one `packaging\make-msix.ps1 -Run <full verification>` makes with the three names
of the Product identity page: from the program that verification worked, unsigned (the Store signs
it), version 1.1.0.0. The Store takes no package whose first number is 0, so the package of Liyab
0.1.0 is 1.1.0.0. The App Certification Kit is run on a test-signed copy of it, and the privacy
policy is online at the address above. [STORE-SUBMISSION.md](STORE-SUBMISSION.md) has the whole
order.
