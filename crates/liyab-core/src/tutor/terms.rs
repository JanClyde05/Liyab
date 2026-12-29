//! Round 22: the words of a first course that no note is about.
//!
//! "What is an actuator?", "series or parallel?", "what is the difference between NPN and PNP?" are asked in every first
//! year. The questions that a language model wrote for the bank come from people with a board on the table, and hardly
//! ask them: the gap was found by asking her for 204 words of a glossary and 89 pairs of things, one after
//! the other. She had a note to say for 156 of the words, and for 47 of the pairs. The others stand here, each with two or three
//! sentences and the note that goes on from there. What has a note of its own is not in this list.
//!
//! Only a question that asks for the word and nothing else is answered here: "what is a fuse", "fuse meaning", "how
//! does a fuse work". "Which fuse do I need" is a question for the notes.

use super::*;

/// The ways to write it, with a bar between them and the one that is shown first, what she says, and the note that goes on.
const TERMS: &[(&str, &str, &str)] = &[
    // Round 27: what people type into a search box and no note was about.
    ("Clock speed|clock rate|clock frequency|processor speed|cpu speed", "The clock speed is how many ticks a second a processor lives by. An Arduino Uno has 16 million of them, and an ESP32-C3 160 million. Each tick does one small step, so more ticks mean more work in the same time, and more current and heat as well.", "clock-speed"),
    ("Oscillator|crystal|crystal oscillator|quartz|quartz crystal|xtal", "An oscillator gives the chip its beat. It is a crystal that swings millions of times a second, or a small circuit inside the chip. With a crystal the time is right to a second or two a day, and a radio or USB needs that. Without one a chip still runs, only less exactly.", "clock"),
    ("Series circuit|series connection|resistors in series|resistors work in series|resistors work in a series circuit|in series", "In series the parts share one way, so the same current flows through each of them. Resistors add up: 100 and 220 ohms make 320. LEDs in series each keep their 2 volts for themselves, so three red ones want more than 6 volts.", "ohms-law"),
    ("Parallel circuit|parallel connection|resistors in parallel|resistors work in parallel|resistors work in a parallel circuit|in parallel", "In parallel each part has a way of its own, so all have the full voltage and the currents add up. Two equal resistors side by side are half of one: two of 220 ohms make 110. Parts on a board are mostly wired so, each between plus and ground.", "ohms-law"),
    ("FPU|floating point unit|hardware floating point", "An FPU is the part of a processor that reckons with fractions. Without one a library does it, many times slower. The first ESP32, the S3 and the STM32F411 have one for f32. The C3, the C6, the RP2040 and the Blue Pill have none, so whole numbers are quicker there.", "floats"),
    ("ALU|arithmetic logic unit", "The ALU is the part of a processor that reckons. It adds, subtracts, compares and puts bits together, mostly two numbers at a time, which the registers hand to it. Everything else that a program does is built out of such steps.", "registers"),
    ("touch screen|touchscreen|resistive touch screen|capacitive touch screen|touch display|touch screen display|tft touch screen|xpt2046", "A touch screen is a display with a part on top that feels a finger. On the cheap ones that is a chip named XPT2046: it shares the SPI wires of the display, has a CS of its own, and gives two raw numbers that you bring to the size of the picture.", "draw-target"),
    ("capacitor code|capacitor codes|104 capacitor|capacitor code 104|capacitor 104|103 capacitor|capacitor code 103|capacitor marking|capacitor markings", "Three digits on a small capacitor are its size in picofarads: two digits and then the number of zeros. So 104 is 100,000 picofarads, which is 100 nanofarads, the usual one beside a chip. 103 is 10 nanofarads, and 22 alone is 22 picofarads.", "decoupling"),
    ("sensor wire colors|sensor cable color code|3 wire sensor color code|sensor color code|sensor wire color code|sensor wire color|3 wire sensor wiring colors", "On small modules red is plus, black is ground, and the third one is the signal. A servo has brown for ground and orange for its signal. Industrial sensors on a cable are another matter: brown is plus, blue is minus and black is the signal. Read the label first.", "wire-a-sensor"),
    ("STM32Cube|stm32cubemx|stm32 cube mx|cubemx|stm32cubeide|stm32 cube ide|stm32 cube|stm32cubeprogrammer|stm32 cube programmer|cube ide", "STM32Cube is the set of free programs of ST. CubeMX shows the chip, lets you choose what each pin does, and writes the beginning of a program in C. CubeIDE is where you write and debug it, and CubeProgrammer puts a finished file on the chip. For Rust you need none of the three.", "st-link"),
    ("Modbus|modbus rtu|modbus tcp|modbus protocol|modbus rs485", "Modbus is an old and simple language of machines: one asks for the numbers in another one's table, and that one answers. It mostly runs over two wires of RS485, and as Modbus TCP over a network. Meters for power, pumps and heaters speak it. In Rust the crate rmodbus knows it.", "how-serial-module"),
    ("RS485|rs 485|max485|rs485 communication|rs485 protocol", "RS485 is a serial port made for long wires: what counts is the voltage between two of them, so it reaches a kilometer and bears noise. A small module such as the MAX485 stands between the board and the wires, and one pin says whether it speaks or listens. Take one for 3.3 volts.", "how-serial-module"),
    ("RS232|rs 232|max3232|max232|db9", "RS232 is the serial port of old computers and of many machines, with 3 to 15 volts both ways, and turned round. It destroys a pin of a board, so a module such as the MAX3232 has to stand between them. After that it is an ordinary serial port.", "how-serial-module"),
    ("Ethernet module|ethernet|ethernet shield|w5500|enc28j60|lan8720|wired network|wired ethernet", "An Ethernet module joins a board to the network with a cable, which is steadier than Wi-Fi. The W5500 speaks SPI and does most of the work itself, and in Rust the crate embassy-net-wiznet drives it. After that it is a network like the one over Wi-Fi.", "tcp-udp"),
    ("Sensor fusion|fusion of sensors", "Sensor fusion puts two sensors together so that each covers the weakness of the other. A gyroscope is quick and drifts, an accelerometer is steady and shakes: mixed, they give a good angle. The simplest way takes 98 parts of the one and 2 of the other in each round.", "how-average"),
    ("WLED", "WLED is a finished program for the ESP32 that lights LED strips and is steered from a phone. You put it on the board from a web page and write no line. What you write here would take its place on the board, and it can be put back the same way.", "neopixel"),
    ("Nucleo board|nucleo|stm32 nucleo|nucleo stm32", "A Nucleo is a board of ST with an STM32 on it and the programmer built in, so it needs only a USB cable. There are dozens, one for nearly each chip. Liyab knows the Blue Pill and the Black Pill, and no Nucleo by its name yet.", "st-link"),
    ("Arduino Cloud|arduino iot cloud|arduino cloud iot", "Arduino Cloud is a service of Arduino: a board sends its values there, and you see them on a page or your phone. It is made for sketches in C++. From a sketch in here, MQTT or a page of its own does the same.", "mqtt-or-http"),
    ("Optiboot|optiboot bootloader", "Optiboot is the bootloader of the Arduino Uno: half a kilobyte that waits a moment after each start for a new sketch over the serial port. When nobody sends one, it starts yours.", "bootloader"),
    ("Monitor mode|promiscuous mode|wifi monitor mode|monitor mode wifi|wifi sniffer|packet sniffer|wifi sniffing", "In monitor mode a radio hears everything that is sent on its channel, and not only what is meant for it. It shows who talks, and not what, for that is encrypted. Use it on your own network only: listening to others is forbidden in most countries.", "wifi-scan"),
    ("Klipper", "Klipper is a program for 3D printers. It runs on a Raspberry Pi with Linux and works out all movements there, and a small board such as a Pico only makes the steps. So the Pico gets the part of Klipper for chips, and no sketch.", "raspberry-computer"),
    ("amplitude", "Amplitude is how far a signal swings from its middle. A loud tone has a large one, and a quiet tone a small one.", "see-signals"),
    ("period", "The period is how long one turn of something that repeats takes. It is one divided by the frequency: at 50 hertz a period lasts 20 milliseconds.", "duty-cycle"),
    ("frequency", "Frequency is how often something repeats in a second, and it is counted in hertz. A light that blinks at 2 hertz goes on twice every second.", "duty-cycle"),
    ("hertz|hz", "Hertz counts how often something happens in a second. 50 hertz are fifty times, a kilohertz is a thousand times, and a megahertz a million times.", "clock"),
    ("inductor|coil|choke|inductance", "An inductor is a coil of wire. It holds energy in its magnetic field and does not let the current change quickly. Motors and relays are coils too, and that is why they kick when they are switched off.", "flyback"),
    ("capacitor|capacitance", "A capacitor holds a small charge, like a bucket holds water. It fills and empties fast, so it evens out a supply that dips for a moment. Its size is counted in farads, and most are millionths of one.", "decoupling"),
    ("resistor", "A resistor lets only so much current through. The more ohms it has, the less flows. It protects an LED, and it holds a pin at high or low while nothing else does.", "resistor-size"),
    ("diode", "A diode lets current through in one direction only. It keeps a battery from being joined the wrong way round, and it catches the kick of a motor or a relay.", "flyback"),
    ("Zener diode|zener", "A Zener diode lets current through backwards above a set voltage and holds the voltage there. It is used to keep a voltage from getting too high.", "levels"),
    ("Schottky diode|schottky", "A Schottky diode loses only about 0.3 volts where an ordinary one loses 0.7. So it is taken where the supply itself flows through a diode.", "voltage-drop"),
    ("Op amp|opamp|operational amplifier", "An op amp is a chip that makes the difference between two voltages much larger. Two resistors set by how much. It lifts a weak signal, such as that of a microphone, to what an ADC can read.", "adc"),
    ("comparator", "A comparator compares two voltages and says with high or low which one is larger. On many sensor boards the small blue screw sets the voltage it compares with.", "threshold-modules"),
    ("boost converter|step up converter", "A boost converter makes a higher voltage out of a lower one, such as 5 volts out of a battery of 3.7. It takes in more current than it gives out.", "battery"),
    ("fuse", "A fuse is a thin wire that melts when too much current flows. So it opens the circuit before something else gets hot.", "short-circuit"),
    ("heat sink|heatsink", "A heat sink is a piece of metal with fins. It takes the heat out of a part and gives it to the air. A regulator or a motor driver needs one when it gets too hot to touch.", "regulator"),
    ("solenoid", "A solenoid is a coil that pulls in an iron rod while current flows through it. It drives door locks and valves. It needs a supply of its own, a transistor, and a diode against the kick.", "solenoid-lock"),
    ("optocoupler|optoisolator|opto isolator", "An optocoupler passes a signal on with light, inside one small case. The two sides share no wire, so a fault on the strong side cannot reach your board.", "relay"),
    ("potentiometer|pot", "A potentiometer is a knob with three legs. The outer two go to 3.3 volts and to ground, and the middle one gives a voltage between them that follows the knob.", "how-read-knob"),
    ("sensor", "A sensor turns something of the world, such as warmth, light or distance, into a voltage or a number that a program can read. An actuator does the opposite.", "sensor-code"),
    ("actuator", "An actuator does something in the world: a motor, a relay, a light, a buzzer. A sensor is its opposite and tells you something about the world.", "switch-choice"),
    ("transducer", "A transducer turns one kind of energy into another. A microphone turns sound into a voltage, and a speaker turns a voltage into sound. Sensors and actuators are both transducers.", "analog-sensors"),
    ("power|electric power", "Power is how much energy is used each second, and it is counted in watts. It is the voltage times the current: 5 volts at 0.2 amps are 1 watt.", "resistor-watts"),
    ("energy", "Energy is power times time. A lamp of 1 watt that burns for two hours uses as much as one of 2 watts that burns for one.", "battery-life"),
    ("impedance", "Impedance is how much a part or a wire holds a signal back. High impedance means that a pin drives nothing at all, neither high nor low, as an input does.", "pin-modes"),
    ("silkscreen", "The silkscreen is the print on a circuit board: the names of the pins and of the parts. It is what you read when you wire something.", "pins-by-name"),
    ("bus|data bus", "A bus is a set of wires that several parts share, with rules about who speaks when. I2C and SPI are buses.", "spi-or-i2c"),
    ("protocol|communication protocol", "A protocol is a set of rules for talking: who begins, how fast, and what each byte means. I2C, UART, HTTP and MQTT are protocols. Both sides have to keep to the same one.", "spi-or-i2c"),
    ("Handshake|handshaking", "A handshake is a short exchange in which each side says that it is ready, before the data comes. TCP does it when a connection opens.", "tcp-udp"),
    ("start bit", "A start bit says that a byte follows. The line of a UART rests high, goes low for one bit, and then the eight bits come, the lowest first.", "uart"),
    ("payload", "The payload is what you really want to send, without the address, the length and the checksum around it.", "message-ends"),
    ("latency", "Latency is the time between something happening and the answer to it: from the press of a button to the light.", "interrupt-latency"),
    ("throughput", "Throughput is how much gets through in a second, such as bytes over Wi-Fi. A link may carry a lot and still be slow to answer.", "loop-speed"),
    ("bandwidth", "Bandwidth is how much a link can carry in a second at the most. Of a signal it is the range of frequencies that gets through.", "spi-or-i2c"),
    ("latch", "A latch remembers a bit: what was there when it was told to hold. A shift register has a latch pin that shows all its bits at once, after they were pushed in one by one.", "shift-register"),
    ("Flip-flop|flipflop", "A flip-flop is a small circuit that remembers one bit until the next tick of the clock. Registers and counters are rows of them.", "registers"),
    ("clock cycle|cycle", "A clock cycle is one tick of the clock of the chip. At 160 megahertz it takes about 6 nanoseconds, and a simple instruction needs one or two of them.", "cycle-counter"),
    ("CPU|processor", "The processor is the part of a chip that reads the program and does what it says, one instruction after another. A microcontroller has one or two of them, with memory and pins around it.", "microcontroller"),
    ("processor core|cpu core|core of a chip", "A core is the part of a chip that runs a program. The RP2040 and the ESP32-S3 have two and run two things at the same moment. The ESP32-C3 has one.", "second-core"),
    ("cache", "A cache is a small, fast memory that keeps a copy of what was read last. Code that lies in it runs at full speed, and other code first has to be fetched from the flash.", "execute-in-place"),
    ("embedded system|embedded systems|embedded programming", "An embedded system is a computer inside a thing that is not a computer: a washing machine, a car key, a thermometer. It does one job, often with little memory and little power.", "microcontroller"),
    ("Raspberry Pi", "A Raspberry Pi is a small computer with Linux and a socket for a screen. The Raspberry Pi Pico has only the name in common: it is a board with a microcontroller, and it works with Liyab.", "pico-first"),
    ("HDMI", "HDMI is the cable that brings picture and sound to a television. The boards here have no such socket. They use small screens over I2C or SPI.", "which-screen"),
    ("memory address", "An address is the number of one byte in the memory of the chip. Registers have such numbers as well: what you write there switches a pin or starts a timer.", "memory-map"),
    ("UID|chip id", "A UID is a number that was burned into a chip and that no other chip has. A card with RFID has one as well, and that is how a door knows it.", "rfid"),
    ("CMSIS-DAP", "CMSIS-DAP is a common language of debug probes. A probe that speaks it, such as a Pico with the program debugprobe on it, works with probe-rs and needs no driver.", "debug-probe"),
    ("nibble", "A nibble is four bits, half a byte. One figure of a hexadecimal number stands for one nibble.", "hex-binary"),
    ("octal|octal number", "Octal is counting with the eight figures from 0 to 7. One figure stands for three bits. In Rust such a number begins with 0o.", "hex-binary"),
    ("hash|hash function", "A hash is a short number worked out from a lot of data. When one byte changes, the hash is another. So it shows whether a file arrived whole.", "checksum"),
    ("operating system", "An operating system runs several programs side by side and shares out the memory, the screen and the disk. A small chip has none: your program is alone on it.", "no-std"),
    ("kernel", "The kernel is the heart of an operating system. It decides which task runs next, and who may use what.", "rust-os"),
    ("process", "A process is a program that runs, with memory of its own. A small chip has only one, and splits its work into tasks.", "threads"),
    ("semaphore", "A semaphore is a counter that tasks share. Who wants to go on takes one from it, and waits when none is left. With a count of one it is much like a mutex.", "mutex-or-channel"),
    ("real time", "Real time means that an answer has to come in time, always. A late one is a wrong one. Who controls a motor has microseconds for it, and a thermostat has a second.", "deadline"),
    ("toolchain", "A toolchain is the set of programs that turn your text into something a chip runs: the compiler, the linker and what belongs to them. In Rust, rustup fetches it.", "rustup-cargo"),
    ("assembly|assembly language|assembly code|assembler", "Assembly is the language that is closest to the chip: one line is one instruction. An assembler turns it into numbers. You will rarely write it, for the compiler does that well.", "inline-assembly"),
    ("terminal|command line|console", "A terminal is a window where you type commands and read what comes back as text. In Liyab you need none: the buttons do the work, and what the board prints stands in the Serial tab.", "cargo-terminal"),
    ("iteration", "An iteration is one turn of a loop. A loop that counts from 0 to 9 makes ten of them.", "for"),
    ("keyword", "A keyword is a word that belongs to the language itself, such as let, loop or match. You cannot give that name to a variable.", "syntax"),
    ("operator", "An operator is a mark that does something with values: a plus adds them, and two equals signs compare them.", "comparison"),
    ("literal", "A literal is a value that is written out in the program: 42, or 3.3, or a text between quotes.", "types"),
    ("snippet|code snippet", "A snippet is a few lines of a program, made to be put into another one. Many of my answers have one, with a button that puts it into your sketch.", "suggestions"),
    ("garbage collector|garbage collection", "A garbage collector looks now and then for memory that nobody uses any more. Python and Java have one. Rust has none: memory is given back at the closing brace, at a moment you can see.", "ownership"),
    ("memory safety", "Memory safety means that a program never reads or writes where it should not: past the end of an array, or in memory that was given back. Rust checks that while it builds.", "why-rust"),
    ("thread safety|thread safe", "Thread safe means that something may be used from two tasks, or from an interrupt as well, and still comes out right.", "race-condition"),
    ("dangling pointer", "A dangling pointer points to memory that was given back and may hold something else by now. A reference in Rust cannot do that: the build stops first.", "lifetimes"),
    ("encapsulation", "Encapsulation means that a thing keeps its inside private and shows only what others need. In Rust everything is private until you write pub.", "visibility"),
    ("Object-oriented programming|oop", "Object-oriented programming keeps data and the functions that work on it together. Rust does that with a struct and its impl block, and has no classes that inherit.", "trait-or-class"),
    ("refactoring", "Refactoring means making a program clearer without changing what it does. Do it in small steps, and press Verify after each.", "messy-code"),
    ("boilerplate|boilerplate code", "Boilerplate is code that stands in every program in much the same words. In a sketch these are the lines at the top, and Liyab writes them for you.", "how-frame"),
    ("RefCell", "RefCell lets you change a value through a shared reference. It checks while the program runs that nobody else is using the value, and when somebody is, it panics.", "borrow-error"),
    ("PhantomData", "PhantomData is a field that takes no room. It tells the compiler of a type that belongs to yours, though nothing of it is stored. Drivers keep the state of a pin in it.", "typestate"),
    ("codegen unit|codegen units", "A codegen unit is a piece of a crate that the compiler works on by itself. Many of them build faster. With a single one the program comes out smaller and quicker.", "opt-level"),
    ("call stack", "The call stack is the list of functions that have begun and not yet ended, the newest on top. After a crash it tells how the program got to that place.", "backtrace"),
    ("telemetry", "Telemetry is measuring in one place and reading it in another, often over the air.", "mqtt"),
    ("timestamp|time stamp", "A timestamp is the moment at which something happened, kept beside it: a date with a time, or the milliseconds since the board started.", "data-logger"),
    ("calibration|sensor calibration|calibrate", "Calibration means that you compare a sensor with something you trust, and put its readings right by that much.", "soil-calibrate"),
    ("client", "A client is the side that asks, and a server the side that answers. A browser is a client, and so is a board that sends its readings away.", "http"),
    ("server", "A server is the side that waits and answers, and the client the side that asks. A board can be one: it serves a page to every browser in the house.", "web-server"),
    ("gateway", "A gateway joins two networks and passes on what goes from one to the other. The router at home is one, and a LoRa gateway hands what it hears to the internet.", "espnow-internet"),
    ("socket", "A socket is one end of a connection over the network. It has an address and a port number, and bytes are read and written there.", "tcp-udp"),
    ("cloud", "The cloud is computers of somebody else that are reached over the internet. A board sends its readings there, so that they can be seen from anywhere.", "outside"),
    ("token|access token", "A token is a long secret word that a program shows in place of a password. Keep it out of what you share, as you do with the password.", "security"),
    ("URL|web address", "A URL is the address of something on the web. It says how to talk, to which server, and for which page.", "http"),
];

/// Two things that are asked about together: both, what tells them apart, and the note that goes on.
const PAIRS: &[(&str, &str, &str, &str)] = &[
    ("sensor|sensors|input device|input devices", "actuator|actuators|output device|output devices", "A sensor tells the program something about the world: warmth, light, a press. An actuator does something in the world: it turns, shines, sounds or switches. The first is an input of the board, and the second an output.", "sensor-code"),
    ("Arduino Uno|uno|arduino uno board", "Arduino Uno R3|uno r3|r3|arduino r3", "They are the same board. R3 is its third version, of 2011, and nearly every Uno you meet is one. The R4 of 2023 is another board: its chip is faster and has 32 bits.", "beginner-board"),
    ("Arduino|arduino board", "Arduino Uno|uno", "Arduino is a company, its boards, and the program they are written in. The Uno is one of these boards, the best known one. So who says an Arduino mostly means the Uno.", "beginner-board"),
    ("sensor|sensors|senser", "censor|censors|sencor", "With an s it is a part that measures: a sensor tells a program how warm, how bright or how near something is. With a c, a censor is a person who strikes out what others may not read. The two only sound alike.", "first-sensors"),
    ("LCD|LCD display", "OLED|OLED display", "An LCD has a lamp behind it and wants 5 volts, and its letters are large and stand in two lines. An OLED has no lamp: each of its points shines by itself, so it is smaller and sharper, draws pictures as well, and runs from 3.3 volts.", "which-screen"),
    ("18650|18650 battery", "LiPo|lipo battery", "Both are lithium cells of 3.7 volts. An 18650 is a round can of steel, sturdy and easy to change in a holder. A LiPo is a flat bag, light and of any shape, and it must not be bent or pierced.", "battery"),
    ("function|functions", "variable|variables", "A variable holds a value, such as a number, under a name. A function holds lines of code under a name, and does them each time you call it.", "functions"),
    ("NPN", "PNP", "An NPN transistor sits between the part and ground, and a high pin switches it on. A PNP sits between the supply and the part, and a low pin switches it on. For a board, take the NPN.", "transistor"),
    ("NPN sensor|npn|npn type sensor|npn proximity sensor|npn output", "PNP sensor|pnp|pnp type sensor|pnp proximity sensor|pnp output", "An NPN sensor joins its signal wire to ground when it sees something, so an input with a pull-up reads it. A PNP sensor puts its supply on that wire, often 12 or 24 volts, and that would destroy a pin: two resistors or an optocoupler have to stand between. For a board take the NPN.", "levels"),
    ("series", "parallel", "In series, parts stand one after the other: the same current flows through all of them, and they share the voltage. In parallel they stand side by side: each has the full voltage, and the currents add up.", "ohms-law"),
    ("AC", "DC", "DC flows in one direction, as from a battery or a USB socket, and boards run on it. AC changes its direction 50 or 60 times a second, as in the wall, and a power supply makes DC out of it.", "safe-to-touch"),
    ("serial|serial communication", "parallel|parallel communication", "Serial sends one bit after another over one wire. Parallel sends eight or more at once, over as many wires. Nearly everything is serial today, because it saves pins.", "uart"),
    ("LDO|linear regulator|regulator", "buck converter|buck|switching regulator|step down converter", "A linear regulator, such as an LDO, turns the voltage that is too much into heat: simple and quiet, and good for a small step. A buck converter stays cool and saves the battery, and brings a little noise.", "regulator"),
    ("sink|sinking|current sink", "source|sourcing|current source", "A pin sources current when it is high and feeds a part that goes to ground. It sinks current when it is low and takes in what comes from 3.3 volts. A light may be wired either way.", "output-current"),
    ("argument|arguments", "parameter|parameters", "A parameter is the name a function gives to what it takes in. An argument is the value you hand over when you call it.", "functions"),
    ("RTOS", "bare metal", "On bare metal your program is alone on the chip, from its first line to its loop. An RTOS is a small system below it that shares the time between tasks. Embassy gives you tasks without one.", "rust-os"),
    ("breadboard", "PCB|circuit board|printed circuit board", "On a breadboard you plug parts together and pull them out again, which is right for trying things. On a printed circuit board they are soldered in place, which is right for what should last.", "pcb"),
    ("capacitor", "resistor", "A resistor lets a set current through and gets warm. A capacitor holds a charge: it evens out what changes, and stops a current that is steady.", "decoupling"),
    ("diode", "LED", "An LED is a diode that glows. Both let current through in one direction only, but an LED needs a resistor and is made to be seen.", "led"),
    ("diode", "transistor", "A diode is a one-way street for current. A transistor is a valve: a small current or voltage at one leg switches a large current through the other two.", "transistor"),
    ("anode", "cathode", "The anode is the plus side of an LED, with the longer leg. The cathode is the minus side, where the rim of the case is flat.", "led"),
    ("PIR|motion sensor", "ultrasonic|ultrasonic sensor", "A PIR notices that something warm moves, anywhere in a room, and says only yes or no. An ultrasonic sensor measures how far away the next thing in front of it is, warm or not.", "pir"),
    ("DC motor|motor", "servo|servo motor", "A motor turns for as long as it has current. A servo turns to the angle you name and holds it, because it measures where it stands.", "servo"),
    ("servo|servo motor", "stepper|stepper motor", "A servo knows its angle and holds it, but turns only half a round. A stepper goes step by step, as far round as you like, and has to look for its zero after each start.", "stepper"),
    ("DC motor|motor", "stepper|stepper motor", "A DC motor runs fast and smoothly, and does not know how far it has come. A stepper goes in exact steps and holds its place, and is slower and warmer.", "stepper"),
    ("C++|cpp", "Rust", "Both make fast programs for small chips. C++ builds many things that go wrong later, and Rust refuses to build them. C++ has more libraries, and most of Arduino is written in it.", "why-rust"),
    ("Arduino|arduino uno", "ESP32", "Arduino is a family of boards, and the words to program them with. The ESP32 is a chip with Wi-Fi and Bluetooth, much faster than an Arduino Uno, and it runs on 3.3 volts. With Rust you program both without the Arduino software.", "which-chip"),
    ("Arduino|arduino uno", "Raspberry Pi", "An Arduino has a microcontroller that runs your one program and starts at once. A Raspberry Pi is a small computer with Linux, that runs many programs and has to be shut down.", "microcontroller"),
    ("USB-C|usbc|type c", "Micro-USB|microusb", "Only the shape of the plug differs. Both bring 5 volts and data to a board. See that the cable has the wires for data, for many can only charge.", "usb"),
    ("BLE|bluetooth low energy", "Bluetooth Classic|classic bluetooth|bluetooth|classic", "Bluetooth Classic sends a steady stream, as to headphones. BLE sends small values now and then, and saves the battery. The ESP32-C3 and the S3 have only BLE, and the first ESP32 has both.", "ble"),
    ("UART", "USART", "A UART sends without a clock wire. A USART can do the same, and with a clock wire as well. On an STM32 the peripheral has the name USART, and you mostly use it as a UART.", "uart"),
    ("variable|variables|let", "constant|constants|const", "A variable is made while the program runs, and with mut it may change. A constant has a value that is known when the program is built, and its name is written in capitals.", "constants"),
    ("let mut|mut", "const", "What is made with let keeps its value, and with let mut it may change. A const is known when the program is built, can stand outside of main, and never changes.", "mutability"),
    ("Option", "Result", "An Option says that there may be nothing: Some with a value, or None. A Result says that something may go wrong: Ok with the value, or Err with the reason.", "result"),
    ("error|errors", "warning|warnings", "An error stops the build, and there is no program until you mend it. A warning lets the build go on and tells you of something that is probably not what you meant.", "warnings"),
    ("sleep", "delay|wait", "During a delay the chip waits with its clock running and saves nothing. Sleep switches most of the chip off until a timer or a pin wakes it, and that is what makes a battery last.", "sleep"),
    ("async|asynchronous", "sync|synchronous", "In ordinary code each line waits until the one before it is done. In async code a task that has to wait lets the others go on meanwhile.", "async"),
    ("function|functions", "method|methods", "A function stands by itself. A method belongs to a type, and is called with a dot after a value of it.", "methods"),
    ("function|functions", "procedure|procedures|subroutine", "A function gives a value back, and a procedure only does something. Rust writes both with fn. What gives nothing back has no arrow.", "functions"),
    ("EEPROM", "flash|flash memory", "Both keep what is in them without power. EEPROM is written byte by byte. Flash is wiped a whole sector at a time, and wears out after about 100,000 times. Most chips here have only flash.", "flash-wear"),
    ("LED|normal led|regular led", "NeoPixel|ws2812|ws2812b|addressable led", "An ordinary LED has one color and takes one pin. A NeoPixel has a small chip inside: one pin sets the color of each light in a whole row.", "neopixel"),
    ("accelerometer", "gyroscope|gyro", "An accelerometer feels which way is down, and every jolt. A gyroscope feels how fast it is being turned. An MPU6050 has both, and together they give a steady angle.", "balancing-robot"),
    ("Zigbee", "LoRa", "Zigbee joins many small things within a house. LoRa reaches for kilometers, and carries only a few bytes now and then.", "lora"),
    ("Wi-Fi|wifi", "LoRa", "Wi-Fi carries a lot over some tens of meters, and takes much power. LoRa carries a few bytes over kilometers, and a battery can last for years.", "lora"),
    ("Wi-Fi|wifi", "internet", "Wi-Fi joins your board to the router. The internet lies behind it. A page that the board serves works in the whole house without any internet.", "wifi"),
    ("station|station mode|sta", "access point|access point mode|ap|ap mode|hotspot", "As a station, the board joins a network that is there. As an access point, it opens one of its own that a phone can join, without internet.", "access-point"),
    ("baud rate|baud", "bit rate|bitrate|bits per second", "Baud counts how often the line may change in a second, and the bit rate how many bits that carries. On a UART they are the same number, and a tenth of it is the bytes in a second.", "baud-rates"),
    ("SDA", "SCL", "SDA carries the data of I2C, and SCL the clock that says when to read it. Each goes to the pin of the same name, and both need a pull-up resistor.", "i2c"),
    ("MOSI", "MISO", "MOSI carries data from the board to the part, and MISO from the part back to the board. Unlike the wires of a UART they are not crossed: each goes to the pin of the same name.", "spi"),
    ("TX", "RX", "TX sends, and RX listens. They are crossed: the TX of one side goes to the RX of the other. Ground goes to ground.", "uart"),
    ("broadcast", "unicast|peer to peer", "Unicast goes to one receiver by its address, and the sender learns whether it arrived. Broadcast goes to everybody who listens, and nobody says that he got it.", "esp-now"),
    ("atomic|atomics", "volatile", "Volatile tells the compiler not to leave a read or a write out. Atomic promises more: no interrupt and no other core comes in between. For a value that is shared, take atomic.", "atomic-use"),
    ("signed", "unsigned", "A signed number may be below zero. An unsigned one may not, and reaches twice as far up. An i8 goes from minus 128 to 127, and a u8 from 0 to 255.", "integers"),
    ("mutable", "immutable", "What is immutable stays as it is. What is mutable may change, and says so with mut. In Rust everything is immutable until you ask for the other.", "mutability"),
    ("hardware", "software", "Hardware is what you can touch: the board, the wires and the parts. Software is the program that tells them what to do.", "program"),
    ("firmware", "software", "Firmware is software that lives in the flash of a device and runs from the moment it has power. What you upload to a board is firmware.", "program"),
    ("client", "server", "The client asks, and the server answers. The browser on your phone is a client, and a board that shows a page is a server.", "web-server"),
    ("register|registers", "variable|variables", "A variable lies in RAM, where the compiler found room for it. A register lies at a fixed address and belongs to the hardware: what you write there switches something.", "registers"),
    ("if", "match", "An if asks one question that is answered with yes or no. A match holds a value against several patterns, and the compiler sees to it that none is forgotten.", "match"),
    ("binary crate|binary", "library crate|library", "A binary crate is a program and has a main. A library crate has none: other crates use what it offers. Your sketch is a binary crate.", "crates"),
    ("breakpoint", "watchpoint", "A breakpoint stops the program at a line. A watchpoint stops it when a value is changed.", "breakpoints"),
    ("JTAG", "SWD", "Both let a probe stop a chip and look inside. JTAG takes four or five wires, and SWD takes two. The ARM chips here use SWD, and an ESP32-C3 has JTAG in its own USB socket.", "debug-probe"),
    ("DAC", "PWM", "A DAC gives a true voltage between 0 and 3.3. PWM only switches on and off quickly, and a lamp or a motor evens that out.", "dac"),
    ("DAC", "ADC", "An ADC turns a voltage into a number, so that the program can read it. A DAC turns a number into a voltage.", "dac"),
    ("stack", "heap", "The stack holds what a function needs while it runs, and is given back when it ends. The size has to be known. On the heap a program asks for room while it runs, as a Vec or a String does. On a chip take the stack, and a static for a large buffer.", "heap"),
    ("static", "heap", "A static has its place and its size from the first moment to the last. What lies on the heap is asked for while the program runs, and may be refused when there is no room.", "heap"),
    ("compile time|build time", "runtime|run time", "Compile time is while the program is being built, and runtime is while it runs on the chip. What Rust finds at compile time can no longer go wrong at runtime.", "compiler"),
    ("accuracy|accurate", "precision|precise", "Accuracy is how close a reading is to the truth. Precision is how close the readings are to each other. A scale that always shows two kilos too much is precise, and not accurate.", "noise"),
    ("microcontroller", "development board|dev board|board", "The microcontroller is the chip. A development board has it soldered on, with a USB socket, a regulator and pins you can reach, so that you can begin at once.", "chip-and-board"),
    ("MCU|microcontroller", "CPU|processor|cpu", "A processor only runs the program. A microcontroller has a processor, memory, and pins with their peripherals, all in one chip.", "microcontroller"),
    ("kilobyte|kb", "megabyte|mb", "A kilobyte is about a thousand bytes, and a megabyte about a million. An RP2040 has 264 kilobytes of RAM, and the flash on a Pico holds 2 megabytes.", "bytes"),
    ("verify", "debug", "Verify builds the sketch and tells you what is wrong with the text. Debug plays it on a board that is drawn on the screen, so you see what it does.", "simulator"),
    ("upload", "debug", "Upload puts the program on the real board. Debug plays it on one that is drawn on the screen, and needs no board at all.", "debug-or-board"),
    ("RAM|ram", "ROM|rom", "RAM holds the values of a program while it runs, and forgets them without power. ROM is only read, and keeps what is in it. On the chips here the flash takes its place: your program lies there and stays.", "flash-ram"),
    ("crate", "package", "A crate is one program or one library. A package is the folder with a Cargo.toml in it, and it may hold a library and several programs. In daily talk both words mean the same.", "crates"),
    ("float|floats|floating point number|decimal", "integer|integers|int|whole number", "An integer is a whole number, exact, and fast on every chip. A float has a fraction, takes more work, and is only nearly right. For counts, times and money take integers.", "floats"),
    ("polling", "DMA|dma", "With polling the program asks again and again whether something has come. With DMA the hardware carries the data into the memory by itself, and says when it is done.", "dma"),
    ("return", "break", "A break leaves the loop, and the program goes on below it. A return leaves the whole function.", "break"),
];

/// Words that are asked for only when the question says so: alone they mean something else, or the wish for a part.
const PLAIN_WORDS: &[&str] = &[
    "power", "energy", "address", "cycle", "coil", "choke", "pot", "potentiometer", "process", "operator", "period", "frequency", "sensor", "token", "cloud",
    "real time", "timestamp", "clock speed", "clock rate", "clock frequency", "processor speed", "cpu speed",
];

/// What a question begins with that asks for a word.
const BEFORE: &[&str] = &[
    "what is the meaning of", "what is meant by", "what do you mean by", "what do we mean by", "what exactly is", "what exactly are", "what is", "what are",
    "whats", "what does", "what do", "how does", "how do", "meaning of", "definition of", "define", "explain what is", "explain", "describe",
    "what is the function of", "what is the purpose of", "what is the role of", "what is the use of", "what is the job of", "tell me about", "tell me what is", "can you explain", "can you tell me what is", "do you know what is", "i want to know what is", "what",
];
/// What stands between that and the word.
const BESIDE: &[&str] = &["a", "an", "the", "word", "term", "this", "that"];
/// What may stand after the word.
const AFTER: &[&str] = &[
    "mean", "means", "meaning", "definition", "exactly", "actually", "really", "do", "does", "work", "works", "used for", "use for", "for", "good for",
    "in electronics", "in electrical", "in programming", "in coding", "in embedded", "in arduino", "in simple words", "in simple terms", "simply",
    "please", "again", "and what does it do", "and how does it work", "and what is it for", "and why do i need it", "and why do we need it",
    // Round 27: "what is bus in microcontroller", "what is a potentiometer used for in electric circuits".
    "in microcontroller", "in microcontrollers", "in a microcontroller", "in microprocessor", "in microprocessors", "in processor", "in processors", "in a processor",
    "in computer", "in computers", "in a computer", "in esp32", "in stm32", "in iot", "in robotics", "in physics", "in embedded systems", "in embedded system",
    "in electrical circuit", "in electrical circuits", "in electric circuit", "in electric circuits", "in an electric circuit", "in circuit", "in circuits", "in a circuit",
];
/// A board that stands before or behind a word and says only where it is met: "esp32 monitor mode", "what is stm32 nucleo board".
const A_BOARD: &[&str] = &["esp32", "esp8266", "arduino", "arduino uno", "stm32", "raspberry pi pico", "pico", "rp2040", "microcontroller"];

/// A question in its plain form: small letters, and nothing but words. `C++` keeps its marks.
fn plain(question: &str) -> String {
    let kept: String = question
        .to_lowercase()
        .replace(['\'', '\u{2019}'], "")
        .chars()
        .map(|letter| if letter.is_alphanumeric() || letter == '+' { letter } else { ' ' })
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cuts any of these words off the front, the longest first, as whole words.
fn without_front<'a>(said: &'a str, words: &[&str]) -> Option<&'a str> {
    let fits = words.iter().filter(|word| said.strip_prefix(**word).is_some_and(|rest| rest.starts_with(' ')));
    fits.max_by_key(|word| word.len()).map(|word| said[word.len()..].trim_start())
}

/// Cuts any of these words off the end, as whole words.
fn without_end<'a>(said: &'a str, words: &[&str]) -> Option<&'a str> {
    let fits = words.iter().filter(|word| said.strip_suffix(**word).is_some_and(|rest| rest.ends_with(' ')));
    fits.max_by_key(|word| word.len()).map(|word| said[..said.len() - word.len()].trim_end())
}

/// The bare name of a thing: without an article, and one of it.
fn bare(said: &str) -> Vec<String> {
    let mut name = said;
    while let Some(rest) = without_front(name, BESIDE) {
        name = rest;
    }
    let one = name.strip_suffix('s').filter(|one| one.len() > 2 && !one.ends_with('s')).unwrap_or(name);
    if one == name { vec![name.to_string()] } else { vec![name.to_string(), one.to_string()] }
}

/// The place of a word in the list, by any way to write it.
fn single(said: &str) -> Option<usize> {
    static READ: OnceLock<HashMap<String, usize>> = OnceLock::new();
    let known = READ.get_or_init(|| {
        let ways = |(at, (names, _, _)): (usize, &(&str, &str, &str))| names.split('|').map(|way| (plain(way), at)).collect::<Vec<_>>();
        TERMS.iter().enumerate().flat_map(ways).collect()
    });
    bare(said).iter().find_map(|name| known.get(name)).copied()
}

/// The place of two things in the list, in either order.
fn pair(one: &str, other: &str) -> Option<usize> {
    let is = |names: &str, said: &[String]| names.split('|').any(|way| said.contains(&plain(way)));
    let (one, other) = (bare(one), bare(other));
    PAIRS.iter().position(|(left, right, _, _)| (is(left, &one) && is(right, &other)) || (is(left, &other) && is(right, &one)))
}

/// The two things a question holds side by side.
fn two_things(said: &str) -> Option<usize> {
    const ASKING: &[&str] = &[
        "what is the difference between", "what is the difference of", "what is difference between", "what are the differences between", "whats the difference between",
        "whats difference between", "the difference between", "difference between", "differences between", "different between", "difference of",
        "explain the difference between", "explain difference between", "what is", "what are", "whats", "how is", "how are", "is it", "is", "are", "compare", "comparison of",
        "which is better", "what is better", "whats better", "explain", "tell me the difference between", "do you know the difference between",
    ];
    const BETWEEN: &[&str] = &[
        " vs ", " versus ", " compared to ", " compared with ", " different from ", " different than ", " different to ", " the same as ", " same as ", " or ", " and ",
    ];
    // "Compare a servo to a motor", and not "from C++ to Rust".
    const COMPARED: &[&str] = &[" to ", " with ", " from "];
    const ENDING: &[&str] = &[
        "difference", "the difference", "differences", "what is the difference", "whats the difference", "the same", "the same thing", "same", "different", "which is better",
        "which one is better", "which one", "better", "please", "in rust", "in electronics", "in programming", "explained", "comparison", "exactly", "meaning",
    ];
    let mut middle = said;
    while let Some(rest) = without_front(middle, ASKING) {
        middle = rest;
    }
    while let Some(rest) = without_end(middle, ENDING) {
        middle = rest;
    }
    let compared = if said.contains("compare") { COMPARED } else { &[] };
    BETWEEN.iter().chain(compared).find_map(|between| {
        let (one, other) = middle.split_once(between)?;
        pair(one, other)
    })
}

/// The word a question asks for, and nothing beside it.
fn one_thing(said: &str) -> Option<usize> {
    let mut middle = said;
    let mut asks = false;
    while let Some(rest) = without_front(middle, BEFORE).or_else(|| without_front(middle, BESIDE)) {
        middle = rest;
        asks = true;
    }
    // "What is a keyword in Rust" asks for the word, and "assembly in Rust" for how Rust does it.
    while let Some(rest) = without_end(middle, AFTER).or_else(|| without_end(middle, &["in rust"]).filter(|_| asks)) {
        middle = rest;
        asks = true;
    }
    if !asks && bare(middle).iter().any(|name| PLAIN_WORDS.contains(&name.as_str())) {
        return None;
    }
    // A part of that name has its wires, and somebody with a board on the table wants those.
    let beside_a_board = || without_front(middle, A_BOARD).or_else(|| without_end(middle, &["board"]));
    let is_no_part = |name: &&str| asks || !bare(name).iter().any(|name| PLAIN_WORDS.contains(&name.as_str()) || wires::parts().find(name).is_some());
    single(middle).or_else(|| beside_a_board().filter(is_no_part).and_then(single))
}

/// The name of a recording: "term-npn-pnp".
fn voice_of(names: &[&str]) -> String {
    let first = |names: &&str| plain(names.split('|').next().unwrap_or(names)).replace('+', "p").replace(' ', "-");
    format!("ask/term-{}", names.iter().map(first).collect::<Vec<_>>().join("-"))
}

/// How it is shown: "NPN and PNP".
fn title_of(names: &[&str]) -> String {
    let shown = names.iter().map(|names| names.split('|').next().unwrap_or(names)).collect::<Vec<_>>().join(" and ");
    let mut letters = shown.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// What the word means, or what tells the two apart. Nothing when something else is asked.
pub(super) fn reply(question: &str) -> Option<Answer> {
    // "What does the ? operator do" asks about the mark.
    let has_a_mark = question.trim_end_matches(|letter: char| !letter.is_alphanumeric()).contains(['?', '`', '{', '(', '=', ';', '&', '<', '!']);
    if question.len() > 120 || has_a_mark {
        return None;
    }
    let said = plain(question);
    let (names, says, note): (Vec<&str>, &str, &str) = match two_things(&said) {
        Some(at) => (vec![PAIRS[at].0, PAIRS[at].1], PAIRS[at].2, PAIRS[at].3),
        None => one_thing(&said).map(|at| (vec![TERMS[at].0], TERMS[at].1, TERMS[at].2))?,
    };
    // "What is the function of the resistor" has a note that was written for it.
    if said.starts_with("what is the ") && syntax::belongs_to_another(question, note, &[]) {
        return None;
    }
    let note = answers::find(note);
    Some(Answer {
        lesson: note.and_then(|note| note.lesson.as_deref()),
        related: note.map(|note| (note.title.clone(), note.title.clone())).into_iter().collect(),
        ..Answer::new(title_of(&names), says).said_as(voice_of(&names))
    })
}

/// The words of a first course: the ways to write each, what she says, and the note that goes on.
pub(super) fn table() -> &'static [(&'static str, &'static str, &'static str)] {
    TERMS
}

/// Everything here with the name of its recording: what she says, and the note that goes on.
fn all() -> impl Iterator<Item = (String, &'static str, &'static str)> {
    let singles = TERMS.iter().map(|(names, says, note)| (voice_of(&[names]), *says, *note));
    singles.chain(PAIRS.iter().map(|(left, right, says, note)| (voice_of(&[left, right]), *says, *note)))
}

/// The note that goes on from what was answered here: what "how do I use it" leans on.
pub(super) fn note_behind(recording: &str) -> Option<&'static Note> {
    if !recording.starts_with("term-") {
        return None;
    }
    all().find(|(voice, _, _)| voice.strip_prefix("ask/") == Some(recording)).and_then(|(_, _, note)| answers::find(note))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    all().map(|(voice, says, _)| (voice, says.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn voice(question: &str) -> Option<String> {
        reply(question).and_then(|answer| answer.voice).map(|voice| voice.trim_start_matches("ask/term-").to_string())
    }

    #[test]
    fn a_word_of_a_first_course_is_told() {
        for (question, wanted) in [
            ("What is an actuator?", "actuator"),
            ("what's a fuse", "fuse"),
            ("what does latency mean", "latency"),
            ("latency meaning", "latency"),
            ("what is an op-amp", "op-amp"),
            ("What are embedded systems?", "embedded-system"),
            ("how does a solenoid work", "solenoid"),
            ("what is a protocol in simple words", "protocol"),
            ("actuator", "actuator"),
            ("what is power", "power"),
            ("what is a capacitor used for", "capacitor"),
            // Round 27: where the word is met says nothing of what it means.
            ("esp32 monitor mode", "monitor-mode"),
            ("what is stm32 nucleo board", "nucleo-board"),
            ("what is a bus in a microcontroller", "bus"),
            ("what is floating point unit in microcontroller", "fpu"),
            ("what is a potentiometer used for in electric circuits", "potentiometer"),
            ("what is clock speed in processor", "clock-speed"),
            ("what is the function of the alu in a microcontroller", "alu"),
        ] {
            assert_eq!(voice(question).as_deref(), Some(wanted), "{question}");
        }
    }

    #[test]
    fn two_things_side_by_side_are_told_apart() {
        for (question, wanted) in [
            ("NPN vs PNP", "npn-pnp"),
            ("npn vs pnp sensor", "npn-sensor-pnp-sensor"),
            ("What is the difference between an NPN and a PNP?", "npn-pnp"),
            ("pnp or npn", "npn-pnp"),
            ("series and parallel difference", "series-parallel"),
            ("what is series and parallel", "series-parallel"),
            ("Is USB-C the same as micro USB?", "usb-c-micro-usb"),
            ("how is a stepper different from a servo", "servo-stepper"),
            ("rust vs c++", "cpp-rust"),
            ("return vs break", "return-break"),
            ("compare a servo to a dc motor", "dc-motor-servo"),
            ("stack vs heap", "stack-heap"),
            ("let vs const", "variable-constant"),
        ] {
            assert_eq!(voice(question).as_deref(), Some(wanted), "{question}");
        }
    }

    #[test]
    fn what_asks_for_more_than_the_word_goes_to_the_notes() {
        for question in [
            "which fuse do i need", "what is the power of my motor", "power", "sensor", "servo or stepper for my robot arm", "is my capacitor broken",
            "what is a good sensor for water", "what is spi", "what is the latency of an interrupt", "how do i use a potentiometer", "what does this mean",
            "how do i connect a sensor and a motor", "what is the address of my display", "why is my servo and motor hot", "", "what is",
            "what does the ? operator do", "assembly in rust", "c++ to rust", "real time", "operators",
        ] {
            assert_eq!(voice(question), None, "{question}");
        }
    }

    /// What a note says it answers is that note's. A word here may take such a question only where it goes on to that note.
    #[test]
    fn no_word_here_has_a_note_of_its_own() {
        let taken: Vec<String> = crate::tutor::declared_texts()
            .into_iter()
            .filter_map(|(owner, question)| {
                let answer = reply(&question)?;
                let voice = answer.voice.unwrap_or_default();
                let goes_on_to = note_behind(voice.trim_start_matches("ask/")).map(|note| note.id.as_str());
                (goes_on_to != Some(owner.as_str())).then(|| format!("{question}: {voice} and not {owner}"))
            })
            .collect();
        assert!(taken.is_empty(), "{} taken:\n{}", taken.len(), taken.join("\n"));
    }

    #[test]
    fn every_word_is_written_once_and_leads_to_a_note_there_is() {
        let ways: Vec<String> = TERMS.iter().flat_map(|(names, _, _)| names.split('|')).map(plain).collect();
        assert_eq!(ways.iter().collect::<BTreeSet<_>>().len(), ways.len());
        let voices: Vec<String> = spoken().map(|(voice, _)| voice).collect();
        assert_eq!(voices.iter().collect::<BTreeSet<_>>().len(), voices.len());
        for (voice, says, note) in all() {
            assert!(answers::find(note).is_some(), "{voice} leads to {note}");
            assert!(says.len() < 300 && says.ends_with('.') && !says.contains([';', '\u{2014}']), "{voice}: {says}");
            assert!(note_behind(voice.strip_prefix("ask/").unwrap()).is_some(), "{voice}");
        }
        // Every pair is found by the first names of both, in either order, and leads to itself.
        for (at, (left, right, _, _)) in PAIRS.iter().enumerate() {
            let first = |names: &str| plain(names.split('|').next().unwrap());
            assert_eq!(pair(&first(left), &first(right)), Some(at), "{left} {right}");
            assert_eq!(pair(&first(right), &first(left)), Some(at), "{right} {left}");
        }
    }
}
