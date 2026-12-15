# Which chips Rust can program, and what Liyab does for each

Written on 13 December 2026. The table of every family, with the versions of its crates and where
each fact came from, is section 1 of `docs/RESEARCH.md`. This page is the answer to one request:

> "i also have an RP2040-Zero here, we can also add that and other Raspberry Pi and even STM32 or
> other microcontrollers. or research other programable chips that we can program, we they do not
> have any Rust dependencies, make one for them. also if possible, lets simplify the programming by
> integrating libraries for it to become a sort-cut like programming with Rust, like how Arduino IDE
> does it."

## 1. The short answer

Four things stand between a sketch and a chip.

1. **A compiler that knows the processor.** Rust has one for ARM, RISC-V, Xtensa (from Espressif),
   AVR, MSP430 and MIPS. It has none for the 8-bit PIC, the 8051 and their like.
2. **A library that knows the chip**: its clocks, its pins, its converters. Where the compiler
   exists, somebody has nearly always written one.
3. **A way to get the program in**: a serial loader, a drive that takes a file, or a probe.
4. **Short words for a first program.** This is what the Arduino IDE adds to C, and what was
   missing in Rust. Liyab now has it: the kit (section 5).

So "make one for them" has two meanings, and they are very different in size. Where the compiler
exists and the words are missing, it is a file of about three hundred lines, and it is done here
for three families. Where the compiler is missing, it is the work of years, and it is not done by
anybody (section 4).

## 2. What Liyab builds for today

Ten boards. "Builds" means every example offered for the board was built for it on this computer
by `liyab-check examples`, and `docs/TESTS.md` has the run.

| Board | Chip | Processor | Library underneath | Examples that build | Lessons | Liyab can upload |
|---|---|---|---|---|---|---|
| ESP32-C3 SuperMini | ESP32-C3 | RISC-V | `esp-hal` | 129 | 127 | yes, with `espflash` |
| ESP32-C3-DevKitM-1 | ESP32-C3 | RISC-V | `esp-hal` | 129 | 127 | yes, with `espflash` |
| ESP32-C6-DevKitC-1 | ESP32-C6 | RISC-V | `esp-hal` | 129 | 127 | yes, with `espflash` |
| ESP32 DevKit V1 | ESP32 | Xtensa | `esp-hal` | 129 | 127 | yes, with `espflash` |
| ESP32-S3-DevKitC-1 | ESP32-S3 | Xtensa | `esp-hal` | 129 | 127 | yes, with `espflash` |
| ESP32-S2 Mini | ESP32-S2 | Xtensa | `esp-hal` | 129 | 127 | yes, with `espflash` |
| Waveshare RP2040-Zero | RP2040 | ARM Cortex-M0+ | `embassy-rp` | 45 | 14 | yes: it becomes a drive and takes a UF2 file |
| Raspberry Pi Pico | RP2040 | ARM Cortex-M0+ | `embassy-rp` | 45 | 14 | yes: it becomes a drive and takes a UF2 file |
| STM32 Blue Pill | STM32F103C8 | ARM Cortex-M3 | `embassy-stm32` | 44 | 11 | not yet: it wants an ST-Link. Verify leaves a `.elf` and a `.bin` for it |
| STM32 Black Pill | STM32F411CE | ARM Cortex-M4F | `embassy-stm32` | 44 | 11 | not yet: it wants an ST-Link. Verify leaves a `.elf` and a `.bin` for it |

What "yes" means in the last column: the way is written and its parts are tested on this computer
(the UF2 file is made and checked block by block, the command of `espflash` is checked as text).
**No program was put on a real board during this work**, because that needs the owner's word each
time. The first upload on a bench decides.

The 129 are 86 examples written with the library of the chip and 43 written with the kit. The 45
are the same 43 and two with the crates of the RP2040 themselves. The 44 are the 43 and one with
the crates of the STM32.

## 3. Chips Rust can program that Liyab has no recipe for yet

All of these work in Rust today. What each needs in Liyab is the same four things: a manifest
with a set of versions that build together, the pins of the board, a file of the kit, and a way
to upload.

| Board or family | What is special | What stands in the way here |
|---|---|---|
| Raspberry Pi Pico W | The Pico with Wi-Fi | Its radio and its light are on a second chip, which wants a driver and files of its own |
| Raspberry Pi Pico 2 (RP2350) | A faster Pico, with ARM and RISC-V cores | A second set of versions, and its own kind of UF2 file |
| micro:bit v2, nRF52840 (Nordic) | Bluetooth on a small battery | The upload goes through the probe on the board, with `probe-rs` |
| Arduino Zero, Feather M0 (SAM D21) | An ARM board in the shape of an Uno | A recipe: the library is `atsamd-hal` |
| Arduino Uno, Nano, Mega (AVR) | The board most students have | A compiler of one fixed night and the AVR linker of the Arduino IDE, which this PC has |
| ATtiny85, Digispark (AVR) | Eight legs, 8 kB | The same as the Uno, and a programmer |
| PIC32MX (MIPS) | The PIC that Rust can reach | A nightly compiler, a linker script for the exact part, and a HEX file |
| CH32V003 and its family (WCH, RISC-V) | Chips for a few pesos | A library taken from its repository and not from crates.io, and a WCH-Link |
| MSP430 | Sixteen bits, very little power | A nightly compiler |
| Teensy 4, Arduino Uno R4 | Fast ARM boards | For the Uno R4 there is no library that is kept up |

The STM32 was in this table until today. The order for the next ones is in `docs/PLAN.md`.

## 4. Chips nothing compiles Rust for

| Chip | Why |
|---|---|
| PIC10, PIC12, PIC16, PIC18 (8-bit PIC) | Rust compiles through LLVM, and LLVM has no part for these processors. Neither has GCC |
| PIC24, dsPIC (16-bit PIC) | The same |
| 8051 and its many copies | The same |
| STM8, Holtek, Padauk and other small 8-bit chips | The same |
| ESP8266 | Its processor is close to the ESP32's, and its Rust library is no longer developed |

What it would take to change that, from the least work to the most:

- **A translator from Rust to C**, so that the maker's own C compiler finishes the job. The
  project `rust-lang/rustc_codegen_c` tries this. It says of itself that it is "highly
  experimental and not ready for production use", and it runs on Linux only. Even when it works,
  the PIC16F877A has 368 bytes of memory and a stack of eight calls that a program cannot see, and the
  library of Rust was not written for that.
- **A new back end in LLVM.** The one for AVR took years and many people before it was let into
  the compiler. Nobody is writing one for the 8-bit PIC.

So for those chips the honest answer is the one Liyab gives on its screen: Rust cannot, and here
is what can. Kislap already runs the PIC16F877A and the PIC16F84A with programs in C. In Rust,
the PIC to take is the PIC32. Whether Liyab should also compile C for the small PICs, so that a
class has one window for every chip, is a question for the owner.

## 5. The short words: the Liyab kit

A first program with the library of a chip is a page long, and most of the page is the same in
every program. The kit is a small crate that Liyab writes beside a sketch. With it a blink is this:

```rust
#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    loop {
        board.led.toggle();
        wait_ms(500);
    }
}
```

That sketch builds, as it stands, for all ten boards of section 2. What the kit gives:

| For | Words |
|---|---|
| The board | `Board::start()`, `board.led`, `board.button`, `board.pin(n)`, `board.analog(n)`, `board.i2c(sda, scl)` |
| Time and text | `wait_ms`, `wait_us`, `milsec`, `microsec`, `print!`, `println!`, `random`, `scale`, `dec`, `hex`, `bin`, `oct` |
| A pin | `Light::at(pin)`, `Button::at(pin)`, `Pin` as an output or an input, `Analog` with `milVolts()`, `microVolts()` and `kilo()` |
| Parts on a pin | `Ultrasonic`, `Dht`, `Ds18b20`, `Buzzer`, `Servo`, `Tm1637`, `Hx711`, `ShiftRegister`, `Stepper`, `RotaryEncoder`, `Keypad`, `Max7219`, `IrRemote` |
| Parts on the I2C bus | `Bh1750`, `Sht31`, `Aht20`, `Ds3231`, `Mpu6050`, `Lcd`, `Oled`, `Bme280`, `Ads1115`, `Ina219`, `Lm75`, `Pcf8574` |

It is not a wall in front of Rust. The crate is in the folder of the sketch and can be read, the
parts on the bus are written against `embedded-hal`, so they work with any library of any chip,
and a sketch may leave the kit at any line and use the library underneath. The lessons teach both
ways: the short one first, on the shelf "Start here", and the long one in the rest of the course.

### How a new family joins the kit

Under the kit each family has one file that gives the same few things:

| It gives | Meaning |
|---|---|
| `start()` | Start the chip and its clock, and the way text gets out |
| `microsec()`, `wait_us()` | Time |
| `print()` | A line to the serial monitor |
| `typed()` | A letter that was typed at the computer and sent, if one has come: `heard()` makes lines of them |
| `RawPin`: `take`, `output`, `input`, `open_drain`, `set`, `get` | A pin by its number |
| `RawAnalog`: `take`, `millivolts` | A voltage on a pin |
| `board_button()`, `Pixel` | A button that is not on a pin, and a colored light, where a board has them |

| Family | File | Lines | Text gets out by | What is typed comes in by |
|---|---|---|---|---|
| ESP32 | `crates/liyab-core/kit/src/esp.rs` | 246 | the serial port of the board | the USB of the chip on an ESP32-C3, C6 and S3, and the first serial port on an ESP32. Not yet on an ESP32-S2 |
| RP2040 | `crates/liyab-core/kit/src/rp.rs` | 363 | its own USB, as a serial port | the same USB |
| STM32 | `crates/liyab-core/kit/src/stm.rs` | 325 | pin A9, to a USB-to-serial adapter | pin A10, from the adapter |

The file for the STM32 was written and built in one sitting, and then all 43 examples of the kit
built for both pills without a change to one of them. That is the measure of what "make one"
costs where the compiler exists.

## 6. What was not done, and what is not known

- Two boards have run programs of Liyab's since this page was first written: a Waveshare
  RP2040-Zero and an ESP32-C3 Super Mini. `docs/HARDWARE.md` is the record. No other board
  has, and no part was wired.
- The STM32 file was compiled and never run. Its clock, its converter and its serial port are
  written from the reference manuals of the two chips.
- A Blue Pill often carries a copy of the STM32F103. Most copies behave the same. This was not
  tried.
- The order of the colored light of the RP2040-Zero (green before red) was taken from
  documents. On 14 December 2026 its owner looked at the board: it shows the colors a
  program names.
- The tables of sections 3 and 4 are from the search of 12 December 2026 recorded in
  `docs/RESEARCH.md`. This field moves: check before buying a class set of anything.
