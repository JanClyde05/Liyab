# Round 13 notes and their sources

Eight notes written on 18 December 2026, before the Round 13 sample was collected, for aspects that
Round 9 to 12 field questions asked and no note answered ([guide](round13-guide.md), item 3). Each
fact a note says was checked against the sources listed under it on that day.

## Why an LED needs a resistor (`led-why-resistor`)

> Once an LED lights, a little more voltage brings far more current, so without a resistor nothing but the pin or the supply limits it, and the LED or the pin can be damaged. The resistor sets the current. It works the same on either side of the LED, at the long leg or the short one, because one current flows through everything in the loop.

- Wayne Storr, LED Resistor and Choosing the Correct Resistor for LED Circuits, Electronics Tutorials, https://www.electronics-tutorials.ws/resistor/led-resistor.html
- SparkFun, Light-Emitting Diodes (LEDs), https://learn.sparkfun.com/tutorials/light-emitting-diodes-leds/all
- Adafruit, All About LEDs, https://cdn-learn.adafruit.com/downloads/pdf/all-about-leds.pdf

## Serial speeds (`baud-rates`)

> Both ends of a serial line must use the same speed, because there is no clock wire: each side times the bits by its own clock, and the two may differ by only a few percent. The usual speeds are 9,600 and 115,200 bits a second, with 19,200, 38,400 and 57,600 between them, and faster ones need short wires. A byte takes ten bits on the line, so 9,600 carries under a thousand bytes a second.

- Eric Pena and Mary Grace Legaspi, UART: A Hardware Communication Protocol, Analog Dialogue, Analog Devices, https://www.analog.com/en/resources/analog-dialogue/articles/uart-a-hardware-communication-protocol.html
- Maxim Integrated, Determining Clock Accuracy Requirements for UART Communications, https://www.analog.com/media/en/technical-documentation/tech-articles/determining-clock-accuracy-requirements-for-uart-communications.pdf

## Several parts on one SPI bus (`spi-many`)

> Several parts can share one SPI bus: the clock and the two data wires go to all of them, and each part gets a select wire of its own. Pull one part's select low at a time, and the others let go of the data line back to the board. To save pins, some parts can be chained instead, the data out of one into the next, all under one select.

- Piyu Dhaker, Introduction to SPI Interface, Analog Dialogue 52(3), Analog Devices, 2018, https://www.analog.com/en/resources/analog-dialogue/articles/introduction-to-spi-interface.html

## A transistor, a MOSFET or a relay (`switch-choice`)

> Pick the switch by the load. A small current, up to a few hundred milliamps, suits an NPN transistor with a resistor at its base. A larger direct-current load, such as a motor, a pump, a fan or an LED strip, suits a logic-level MOSFET, whose datasheet must give its resistance when on at 3.3 volts. Put a diode across a motor or a pump. A relay keeps the load apart from the board and can switch mains, but it is slow, clicks and wears out.

- Wayne Storr, Relay Switch Circuit and Types of Relay Switching Circuits, Electronics Tutorials, https://www.electronics-tutorials.ws/blog/relay-switch-circuit.html
- Halfbridge Engineering, Transistors as switches: MOSFETs and BJTs from a microcontroller, https://www.halfbridge.eu/learn/transistors-mosfet-bjt-as-switches/
- Derek Molloy, Driving loads, https://book.derekmolloy.ie/connected-embedded/06-gpio-interrupts/62-driving-loads/

## static in Rust (`rust-static`)

> A static is one value at a fixed place in memory for the whole run of the program, unlike a let, which ends with its block, and a const, which is copied in wherever it is used. Reading a static is safe, but touching a static mut needs unsafe: share a changing value through an atomic or a Mutex. An attribute can place a static in a named part of memory. A fixed address of the chip is reached through a raw pointer, not a static.

- The Rust Reference, Static items, https://doc.rust-lang.org/stable/reference/items/static-items.html
- The Rust Reference, Constant items, https://doc.rust-lang.org/stable/reference/items/constant-items.html
- The Rust Reference, Application binary interface: the link_section attribute, https://doc.rust-lang.org/reference/abi.html
- The Embedded Rust Book, Concurrency, https://doc.rust-lang.org/embedded-book/concurrency/index.html
- The Rust Edition Guide, Unsafe attributes (Rust 2024), https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html
- The Rust Reference, Pointer types (raw pointers), https://doc.rust-lang.org/reference/types/pointer.html
- Rust core library, AtomicU32, https://doc.rust-lang.org/core/sync/atomic/struct.AtomicU32.html

The example shown under the note (Rust 2024):

```rust
use core::sync::atomic::AtomicU32;
static TICKS: AtomicU32 = AtomicU32::new(0);
static LIMIT: u32 = 100;
static LIMIT_AT: &u32 = &LIMIT;   // a static may hold the address of another
#[unsafe(link_section = ".data")]
static TABLE: [u8; 4] = [1, 2, 3, 4];
const STATUS: *mut u32 = 0x6000_4000 as *mut u32;   // a fixed address: a raw pointer
```

## Wiring a strip of addressable LEDs (`strip-wiring`)

> Each LED of a WS2812 strip can draw about 60 milliamps at full white, so a strip of 60 needs a supply of several amps of its own, never a pin. Put a large capacitor, around a thousand microfarads, across the strip's supply, and a resistor of 300 to 500 ohms in the data line near the first LED. Join the grounds, and join ground first. A 5 volt strip may need a level shifter for a 3.3 volt data line.

- Phillip Burgess, Adafruit NeoPixel Uberguide: Best Practices, https://learn.adafruit.com/adafruit-neopixel-uberguide/best-practices
- Phillip Burgess, Adafruit NeoPixel Uberguide: Powering NeoPixels, https://learn.adafruit.com/adafruit-neopixel-uberguide/powering-neopixels

## Making flash and EEPROM last (`flash-wear`)

> Each spot of flash or EEPROM takes only so many erases before it fails, from ten thousand to a hundred thousand on most chips. So keep a changing value in RAM and write it only when it has changed, every few minutes, or when the power is going. Spread the writes over many spots, not one: the storage an ESP32 keeps settings in does that for you, as long as its space is not nearly full.

- Espressif, ESP-IDF Programming Guide: Non-Volatile Storage Library, https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/storage/nvs_flash.html
- Espressif, ESP-IDF Programming Guide: Wear Levelling API, https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/storage/wear-levelling.html
- Espressif, ESP-IDF Programming Guide: File System Considerations, https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-guides/file-system-considerations.html
- STMicroelectronics, STM32F103x8/B datasheet: flash endurance 10 kcycles minimum (Round 12 figure source)

## Measuring a negative voltage (`negative-voltage`)

> An ADC pin reads only from 0 volts up to its range, and much below 0 can damage it. To read a signal that swings below zero, shift it up first: one resistor from the signal and one from a steady 3.3 volts meet at the pin. With equal resistors, minus 3.3 to plus 3.3 volts lands between 0 and 3.3, so pick values that keep it inside your chip's range. The program takes the shift back off.

- Texas Instruments E2E, [FAQ] Can my ADC measure negative voltages?, https://e2e.ti.com/support/data-converters-group/data-converters/f/data-converters-forum/1048636/faq-can-my-adc-measure-negative-voltages
- Analog Devices, ADC Input Translator (design note), https://www.analog.com/en/resources/design-notes/adc-input-translator.html
- Mike McGlinchy, Double The Span And Digitize Bipolar Signals Using An MCU's ADC, Electronic Design, 2011

## Changes after the first writing, all before the sample was collected

- `rust-static`: the sentence on a fixed address of the chip (a raw pointer, not a static) and the
  example were added, and the first two sentences shortened to keep the note within the 460 letters
  a note may have (one breath of the voice, `a_note_is_sentences_that_can_be_said`).
- `flash-wear`: "instead" became "not", so the note no longer reads as a comparison (the Round 12
  comparison rule would otherwise let it answer "What is the difference between Flash memory and
  EEPROM?", guard `guard13-compare-flash-no`).
- `spi-many`, `strip-wiring` and `negative-voltage` were given subject words, as the Round 12 notes on
  scaling, restarts and random numbers were, so that a word around the subject does not bring them.
- `switch-choice`: names the loads it is about (a motor, a pump, a fan, an LED strip) and the diode a
  motor or pump needs, so that a question naming its load is not stopped for a word the note never says
  (18:50, after the developer guards showed it; the sample was not yet collected).
