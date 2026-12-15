# The course: every shelf, what is written and what is still to come

Written by `liyab-check curriculum` from `crates/liyab-core/lessons/`. Do not edit it by hand: change
`shelves.toml` or a lesson file and run the tool again.

**167 lessons are written. 401 are planned in all.** A lesson counts as written when its file is
there, every program in it builds, and the tests of the lessons pass. The others are titles: they say what
will be taught, in the order it will be taught, so that nothing is forgotten.

Where the order and the subjects come from is in `docs/RESEARCH.md`, section 10.

| Shelf | Written | Still to come |
|---|---|---|
| Start here | 5 | 5 |
| The window, part by part | 20 | 1 |
| The Liyab libraries | 15 | 3 |
| Rust from nothing, on a chip | 27 | 8 |
| How a microcontroller works | 5 | 25 |
| Pins, buses and parts, one by one | 59 | 12 |
| The ESP32 and the internet of things | 21 | 64 |
| Async and Embassy | 9 | 16 |
| Board by board | 6 | 37 |
| Tools, and finding what is wrong | 0 | 22 |
| Writing drivers and libraries | 0 | 15 |
| Mastery | 0 | 26 |

## Start here

The window, a first program, a first error, and the chip talking back. No board is needed for any of it.

- **Liyab in five minutes** (5 min, written). A walk round the window: where the program is written, checked, sent to the board and heard back from. *Draws on: The layout of the Arduino IDE 2; docs/DESIGN.md.*
- **Your first light** (8 min, written). The blink program, written with the Liyab libraries and taken line by line: what kind of program runs on a chip, and what each part of it is for. *Draws on: The Embedded Rust Book: no_std; Discovery: Hello World; Arduino: Blink, the first sketch of every board; The Liyab kit: lib.rs.*
- **When it goes red** (6 min, written). A program with one small mistake, on purpose: how to read what the compiler says, and where to look first. *Draws on: The Rust Programming Language: Variables and Mutability; rustc: error code E0596; Research on novices and compiler messages (docs/RESEARCH.md, section 9).*
- **The chip talks back** (6 min, written). Printing from the chip to the computer: the first tool for finding out what a program is really doing. *Draws on: The Embedded Rust Book: Semihosting and printing; Discovery: the serial port; The Liyab kit: print and println.*
- **The long way: the same light without the libraries** (8 min, written). The blink again, with nothing between the sketch and the library of the chip: what the Liyab libraries do for you, seen from underneath. *Draws on: The Rust on ESP Book: Application Startup and Bootloader; The Embedded Rust Book: no_std; Discovery: Hello World; esp-generate 2.0.0: the blocking template.*
- Plugging a board in: cables, ports and drivers
- Your first upload, and what to do when it will not go
- Choosing a board: what the chips are and what they cost
- How to read a pin map
- Electricity for programmers: voltage, current, and why an LED needs a resistor

## The window, part by part

A lesson for every part of Liyab: what it is for, where it is, and the key that does the same. Lia points at each thing as she speaks of it, and opens it for you.

- **The bar at the top** (5 min, written). The menus, Verify, Upload, Debug, the board and its port, Focus, the voice and the window's own buttons: what each is for, from left to right. *Draws on: Arduino IDE 2: the toolbar (docs.arduino.cc); Nielsen Norman Group: onboarding and contextual help; docs/research/03-guided-tutorials-in-tools.md.*
- **The six lists at the left** (5 min, written). Lessons, examples, libraries, sketches, boards and tools: what is in each list, and how to find something in it. *Draws on: Arduino IDE 2: sketchbook, boards manager and library manager (docs.arduino.cc); docs/research/09-know-your-tool-courses.md.*
- **The editor** (5 min, written). Where a sketch is written: line numbers, colors, the size of the text, saving, and the borders you can drag. *Draws on: Visual Studio Code: basic editing; Arduino IDE 2: the editor (docs.arduino.cc).*
- **What a build says: Output and Problems** (6 min, written). The drawer under the editor: the compiler's own account, the list of problems, how much of the chip a program takes, and the bar that says where things stand. *Draws on: Arduino IDE 2: verify, output and error messages (docs.arduino.cc); rustc: how diagnostics are laid out; docs/research/05-beginner-walls-arduino-esp32-rp2040.md.*
- **The serial monitor: the board talks** (6 min, written). Where the words of a board arrive, how numbers in them become a graph, and why only one program can listen to a port. *Draws on: Arduino IDE 2: the Serial Monitor and the Serial Plotter (docs.arduino.cc); Discovery: the serial port; docs/LEARNED.md, entry 9: the plot drew a sentence.*
- **Step through: watch a program run** (7 min, written). The simulator: a sketch run on this computer one operation at a time, with its light, its clock and its values in view. *Draws on: Research on teaching debugging: predict, run, compare (docs/research/04-teaching-the-debugger.md); Ferrous Systems: Workbook for Embedded Workshops, Using GDB; ENGS 28, Dartmouth: Debugging Embedded Programs.*
- **Finding a mistake by stepping** (7 min, written). A sketch that builds and still does the wrong thing: how to find the place by choosing one value and watching it. *Draws on: Research on teaching debugging: a method, not a talent (docs/research/04-teaching-the-debugger.md); The Embedded Rust Book: debugging; Agans: Debugging, the nine rules (quit thinking and look).*
- **Lia, and asking her** (5 min, written). Lia's side of the window: her words, Explain code, Step through, and the Ask tab, with what she knows, the lines of a program she answers with, and what she does not know. *Draws on: Mayer: the modality and segmenting principles (docs/research/03-guided-tutorials-in-tools.md); JetBrains IDE Features Trainer: learn inside the tool.*
- **The Board tab and the Boards list** (4 min, written). What Liyab knows about your board: its chip, its pins, what to be careful with, and what the words Builds and Planned mean. *Draws on: Arduino IDE 2: selecting a board and a port (docs.arduino.cc); docs/CHIPS.md.*
- **The Libraries list** (5 min, written). Two kinds of library and three tabs: the Liyab libraries that come with Liyab, the crates other people publish, and what the open sketch uses. *Draws on: Arduino IDE 2: installing libraries (docs.arduino.cc); The Cargo Book: dependencies; docs/research/11-teaching-a-hardware-library.md.*
- **Your sketches, and the project behind them** (4 min, written). Where your work is kept, how an example becomes yours, a sketch from anywhere on the computer, what a new sketch begins as, renaming and deleting, the question before changes are lost, and the Cargo project Liyab writes round a sketch. *Draws on: Arduino IDE 2: the sketchbook (docs.arduino.cc); The Cargo Book: the layout of a package; docs/DESIGN.md: the project around a sketch is hidden, not secret.*
- **Tools, settings and the keys** (5 min, written). What Liyab found on this computer, the two settings, and every key that saves a reach for the mouse. *Draws on: rustup: toolchains and targets; Web Content Accessibility Guidelines: animation from interactions; Arduino IDE 2: keyboard shortcuts.*
- **Getting a program onto a board** (6 min, written). What Upload does for each kind of board: a port for an ESP32, a drive for a Raspberry Pi Pico, two files for an STM32, and what to do when it will not go. *Draws on: Espressif: boot mode selection, and espflash; Raspberry Pi: the UF2 bootloader of the RP2040; Run on an RP2040-Zero on 13 December 2026: docs/HARDWARE.md; docs/research/05-beginner-walls-arduino-esp32-rp2040.md.*
- **Looking inside a word** (7 min, written). Where a word of your program is written: look at it under your own line, go to it and come back, and step over or out of a function in the simulator. *Draws on: Visual Studio: Peek Definition and Go To Definition; Visual Studio Code: code navigation, Go to Definition and Peek; rust-analyzer manual: Go to Definition, Hover; Research on teaching debugging: predict, run, compare (docs/research/04-teaching-the-debugger.md).*
- **The menus at the top** (6 min, written). File, Edit, Sketch, Tools and Help: what each menu holds, how a line of a menu is read, and where the things of the Arduino IDE are found here. *Draws on: Arduino IDE 2: the menus File, Edit, Sketch, Tools and Help (docs.arduino.cc); Nielsen Norman Group: menu design, and shortcuts shown beside commands; docs/research/03-guided-tutorials-in-tools.md.*
- **Tools, line by line** (7 min, written). Every line of the Tools menu from the top to the bottom: Auto format, archiving a sketch, the libraries, the serial monitor and plotter, the board and its port, what is installed, and the settings. *Draws on: Arduino IDE 2: the Tools menu (docs.arduino.cc); rustfmt: the Rust style guide and how the tool applies it (rust-lang.github.io/rustfmt); Arduino IDE 2: the Serial Plotter (docs.arduino.cc); docs/research/03-guided-tutorials-in-tools.md.*
- **Edit: working on the text of a sketch** (8 min, written). The Edit menu and its keys: undo and redo, copying for a forum, comments, moving lines in and out, going to a line, finding and replacing, and tidying. *Draws on: Arduino IDE 2: the Edit menu and its shortcuts (docs.arduino.cc); Visual Studio Code: basic editing, find and replace; CommonMark: fenced code blocks; docs/research/03-guided-tutorials-in-tools.md.*
- **The right mouse button: a menu for one word** (7 min, written). What the right mouse button opens on a word of a sketch: where the word is written, another name for it in every place, tidying a selection, asking Lia, and in debug mode the lines that stop the program where you point. *Draws on: Arduino IDE 2: the context menu of the editor (docs.arduino.cc); Visual Studio Code: Go to Definition, Peek, Rename Symbol and Change All Occurrences; rust-analyzer manual: Rename, and why a rename follows the name and not the letters; docs/research/04-teaching-the-debugger.md.*
- **Debug mode: stop where you choose** (9 min, written). Debug mode from opening it to a mended mistake: the controls, the values, a breakpoint and Play, Run to this line, what a name holds at a step, and how to leave. *Draws on: Arduino IDE 2: debugging fundamentals, breakpoints and stepping (docs.arduino.cc); Visual Studio Code: debugging, breakpoints and Run to Cursor; Agans: Debugging, the nine rules (quit thinking and look); docs/research/04-teaching-the-debugger.md.*
- **Words that are offered, and slips that are mended** (8 min, written). The list of words that opens as you type, what it holds after a dot and on an empty line, the word that was meant when one is written another way, the change the compiler proposes, and lines of a program from Ask. *Draws on: Visual Studio Code: IntelliSense, how completion lists are shown and taken; rust-analyzer manual: completion, and postfix snippets; rustc: suggestions that can be applied by a tool (rustc-dev-guide, diagnostics); Research on novices and compiler messages (docs/RESEARCH.md, section 9).*
- Liyab on a second screen, and at other sizes of text

## The Liyab libraries

The short words that come with Liyab, one library at a time: the board, the light, the button, pins, time, the bus and the twenty five parts. Then what is under them, and how to write one.

- **One line at the top** (5 min, written). What the Liyab libraries are, the one line that brings them into a sketch, and where to find every one of them. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; The Rust Programming Language: bringing paths into scope with use.*
- **The board: start it once** (5 min, written). Board::start, what it hands over, why it is called once, and the names of the pins that are the same on every board. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; The Embedded Rust Book: singletons.*
- **The light** (5 min, written). On, off, toggle, set and color: the light of the board, and an LED of your own on any pin. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Worldsemi: WS2812B data sheet; Run on an RP2040-Zero on 13 December 2026: docs/HARDWARE.md.*
- **The button** (5 min, written). Is it pressed now, was it pressed since I last asked, and wait for a press: three words, with the bouncing of the contacts already dealt with. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Ganssle: A Guide to Debouncing.*
- **Pins by their numbers** (7 min, written). A lamp and a button of your own on two pins, asked for by number, and why the board hands each pin out only once. *Draws on: The Arduino core: pinMode, digitalWrite and digitalRead; crates/liyab-core/kit/src/lib.rs.*
- **Analog input: how much, not only whether** (5 min, written). A pin that measures a voltage: millivolts, a share of full scale, and a number taken from one range to another. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Espressif: ADC of the ESP32 family; Raspberry Pi: RP2040 data sheet, the ADC.*
- **Time and printing** (8 min, written). Time a short wait, then print the same number in decimal, hex, binary and octal. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Arduino: BlinkWithoutDelay; The Rust Programming Language: println! and its braces; Rust core::fmt: Display, UpperHex, Binary, Octal.*
- **A sensor in three lines** (7 min, written). A DHT22 read with the kit: one line to make the part, one to read it, and an honest answer when there is no reading. *Draws on: Aosong DHT22 data sheet; crates/liyab-core/kit/src/parts.rs.*
- **Many parts on one bus** (7 min, written). The I2C bus with the kit: finding what is on the two wires, and lending the bus to a sensor and a screen at once. *Draws on: NXP UM10204, the I2C-bus specification; crates/liyab-core/kit/src/soft_i2c.rs.*
- **The sensors: make it, read it, check it** (8 min, written). The sixteen sensor libraries read the same way. Read temperature and current, then check the other sensors on their cards. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Aosong: DHT22 data sheet; Texas Instruments: INA219 data sheet, registers 01 and 02; docs/SENSORS.md.*
- **Displays, sound and motion** (6 min, written). The nine libraries that make something happen: screens, a buzzer, a servo, a stepper and more pins, and the one rule about power. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; Tower Pro: SG90 data sheet; Solomon Systech: SSD1306 data sheet; docs/SENSORS.md.*
- **What the kit does for you, and what it costs** (6 min, written). The kit taken apart: the file for your board, the file for your chip, and what short words cost in speed. *Draws on: crates/liyab-core/kit/src/lib.rs; crates/liyab-core/src/project.rs.*
- **A part of your own** (6 min, written). A struct, a way to make it from its pins, and a method that says what it does: how every Liyab library is written, and how to write one like them. *Draws on: The Liyab kit: lib.rs and parts.rs, written beside every sketch; Arduino: the language reference; docs/research/11-teaching-a-hardware-library.md; The Rust Programming Language: structs and method syntax; The Embedded Rust Book: design patterns for drivers.*
- **Two things at once: Every** (6 min, written). A light that blinks to its own rhythm while a button is watched: the loop asks whether it is time yet, and waits nowhere. *Draws on: Arduino: Blink Without Delay; The Embedded Rust Book: Concurrency; The Liyab libraries: lib.rs, Every.*
- **The board listens: heard** (6 min, written). What you type in the serial monitor reaches the sketch a whole line at a time. The sketch compares it with a word, or reads it as a number, and answers. *Draws on: Arduino: Serial.available, Serial.readStringUntil and Serial.parseInt; The Liyab libraries: lib.rs, heard and Line; Run on a real RP2040-Zero and on a real ESP32-C3 Super Mini on 14 December 2026.*
- The sound of a buzzer: notes, tunes and silence
- Numbers on a display: four digits and a square of lights
- Weight, current and the finer converter

## Rust from nothing, on a chip

The language, in the order of The Rust Programming Language, but every idea is seen on a light or in the serial monitor instead of on a PC.

- **Names for values: let and mut** (7 min, written). How a value gets a name, and why Rust makes you say which names may change. *Draws on: The Rust Programming Language, 3.1: Variables and Mutability; Rust by Example: Variable Bindings.*
- **Numbers have sizes** (8 min, written). Why a number on a chip is a u8 or a u32 and not just a number, what happens at the end of its range, and how one size becomes another. *Draws on: The Rust Programming Language, 3.2: Data Types; The Embedded Rust Book: Performing Math Functionality; Rust by Example: Primitives, Casting.*
- **Functions: giving a job a name** (7 min, written). How a piece of work becomes a function with things going in and a value coming out, and how if chooses. *Draws on: The Rust Programming Language, 3.3: Functions and 3.5: Control Flow; Rust by Example: Functions.*
- **Who owns the pin?** (9 min, written). Ownership, the idea Rust is built on, shown on the thing it suits best: a pin that exists exactly once. *Draws on: The Rust Programming Language, 4.1: What Is Ownership?; The Embedded Rust Book: Peripherals, Singletons; The Rust on ESP Book: Application Startup.*
- **Borrowing: lending the light** (9 min, written). How a function uses something it does not own: references, written & and &mut, and the rule that keeps them safe. *Draws on: The Rust Programming Language, 4.2: References and Borrowing; The Embedded Rust Book: The Borrow Checker; Rust by Example: Borrowing.*
- **Choosing and repeating: if, loop, while, for** (9 min, written). The four ways a program leaves the straight line from top to bottom, and why a number is not a yes or a no. *Draws on: The Rust Programming Language, 3.5: Control Flow; Rust by Example: Flow of Control.*
- **Several values together: tuples and arrays** (10 min, written). Two simple ways to keep values together: a few of different kinds, or a fixed row of one kind. *Draws on: The Rust Programming Language, 3.2: Data Types, compound types; Rust by Example: Tuples, Arrays and Slices.*
- **Slices: a view into part of an array** (8 min, written). A function that takes any number of values: a borrowed view that knows where it starts and how long it is. *Draws on: The Rust Programming Language, 4.3: The Slice Type; Rust by Example: Arrays and Slices.*
- **Text on a chip: str, bytes, and why there is no String yet** (9 min, written). Text as a view of bytes in the flash: letters as numbers, letters of more than one byte, and the type a bare chip does not have. *Draws on: The Rust Programming Language, 8.2: Storing UTF-8 Encoded Text with Strings; The Embedded Rust Book: no_std; Rust by Example: Strings.*
- **Structs: your own kind of value** (10 min, written). Values that belong together, made into one value with a name, whose parts have names and types as well. *Draws on: The Rust Programming Language, 5.1: Defining and Instantiating Structs; Rust by Example: Structures.*
- **Methods: what a value can do** (10 min, written). Functions that belong to a type: one that makes a value, one that looks at it, one that changes it. *Draws on: The Rust Programming Language, 5.3: Method Syntax; Rust by Example: Methods.*
- **Enums: one of several things** (8 min, written). A value that is exactly one of a fixed list of possibilities, some of which carry data of their own. *Draws on: The Rust Programming Language, 6.1: Defining an Enum; Rust by Example: Enums.*
- **match: saying what happens in every case** (9 min, written). The rule that makes match more than a row of ifs: every case must be dealt with, and the compiler checks. *Draws on: The Rust Programming Language, 6.2: The match Control Flow Construct; Rust by Example: match.*
- **Option: a value that may not be there** (9 min, written). Some and None: how Rust says that there may be no answer, and how the value is taken out safely. *Draws on: The Rust Programming Language, 6.1: Defining an Enum (Option); Rust by Example: Option.*
- **Result: a job that may fail, and the question mark** (11 min, written). Ok and Err: how a function says that it can fail and why, and how the question mark keeps the code short. *Draws on: The Rust Programming Language, 9.2: Recoverable Errors with Result; Rust by Example: Result.*
- **Traits: what different things have in common** (11 min, written). A trait is a list of what a type can do. Code written against the list works with every type that keeps to it. *Draws on: The Rust Programming Language, 10.2: Traits; Rust by Example: Traits; The Embedded Rust Book, 3.1: HAL design patterns.*
- **Generics: one function for many types** (10 min, written). A function or a struct written once, with a letter where the type goes, and what that letter has to promise. *Draws on: The Rust Programming Language, 10.1: Generic Data Types; Rust by Example: Generics.*
- **Closures: a function you can carry about** (9 min, written). A small function written where it is used, which can see the names round it and be handed to other functions. *Draws on: The Rust Programming Language, 13.1: Closures; Rust by Example: Closures.*
- **Iterators: going through things without counting** (10 min, written). map, filter, sum and their relatives: going through a list with no counter to get wrong, and at no cost in speed. *Draws on: The Rust Programming Language, 13.2: Processing a Series of Items with Iterators; Rust by Example: Iterators.*
- **const and static: values that live for the whole program** (10 min, written). A const is a value with a name. A static is one place in memory. And a static that changes needs a guard. *Draws on: The Rust Programming Language, 3.1: Constants; The Rust Programming Language, 20.1: Accessing or Modifying a Mutable Static Variable; The Embedded Rust Book, 2.4: Concurrency.*
- **Bits: and, or, shifting, and masks** (11 min, written). Setting, clearing, toggling and testing one bit, and putting bytes together and taking them apart. *Draws on: The Rust Reference: Arithmetic and Logical Binary Operators; The Embedded Rust Book, 2.2: Memory Mapped Registers.*
- **Integer overflow: checked, wrapping, saturating** (9 min, written). What happens when a number does not fit any more, and how to say which behavior you mean. *Draws on: The Rust Programming Language, 3.2: Integer Overflow; Rust std documentation: u8, wrapping_add, saturating_add, checked_add.*
- **Converting between types: From, Into, TryFrom, as** (10 min, written). Three ways to turn one number type into another: one that cannot fail, one that says when it fails, and one that never says anything. *Draws on: The Rust Programming Language, 3.2: Data Types; Rust by Example: Conversion (From, Into, TryFrom); The Rust Reference: Type cast expressions.*
- **Fixed-size collections: heapless Vec and String** (9 min, written). A list and a piece of text that can grow, up to a size that is fixed when the program is built. *Draws on: heapless 0.9 documentation: Vec, String; The Embedded Rust Book, 3.9: Collections.*
- **Shadowing, blocks, and scope** (8 min, written). A name can be declared again, and a name lives only as long as the braces round it. *Draws on: The Rust Programming Language, 3.1: Shadowing; Rust by Example: Scope and Shadowing.*
- **Panic: when a program gives up, and what the chip does then** (9 min, written). What makes a Rust program stop on purpose, what a chip does when that happens, and how to write code that does not. *Draws on: The Rust Programming Language, 9.1: Unrecoverable Errors with panic!; The Embedded Rust Book, 2.3: Panicking; esp-backtrace 0.20 documentation.*
- **Numbers with fractions on a chip that has no hardware for them** (10 min, written). What f32 costs on a small chip, and the old craft of doing the sum in whole numbers of a smaller unit. *Draws on: The Embedded Rust Book, 3.4: Tips for embedded C developers; Espressif datasheets: ESP32-C3, ESP32-S3 (FPU); The Rust Programming Language, 3.2: Floating-Point Types.*
- Lifetimes, as much as a driver needs
- Modules: a sketch in more than one file
- Crates: using other people's work
- Printing without std: core::fmt, write!, and what it costs
- Macros: using them, and reading what they expand to
- unsafe: what it allows, and what you promise when you write it
- Tests on the PC for code that runs on the chip
- Reading documentation on docs.rs

## How a microcontroller works

What is under the HAL: memory, registers, start-up, interrupts. The Embedded Rust Book and the Embedonomicon, taken apart into lessons.

- **What is inside the chip: processor, flash, RAM, peripherals** (6 min, written). The four parts of every microcontroller, and a sketch that asks the chip itself how wide its processor is and how fast it counts. *Draws on: The Embedded Rust Book: Hardware; Discovery: Meet your hardware; ESP32-C3 Series Datasheet: functional block diagram; RP2040 Datasheet: chapter 2, System description; Run on a real ESP32-C3 Super Mini on 14 December 2026; Run on a real RP2040-Zero on 14 December 2026.*
- **The memory map: everything has an address** (7 min, written). Every byte the processor can reach has a number. A sketch prints the addresses of four of its own things, and the first figures say whether each lives in flash or in RAM. *Draws on: The Embedded Rust Book: Memory Mapped Registers; The Embedonomicon: Memory layout; ESP32-C3 Technical Reference Manual: System and Memory; RP2040 Datasheet: section 2.2, Address map; Run on a real ESP32-C3 Super Mini on 14 December 2026; Run on a real RP2040-Zero on 14 December 2026.*
- **A register is a row of switches** (7 min, written). A register is thirty-two switches at one address. A sketch reads the row that drives the pins, and one switch in it follows a pin as the libraries drive it high and low. *Draws on: The Embedded Rust Book: Memory Mapped Registers; Discovery: Registers; ESP32-C3 Technical Reference Manual: IO MUX and GPIO Matrix, register GPIO_OUT_REG; RP2040 Datasheet: section 2.3.1.7, SIO registers, GPIO_OUT; Run on a real ESP32-C3 Super Mini on 14 December 2026; Run on a real RP2040-Zero on 14 December 2026.*
- **Setting, clearing and toggling one bit** (7 min, written). The four moves on a register: set a bit, clear it, flip it, and ask whether it is set. And why most chips have a row that sets and a row that clears. *Draws on: The Embedded Rust Book: Memory Mapped Registers; Discovery: Registers, and RTRM: reading the reference manual; The Rust Reference: Arithmetic and logical binary operators; ESP32-C3 Technical Reference Manual: GPIO_OUT_W1TS_REG and GPIO_OUT_W1TC_REG; Run on a real ESP32-C3 Super Mini on 14 December 2026; Run on a real RP2040-Zero on 14 December 2026.*
- **Blink with no HAL: writing to the address yourself** (8 min, written). The sketch drives a pin with its own hands: it writes a one into the row that sets and the row that clears, and reads the pins back to see that it worked. *Draws on: The Embedded Rust Book: Memory Mapped Registers; The Embedonomicon: the smallest no_std program; ESP32-C3 Technical Reference Manual: GPIO_OUT_REG, GPIO_OUT_W1TS_REG, GPIO_OUT_W1TC_REG; RP2040 Datasheet: section 2.3.1.7, SIO registers GPIO_OUT, GPIO_OUT_SET, GPIO_OUT_CLR; The crates esp32c3 0.34.0 and rp-pac 7.0.0, for the addresses; Run on a real ESP32-C3 Super Mini on 14 December 2026; Run on a real RP2040-Zero on 14 December 2026.*
- Why volatile: the compiler must not be clever here
- The peripheral access crate: registers with names
- From registers to a HAL: the same blink at three levels
- Singletons: why the chip's peripherals can be taken once
- The clock: what makes the chip tick, and how fast
- What happens before main: reset, the stack, .data and .bss
- The vector table
- The linker script and memory.x
- no_std and no_main, in full
- The panic handler: halt, print, or restart
- The stack, and what a stack overflow looks like on a chip
- A heap on a chip: when, and at what price
- Interrupts: the chip is tapped on the shoulder
- Writing an interrupt handler
- Critical sections: do not disturb
- Sharing a value with an interrupt: Mutex and RefCell
- Atomics: sharing a number without a lock
- Timers: counting ticks
- The watchdog: a timer that restarts a stuck chip
- Sleep: doing nothing, cheaply
- The bootloader, and what flashing really does
- Flash memory: pages, erasing, and wearing out
- Endianness: which byte comes first
- Typestate: wrong set-ups that will not compile
- What zero cost means: reading the machine code of a blink

## Pins, buses and parts, one by one

Each peripheral and each common module: how it works, the wiring, the sums, and a program that is built before it is shown. The order of impl Rust for ESP32 and of Discovery.

- **ADC: measuring a voltage** (8 min, written). A pin that reads not just high or low but how high: the converter, its range, and what its number means. *Draws on: impl Rust for ESP32: ADC; esp-hal 1.2.3: analog::adc; Espressif: ESP-IDF programming guide, ADC.*
- **A potentiometer as a knob** (7 min, written). A knob that sets how fast the light blinks: from a reading to a range of your own, with whole numbers. *Draws on: impl Rust for ESP32: ADC, potentiometer; esp-hal 1.2.3: analog::adc.*
- **A voltage divider, and reading a battery** (8 min, written). Two resistors bring a voltage that is too high down to what a pin may see, and a calibrated reading says how full the battery is. *Draws on: Practical Electronics for Inventors: voltage dividers; esp-hal 1.2.3: analog::adc; Espressif: ESP-IDF programming guide, ADC calibration.*
- **A light sensor (LDR)** (7 min, written). A resistor that changes with light, in a divider, and two limits that stop a light from flickering at dusk. *Draws on: impl Rust for ESP32: LDR; esp-hal 1.2.3: analog::adc.*
- **A thermistor: from resistance to temperature** (9 min, written). A resistor that changes with heat, the two sums that turn a voltage into degrees, and a library for the logarithm. *Draws on: impl Rust for ESP32: thermistor; Vishay: NTC thermistors, the B parameter equation; docs.rs: micromath 2.1.0.*
- **A joystick** (6 min, written). Two potentiometers and a button under one stick: two readings, a middle at zero, and numbers that can be negative. *Draws on: impl Rust for ESP32: joystick; esp-hal 1.2.3: analog::adc.*
- **Soil moisture: a reading you calibrate yourself** (7 min, written). A sensor that only makes sense once you have measured dry and wet with it yourself, and a number kept inside its range. *Draws on: DFRobot: capacitive soil moisture sensor, product wiki; esp-hal 1.2.3: analog::adc; The Rust Programming Language, 3.2: Data Types.*
- **A gas sensor (MQ-2): warming up, and a threshold** (8 min, written). A sensor with a heater in it: why it must warm up, why clean air is measured and not assumed, and what such a part cannot tell you. *Draws on: Hanwei: MQ-2 datasheet; esp-hal 1.2.3: analog::adc; Random Nerd Tutorials: MQ-2 gas sensor.*
- **An LED of your own: the resistor, worked out** (7 min, written). An LED on the breadboard, the sum for its resistor, and why its direction and its wiring decide what the code says. *Draws on: Practical Electronics for Inventors: LEDs; impl Rust for ESP32: external LED; esp-hal 1.2.3: gpio.*
- **Debouncing: one press is many** (8 min, written). Why one press of a button looks like five to a chip, and a few lines that count it as one. *Draws on: Jack Ganssle: A Guide to Debouncing; impl Rust for ESP32: button; esp-hal 1.2.3: gpio.*
- **A button by interrupt** (10 min, written). The chip tells the program that the button went down, instead of the program asking again and again. *Draws on: esp-hal 1.2 examples: gpio interrupt; The Embedded Rust Book, 2.4: Concurrency; impl Rust for ESP32: interrupts.*
- **PWM: a pin that is on part of the time** (7 min, written). How a pin that is only ever on or off dims a light and slows a motor: rounds, and the share of each that is on. *Draws on: impl Rust for ESP32: PWM; Discovery: PWM; esp-hal 1.2.3: gpio.*
- **Fading an LED** (8 min, written). The hardware of the chip that makes PWM by itself: a timer, a channel, a duty, and a light that breathes. *Draws on: impl Rust for ESP32: LEDC; esp-hal 1.2.3: ledc; Espressif: ESP-IDF programming guide, LED control.*
- **Colors: an RGB LED** (7 min, written). Three LEDs in one case and three channels of PWM: any color as three numbers. *Draws on: impl Rust for ESP32: RGB LED; esp-hal 1.2.3: ledc.*
- **A buzzer, notes and a tune** (8 min, written). Sound as a pin switched at the right speed: frequency, the length of a wave, and a tune kept in an array. *Draws on: impl Rust for ESP32: buzzer; Discovery: the speaker; esp-hal 1.2.3: gpio.*
- **A servo: position from pulse width** (9 min, written). A motor that goes to an angle and holds it, told by the width of a pulse fifty times a second. *Draws on: impl Rust for ESP32: servo; esp-hal 1.2.3: ledc; Tower Pro: SG90 datasheet.*
- **A DC motor through an H-bridge** (8 min, written). Four switches around a motor: both directions from two pins, speed from a third, and a supply of its own. *Draws on: impl Rust for ESP32: DC motor; STMicroelectronics: L298 datasheet; esp-hal 1.2.3: ledc.*
- **A stepper motor** (9 min, written). A motor that moves by exact small steps: the order of its coils, an array of pins, and counting instead of measuring. *Draws on: impl Rust for ESP32: stepper motor; Kiatronics: 28BYJ-48 datasheet; esp-hal 1.2.3: gpio.*
- **A relay, and the diode across its coil** (7 min, written). A switch worked by a magnet: what stands between a pin and a coil, and a level that means on. *Draws on: Practical Electronics for Inventors: relays; impl Rust for ESP32: relay; esp-hal 1.2.3: gpio.*
- **A PIR motion sensor** (6 min, written). A sensor that notices warm things moving: one wire to read, and acting on the change and not on the level. *Draws on: impl Rust for ESP32: PIR sensor; Adafruit: PIR motion sensor guide; esp-hal 1.2.3: gpio.*
- **An ultrasonic distance sensor (HC-SR04)** (9 min, written). Distance from the time of an echo: a clock, waits that give up, a result that may be missing, and one sum. *Draws on: impl Rust for ESP32: ultrasonic sensor; Elecfreaks: HC-SR04 datasheet; esp-hal 1.2.3: time::Instant.*
- **A rotary encoder** (7 min, written). A knob with no end: two switches that close one after the other, and a count that can go below zero. *Draws on: impl Rust for ESP32: rotary encoder; esp-hal 1.2.3: gpio.*
- **Switches of other kinds: reed, tilt, hall and touch** (7 min, written). Sensors that are only switches which something other than a finger closes, and the pull that each one needs. *Draws on: SparkFun: reed switch hookup guide; Tontek: TTP223 datasheet; esp-hal 1.2.3: gpio.*
- **Modules with a threshold: flame, obstacle, line, sound and rain** (8 min, written). The family of cheap sensor boards with a blue screw: what the comparator on them does, and timing how long they see something. *Draws on: Texas Instruments: LM393 datasheet; Random Nerd Tutorials: guides for the KY sensor modules; esp-hal 1.2.3: time::Instant.*
- **A DHT22, and why its timing is hard** (11 min, written). Temperature and humidity over one wire with no clock: a pin that only pulls low, pulses measured in microseconds, and a sum that catches a misread bit. *Draws on: Aosong: DHT22 (AM2302) datasheet; Rust Embedded Drivers book: a driver for the DHT22; esp-hal 1.2.3: gpio::Flex.*
- **A four-digit display (TM1637)** (8 min, written). Seven strokes a figure, a table of patterns, and a two-wire protocol sent by hand. *Draws on: Titan Micro: TM1637 datasheet; esp-hal 1.2.3: gpio::Flex.*
- **More outputs with a shift register (74HC595)** (8 min, written). Eight outputs from three pins: bits that march along a row, and a latch that shows them all at once. *Draws on: Texas Instruments: SN74HC595 datasheet; impl Rust for ESP32: shift register; esp-hal 1.2.3: gpio.*
- **A keypad: rows and columns** (9 min, written). Many keys on few pins: a grid, asked one row at a time. *Draws on: impl Rust for ESP32: keypad; esp-hal 1.2.3: gpio.*
- **1-Wire: a DS18B20 thermometer** (11 min, written). A protocol written out bit by bit: reset, write, read, commands, and a check on what came back. *Draws on: Analog Devices: DS18B20 datasheet; Analog Devices: application note 126, 1-Wire in software; esp-hal 1.2.3: gpio::Flex.*
- **A load cell and the HX711: weighing** (9 min, written). A change too small for a pin, fetched bit by bit from a chip that measures it: clocking data in, a sign in 24 bits, tare and scale. *Draws on: Avia Semiconductor: HX711 datasheet; SparkFun: load cell amplifier HX711 hookup guide; esp-hal 1.2.3: gpio.*
- **An infrared remote: receiving a code** (8 min, written). The flashes of a TV remote, timed and taken apart into the number of the key. *Draws on: Vishay: TSOP382 datasheet; SB-Projects: the NEC infrared protocol; esp-hal 1.2.3: time::Instant.*
- **I2C: two wires, many devices** (9 min, written). The bus most sensors speak: a data wire, a clock wire, an address for each device, and a first device read over it. *Draws on: impl Rust for ESP32: I2C; NXP: UM10204, the I2C-bus specification; esp-hal 1.2.3: i2c::master; ROHM: BH1750FVI datasheet.*
- **Scanning the I2C bus** (6 min, written). The first thing to do with any new I2C part: ask every address, and see who answers. *Draws on: impl Rust for ESP32: I2C scanner; esp-hal 1.2.3: i2c::master.*
- **Reading a register of a sensor** (8 min, written). How nearly every I2C part is used: numbered registers, write to say which, read to get it, and the datasheet as the map. *Draws on: Rust Embedded Drivers book: reading a datasheet; InvenSense: MPU-6000 and MPU-6050 register map; esp-hal 1.2.3: i2c::master.*
- **Temperature, humidity and pressure (BME280)** (7 min, written). A sensor whose sums fill pages of datasheet, read in three lines with a crate somebody else wrote. *Draws on: Bosch Sensortec: BME280 datasheet; docs.rs: bme280 0.5.1; esp-hal 1.2.3: i2c::master.*
- **Twenty bits in three bytes (AHT20)** (7 min, written). A cheap sensor that packs two readings of twenty bits into five bytes, and the shifts and masks that take them apart. *Draws on: Aosong: AHT20 datasheet; The Rust Reference: arithmetic and logical binary operators; esp-hal 1.2.3: i2c::master.*
- **An accelerometer and gyroscope (MPU-6050)** (8 min, written). Which way is down and how fast the board turns: fourteen bytes read in one go, and steps turned into units. *Draws on: InvenSense: MPU-6000 and MPU-6050 product specification; impl Rust for ESP32: MPU-6050; esp-hal 1.2.3: i2c::master.*
- **A real-time clock (DS3231)** (8 min, written). A chip that keeps the date and time on a coin cell, numbers kept as decimal figures, and setting it once. *Draws on: Analog Devices: DS3231 datasheet; impl Rust for ESP32: RTC; esp-hal 1.2.3: i2c::master.*
- **An OLED display (SSD1306): text** (9 min, written). A small screen on two wires: a picture kept in memory, letters drawn on it, and a number made into text. *Draws on: docs.rs: ssd1306 0.10.0; docs.rs: embedded-graphics 0.8.1; impl Rust for ESP32: OLED.*
- **An OLED display: drawing with embedded-graphics** (8 min, written). Shapes with styles, and a ball that bounces: a picture drawn again many times a second. *Draws on: docs.rs: embedded-graphics 0.8.1, primitives; docs.rs: ssd1306 0.10.0.*
- **A character LCD through an I2C backpack** (10 min, written). Two lines of sixteen letters: half bytes, a pulse to say now, and a struct that hides it all behind print. *Draws on: Hitachi: HD44780U datasheet; NXP: PCF8574 datasheet; impl Rust for ESP32: LCD.*
- **Temperature and humidity, with a check (SHT31)** (8 min, written). A sensor that adds a check byte to every number it sends, and how a program uses it to throw away a damaged reading. *Draws on: Sensirion: SHT3x-DIS datasheet; esp-hal 1.2.3: i2c::master.*
- **Current and power (INA219)** (7 min, written). How much a circuit draws: a tiny resistor in its supply, the voltage across it, and the law that joins them. *Draws on: Texas Instruments: INA219 datasheet; Adafruit: INA219 current sensor breakout; esp-hal 1.2.3: i2c::master.*
- **A sixteen-bit converter (ADS1115)** (8 min, written). Four voltages measured sixteen times more finely than the chip can: settings packed into bits, and a range of its own. *Draws on: Texas Instruments: ADS1115 datasheet; Adafruit: ADS1115 16-bit ADC breakout; esp-hal 1.2.3: i2c::master.*
- **More pins over I2C (PCF8574)** (7 min, written). Eight more pins for two wires: one byte for all of them, and bits that are outputs and inputs at once. *Draws on: NXP: PCF8574 datasheet; impl Rust for ESP32: I/O expander; esp-hal 1.2.3: i2c::master.*
- **A color sensor (TCS34725)** (7 min, written). Four light sensors behind colored filters: a bit that marks a command, and color as shares of the whole. *Draws on: ams: TCS3472 datasheet; Adafruit: TCS34725 RGB color sensor; esp-hal 1.2.3: i2c::master.*
- **A compass (QMC5883L)** (7 min, written). The magnetic field of the earth on two axes, and the angle between them: where north is. *Draws on: QST: QMC5883L datasheet; docs.rs: micromath 2.1.0; esp-hal 1.2.3: i2c::master.*
- **A thermometer that does not touch (MLX90614)** (7 min, written). Temperature from the heat glow of a thing: a function that may have no answer, and two answers looked at together. *Draws on: Melexis: MLX90614 datasheet; The Rust Programming Language, 9.2: Recoverable Errors with Result; esp-hal 1.2.3: i2c::master.*
- **Memory that survives: an EEPROM** (7 min, written). A number that is still there after the power was off: reading, writing, waiting, and wearing out. *Draws on: Microchip: AT24C32 datasheet; The Embedded Rust Book: memory; esp-hal 1.2.3: i2c::master.*
- **Carbon dioxide (SCD40)** (7 min, written). The number that says open a window: a slow sensor, three checked readings, and a match on ranges. *Draws on: Sensirion: SCD4x datasheet; Umweltbundesamt: health evaluation of carbon dioxide in indoor air; esp-hal 1.2.3: i2c::master.*
- **SPI: four wires, fast** (8 min, written). The other common bus: a clock, a wire each way, and a chip select for every device. Read with a thermocouple. *Draws on: impl Rust for ESP32: SPI; Analog Devices: MAX6675 datasheet; esp-hal 1.2.3: spi::master.*
- **SPI loopback: talking to yourself** (6 min, written). A bus tested with one wire and no device: what goes out comes back, because SPI always does both at once. *Draws on: esp-hal 1.2.3: examples, spi_loopback; esp-hal 1.2.3: spi::master.*
- **An LED matrix (MAX7219)** (8 min, written). Sixty-four LEDs behind one chip: registers over SPI, pictures as rows of bits, and a driver in a dozen lines. *Draws on: Analog Devices: MAX7219 datasheet; Rust Embedded Drivers book: a driver for the MAX7219; esp-hal 1.2.3: spi::master.*
- **An RFID reader (RC522): reading a card** (10 min, written). A card with no battery says its number: a reader with sixty registers, a conversation in two steps, and a test that needs no card. *Draws on: NXP: MFRC522 datasheet; NXP: MIFARE Classic EV1 1K datasheet; ISO/IEC 14443-3: initialization and anticollision; esp-hal 1.2.3: spi::master.*
- **UART: two wires, one byte at a time** (8 min, written). The oldest way two devices talk: one wire each way, no clock, and a speed both sides must agree on. *Draws on: impl Rust for ESP32: UART; Discovery: serial communication; esp-hal 1.2.3: uart.*
- **A serial echo, and reading a line** (8 min, written). Bytes arrive one at a time and never as whole messages: gathering them into a line, with a buffer of fixed size. *Draws on: impl Rust for ESP32: UART; docs.rs: heapless 0.9.4; esp-hal 1.2.3: uart.*
- **Talking to a GPS module (NMEA)** (9 min, written). A module that sends its position as lines of text: taking a line apart at its commas, and turning text into numbers. *Draws on: u-blox: NEO-6 receiver description, NMEA protocol; NMEA 0183: the GGA sentence; The Rust Programming Language, 13.2: Iterators.*
- **Dust in the air (PMS5003)** (8 min, written). A sensor that reports in frames of bytes and not in text: finding where a frame starts, and checking it before believing it. *Draws on: Plantower: PMS5003 data manual; World Health Organization: global air quality guidelines 2021; esp-hal 1.2.3: uart.*
- **A question and an answer over serial (MH-Z19)** (7 min, written). A sensor that speaks only when asked: nine bytes out, nine bytes back, and a check byte on both. *Draws on: Winsen: MH-Z19B user manual; esp-hal 1.2.3: uart.*
- An SD card: reading and writing files
- A color display (ST7789) with mipidsi
- RFID: MIFARE memory and access
- Addressable LEDs (WS2812)
- An infrared remote: receiving and sending
- I2S: sound in and out
- CAN: the bus of cars and machines
- USB: the board as a serial device
- USB: the board as a keyboard
- DMA: moving data without the processor
- An e-paper display
- LoRa with an SX1278 (Ra-02): two boards, kilometers apart

## The ESP32 and the internet of things

From the first pin to a device on the internet: Wi-Fi, web servers, WebSockets, MQTT, ESP-NOW, Bluetooth, sleep, updates over the air. The examples of esp-hal, each as a lesson.

- **A button, and why pressed reads as low** (7 min, written). Reading a pin: inputs, the pull-up resistor inside the chip, and a light that follows a button. *Draws on: impl Rust for Pico: Button, Pull Up and Down; Discovery: Inputs and Outputs, Polling; esp-hal 1.2.3: examples/interrupt/gpio.*
- **Two things at once** (9 min, written). Why a delay stops everything, and how async tasks let a chip with one processor do several jobs. *Draws on: The Embassy Book: A basic Embassy application; The Rust on ESP Book: Async; esp-hal 1.2.3: examples/async/embassy_hello_world; impl Rust for ESP32: ESP RTOS (Embassy).*
- **Boards that talk with no router: ESP-NOW** (10 min, written). Two boards send each other messages directly by radio, with no network, no password and no internet. *Draws on: esp-hal 1.2.3: examples/esp-now/embassy_esp_now; Espressif: ESP-NOW protocol documentation; esp-radio 1.0.0-beta.1: esp_now module.*
- **Joining Wi-Fi** (11 min, written). The board joins your network as a phone does, and gets an address: the first step of every internet project. *Draws on: esp-hal 1.2.3: examples/wifi/embassy_dhcp; impl Rust for ESP32: Wi-Fi, Station Mode; Espressif no_std training: Wi-Fi connectivity; embassy-net 0.9 documentation.*
- **The ESP32 family: which chip has what** (8 min, written). The first ESP32, the S2, S3, C3, C6 and their relatives: what each can do, and how to choose one. *Draws on: Espressif product selector and datasheets: ESP32, ESP32-S2, ESP32-S3, ESP32-C3, ESP32-C6, ESP32-H2; The Rust on ESP Book: Overview of development approaches.*
- **Pins that are not free: strapping, flash, input-only, ADC2 with Wi-Fi** (9 min, written). Which pins the chip needs for itself, which decide how it starts, and which can do less than the others. *Draws on: Espressif datasheets: ESP32 and ESP32-C3, pin definitions and strapping pins; Espressif ESP-IDF Programming Guide: GPIO and ADC restrictions.*
- **The ADC of an ESP32: attenuation, and why readings bend** (9 min, written). How far to trust an analog reading: the range that really works on each chip, calibration, and averaging. *Draws on: Espressif ESP-IDF Programming Guide: Analog to Digital Converter, calibration; Espressif datasheets: ADC characteristics; esp-hal 1.2 documentation: analog::adc.*
- **Scanning for networks** (7 min, written). The board listens on every channel and lists the networks it can hear, with the strength of each. *Draws on: esp-radio 1.0 documentation: WifiController::scan_async; Espressif ESP-IDF Programming Guide: Wi-Fi scan.*
- **DNS: from a name to an address** (7 min, written). How a name such as example.com becomes the number a connection needs. *Draws on: embassy-net 0.9 documentation: Stack, tcp::TcpSocket, dns; RFC 1945 and RFC 9110: HTTP; RFC 1035: Domain names.*
- **TCP: a connection, by hand** (10 min, written). A socket, a connect, and why writing and reading both have to be done in a loop. *Draws on: embassy-net 0.9 documentation: Stack, tcp::TcpSocket, dns; RFC 1945 and RFC 9110: HTTP; RFC 1035: Domain names.*
- **HTTP, read as text: a GET request by hand** (9 min, written). The language of the web is plain text. A request is a few lines, and so is the start of every answer. *Draws on: embassy-net 0.9 documentation: Stack, tcp::TcpSocket, dns; RFC 1945 and RFC 9110: HTTP; RFC 1035: Domain names.*
- **A web server: the board serves a page** (9 min, written). The board waits for a browser on your network, and answers it with a page made at that moment. *Draws on: embassy-net 0.9 documentation: Stack, tcp::TcpSocket, dns; RFC 1945 and RFC 9110: HTTP; RFC 1035: Domain names; esp-hal examples: wifi embassy access point and server.*
- **A web server: switching an LED from a phone** (8 min, written). Two links on a page, and the path of each request tells the board what to do. *Draws on: embassy-net 0.9 documentation: Stack, tcp::TcpSocket, dns; RFC 1945 and RFC 9110: HTTP; RFC 1035: Domain names.*
- **UDP: messages with no connection** (8 min, written). Short messages sent to an address, or to everybody at once, with no connection and no promises. *Draws on: embassy-net 0.9 documentation: udp::UdpSocket; RFC 768: User Datagram Protocol.*
- **The time, from the internet (SNTP)** (10 min, written). One question of 48 bytes to a time server, and the board knows the date and the time of day. *Draws on: RFC 4330: Simple Network Time Protocol; embassy-net 0.9 documentation: udp::UdpSocket; Howard Hinnant: chrono-Compatible Low-Level Date Algorithms.*
- **MQTT: brokers, topics, publish and subscribe** (7 min, written). The post office of the internet of things: how a sensor and a phone reach each other without ever connecting to each other. *Draws on: MQTT Version 3.1.1, OASIS Standard; HiveMQ: MQTT Essentials.*
- **MQTT: a sensor that reports** (11 min, written). The board connects to a broker and publishes a reading every ten seconds, with each packet built by hand. *Draws on: MQTT Version 3.1.1, OASIS Standard: CONNECT, CONNACK, PUBLISH, SUBSCRIBE, PINGREQ; embassy-net 0.9 documentation: tcp::TcpSocket.*
- **MQTT: a light that listens** (11 min, written). The board subscribes to a topic, reads the packets that arrive, and switches its light when one says on or off. *Draws on: MQTT Version 3.1.1, OASIS Standard: CONNECT, CONNACK, PUBLISH, SUBSCRIBE, PINGREQ; embassy-net 0.9 documentation: tcp::TcpSocket.*
- **ESP-NOW: to one board only** (8 min, written). A message to one address, and how the sender learns that it arrived. *Draws on: esp-radio 1.0 documentation: esp_now; Espressif ESP-IDF Programming Guide: ESP-NOW.*
- **ESP-NOW: many sensors, one receiver** (10 min, written). A small report with a fixed layout in bytes, sent by any number of boards and read by one. *Draws on: esp-radio 1.0 documentation: esp_now; Espressif ESP-IDF Programming Guide: ESP-NOW.*
- **Deep sleep, and what wakes the chip** (10 min, written). Nearly everything switched off, a timer to wake up, the little memory that survives, and the sum that tells how long a battery lasts. *Draws on: esp-hal 1.2 documentation: rtc_cntl::sleep; Espressif ESP-IDF Programming Guide: Sleep Modes; Espressif datasheets: current consumption.*
- Download mode, BOOT and EN: how a program gets in
- LEDC: the ESP32's own PWM
- MCPWM: PWM for motors
- Touch pins
- The chip's own temperature sensor
- RMT: precise pulses, for LEDs and remotes
- The second core
- A fixed address instead of DHCP
- The board as an access point
- Access point and station at once
- A captive portal: setting the password from a phone
- An HTTP client: fetching a page
- JSON on a chip
- HTTPS: TLS, certificates, and the memory it costs
- Calling a web API: the weather, on a display
- A web server: forms and a small REST API
- A web page kept in flash
- Server-sent events: the page updates itself
- WebSocket: a line that stays open
- WebSocket: a live graph of a sensor in a browser
- A WebSocket client
- MQTT with TLS, and a last will
- Home Assistant finds your device
- mDNS: reaching the board by name
- OTA: updating a device over Wi-Fi
- Partitions: how the flash is divided
- Keeping settings: storage that survives a restart
- ESP-NOW: both ways, and knowing it arrived
- ESP-NOW: a remote control
- ESP-NOW: encrypted
- ESP-NOW: long range mode
- ESP-NOW beside Wi-Fi: a gateway to the internet
- Bluetooth LE: what it is, GAP and GATT
- BLE: advertising
- BLE: a GATT server with a battery service
- BLE: notifying a phone
- BLE: an app on your phone as the client
- BLE: scanning for other devices
- BLE: pairing and bonding
- Wi-Fi and Bluetooth at the same time
- Light sleep
- A sensor that runs a year on a battery
- The low-power core
- Measuring current, and where it goes
- I2S: a microphone
- I2S: playing sound
- A camera (OV2640)
- A display with a touch screen
- An SD card as a data logger
- TWAI: CAN on the ESP32
- USB on the S2 and S3
- Thread and Zigbee: the 802.15.4 radio of the C6 and H2
- Matter
- LoRa and LoRaWAN
- GPS: where am I
- The std way: esp-idf-svc, and when to choose it
- std: an HTTP server and MQTT with the C framework underneath
- Secure boot and flash encryption
- Brownouts, watchdogs and a device that recovers
- Project: a weather station
- Project: a door sensor that sleeps
- Project: a web dashboard for a room
- Project: boards that chat
- Project: a remote-controlled car

## Async and Embassy

How one small processor does many things: futures, executors, tasks, and the ways tasks share. The Embassy Book and RTIC by example.

- **What a future is** (9 min, written). An async function hands back a job that has not begun. Awaiting it is what does the work. *Draws on: The Embassy Book: Embassy executor; Asynchronous Programming in Rust: Futures; The Rust Programming Language, 17.1: Futures and the Async Syntax.*
- **Timers and tickers** (8 min, written). Two ways to wait: for a while from now, or until the next beat. Only one of them keeps time. *Draws on: embassy-time documentation: Timer, Ticker, Instant; The Embassy Book: Time-keeping.*
- **Timeouts** (7 min, written). Every wait for the outside world should have an end. with_timeout gives it one. *Draws on: embassy-time documentation: with_timeout; The Embassy Book: Time-keeping.*
- **Channels: tasks that send each other values** (10 min, written). A queue between tasks: small tasks that watch one thing each, and one task that decides. *Draws on: embassy-sync documentation: channel::Channel; The Embassy Book: Sharing peripherals between tasks.*
- **Signals** (7 min, written). A place for one value, where a new one replaces the old: for readings, settings and requests to stop. *Draws on: embassy-sync documentation: signal::Signal; The Embassy Book: Sharing peripherals between tasks.*
- **Async pins: wait for the edge** (7 min, written). A button read with one awaited line: it reads like asking, and underneath it is an interrupt. *Draws on: esp-hal 1.2 documentation: gpio::Input (wait_for_falling_edge); embedded-hal-async documentation: digital::Wait.*
- **join and select: waiting for several things** (9 min, written). join waits until two jobs are both done. select goes on with whichever is done first, and drops the other. *Draws on: embassy-futures documentation: join, select; The Embassy Book: Embassy executor.*
- **A mutex that waits** (9 min, written). A lock between tasks that may be held across a wait, while every other task goes on running. *Draws on: embassy-sync documentation: mutex::Mutex; The Embassy Book: Sharing peripherals between tasks.*
- **Blocking in an async task: the mistake, and how it shows** (8 min, written). Tasks change over only at an await. One wait that does not give way freezes all the others. *Draws on: The Embassy Book: Frequently Asked Questions; Asynchronous Programming in Rust: Executors and blocking; embassy-time documentation: Timer.*
- The executor: who runs the tasks
- Publish and subscribe inside the chip
- Async UART, I2C and SPI
- Sharing a bus between drivers
- Sharing a peripheral between tasks
- How large is a task: the arena
- Priorities: more than one executor
- Interrupts under async
- From registers to async: the same blink at five levels
- embassy-net, in depth
- embassy-usb
- Async on two cores
- RTIC: the other way, with priorities checked by the compiler
- RTIC: resources and locks
- RTIC and Embassy side by side
- Writing an async driver

## Board by board

The same first steps on each family, and what is special about it: the Uno and ATtiny85, the Pico, the STM32 pills, the micro:bit, and the PIC32. Each shelf opens when Liyab can build for the board.

- **Which chips Rust can program** (7 min, written). Where each family of microcontrollers stands with Rust, which ones it cannot reach, and why a library alone would not change that. *Draws on: docs/CHIPS.md; The Rust platform support list; awesome-embedded-rust.*
- **The RP2040: the Pico and the RP2040-Zero** (6 min, written). The chip of the Raspberry Pi Pico, what is special about it, and the colored light of the RP2040-Zero. *Draws on: Raspberry Pi: RP2040 datasheet; Waveshare: RP2040-Zero; The embassy-rp documentation.*
- **Uploading to a board that is a drive** (5 min, written). How a Pico takes a program: the BOOT button, the drive that appears, the UF2 file, and what to do when no drive shows up. *Draws on: Raspberry Pi: getting started with Pico; Microsoft: the UF2 file format.*
- **One sketch, two boards** (5 min, written). The same sketch built for an ESP32 and for a Pico, and the rule that makes it possible. *Draws on: crates/liyab-core/kit/src/lib.rs; The embedded-hal documentation.*
- **The RP2040 without the kit** (7 min, written). A blink and two tasks with embassy-rp itself: what is under the kit on this chip, and what await gives you. *Draws on: The embassy book; The embassy-rp documentation.*
- **The STM32: the Blue Pill and the Black Pill** (6 min, written). Two cheap boards with chips of the largest family there is: how their pins are named, where their text goes, and what Liyab can and cannot do for them yet. *Draws on: STMicroelectronics: STM32F103x8 datasheet; STMicroelectronics: STM32F411xC/E datasheet; The embassy-stm32 documentation.*
- Arduino Uno in Rust: what is different from a sketch in C
- Uno: blink and serial
- Uno: analog in, PWM out
- Uno: timers, and counting milliseconds yourself
- Uno: interrupts
- Uno: EEPROM
- Uno: I2C and SPI
- Uno: 2 kB of RAM, and living in it
- ATtiny85: eight legs
- ATtiny85: getting a program in with a USBasp or an Arduino as programmer
- ATtiny85: blink and PWM
- ATtiny85: sleep, and microamps
- Digispark: an ATtiny85 on USB
- Pico: blink, button, ADC
- Pico: PIO, pins that are small machines
- Pico: WS2812 with PIO
- Pico: two cores
- Pico: USB serial
- Pico W: Wi-Fi
- Pico 2: what is new, and its RISC-V cores
- A debug probe: stepping through a program
- Blue Pill: the ST-Link and the two jumpers
- STM32: the clock tree
- STM32: timers in depth
- STM32: ADC with DMA
- STM32: CAN
- STM32: USB
- Black Pill: programming over USB with DFU
- micro:bit: the LED matrix
- micro:bit: buttons and the speaker
- micro:bit: a compass
- micro:bit: a snake game
- nRF52840: Bluetooth LE with TrouBLE
- PIC32MX in Rust: what it takes
- PIC32MX: blink and UART
- The Arduino Uno R4, the Teensy, the CH32: where they stand
- Choosing a chip for a product

## Tools, and finding what is wrong

The compiler's messages, the project Liyab writes for you, and the instruments: probe-rs, RTT, defmt, the debugger, tests, simulators.

- Reading a compiler error from top to bottom
- The ten errors you will meet most
- Warnings: what they are for
- What Liyab writes for you: Cargo.toml
- What Liyab writes for you: the target, the linker script, build.rs
- Leaving Liyab: the same project with cargo in a terminal
- Crates and versions: why an example from last year does not build
- Features of a crate
- probe-rs: a debug probe on the chip
- RTT: printing with no serial port
- defmt: logging that costs almost nothing
- Breakpoints and stepping
- Reading a backtrace
- A logic analyser: seeing the wires
- How large is my program, and why
- Making a program smaller
- Testing on the PC what runs on the chip
- Tests on the chip itself
- A pretend board for tests: embedded-hal-mock
- Simulators: running with no board
- Finding a fault that comes once a day
- Formatting and Clippy

## Writing drivers and libraries

From a datasheet to a crate that works on every chip. The method of the Rust Embedded Drivers book.

- embedded-hal: the traits every HAL speaks
- Reading a datasheet
- A driver for a DHT22, from its timing diagram
- Errors of a driver
- A driver for a MAX7219: registers over SPI
- A driver for a DS3231: time over I2C
- A driver that anybody can draw on: DrawTarget
- Testing a driver with no hardware
- An async driver
- Sharing a bus: embedded-hal-bus
- A crate of your own: structure and documentation
- Publishing a crate
- Using a C library from Rust
- A small protocol of your own, with postcard
- A command line over serial

## Mastery

What the people who write the HALs know: the Embedonomicon, start-up code, bootloaders, real-time guarantees, safety.

- The smallest no_std program, from an empty file
- Memory layout: writing a linker script
- Start-up code: your own reset handler
- Exceptions and fault handlers
- A custom target
- svd2rust: making a peripheral access crate
- Writing a HAL for a peripheral
- Typestate in depth
- Global singletons, done soundly
- DMA, safely
- A bootloader
- Firmware updates that cannot brick a device
- A file system on flash
- Wear leveling
- Power: from milliamps to microamps
- Real time: latency, jitter, and proving a deadline
- Priority inversion
- Lock-free queues
- unsafe: the rules for writing it soundly
- Miri and other ways to check unsafe code
- Assembly in Rust
- Reading the machine code the compiler makes
- Security: keys, secure boot, and updates you can trust
- Rust in safety-critical work: Ferrocene and the standards
- Operating systems in Rust: Tock, Hubris, Ariel OS
- From a prototype to a product: versions, provisioning, the test at the factory
