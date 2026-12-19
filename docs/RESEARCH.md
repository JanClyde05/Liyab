# What was looked up, and what follows from it

Looked up on 12 December 2026 for the first pass of Liyab. The owner asked for "a deep research
into this, so we can not miss any information to teach", and to "log all of them". This file is
that log, in the order the questions came up. `docs/CURRICULUM.md` has what it means for the
lessons, `docs/PLAN.md` what it means for the work, `docs/DESIGN.md` what it means for the screen.

**AI research, updated 17 December 2026.** The [portable training handbook](research/README.md)
indexes Lia's distillation and verification experiments, including negative results,
source references, a protocol for other assistants and a separate vehicle counting
proposal. [Round 8](research/18-lia-numeric-reliability.md) records controlled
knowledge distillation trials, paired errors, numerical oracles and a separate
wording test. It builds on [round 7](research/16-lia-training-and-transfer.md).
The [63-source bibliography](research/ai-references.bib) separates reading from
project measurements. The [VIBE counter design](research/17-camera-counting.md) has only
synthetic scoring tests, not camera results.

## 0. How this was checked

Two kinds of source were used, and they are not worth the same.

- **First hand.** The file itself, fetched that day: the crates.io record of a crate, a file of a
  repository at a named tag, the table of contents of a book as its repository has it. Everything
  in sections 1 to 6 and 10 that names a version, a file or a chapter is of this kind unless it
  says otherwise. The copies are in `docs/research/raw/sources/`, each with its address in its
  first line; `docs/research/raw/crates-io-2026-12-12.json` is the record of 244 crates.
- **A search that answers in a paragraph.** Thirty-two questions were put to a web search that
  writes a short answer with its sources (`docs/research/raw/01-...md` to `29-...md`, and
  `40-...md` to `43-...md` for four pin maps; question and answer).
  These were used to find sources, and for what is not a version or a file: research on teaching,
  on error messages, on mascots. **Twice the paragraph was wrong where the source was right**
  (section 13), so nothing that the application depends on was taken from a paragraph alone.

What nobody checked: no board was programmed (section 6). Nothing here was measured on hardware.

## 1. What Rust can program, and what it cannot

"This should support all kinds of microcontroller. Even ATtiny85, or even PIC." Rust reaches a chip
only where its compiler has a back end for the processor inside. That decides everything below.

| Family | Processor | Rust target | Compiler needed | Main crates (12 Dec 2026) | How a program gets in | In Liyab now |
|---|---|---|---|---|---|---|
| ESP32-C2, C3 | RISC-V | `riscv32imc-unknown-none-elf` | stable Rust | `esp-hal` | `espflash` over USB serial | the C3 builds here, on two boards (`docs/TESTS.md`); no C2 board yet |
| ESP32-C5, C6, C61, H2 | RISC-V | `riscv32imac-unknown-none-elf` | stable Rust | `esp-hal` | `espflash`; `probe-rs` on the built-in USB-JTAG | the C6 builds here; no board of the others yet |
| ESP32-P4 | RISC-V | `riscv32imafc-unknown-none-elf` | stable Rust | `esp-hal` | `espflash` | not in the application yet |
| ESP32, ESP32-S2, ESP32-S3 | Xtensa | `xtensa-esp32-none-elf`, `...s2...`, `...s3...` | the `esp` toolchain that `espup` installs: Xtensa is still not in the Rust that rustup hands out | `esp-hal` | `espflash` | all three build here, after one fault was mended (`docs/TESTS.md`, section 4) |
| ESP8266 | Xtensa LX106 | none that is kept up | `esp8266-hal` is not developed any more and `espup` does not install for it (search, not checked further) | | | listed as "Rust cannot", with why |
| ATmega328P (Uno, Nano), ATmega2560, 32U4 | AVR | `avr-none` with `-C target-cpu=atmega328p` | nightly Rust (the template pins `nightly-2026-10-31`), `-Z build-std=core`, and `avr-gcc` to link | `arduino-hal` from the `avr-hal` repository (not on crates.io: taken by git revision), `avr-device` 0.9.0 | `ravedude` 0.3.0, which drives `avrdude` | listed (Uno, Nano, Mega); nothing built |
| ATtiny85, ATtiny84, ATtiny13 | AVR | `avr-none` with `-C target-cpu=attiny85` | as above | `attiny-hal` (same repository) | USBasp, an Arduino as ISP, or the micronucleus bootloader of a Digispark | listed (ATtiny85, Digispark); nothing built |
| Raspberry Pi Pico (RP2040) | Cortex-M0+ | `thumbv6m-none-eabi` | stable Rust | `rp2040-hal` 0.12.0, `embassy-rp` 0.10.0 | hold BOOTSEL, copy a UF2 file (`elf2uf2-rs` 2.2.0, `picotool`); or a debug probe with `probe-rs` | the Pico and the RP2040-Zero build here since 13 December, with `embassy-rp` and the Liyab kit, and are uploaded as a UF2 file that Liyab makes itself (`docs/CHIPS.md`); the Pico W is listed |
| Pico 2 (RP2350) | Cortex-M33, or its RISC-V cores | `thumbv8m.main-none-eabihf`, `riscv32imac-unknown-none-elf` | stable Rust | `rp235x-hal` 0.4.0, `embassy-rp` | as the Pico | listed; nothing built |
| STM32 (Blue Pill F103, Black Pill F411, Nucleo) | Cortex-M3, M4F | `thumbv7m-none-eabi`, `thumbv7em-none-eabihf` | stable Rust | `stm32f1xx-hal` 0.11.0, `stm32f4xx-hal` 0.23.0, `embassy-stm32` 0.6.0 | ST-Link with `probe-rs` 0.32.0; the USB DFU bootloader with `dfu-util`; the serial bootloader | the Blue Pill and the Black Pill build here since 13 December, with `embassy-stm32` and the Liyab kit; Liyab cannot upload to them yet (`docs/CHIPS.md`) |
| nRF52840 DK, micro:bit v2 (nRF52833) | Cortex-M4F | `thumbv7em-none-eabihf` | stable Rust | `nrf52840-hal` 0.19.0, `microbit-v2` 0.16.0, `embassy-nrf` 0.11.0, `trouble-host` 0.8.0 for Bluetooth | the probe on the board, with `probe-rs` | listed; nothing built |
| SAM D21 (Arduino Zero, Feather M0) | Cortex-M0+ | `thumbv6m-none-eabi` | stable Rust | `atsamd-hal` 0.23.4 | UF2, `bossac`, or a probe | not in the application yet |
| Arduino Uno R4 (Renesas RA4M1) | Cortex-M4 | `thumbv7em-none-eabihf` | stable Rust | `ra4m1` 0.2.0, of 2022: there is no kept-up HAL | DFU | not in the application yet |
| Teensy 4 (i.MX RT) | Cortex-M7 | `thumbv7em-none-eabihf` | stable Rust | `teensy4-bsp` 0.6.0, `imxrt-hal` 0.6.1 | `teensy_loader_cli` | not in the application yet |
| **PIC32MX** (MIPS) | MIPS32r2 | `mipsel-unknown-none` | nightly Rust, `-Z build-std` | `pic32-hal` 0.13.0 (December 2024), `mips-rt` 0.3.8 (October 2026), `pic32mx2xx` 0.7.0 | a HEX file made with `cargo objcopy`, then `pic32prog`, a PICkit or MPLAB IPE | listed; nothing built |
| PIC32C, PIC32CM, PIC32CK, SAM | Cortex-M | the thumb targets | stable Rust | `atsamd-hal` for the SAM parts it covers | a probe | not in the application yet |
| **PIC10, PIC12, PIC16, PIC18** | 8-bit PIC | **none** | **nothing compiles Rust for them** (section 4) | | | listed as "Rust cannot" (PIC16F877A, PIC16F84A, PIC18F4550), with why |
| PIC24, dsPIC | 16-bit PIC | none | nothing | | | not in the application yet |
| CH32V003, V203, V307 (WCH) | RISC-V | `riscv32ec-unknown-none-elf` and others | nightly for the smallest | `ch32-hal` (by git: the crates.io entry is an empty place holder), `qingke` 0.8.4 | `wlink` 0.1.3 with a WCH-Link, `wchisp` 0.3.0 over USB | not in the application yet |
| MSP430 | MSP430 | `msp430-none-elf` | nightly | `msp430-rt` 0.4.1, `msp430fr2x5x-hal` 0.8.0 | `mspdebug` | not in the application yet |
| Puya PY32 | Cortex-M0+ | `thumbv6m-none-eabi` | stable | `py32-hal` 0.5.0 | a probe | not in the application yet |
| STM8, 8051, Holtek and the like | 8-bit | none | no back end | | | not in the application yet |

Three lines of this table are the answer to "all kinds":

1. **Every 32-bit chip a student is likely to hold can be programmed in Rust today**, most with the
   Rust that rustup installs and nothing else.
2. **AVR works but asks for more**: a nightly compiler of a known date and the C linker for AVR.
   This PC already has that linker and `avrdude`, because the Arduino IDE keeps them in
   `%LOCALAPPDATA%\Arduino15\packages\arduino\tools\` (avr-gcc 7.3.0, avrdude 8.0.0, dfu-util 0.11).
   Liyab looks there before it asks anyone to install anything.
3. **The 8-bit PICs cannot be done by anybody.** That is not a gap in Liyab. Section 4.

The last column uses three words. **Builds here** means every example and every program of
every lesson was built for that board on this PC, and `docs/TESTS.md` has the run. **Listed**
means the board is in the application's list with what it needs or why Rust cannot program it,
and nothing was built for it: the screen calls these "Planned" and "Rust cannot". **Not in the
application yet** means it is in this table and nowhere else.

## 2. The ESP32 family, which gets the most lessons

Read from the repository of `esp-hal` at the tag `esp-hal-v1.2.3` and from `esp-generate` at
`v2.0.0`, the tool Espressif gives out to make a new project.

**The versions move fast, and the newest does not build on this PC.** `esp-hal` 1.3.0 came out on
8 December 2026 and asks for Rust 1.100. This PC has Rust 1.95.0 (April 2026) and the `esp`
toolchain 1.95.0.0. So Liyab pins the set before it, which asks for 1.95 and which `esp-generate`
2.0.0 was written for:

| Crate | Pinned | What it is |
|---|---|---|
| `esp-hal` | 1.2.3 (26 November 2026) | the chip's peripherals. Its 1.x part is stable; the rest is behind the feature `unstable` |
| `esp-rtos` | 0.4.0 | the scheduler, and the bridge to Embassy (`esp-hal-embassy` was folded into it) |
| `esp-radio` | 1.0.0-beta.1 | Wi-Fi, Bluetooth LE, ESP-NOW, 802.15.4 (it was `esp-wifi` until October 2025) |
| `esp-bootloader-esp-idf` | 0.6.0 | the description of the program that the bootloader wants: `esp_app_desc!()` |
| `esp-println` 0.18.0, `esp-backtrace` 0.20.0, `esp-alloc` 0.11.0 | | printing, what is shown on a panic, a heap |
| `embassy-executor` 0.10.0, `embassy-time` 0.5, `embassy-net` 0.9.1, `smoltcp` 0.14.0 | | async tasks, time, the network |
| `trouble-host` 0.7.0, `bt-hci` 0.9.0 | | the Bluetooth LE host |

Tools: `espflash` 4.7.0 is the newest, 4.4.0 is installed here; `espup` 0.19.0, 0.17.1 here.

**What a project for these chips consists of**, which is what Liyab writes so that a student does
not have to: `Cargo.toml` with the chip as a feature of five crates; `.cargo/config.toml` with the
target and one flag (`force-frame-pointers` on RISC-V, `link-arg=-nostartfiles` on Xtensa);
`build.rs` that adds the linker script `linkall.x`; `rust-toolchain.toml`; and for Xtensa
`build-std = ["core"]` and the Xtensa C compiler on the path. A program begins with
`#![no_std]`, `#![no_main]`, a panic handler, `esp_bootloader_esp_idf::esp_app_desc!();`,
`#[main] fn main() -> !` and `esp_hal::init(esp_hal::Config::default())`. The async kind begins
with `#[esp_rtos::main] async fn main(spawner: Spawner)` and starts the scheduler with a timer.

**The examples that ship with 1.2.3**, each a seed for a lesson (52 of them):
async: hello, multicore, multiprio, RMT in and out, serial, SPI, TWAI, USB serial, USB HID host,
Ethernet, automatic light sleep. Bluetooth LE: a battery service, a scanner. ESP-NOW: send and
receive, two ways. Wi-Fi: DHCP with a TCP client, access point, access point with station, Wi-Fi
with Bluetooth, SNTP, sniffer, raw 802.11. 802.15.4: five. Interrupts on a pin and on the UART.
OTA update. Peripherals: DMA, I2C, SPI three ways, touch, TWAI, flash, the low-power core, HMAC.
And 47 more in `qa-test`: ADC, I2S four ways, MCPWM, the camera, LCD, PSRAM, SD card, sleep with a
timer, a pin and Wi-Fi, the temperature sensor.

**The std way.** `esp-idf-svc` 0.54.2, `esp-idf-hal` 0.48.0 and `esp-idf-sys` 0.39.0 put Rust on
top of Espressif's C framework, with its HTTP server, WebSocket, MQTT, OTA and the rest ready
made. They are kept up by the community; Espressif's own people work on `esp-hal` and recommend it
for new projects (search, with the book's FAQ as its source). A first build downloads and compiles
ESP-IDF and wants Python and git. Liyab teaches the `no_std` way first and has the std way as a
later shelf.

## 3. AVR: the Uno, the Nano and the ATtiny85

Read from `Rahix/avr-hal-template` as it stood on 12 December 2026.

- The target is `avr-none`, the chip is named by `-C target-cpu=...`, and `core` is built from
  source (`[unstable] build-std = ["core"]`). So it is nightly Rust, and the template pins
  `nightly-2026-10-31` with `rust-src`.
- `arduino-hal` is taken from the repository by revision
  (`0bbec46f7cfee8542f89f0257619d76cddbf835b`), with the board as a feature: `arduino-uno`,
  `arduino-nano`, `arduino-mega2560`, `arduino-leonardo`, `trinket` (an ATtiny85) and eight more.
- Small memory decides the profile: `panic = "abort"`, `lto = true`, `opt-level = "s"`.
- `ravedude` knows the boards by name and opens the serial console at 57600 baud after an upload.
- The repository has 21 examples for the Uno: ADC, blink, EEPROM, external and pin-change
  interrupts, HC-SR04, I2C scan, infrared, a servo by hand and by a 16-channel driver, `millis`,
  panic, println, PWM, SPI, a timer, USART, the watchdog, a 74HC595.

Not done here: the nightly of that date is not installed, so no AVR program was built. Kislap has
an ATmega328P and an ATtiny85 in software that run real machine code; a Rust program for them
would run there with no board at all (`docs/PLAN.md`, phase 6).

## 4. PIC: what is true

- **PIC32MX works.** `kiffie/pic32-rs` has a runtime, a HAL (core timer, GPIO, interrupts, SPI,
  UART, I2C, USB) and three examples (blinky, an OLED on I2C, USB serial). It needs nightly Rust,
  `build-std`, a linker script for the exact part and a HEX file with physical addresses.
- **PIC32C, PIC32CM, PIC32CK** are ARM Cortex-M chips with the PIC name, and are programmed as
  any Cortex-M is. Embassy has a folder of examples named `microchip`.
- **PIC16F877A, PIC16F84A, PIC18F4550 and all 8-bit PICs: no.** LLVM, which Rust compiles
  through, has no back end for them, and neither has GCC. `rust-lang/rustc_codegen_c`, which turns
  Rust into C so that any C compiler could finish the job, says of itself that it is "highly
  experimental and not ready for production use" and runs on Linux only. `llvm-pic` and `MPRS8`
  are old and still. Nobody has shown a PIC16 blinking from Rust.
- A search answered that a project named `pic16cc` is "a native Rust compiler for PIC16". Its own
  README says: "An experimental C compiler written in Rust for classic mid-range PIC16
  microcontrollers." It compiles C. It is under GPL 3.

So Liyab shows the 8-bit PICs in its list of boards, says in one sentence why Rust cannot reach
them, and points to what does: Kislap, which runs the PIC16F877A and PIC16F84A with programs in C,
and the PIC32. Whether Liyab should also compile C for those PICs, so that the class has one
window for every chip, is a question for the owner (`CONTEXT.md`).

## 5. The other 32-bit boards

- **Embassy** is where most of the work is. Its repository has examples for 90 kinds of board:
  89 for the RP2040 (ADC, PIO for WS2812, HD44780, I2S, 1-Wire, rotary encoders and steppers,
  USB as keyboard, mouse, MIDI, serial and Ethernet, Wi-Fi on the Pico W), 72 for the RP2350,
  48 for the STM32F4, 15 for the F1, 61 for the nRF52840.
- **probe-rs 0.32.0** programs and debugs ARM, RISC-V and Xtensa through ST-Link, J-Link,
  CMSIS-DAP, WCH-Link and the USB-JTAG inside the newer ESP32 chips, and prints what the chip logs
  (RTT, defmt). It does not do AVR. It installs on Windows without compiling
  (`irm .../probe-rs-tools-installer.ps1 | iex`). ST-Link and J-Link want the WinUSB driver.
- **The foundations are settled**: `embedded-hal` 1.0.0 since January 2024, `cortex-m` 0.7.10,
  `cortex-m-rt` 0.7.7, `defmt` 1.2.0, `heapless` 0.9.4, `critical-section` 1.2.0.

## 6. What is on this PC, and what was run

| | |
|---|---|
| Rust | stable 1.95.0 with the three bare RISC-V targets and `rust-src`; 1.84.0 (the default); 1.76.0; the `esp` toolchain 1.95.0.0 with the Xtensa C compiler 15.2.0 |
| Tools of Rust | `espflash` 4.4.0, `espup` 0.17.1, `cargo-generate`. No `probe-rs`, no `ravedude`, no nightly |
| From the Arduino IDE | avr-gcc 7.3.0, avrdude 8.0.0, dfu-util 0.11.0, esptool, OpenOCD for ESP32 |
| A board | one is plugged in: USB ID `303A:1001`, the USB-JTAG and serial of an ESP32-C3, C6, H2 or S3, on COM6 |

**The board was not touched.** Asking it what it is restarts it, and an upload replaces what is on
it. It is the owner's, so both wait for his word.

What was built on this PC, and how long it took, is in `docs/TESTS.md`.

## 7. How the Arduino IDE makes it easy, and where beginners still fall

"Lets develop a way similar or better than Arduino IDE made it. With the same layout, but better
UI."

**What it does** (arduino-cli 1.6.0 behind the IDE 2; search, with Arduino's documents as source):

- A sketch is a folder with one file. The project around it is invisible: the IDE adds the
  include, writes the function prototypes, and builds in a hidden folder.
- A board is picked from a list. An index file names, for every board package, the compiler and
  the upload tool to download, with checksums. `boards.txt` and `platform.txt` hold the recipes.
- The core of a board is compiled once and kept, so the second build is quick.
- Ports are found by the USB vendor and product numbers of the device.
- Two buttons: Verify and Upload. The window: a toolbar (Verify, Upload, Debug, the board and
  port box, serial plotter and monitor at the right), a strip at the left (sketchbook, boards
  manager, library manager, debug, search), the editor, the output at the bottom, a status line.

**Where it leaves a beginner alone** (search, with Arduino's support pages and Random Nerd
Tutorials as sources):

| What the beginner sees | What it is | What Liyab does about it |
|---|---|---|
| "exit status 1" and a wall of text | the first error is far above the last line | **done**: the first error is shown at its line, in a sentence, before anything else |
| "stk500_recv(): programmer is not responding" | wrong board, wrong port, a cable that only charges, the old Nano bootloader | **planned**, with AVR. For the ESP32's tool the same is written: what `espflash` says is known by its words and answered with what to try, in order. It was never seen to happen, because nothing was uploaded |
| "Failed to connect to ESP32: Timed out waiting for packet header" | the chip is not in download mode | **written, not run**: answered in words. A drawing of the BOOT button of that board is **planned** |
| "Access is denied", "port busy" | another program holds the port, often the serial monitor itself | **written, not run**: Liyab closes its own monitor for the upload. Opening it again afterwards, and naming the other program, are **planned** |
| The port is grey | no driver for the CH340 or CP210x, or a charge-only cable | **done**: the port list names what is on the port ("COM6: the USB of an ESP32 chip"). Saying that a device is seen by USB but has no port is **planned** |
| Which COM is my board? | nothing says | **done**: a port is named by its USB numbers, with the boards it may be under it, and the list is read again every two seconds so a board that is plugged in appears |
| No idea what a pin is | the pin map is a picture found on the web | **done for three boards**: drawn in the window, each pin coloured by what it is, with its note on hover. Lighting the pins a sketch uses is **planned** |
| Nothing teaches | tutorials are elsewhere | **done**: 13 lessons in the window that operate it. 324 more are planned |

## 8. Which interface library

"Research for the best UI that we can associate with Rust." Versions from crates.io on the day;
judgements from three surveys the search found (boringcactus 2025, two of 2026) and from what
Kislap already knows.

| Library | Version | For a code editor | Why not, or why |
|---|---|---|---|
| **egui / eframe** | 0.38.0 (1 December 2026) | no editor widget of its own; `TextEdit` with a layouter colours code but lays the whole text out, so it slows on files of thousands of lines; `egui_code_editor` 0.5.1 wraps that | **chosen**: see below |
| iced | 0.14.0 | has a `text_editor` on cosmic-text, a real one | a second design system to build beside Kislap's; weaker IME and accessibility (survey) |
| Slint | 1.19.1 | strong text input and accessibility | its own language for the interface; licence terms to read for an application that is given away |
| GPUI | 0.3.0, on crates.io since 2026 | what Zed is built on, but the editor is Zed's, not a part to take | young outside Zed |
| Tauri 2 | 2.13.0 | the best text editing there is, because it is a browser | the interface would be web code, and the owner asked for Rust |
| Dioxus 0.7, Xilem 0.5, Makepad 1.0, Freya, Floem | | none has a finished code editor to take | Xilem asks for Rust 1.100; Floem has had no release since 2024 |

**egui, and the version Kislap uses (0.31.1), for this pass.** The reasons, in order of weight:

1. Kislap's whole look exists in it: the colours, the two typefaces and how they are corrected,
   icons drawn in code, Kisla in pixels, lessons that operate the application. The owner said of
   his applications that they are the model for the look. A second toolkit would mean building
   that again, differently.
2. It is known to hold 60 frames a second on this laptop's GeForce MX110 with Direct3D 12.
3. A sketch is a short file. The weakness of `TextEdit` is long files, and it was measured, not
   guessed: laying out the window takes 0.31 ms a frame with a program of 97 lines and 2.30 ms
   with one of 2,910 lines, of the 16.7 ms a frame has (`docs/TESTS.md`, section 6).
4. 0.31.1 and not 0.38: the newer ones renamed much (`App::update`, `SidePanel`, `Frame::none()`
   are gone since 0.36, by the README of the egui skills in section 12), and the crates of 0.31.1
   are already on this disk. Moving up is a job of its own, in `docs/PLAN.md`.

What would change the choice: lessons on long files, or right-to-left and Asian text input. Then
the editor becomes a widget of our own on a rope (`ropey`, `crop`) that draws only the lines in
view, as the Ferrite editor did when it left `TextEdit`. The rest of the application stays.

## 9. What makes it easy for somebody who has never done it

"We aim for all levels of programming capabilities here. From 0 to mastery." And: do not take
Thonny as the model. So: what the tools that were made for beginners say they learned, and what
research on teaching programming found. All from search paragraphs; the papers are named so that
they can be read.

**From editors made for beginners**

- *Mu* (Tollervey): "less is more", one obvious way to do a thing, buttons with words on them, and
  errors in plain language instead of "computer-ese". Teachers asked for one window, big obvious
  buttons, zoom, line numbers.
- *The micro:bit Python editor of 2022*: a reference panel beside the code with pieces to drag in,
  ideas to start from so that nobody faces an empty page, the structure of the code shown, errors
  explained where they are, a simulator.
- *MakeCode* (Ball and others, 2019): the simulator beside the code let groups get further; lessons
  inside the editor instead of in another tab; the step from "it compiled" to "it is on the
  board" was the hard one for beginners until it was one button.

**From research on error messages** (Becker and others 2019; Denny, Prather and Becker 2020, 2021)

Say it in a full sentence. No jargon. Simple words, also for those whose first language is not
English. As short as stays clear. Say what to do next. Rust's compiler is already better at this
than most; what a beginner still lacks is the vocabulary ("borrow", "moved", "trait bound").

**From research on teaching programming**

- *PRIMM* (Sentance): predict what a program does, run it, investigate, modify, make. Reading
  before writing.
- *Worked examples* (Sweller): for a beginner a solved example teaches more than a problem, and the
  help should be taken away step by step.
- *Subgoal labels* (Margulieux, Morrison): name what a group of lines is for ("set the pin up",
  "wait"); learners solve more and give up less.
- *Parsons problems* (Ericson): put given lines in order. The logic without the typing mistakes.
- Asking again later what was learned, with gaps between, keeps it.

**From research on learning with pictures and voices** (Mayer 2020; median effect sizes as the
search gave them): words with pictures rather than words alone (1.39); leave out what does not
belong (0.86); point at what is being talked about (0.70); words next to what they describe (0.82)
and at the same moment (1.31); in steps the learner paces (0.67); name the parts before the
lesson (0.78); spoken rather than written beside a moving picture (1.00); talk to the learner as
"you" (1.00); a human voice (0.74).

**From research on characters that teach** (Schroeder and others 2013; Castro-Alonso and others
2021; Davis 2018): a character helps a little on average (g about 0.2), more when it points and
gestures at the thing it speaks of (0.39 for carrying over to new problems). It does not help by
being there. It distracts when it is decoration.

What follows from all of this is in `docs/DESIGN.md` as rules, each with its source.

## 10. The books and courses, and what each gives the lessons

Tables of contents read from each book's repository on the day. Nothing is copied from them: they
give the order and say what must not be missing; the words, the drawings and the programs of
Liyab's lessons are written for Liyab and compiled before they are shown.

| Source | What it covers | Where it goes in the lessons |
|---|---|---|
| *The Rust Programming Language* | the language, 21 chapters | shelf 2, on a chip instead of on a PC |
| *Rust by Example*, *rustlings* | the language by small programs and by exercises that fail until fixed | the form of the practice steps |
| *The Embedded Rust Book* | `no_std`, memory-mapped registers, semihosting, panicking, exceptions, interrupts, peripherals and the borrow checker, singletons, typestate, zero-cost abstractions, portability, concurrency, collections, HAL design, Rust with C, size and speed | shelves 3 and 10 |
| *Discovery*, micro:bit v2 edition | LED roulette, polling inputs, registers, serial and UART, I2C with a compass, a "punch-o-meter", interrupts with debouncing, PWM, a snake game | the micro:bit shelf, and the order of shelf 4 |
| *The Embedonomicon* | the smallest `no_std` program, memory layout, a `main` interface, exceptions, assembly, logging with symbols, global singletons, DMA, a custom target | shelf 10 |
| *The Rust on ESP Book* | the hardware, the crates, toolchain and tools, start-up and the bootloader, configuration, logging, a heap, async, testing, OTA | shelf 5 |
| Espressif's std training (Ferrous Systems) | HTTP and HTTPS client, an HTTP server, MQTT both ways, low-level I/O, I2C and writing a driver twice, interrupts | shelf 5, the std part |
| *impl Rust for ESP32* | from std to `no_std`, PWM and LEDC and MCPWM, Embassy, buzzer and songs, ultrasonic, PIR, servo, ADC, LDR, **Wi-Fi: station, a web site, a web server, static IP, an LED from a page, an access point**, I2C, OLED, thermistor with its equations, SPI, SD card, RFID in depth, joystick, **Bluetooth LE with TrouBLE**, LCD with custom characters, e-paper with a weather station, TFT | shelves 4 and 5: the nearest thing there is to what the owner asked for |
| *impl Rust for Pico* (pico-pico) | the same parts on the Pico 2, with a debug probe, RTT, interrupts, USB serial, the MAX7219, GDB, the watchdog | the Pico shelf |
| *Rust Embedded Drivers* (RED book) | writing a driver from the datasheet: DHT22, MAX7219, a real-time clock HAL with DS1307 and DS3231 | shelf 9 |
| *The Embassy Book* | a basic application, layer by layer from registers to async, sharing peripherals, time keeping, the bootloader, best practices, a FAQ | shelf 6 |
| *RTIC by example* | the app, hardware and software tasks, resources, channels, monotonics | shelf 6, as the other way |
| *defmt* book | logging that costs almost nothing on the chip | shelf 8 |
| Ferrous Systems' exercises | an nRF52 radio exercise, a USB device built from its events, STM32 UART by interrupt, TrustZone | shelf 10 and the nRF shelf |
| Google's *Comprehensive Rust*, bare-metal day | `no_std`, microcontrollers, application processors | checked against shelf 3 |
| `awesome-embedded-rust` | the list of HALs, drivers and tools (154 kB) | the list of libraries |
| DigiKey's *Intro to Embedded Rust* (Shawn Hymel, 2025) | a video course; its repository is a Docker set-up with rustlings | named for those who want video; its episode list was not got |

Not found or not read: the AVR-Rust book's repository moved (the address tried gave 404);
`esp-rs/no_std-training` likewise; Omar Hiari's two *Simplified Embedded Rust* books are sold, not
open.

## 11. Running a program with no board

| | What it is | For Liyab |
|---|---|---|
| **Kislap's own chips** | `kislap-avr` (ATmega328P, ATtiny85), `kislap-pic`, `kislap-esp`: the owner's, in Rust, in the next folder | the first choice for AVR: same author, same language, runs real machine code. Phase 6 |
| **esp-emulator** (Espressif) | "Run ESP32 firmware on your computer or in a browser tab. No board needed." Boots the real ROM and bootloader, gives the program a console, Wi-Fi and Bluetooth; says firmware built with `esp-hal` runs unchanged where the peripherals are emulated. Apache 2.0 | the first choice for the ESP32 shelves. Its README gives an installer for Linux and macOS; Windows was not looked into |
| Wokwi | the engine is closed and runs in their cloud; the command-line tool needs a token | not for an application that must work in a classroom without a network |
| Renode | MIT, Windows, boards such as the nRF52840 and STM32F4 | later, for Cortex-M |
| `avr-tester`, `avr-simulator` 0.6.4 | AVR in tests, on simavr | for checking AVR lessons without a board |

## 12. Skills

"Search also for useful skills that you might need." `docs/SKILLS.md`.

## 13. Where a search paragraph was wrong, or could not be settled

Kept as a warning for whoever works on this next.

1. Asked for the blinky that `esp-generate` makes, the paragraph gave one with
   `use esp_hal::prelude::*`, `#[entry]` and `Peripherals::take()`. That is the API of 2024. The
   template at `v2.0.0` has `#[main]`, `esp_hal::init(config)` and `esp_app_desc!()`.
2. `pic16cc` was called a Rust compiler for PICs. It is a C compiler written in Rust (section 4).
3. The versions the same paragraph gave for `esp-hal` (1.3.0, Rust 1.100) were right. So a
   paragraph is right often enough to be believed and wrong often enough to matter: the rule is
   that a version, a file name or a line of code is taken from the source or not at all.
4. Asked to confirm the order of the pins of the 30-pin ESP32 DevKit V1, the paragraph gave an
   order that differs from the one asked about in two places near the USB end (GND and D13
   swapped on one side; D0 added and GND left out on the other). Which is right was not settled,
   so that board has no pin map in the application (`docs/research/raw/41-...md`).

## 14. What build 9 asked: lessons that point, the tool that teaches itself, a camera, and sound

Twelve questions were put to the search tool on 13 December 2026. Each answer, with its
sources, is kept as it came in `docs/research/01` to `12`. An answer of that kind is a pointer
to sources and not a source (section 0): where it gave a number about this hardware, the
hardware was asked, and twice the answer was wrong (section 13 and `docs/HARDWARE.md`).

### Marking what is spoken of (answer 03)

Mayer's work on learning from words and pictures names three things with measured effects:
signalling, which is marking what matters at the moment it is spoken of (an effect of about
0.46 of a standard deviation), segmenting, which is cutting a lesson into parts the learner
steps through at their own pace (about 0.70), and telling the names of things before the
lesson uses them (about 0.46). The study of stencil tutorials at Carnegie Mellon (Kelleher and
Pausch, 2005) found that a tutorial laid over the real interface, where the learner does the
thing, beats instructions beside it. The Nielsen Norman Group warns against tours that are
pushed at a user and against chains of tips, and asks that an overlay looks unlike the
interface under it.

What Liyab does with it:

- A step of a lesson lights the part it speaks of, steps the rest of the window back by a
  third, and sends a pointer there from Lia (`guide.rs`). That is signalling. Her own panel
  stays bright, so the words stay readable beside the thing.
- A lesson is steps of one sentence or two, and the student presses Next. That is segmenting.
- A lesson is opened by the student and can be left at any step. Nothing is pushed.
- The light is an ember box with two lights running round it, and a pointer made of squares:
  it looks like nothing else in the window.
- When a step opens a list or steps the simulator itself, the pointer goes to the control and
  presses it first, so nothing changes without the student seeing what was pressed.

What it does not do yet, and should: most steps of the lessons on the window show a thing and
do not ask the student to do it. The application can only see a build, an upload and a change
in the sketch. It cannot yet tick "you opened the list" or "you stepped three times". That is
the next thing for these lessons (`docs/PLAN.md`).

### Teaching the debugger (answer 04)

The courses that teach it (Dartmouth's ENGS 28, the Ferrous Systems workbook, the maker's
labs of NXP and TI) go in one order: stopping and stepping first, then looking at values, then
the registers of the chip, then logging. They teach finding a fault as a method and say that
needing it is no failure. Beginners trip on the difference between a line of source and an
instruction, and on believing the debugger shows the chip as it is this instant.

Liyab's two lessons follow that: "Step through" is stopping, stepping and reading values, on a
sketch whose one value changes. "Finding a mistake by stepping" gives a sketch that builds and
does the wrong thing, and the method: choose the value the fault depends on, say what it
should be, look. Both say plainly that this is a simulator of the sketch and not the chip.
Registers and logging from a real chip are not there: Liyab has no probe yet.

### What a tool teaches about itself (answer 09)

The Arduino IDE 2 has a tutorial for each of its parts: the sketchbook, the board manager, the
library manager, the serial monitor, the plotter, the debugger, autocomplete. The micro:bit
Python editor has a tour of its reference, its snippets, its error marks and its simulator.
Thonny explains its variables view and its simple debugger.

The shelf "The window, part by part" has a lesson for each part of Liyab in the same way, 13
of them: the bar at the top, the six lists, the editor, what a build says, the serial monitor
and its plot, stepping through, finding a mistake, Lia and Ask, the Board tab, the Libraries
list, sketches, tools and keys, and putting a program on a board.

### Where beginners fall (answer 05)

The reports agree on the walls: a cable that only charges, a missing driver for the CH340 or
the CP210x, the wrong board chosen, a chip that wants its BOOT button held, a serial monitor at
the wrong speed, 5 V on a pin that takes 3.3 V, and pins the chip needs for itself. The lesson
on putting a program on a board goes through the first five. The notes over the parts of the
kit say which part gives 5 V and what goes in between. The pins a chip needs for itself are
marked on the Board tab.

### Teaching a library (answer 11)

The libraries that beginners learn from (Arduino's reference, CircuitPython's guides,
MicroPython's quick reference, the micro:bit's pages) keep two things apart and give both: a
guide that goes step by step with a small program that runs as it stands, and a reference
that lists every function with what goes in and what it does, with the pins of each board.

Liyab has both now. The shelf "The Liyab libraries" is the guide, 13 lessons. The reference
is `docs/LIBRARIES.md`, written by a program from the sentences over the functions of the
libraries themselves, with a table of pins for every board, and the same words are on the card
of each library and in what Ask answers. What it lacks that the best of them have: a drawing
of the wiring for each part. The wiring is said in words.

### A camera for the opening (answers 06 and 08)

Motion design for a short ident: a slow push in, layers at different depths that move at 20
to 40 percent of the speed of the nearest, a jolt that dies away at an impact, moves that
set out and arrive gently, a hold at the end long enough to read, and sound that comes a
thirtieth to a fifteenth of a second after what it belongs to. For a picture made of squares:
scale by whole numbers, move by whole pixels, and let shaking be switched off.

What the opening does: a camera that begins close on Lia, draws back as the editor opens, goes
in on the code, draws back for the bolt, goes in on the mark as it comes whole, and draws back
to the name. The board of pads is a layer at 0.4 of the depth of the scene, a few sparks are
at 1.6. The bolt and the mark jolt it, and the jolt is gone in 0.4 s. Where the camera stays,
it is an eighth or a quarter closer, so in a window of 1280 by 720 a square of Lia is nine or
ten points and stays even (at another size of window the scene is scaled by a part of a
point before the camera looks at it, and her squares are only nearly even),
and layers move by whole pixels. With the setting that reduces motion the opening is not
played at all. What it does not do: there is no blur of depth and no darkening of the corners,
and while the camera moves between two stops her squares are, for those moments, not whole.

### Sound made by arithmetic (answer 07)

Recipes from Farnell's "Designing Sound" and from two programs that make interface sounds: a
key is a few thousandths of a second of noise with a short tone; air is noise through a filter
whose pitch moves; an impact is a low body near 80 Hz under a sharp edge; a bell has tones that
are no whole multiple of its note; a laptop gives little under 150 Hz, so what is low needs
its multiples; nothing should be louder than it needs to be.

`sound.rs` makes 18 sounds that way and no recording is used. The thud of the mark rests at
82 Hz with its double and triple. The notes of the name carry a tone at 2.76 times each note,
as a bell does. The whole opening has a mean level of about a twelfth of full scale. Nobody
who made them could hear them: `docs/TESTS.md` says what was checked instead.

### The other answers

- 01 and 02, the RP2040-Zero and the sign at 1200 baud: used to plan the run on the board, and
  wrong in two places, which the board corrected.
- 10, speech inside a program: three hours of speech at the rate used is about 90 MB, and a
  program of that size starts no slower than a small one with a file beside it. The voice stays
  inside the program.
- 12, the chapters of the free books on embedded Rust: held against `docs/CURRICULUM.md` to
  look for gaps. The gaps are the titles that page already lists as planned.


## 15. What build 10 asked: where the rows of switches for the pins are

The shelf "How a microcontroller works" has two lessons that reach a register by its address:
one reads the row that says what every pin is driven to, the other writes to the rows that
set and clear. A wrong address in such a lesson is worse than no lesson, so no address was
taken from memory or from a search.

**First hand: the crates that name the registers of each chip**, as cargo keeps their source
on this computer (`~/.cargo/registry/src/`). Each is written by a program from the
manufacturer's own description of the chip.

| Chip | Crate | The block | What the pins are driven to | A 1 drives a pin high | A 1 drives a pin low |
|---|---|---|---|---|---|
| ESP32-C3 | esp32c3 0.34.0 | GPIO, 0x6000_4000 | `out`, 0x6000_4004 | `out_w1ts`, 0x6000_4008 | `out_w1tc`, 0x6000_400C |
| ESP32-S3 | esp32s3 0.37.0 | GPIO, 0x6000_4000 | 0x6000_4004 | 0x6000_4008 | 0x6000_400C |
| ESP32-C6 | esp32c6 0.25.0 | GPIO, 0x6009_1000 | 0x6009_1004 | 0x6009_1008 | 0x6009_100C |
| ESP32 | esp32 0.42.0 | GPIO, 0x3FF4_4000 | 0x3FF4_4004 | 0x3FF4_4008 | 0x3FF4_400C |
| ESP32-S2 | esp32s2 0.33.0 | GPIO, 0x3F40_4000 | 0x3F40_4004 | 0x3F40_4008 | 0x3F40_400C |
| RP2040 | rp-pac 7.0.0 | SIO, 0xD000_0000 | 0xD000_0010 | 0xD000_0014 | 0xD000_0018 |

The rows of an ESP32 with more than 32 pins hold the first 32. The pin the lesson writes
to is below 32 on every board, which a test holds, and so is pin A, which the lesson that
reads drives through the libraries.

An STM32 was looked at in stm32-metapac 21.0.0 and left out of the two lessons. It keeps its
pins in ports of sixteen, each with rows of its own (port B of an STM32F103 at 0x4001_0C00,
with the row of what is driven at 0x0C, set and clear in one row at 0x10, clear at 0x14; port
B of an STM32F411 at 0x4002_0400, with 0x14 and 0x18), and the light of both boards is on
port C. A lesson for the ports of an STM32 is not written.

**Then the chip.** On the owner's ESP32-C3 Super Mini the lesson's own program read
0x6000_4004 and wrote 0x6000_4008 and 0x6000_400C: a 1 written to the row that sets showed
at once in the first row, at the place of the pin, and a 1 written to the row that clears
took it away (`docs/HARDWARE.md`). The addresses of the other five chips were never read on a
chip. Their programs build.

**Last, a search**, for the sections of the manufacturers' documents that the lessons name
as what they draw on (`docs/research/13-where-the-rows-of-the-pins-are.md`): the address map
of the RP2040 is section 2.2 of its datasheet and the registers of its SIO block are in
2.3.1.7, and Espressif's manual for the ESP32-C3 has the three registers in its chapter "IO
MUX and GPIO Matrix" as GPIO_OUT_REG, GPIO_OUT_W1TS_REG and GPIO_OUT_W1TC_REG. The answer
agrees with the crates. The documents themselves were not opened.

Two things the lessons say that came from the chip and from nowhere else: that an ESP32-C3
counts to about fifty-nine thousand in a tenth of a second when it asks the clock each time
round (59,159 to 59,697 in nine rounds), and where the four things of the lesson on the
memory map lie: a function at 0x4201_0184, fixed text at 0x3C00_0120, a shared number at
0x3FC8_1204 and a name inside `main` at 0x3FCC_E384.

## 16. What build 11 asked: hearing what is typed, and knowing whether somebody listens

The libraries got a word that gives a sketch what is typed in the serial monitor. How a
chip receives that is different in each family, so each way was read in the source of the
crate that is used, as cargo keeps it on this computer (`~/.cargo/registry/src/`), and not
taken from memory or from a search.

| Family | Read in | What it says |
|---|---|---|
| ESP32-C3, C6, S3 | esp-hal 1.2.3, `src/usb/usb_serial_jtag.rs` | The chip's own USB keeps what the computer sent. A bit says that a letter is there (`ep1_conf`, `serial_out_ep_data_avail`), and reading `ep1` takes it. The libraries read those two places and set nothing up, so printing is left as it was |
| ESP32 | esp-hal 1.2.3, `src/uart/` | Reading the first serial port by its registers alone is not safe on this chip: its own errata are worked round in the driver (`low_level/v1.rs`). So the driver is used (`UartRx`), and made only when a sketch first asks, because making it resets the port |
| ESP32-S2 | the same | It has no USB of the kind the C3 has. On the S2 Mini the socket is the other USB of the chip, which the libraries do not speak. It does not hear |
| RP2040 | embassy-rp 0.10.0, `src/usb.rs`, and embassy-usb 0.6.0, `src/class/cdc_acm.rs` | A read that is given up loses nothing: what came stays in the chip until it is taken. So one task can wait for a change to the port and for what is typed at once. A write returns when the packet is handed to the chip, and the next write waits until the computer has taken it |
| STM32F103, STM32F411 | embassy-stm32 0.6.0, `src/usart/mod.rs` | The way to read one letter without waiting is not open to a program outside the crate. The two registers are read through the crate that names them: a letter is there when `rxne` is set, and reading the letter clears what the port noted about it |

**Whether somebody listens.** A board with its own USB can keep what a sketch prints until
a serial monitor is open. To know that one is, the usual sign is the line called DTR, which
most terminals raise when they open a port. Liyab's own monitor lets it go, on purpose
(`ports.rs`: on an ESP32 with an adapter chip the two lines hold the chip in reset). What
`embassy-rp` shows instead: a packet that was handed to the chip is taken by the computer
only while a program there has the port open. So an empty packet is a knock that costs
nothing and says who is there. Seen on the real RP2040-Zero on 14 December 2026, with
Liyab's monitor, which raises no line: a sketch left alone for 20 seconds was then shown
from its line 167 on.

**What the ESP32-C3 does while nobody listens** was seen on the real chip and not read: the
first 64 letters after a start are kept, which are the chip's own notes, and what a sketch
prints after them is lost until a monitor is open.

**Sound.** The recorder of Lia's voice ended with exit code 0xC00000FD on a line of twenty
seconds. That code is a stack that ran out. It came from `soundfile.write` with the format
OGG and the subtype VORBIS, on Windows, for one long block: written a second at a time
the same line is recorded. No report of it was looked for. It was found by recording a
line a sentence at a time, which worked, and then whole with Python's fault handler on,
which named `soundfile.write` as the place where it ended.
