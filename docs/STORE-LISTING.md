# The Microsoft Store listing of Liyab IDE 0.1.0

Every text that Partner Center asks for, each in a block of its own. Nobody copies them out of this file:
`packaging/store_page.py` makes one page of them, in the order Partner Center asks, with a button that
copies each ([STORE-SUBMISSION.md](STORE-SUBMISSION.md)). Change a word here and make the page again. It
checks how long each text is, how large each picture, and what the package says of itself, and it stops
where Partner Center would object.

Written anew on 1 January 2027, after Microsoft's pages were read again that day: Store Policies 7.20 (in
force since 22 October 2026), the limits of every field, and the order of the steps. Every number comes from
the code or from a run recorded in [TESTS.md](TESTS.md).

What decided the words:

- **10.1.1 and 10.2.4.** What Liyab depends on stands at the very beginning of the description, with its
  limits: the downloads, the board, Windows in S mode, a user folder with a letter beyond A to Z.
- **10.1.3.** No search term is the title of another product. "Arduino" is none of them for that reason.
- **10.5.1.** A desktop program must always give a privacy policy, also when it collects nothing.
- **11.16** is about what a model writes while the product runs, and nothing does in Liyab. Its box stays
  unticked. That AI tools helped to write Lia's notes beforehand is said in the description all the same.
- No web address and no code in the description, and nothing under "What's new": Microsoft asks for that on a
  first submission.

## Product name

```text
Liyab IDE
```

It is the name to reserve, and `DisplayName` in `packaging/AppxManifest.xml` says the same. The words behind it, "Embedded Rust,
made simple", are no part of the name: 10.1.1 wants a name without a description in it.

## Category

Developer tools, subcategory Development kits. Secondary category: Education.

## Description

At most 10,000 letters.

```text
Needs an internet connection the first time you use a board, to download free tools. For the Raspberry Pi Pico, RP2040-Zero, ESP32-C3, ESP32-C6 and STM32 boards that is about 180 MB, using about 2 GB of disk. The ESP32, ESP32-S2 and ESP32-S3 also need Espressif's Rust (about 490 MB more, 1.7 GB on disk) and, when they are not installed, Microsoft's free C++ Build Tools (about 2 GB, 6 GB on disk), which Liyab installs through Microsoft's own installer. After that, sketches build without the internet, except the first time one uses a Rust library that is not on the computer yet. To run a program you need one of these boards and a USB cable that carries data. The lessons, Lia and the simulator need no board. Not for Windows in S mode, which does not run the compilers that Liyab downloads.

Liyab IDE: Embedded Rust, made simple. Write a sketch, press Verify to build it, press Upload to put it on the board. It works the way the Arduino IDE does, and the language is Rust. It is made for students who begin at zero, and for those who want to go all the way down to the registers.

- 408 lessons, from the first blinking light to sensors, displays, Wi-Fi, web servers, WebSockets, ESP-NOW and the bare chip. Lia, a pixel-art teacher, reads every step aloud while the line it is about lights up in the program.
- The Liyab libraries: short words for lights, buttons, servos, motors, displays and sensors. One line at the top of a sketch brings all of them in.
- Ask Lia for a program in your own words: "turn on a fan when it is above 30 degrees and show the temperature on the OLED". She shows the lines, the wires and the pins of your board, and one button makes a sketch of it. She can do that for many small projects, and not for every one.
- Your questions and her answers are kept on your own computer, so that you find them again. You can delete them at any time.
- Errors of the compiler in plain words, on the line where it went wrong.
- Debug mode steps through your sketch in a simulator and shows what every name holds.
- A serial monitor for what the board says, which draws numbers as a plot.
- 148 examples, ready to build.

What Lia is: she answers on your own computer, without an account and without the internet. While you use Liyab, no generative AI writes anything. Her notes, her short answers and the parts of her programs were written beforehand, much of them with the help of AI tools, and small networks inside Liyab choose among them. She says so when she has no note, and she calls a guess a guess. She can still be wrong, or answer another question than the one you meant: check what she says, and press Report under an answer to tell us. Her voice is a computer voice that was recorded beforehand.

Boards that build: ESP32 DevKit, ESP32-S2 Mini, ESP32-S3 DevKitC, ESP32-C3 DevKitM and Super Mini, ESP32-C6 DevKitC, Raspberry Pi Pico, Waveshare RP2040-Zero, STM32 Blue Pill and Black Pill. Upload works for the ESP32 boards over USB and for the RP2040 boards as a drive. STM32 boards build, and putting the program on them needs an ST-Link and STM32CubeProgrammer. The ESP32, ESP32-S2 and ESP32-S3 do not build when the name of your Windows user folder has a letter beyond A to Z in it, such as ñ: Liyab says so, and how to give it another folder.

Liyab is free, for learning and for everything else that is not commercial (PolyForm Noncommercial 1.0.0). What you build with it is yours. It does not work with a screen reader yet. Liyab is an independent project by Jan Clyde T. Talosig. It is not affiliated with Arduino, Espressif, Raspberry Pi or STMicroelectronics.
```

## Short description

At most 270 letters, so that no place of the Store cuts it.

```text
Learn and write Rust for microcontrollers. Write a sketch, press Verify, press Upload to an ESP32 or a Raspberry Pi Pico. Lia, the teacher beside the editor, reads 408 lessons aloud, explains errors in plain words and shows programs for your parts, all offline.
```

## Product features

At most 20, of 200 letters each. One a line:

```text
Write a sketch, press Verify, press Upload: a simple way of working for a real language.
408 lessons, every step in Lia's voice, from a first blink to Wi-Fi, web servers and ESP-NOW.
Ask Lia for a program in your own words, and get its lines, its wires and the pins of your board.
Your chats with Lia are kept on your own computer. Find them again, or delete them.
The Liyab libraries: short words for lights, buttons, servos, motors, displays and sensors.
Errors of the compiler explained in plain words, on the line where it went wrong.
Get ready installs Rust and the tools of your board with one button, in Liyab's own folder.
Upload to ESP32 boards over USB and to RP2040 boards as a drive.
Debug mode steps through a sketch in a simulator, with no board.
A serial monitor that draws numbers as a plot.
148 examples for boards, sensors, displays and motors.
No account, no ads, and nothing you write leaves your computer.
```

## Search terms

At most seven, of 40 letters each and 21 words in all. "Rust" is the language. It is also the first word of a
game in the Store, "Rust Console Edition": if certification objects to it, write "Rust programming" in its place.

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
© 2026-2027 Jan Clyde T. Talosig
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

## Privacy policy, website and support

On the page Properties. The policy has its address once `docs/PRIVACY.md` is on GitHub in the branch `main`.

```text
Privacy policy URL: https://github.com/JanClyde05/Liyab/blob/main/docs/PRIVACY.md
Website: https://github.com/JanClyde05/Liyab
Support contact info: https://github.com/JanClyde05/Liyab/issues
```

## Additional system requirements

Under the supplemental fields of the listing, up to 11 of each kind, of 200 letters each:

```text
Minimum: A microcontroller board to run programs on: an ESP32 (also S2, S3, C3 or C6) or one with the RP2040, such as the Raspberry Pi Pico
Minimum: A USB cable that carries data, and a free USB port
Minimum: 3 GB of free disk space for the RP2040, ESP32-C3, ESP32-C6 and STM32 boards
Minimum: An internet connection when the tools of a board are fetched for the first time
Recommended: 10 GB of free disk space for the ESP32, ESP32-S2 and ESP32-S3, whose tools are larger
Recommended: Speakers or headphones, to hear Lia read the lessons
```

On the page Properties: a keyboard and a mouse for both columns, and 4 GB of memory at least, 8 GB recommended. The rest stays
unset. What the Store says of Windows comes from the package: Windows 10 version 1809 or later, 64-bit.

## Product declarations

On the page Properties. "Alternate drives" stays ticked. "Backups to OneDrive" is unticked, for the tools Get ready installs are some
gigabytes. Not ticked: accessibility, for Liyab has not been tested with a screen reader, and generative AI.

## Age rating

The kind of product for tools and learning, not a game and nothing social. Every answer is no: no violence, no fear, no sexual content,
no bad language, no drugs, no gambling, no purchases, no exchange with other people, no sharing of where somebody is, and no browser.
Liyab downloads tools from fixed addresses when asked, and opens links in the person's own browser.

## Pictures

Ten screenshots of 1366 x 768, the smallest size the Store takes (PNG, at most ten, a caption of at most 200 letters). They are the
program's own pictures: a script works the window and the program writes what it drew (`packaging/store-pictures.ps1`, with the scenes in
`packaging/store-scenes`). Nothing in them was drawn or changed afterwards. In this order:

**1. `1-start.png`**

![The window as it opens](pictures/store/1-start.png)

```text
The window as it opens: your sketch in the middle, Verify and Upload at the top, the lessons at the left, and Lia, your teacher, at the right.
```

**2. `2-lesson.png`**

![A lesson with the line it is about lit](pictures/store/2-lesson.png)

```text
A lesson lights the very line it is about, and Lia reads each step aloud. 408 lessons go from a first blink to Wi-Fi and web servers.
```

**3. `5-ask.png`**

![Lia shows the program that was asked for](pictures/store/5-ask.png)

```text
Ask Lia in your own words. She shows the program for your parts, with the pins of your board, and one button makes a sketch of it.
```

**4. `4-library.png`**

![A servo from the Liyab libraries, built](pictures/store/4-library.png)

```text
The Liyab libraries give parts short names, such as Servo::new and turn_to. Every word is explained beside the sketch, and Verify says how much of the chip's flash the program takes.
```

**5. `3-error.png`**

![A compiler error, explained by Lia](pictures/store/3-error.png)

```text
When the compiler says no, Lia says what it means in plain words, on the line where it went wrong.
```

**6. `6-debug.png`**

![Debug mode, stopped at a marked line](pictures/store/6-debug.png)

```text
Debug mode steps through your sketch in a simulator: mark a line to stop at, press Play, and see what a name holds. No board is needed.
```

**7. `10-chats.png`**

![The page of the chats with Lia](pictures/store/10-chats.png)

```text
Your questions and Lia's answers are kept on your own computer. Find one again, or delete them.
```

**8. `7-serial.png`**

![The serial monitor and its plot](pictures/store/7-serial.png)

```text
The serial monitor shows what the board says, and draws the numbers it sends as a plot.
```

The lines in the monitor were given to it by the script. No board was read for this picture.

**9. `8-boards.png`**

![The boards, and a pin map](pictures/store/8-boards.png)

```text
Ten boards build today: six of the ESP32 family, two with the RP2040 and two STM32. Each card says what to know before you wire the board, with a pin map where one is drawn.
```

**10. `9-ready.png`**

![Get ready, on a computer with no Rust](pictures/store/9-ready.png)

```text
Get ready installs Rust and what your board needs with one button, into Liyab's own folder. It says first how much it will fetch and how long it takes.
```

Taken with an empty Liyab home and the developer's own Rust hidden. Nothing was pressed.

The logos and the large picture at the top of the page are made by `tools/store_art.py` from Liyab's own pixels: `tile-300.png` (1:1, the
logo of the package), `poster-1440x2160.png` (2:3), `box-2160.png` (1:1) and `hero-1920x1080.png` (16:9, without words, windows or devices, as Microsoft asks).

## Notes for certification

On the page Submission options. At most 2,000 letters.

```text
Thank you for testing Liyab IDE. It needs no account and no sign-in.

Liyab is an IDE for learning and writing Rust for microcontroller boards. Most of it can be tested with no board:

1. Start. A short intro plays; a click, Space or Esc skips it. The window opens with a starter sketch, and Lia, the teacher, at the right.
2. Lessons (list at the left): open a lesson and press Next. Each step is read aloud from a recording.
3. Ask (tab beside Lia): type "show hello on the oled" and press Enter. She shows a program with its wires. History lists what was asked, and deletes it.
4. Debug (button at the top) steps through the open sketch in a simulator. No board is used.
5. Building: choose "Raspberry Pi Pico" in the board list at the top. Tools (list at the left) then shows "Get this computer ready". Press Get ready: Liyab downloads Rust and its libraries from their makers into its own folder (about 180 MB, about 8 minutes). Then press Verify (Ctrl+R): the Output says "It builds".
6. Upload (Ctrl+U) needs a real board on USB. With none it says "Nothing is plugged in that a program could be sent to".

The internet is needed only for step 5. For the ESP32, ESP32-S2 and ESP32-S3 boards, Get ready also offers Microsoft's C++ Build Tools through Microsoft's own installer. The other boards need no administrator. Liyab installs no driver and no service: a board with a USB-to-serial chip uses the driver Windows has for it.

Lia generates nothing while the app runs: her answers are notes and programs written beforehand, and her voice is a set of recordings. Nothing typed leaves the computer. "Report" under an answer opens the browser on a GitHub issue form; the app itself sends nothing.

Uninstalling removes everything Liyab put into its package folder, with the tools Get ready installed and the chats. Sketches in Documents\Liyab stay.
```

## Restricted capabilities: runFullTrust

On the page Submission options, where the package has been uploaded.

```text
Liyab IDE is a desktop development tool, a packaged Win32 program written in Rust. It needs runFullTrust because its main functions cannot run in an app container:

1. It starts compilers as child processes. cargo and rustc, which Liyab installs into its own package folder when the user presses Get ready, build the user's program for a microcontroller.
2. It opens serial (COM) ports, to send the built program to an ESP32 board with the bundled espflash.exe and to show what the board prints in the serial monitor.
3. It copies the built program onto a Raspberry Pi Pico, which appears as a USB drive.
4. It opens and saves the user's sketches as ordinary files, in Documents\Liyab or where the user chooses.

It installs no driver and no service, changes no Windows setting, and writes only inside its package folder and where the user saves sketches. Testers can see it with the steps in Notes for certification: Verify uses 1, and Upload and the serial monitor use 2 and 3 and need a board.
```
