# The Microsoft Store listing of Liyab IDE 0.1.0

Draft, 19 December 2026 (what Lia is: 20 December, after Round 16), for the owner to paste into
Partner Center. Every number here comes from the code or from a run recorded in `docs/TESTS.md`;
change one only with what it was measured by. The rules it follows: Microsoft Store Policies
10.1.1 (an accurate description, with its limits), 10.2.4 (dependencies stated first) and 11.16
(what an assistant is).

## Product name

Liyab IDE

## Category

Developer tools (Education also fits).

## Description

> Needs an internet connection the first time you use a board, to download free tools: Rust from
> rust-lang.org and the board's crates from crates.io. That is about 180 MB, using about 2 GB of
> disk, for the Raspberry Pi Pico, RP2040-Zero, ESP32-C3, ESP32-C6 and STM32 boards. The ESP32,
> ESP32-S2 and ESP32-S3 also need Espressif's Rust (about 490 MB more, 1.7 GB on disk) and, when they
> are not installed, Microsoft's free C++ Build Tools (about 2 GB, 6 GB on disk), which Liyab
> installs through Microsoft's own installer. After that, sketches build without the internet,
> except the first time one names a crate that is not on the computer yet.
>
> Liyab IDE: Embedded Rust, made simple. Liyab is a place to learn and write Rust for
> microcontrollers, made for students. It has the layout of the Arduino IDE: write a sketch,
> press Verify to build it, press Upload to put it on the board. Lia, a pixel-art teacher beside the
> editor, walks you through the lessons, says what the compiler means in plain words, and answers
> questions about Rust and your board.
>
> What Lia is: Lia does not use a generative AI model, and nothing you ask her leaves your
> computer. Her answers come from notes written for Liyab and from the source of its libraries.
> When she has no note that fits your question she says so, and offers the nearest notes to
> choose from. She can still be wrong, or answer another question than the one you meant. Check
> what she says against the lessons, and press Report under an answer to tell us.
>
> Boards that build: ESP32 DevKit, ESP32-S2 Mini, ESP32-S3 DevKitC, ESP32-C3 DevKitM and SuperMini,
> ESP32-C6 DevKitC, Raspberry Pi Pico, Waveshare RP2040-Zero, STM32 Blue Pill and Black Pill.
> Upload: ESP32 boards over USB, RP2040 boards as a drive. STM32 boards build; putting the program
> on them needs an ST-Link and STM32CubeProgrammer.
>
> Liyab is free and noncommercial (PolyForm Noncommercial 1.0.0). What you build with it is yours.

## Product features

1. The Arduino IDE's layout: write a sketch, Verify, Upload.
2. Get ready installs Rust and each board's tools with one button, in Liyab's own folder.
3. 401 lessons, every step in Lia's voice, from a first blink to Wi-Fi, web servers and ESP-NOW.
4. The Liyab libraries: short words for lights, buttons, sensors and displays.
5. Compiler errors explained in plain words.
6. Upload to ESP32 boards over USB and to RP2040 boards as a drive.
7. Step through a program in a simulator and watch what it does.
8. A serial monitor for what the board says.
9. Examples for 53 kinds of sensors and parts.
10. Lia answers questions on your computer, without the internet.

## What's new in this version

The first release.

## System requirements

- Windows 10 version 1809 or later, 64-bit.
- About 2 GB of free disk for each family of boards; up to 10 GB with the ESP32, S2 or S3 and
  Microsoft's C++ Build Tools.
- An internet connection the first time each board is set up.
- A USB port and the board's USB cable to upload.

## Search terms

Rust, embedded, ESP32, Raspberry Pi Pico, microcontroller, Arduino, IoT

## Copyright

© 2026 Jan Clyde T. Talosig

## Additional licence terms

https://github.com/JanClyde05/Liyab/blob/main/LICENSE (PolyForm Noncommercial 1.0.0). The Liyab
libraries that go into a sketch are MIT.

## Privacy policy

`docs/PRIVACY.md`, once it is on GitHub: https://github.com/JanClyde05/Liyab/blob/main/docs/PRIVACY.md

## Support

https://github.com/JanClyde05/Liyab/issues

## Pictures

1366 x 768 pictures of the window, from `docs/pictures` and the Get ready runs: the editor with
Lia, a lesson with its marked words, an explained error, Get ready offering what a board needs,
Get ready done, Verify done. Only pictures of the version that is submitted.

## Age rating (the IARC questionnaire in Partner Center)

No violence, no fear, no sexual content, no gambling, no purchases, no chat with other people,
no sharing of the person's information, no location. Lia's answers are fixed notes written for
Liyab. Expected rating: suitable for everyone.

## Before submitting

- The package from `packaging\make-msix.ps1` with the identity and publisher Partner Center gives
  for the reserved name (not the test identity), unsigned: the Store signs it.
- The App Certification Kit run on that package (see `docs/RELEASE-0.1.0.md`, Gate 2).
- The privacy policy online at the address above.
