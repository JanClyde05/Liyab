//! Round 22: what the letters of a short form stand for.
//!
//! "What does SPI stand for?" is asked in every first class, and no network can work it out: the words are
//! known, or they are not. Until the end of Round 22 she answered it with her note on SPI, which tells what
//! the thing is and never says the words. So they stand in a list here, each with a sentence about the thing
//! and the note that tells the rest. Names whose letters have changed their meaning, or never had one (AVR,
//! PIC, ARM, MQTT, Wi-Fi), were looked up with their makers.
//!
//! Who asks for the letters gets them. "What is SPI?" asks for the thing and goes to its note, with the words
//! below it. Where there is no note on the thing, its sentence here is the best there is.

use super::*;

/// The ways to write it, with a bar between them and the usual one first, the sentence she says, and the note
/// that tells more, or nothing.
const LETTERS: &[(&str, &str, &str)] = &[
    ("I2C|IIC|I²C", "I2C stands for Inter-Integrated Circuit. Two wires join many parts to one board.", "i2c"),
    ("TWI", "TWI stands for Two-Wire Interface. It is another name for I2C.", "i2c"),
    ("SDA", "SDA stands for serial data. It is the data wire of I2C.", "i2c"),
    ("SCL", "SCL stands for serial clock. It is the clock wire of I2C.", "i2c"),
    ("SPI", "SPI stands for Serial Peripheral Interface. It is a fast bus with a clock wire, and one select wire for each part.", "spi"),
    ("SCK|SCLK", "SCK stands for serial clock. It is the clock wire of SPI.", "spi"),
    ("MOSI", "MOSI stands for master out, slave in. It carries data from the board to the part. Newer papers call it COPI.", "spi"),
    ("MISO", "MISO stands for master in, slave out. It carries data from the part back to the board. Newer papers call it CIPO.", "spi"),
    ("COPI", "COPI stands for controller out, peripheral in. It carries data from the board to the part. Older papers call it MOSI.", "spi"),
    ("CIPO", "CIPO stands for controller in, peripheral out. It carries data from the part back to the board. Older papers call it MISO.", "spi"),
    ("CS|CSN|NSS", "CS stands for chip select. The board pulls it low to speak to one part on an SPI bus.", "spi"),
    ("SS", "SS stands for slave select. It is an older name for CS, the chip select of SPI.", "spi"),
    ("UART", "UART stands for Universal Asynchronous Receiver-Transmitter. It is the part of a chip that sends and reads serial data.", "uart"),
    ("USART", "USART stands for Universal Synchronous and Asynchronous Receiver-Transmitter. It is a UART that can send a clock along.", "uart"),
    ("TX|TXD", "TX stands for transmit. It is the pin that sends, and it goes to the RX of the other side.", "uart"),
    ("RX|RXD", "RX stands for receive. It is the pin that listens, and it goes to the TX of the other side.", "uart"),
    ("RS232|RS-232", "RS-232 stands for Recommended Standard 232. It is an old serial port, and its voltages are far too high for a pin of your board.", ""),
    ("RS485|RS-485", "RS-485 stands for Recommended Standard 485. A pair of wires carries serial data over a long way.", ""),
    ("I2S|I²S", "I2S stands for Inter-IC Sound. It is a bus for digital sound.", "i2s-sound"),
    ("CAN|CANBUS", "CAN stands for Controller Area Network. It is the bus on which the parts of a car talk to each other.", "can-bus"),
    ("TWAI", "TWAI stands for Two-Wire Automotive Interface. It is what Espressif calls the CAN part of its chips.", "can-bus"),
    ("USB", "USB stands for Universal Serial Bus. One cable carries the data and five volts.", "usb"),
    ("HID", "HID stands for Human Interface Device. A keyboard and a mouse are such devices, and a board with USB can be one as well.", "usb-keyboard"),
    ("CDC", "CDC stands for Communications Device Class. It is how a board with USB shows up as a serial port.", "usb-device"),
    ("GND", "GND stands for ground. It is the zero from which every voltage on the board is measured.", "common-ground"),
    ("VCC", "VCC stands for the voltage at the common collector, a word from the days of the first transistors. Today it is the plus supply of a part.", ""),
    ("VDD", "VDD stands for the voltage at the drain of a transistor. Today it is the plus supply of a chip.", ""),
    ("VSS", "VSS stands for the voltage at the source of a transistor. On nearly every chip that is ground.", "common-ground"),
    ("VBUS", "VBUS stands for the voltage of the USB bus. It is the five volts that come out of the cable.", "vbus"),
    ("VIN", "VIN stands for voltage in. Through that pin the board takes its power.", "regulator"),
    ("VREF", "VREF stands for reference voltage. It is what an analog reading is measured against.", "vref"),
    ("EN|CHIP_EN", "EN stands for enable. While that pin is low, the chip is held in reset or switched off.", "en-pin"),
    ("RST|NRST", "RST stands for reset. Pulled low, it starts the chip or the part anew.", "reset"),
    ("ENA|ENB", "ENA stands for Enable A, and ENB for Enable B. They switch the two sides of a motor driver on, and PWM on them sets the speed.", "motor"),
    ("IN1|IN2|IN3|IN4", "IN stands for Input. On a driver for motors IN1 and IN2 say which way the first one turns, and IN3 and IN4 the second.", "motor"),
    ("STBY", "STBY stands for Standby. A driver sleeps until this leg gets 3.3 volts.", "motor"),
    ("VM|VMOT", "VM stands for Voltage of the Motor. The battery of the motor goes there, and not the 3.3 volts of the board.", "motor"),
    ("TRIG", "TRIG is short for Trigger. A short pulse on it tells an ultrasonic sensor to send its sound.", "distance"),
    ("ECHO", "ECHO is the leg of an ultrasonic sensor that stays high as long as its sound is on the way. From that time comes the distance.", "distance"),
    ("SIG", "SIG stands for Signal. This leg goes to a pin of your board, and the other two are plus and ground.", "where-wires-go"),
    ("CLK", "CLK stands for Clock. With each beat of this line one bit goes over the data line beside it.", "spi"),
    ("DIO", "DIO stands for Data In and Out. On four digits with a TM1637 the numbers go over it, with CLK beside it.", "tm1637"),
    ("DIN", "DIN stands for Data In. It is the end of a strip or the leg of a display where the data go in.", "neopixel"),
    ("DOUT", "DOUT stands for Data Out. There the data come out, at the far end of a strip or at a sensor.", "neopixel"),
    ("AOUT|AO", "AO stands for Analog Out. A sensor module gives its reading there as a voltage, for a pin that can measure.", "adc"),
    ("NC", "NC has two meanings. On a chip it is a pin that is not connected. On a relay it is the contact that is normally closed.", ""),
    ("NO", "NO stands for normally open. That contact of a relay closes when the relay is switched on.", "relay"),
    ("COM", "COM has two meanings. On a relay it is the common contact, and a COM port is a communication port of your computer.", ""),
    ("GP", "GP stands for general purpose. GP15 on a Pico is pin 15 of the chip, and not the fifteenth leg of the board.", "pin-map"),
    ("BOOTSEL", "BOOTSEL stands for boot select. Held down while you plug the Pico in, it makes the board wait for a new program.", "boot-mode"),
    ("GPIO", "GPIO stands for General-Purpose Input and Output. Your program can read or switch such a pin.", "gpio"),
    ("IO|I/O", "IO stands for input and output. Your program reads an input, and it switches an output.", "pin-in-or-out"),
    ("OD", "OD stands for open drain. Such a pin can only pull a wire low, and a resistor pulls it high again.", "pin-modes"),
    ("PP", "PP stands for push-pull. Such a pin drives its wire both high and low by itself.", "pin-modes"),
    ("PWM", "PWM stands for Pulse-Width Modulation. A pin goes on and off very fast, and the width of the pulse sets how much gets through.", "pwm"),
    ("ADC", "ADC stands for Analog-to-Digital Converter. It turns a voltage into a number.", "adc"),
    ("DAC", "DAC stands for Digital-to-Analog Converter. It turns a number into a voltage.", "dac"),
    ("DMA", "DMA stands for Direct Memory Access. Data moves by itself while the processor does something else.", "dma"),
    ("PIO", "PIO stands for Programmable Input and Output. An RP2040 runs tiny programs there, beside its processor.", "pio"),
    ("RMT", "RMT stands for Remote Control Transceiver. On an ESP32 it sends and reads exact pulses, for remotes and for colored lights.", "ir-remote"),
    ("RTC", "RTC stands for Real-Time Clock. It keeps the time, often with a small battery of its own.", "rtc"),
    ("ISR", "ISR stands for Interrupt Service Routine. It is the function that runs when an interrupt comes.", "interrupt-write"),
    ("IRQ", "IRQ stands for Interrupt Request. With it a part asks the processor to stop and look.", "interrupt-write"),
    ("NVIC", "NVIC stands for Nested Vectored Interrupt Controller. On a Cortex-M chip it decides which interrupt runs first.", "priorities"),
    ("FPU", "FPU stands for Floating-Point Unit. It is the part of a processor that calculates with decimals.", "floats"),
    ("WDT|WDG", "WDT stands for watchdog timer. It restarts the chip when the program no longer reports.", "watchdog"),
    ("PLL", "PLL stands for Phase-Locked Loop. It makes the fast clock of a chip out of a slow crystal.", ""),
    ("MCU", "MCU stands for Microcontroller Unit. It is a whole small computer in one chip.", "microcontroller"),
    ("CPU", "CPU stands for Central Processing Unit. It is the part that carries out your program.", "microcontroller"),
    ("SoC", "SoC stands for System on a Chip. Processor, memory and radio sit in one piece.", "chip-and-board"),
    ("IC|ICs", "IC stands for Integrated Circuit. It is the full name of what everybody calls a chip.", "chip-and-board"),
    ("PCB|PCBs", "PCB stands for Printed Circuit Board. It is the plate with copper lines that holds the parts and joins them.", "schematic"),
    ("RAM", "RAM stands for Random-Access Memory. It holds your values while the program runs, and forgets them without power.", "flash-ram"),
    ("ROM", "ROM stands for Read-Only Memory. What is in it was put there in the factory and stays.", "flash-ram"),
    ("SRAM", "SRAM stands for Static Random-Access Memory. It is the kind of RAM inside your chip.", "flash-ram"),
    ("PSRAM", "PSRAM stands for Pseudo-Static Random-Access Memory. It is extra memory in a chip beside the processor.", "flash-ram"),
    ("EEPROM", "EEPROM stands for Electrically Erasable Programmable Read-Only Memory. It keeps a value without power.", "eeprom"),
    ("NVS", "NVS stands for Non-Volatile Storage. It is the place in the flash of an ESP32 that keeps settings without power.", "eeprom"),
    ("AVR", "AVR is the family of chips on the older Arduino boards. Its makers say that the name stands for nothing. Most people read Alf and Vegard's RISC processor, after the two students who designed it.", ""),
    ("PIC", "PIC once stood for Peripheral Interface Controller. Today it is only the name of a family of chips by Microchip.", ""),
    ("ARM", "ARM first stood for Acorn RISC Machine, and later for Advanced RISC Machines. Today Arm is only a name.", "riscv-or-arm"),
    ("RISC", "RISC stands for Reduced Instruction Set Computer. Such a processor has few and simple instructions.", "riscv-or-arm"),
    ("RISC-V|RISCV", "RISC-V stands for the fifth RISC design from the university in Berkeley. Everybody may build a chip after it.", "riscv-or-arm"),
    ("ESP", "ESP comes from Espressif, the company in Shanghai that makes these chips.", "esp32-kinds"),
    ("ESP32", "ESP comes from Espressif, the company that makes the chip, and 32 says that it works on 32 bits at a time.", "esp32-kinds"),
    ("STM32", "ST is the maker, STMicroelectronics. M stands for microcontroller, and 32 for its 32 bits.", "stm32-first"),
    ("RP2040", "RP stands for Raspberry Pi. The figures tell that it has two cores, which kind they are, how much RAM there is, and that there is no flash inside.", "pico-first"),
    ("HAL", "HAL stands for Hardware Abstraction Layer. It is the crate that gives pins and buses plain functions.", "hal-pac"),
    ("PAC", "PAC stands for Peripheral Access Crate. It gives you every register of a chip by its name.", "hal-pac"),
    ("BSP", "BSP stands for Board Support Package. In Rust it is a crate that knows the pins of one board.", "hal-pac"),
    ("SVD", "SVD stands for System View Description. In that file the maker lists every register of a chip.", "svd"),
    ("RTT", "RTT stands for Real-Time Transfer. The chip prints through the debug probe, without a serial port.", "rtt-defmt"),
    ("SWD", "SWD stands for Serial Wire Debug. A debug probe reaches a chip through its two wires.", "debug-probe"),
    ("JTAG", "JTAG stands for Joint Test Action Group, the people who wrote that standard. A debug probe speaks it with the chip.", "debug-probe"),
    ("GDB", "GDB stands for GNU Debugger. It stops a program and shows what is in its variables.", "debug-on-board"),
    ("ELF", "ELF stands for Executable and Linkable Format. It is the file that the build makes.", "elf-file"),
    ("UF2", "UF2 stands for USB Flashing Format. You copy such a file onto the board, and it becomes the program.", "uf2"),
    ("IDE", "IDE stands for Integrated Development Environment. You write, build and upload in one window, as you do here.", ""),
    ("SDK", "SDK stands for Software Development Kit. It is the tools and libraries that a maker gives with a chip. Rust has crates instead, and Liyab installs them for you.", ""),
    ("API|APIs", "API stands for Application Programming Interface. It is the list of what you may ask of a library or of a web server.", "http"),
    ("CLI", "CLI stands for Command-Line Interface. You type commands instead of pressing buttons.", "cargo-terminal"),
    ("OS", "OS stands for Operating System. A small chip has none, and your program has it all to itself.", "no-std"),
    ("RTOS", "RTOS stands for Real-Time Operating System. It shares one processor among several tasks, and sees that the urgent one runs in time.", ""),
    ("FSM", "FSM stands for Finite State Machine. The program is in one state at a time, and an event takes it to the next.", "state-machine"),
    ("PID", "PID stands for Proportional, Integral, Derivative. Three shares together steer toward a value.", "pid"),
    ("FIFO", "FIFO stands for First In, First Out. What came first leaves first, as in a queue at a counter.", "buffer"),
    ("LIFO", "LIFO stands for Last In, First Out. What came last leaves first, as from a pile of plates.", ""),
    ("CRC", "CRC stands for Cyclic Redundancy Check. It is a number that shows whether the bytes arrived as they were sent.", "checksum"),
    ("MSB", "MSB stands for Most Significant Bit. It counts the most, and it is written at the left.", "hex-binary"),
    ("LSB", "LSB stands for Least Significant Bit. It counts for one, and it is written at the right.", "hex-binary"),
    ("ASCII", "ASCII stands for American Standard Code for Information Interchange. It gives every letter a number.", "ascii"),
    ("UTF-8|UTF8", "UTF-8 stands for Unicode Transformation Format with 8 bits. It writes the letters of every language as one to four bytes.", "ascii"),
    ("UB", "UB stands for undefined behavior. The language promises nothing about what such a program does.", "unsafe"),
    ("FFI", "FFI stands for Foreign Function Interface. Through it Rust calls functions that are written in C.", "c-library"),
    ("LED|LEDs", "LED stands for Light-Emitting Diode. Current goes through it one way only.", "led"),
    ("RGB", "RGB stands for red, green and blue. Every color of a light is mixed from these three.", "neopixel"),
    ("OLED", "OLED stands for Organic Light-Emitting Diode. Every dot of such a screen shines by itself.", "how-screen"),
    ("LCD", "LCD stands for Liquid-Crystal Display. It lets light through or holds it back.", "lcd-contrast"),
    ("TFT", "TFT stands for Thin-Film Transistor. Behind every dot of such a screen sits a small transistor.", ""),
    ("LDR", "LDR stands for Light-Dependent Resistor. Its resistance falls when light falls on it.", "ldr"),
    ("NTC", "NTC stands for Negative Temperature Coefficient. Its resistance falls when it gets warmer.", "thermistor-read"),
    ("PIR", "PIR stands for Passive Infrared. It sees warmth that moves, and sends nothing out itself.", "pir"),
    ("IR", "IR stands for infrared. It is light that we cannot see.", "ir-remote"),
    ("DHT", "DHT stands for digital humidity and temperature. A DHT11 and a DHT22 measure both.", "how-temperature"),
    ("RFID", "RFID stands for Radio-Frequency Identification. A card without a battery tells its number to a reader.", "rfid"),
    ("NFC", "NFC stands for Near-Field Communication. It is the kind of RFID that phones use.", "rfid"),
    ("GPS", "GPS stands for Global Positioning System. A receiver works out where it is from the signals of satellites.", "gps"),
    ("GNSS", "GNSS stands for Global Navigation Satellite System. GPS is the best known of them.", "gps"),
    ("NMEA", "NMEA stands for National Marine Electronics Association. A GPS module writes its lines the way they laid down.", "gps"),
    ("IMU", "IMU stands for Inertial Measurement Unit. It feels turning, and it feels speeding up.", ""),
    ("MEMS", "MEMS stands for Micro-Electro-Mechanical Systems. They are tiny moving parts inside a chip, as in an accelerometer.", ""),
    ("DOF", "DOF stands for degrees of freedom. It counts in how many ways a sensor measures movement.", ""),
    ("DC", "DC stands for Direct Current. It flows one way all the time, as from a battery.", ""),
    ("AC", "AC stands for Alternating Current. It changes its direction many times a second, as in a wall socket. Keep your board away from that.", ""),
    ("BLDC", "BLDC stands for Brushless Direct Current. Such a motor has no brushes, and needs a driver that turns the current round.", ""),
    ("ESC", "ESC stands for Electronic Speed Controller. It drives a brushless motor, and listens to the same pulses as a servo.", ""),
    ("BJT", "BJT stands for Bipolar Junction Transistor. A small current into its base switches a larger one.", "transistor"),
    ("FET", "FET stands for Field-Effect Transistor. A voltage at its gate switches it.", "switch-choice"),
    ("MOSFET|MOSFETs", "MOSFET stands for Metal-Oxide-Semiconductor Field-Effect Transistor. A voltage at its gate switches a large current.", "switch-choice"),
    ("NPN", "NPN stands for negative, positive, negative, the three layers of such a transistor. It switches the ground side of a load.", "transistor"),
    ("PNP", "PNP stands for positive, negative, positive, the three layers of such a transistor. It switches the plus side of a load.", "transistor"),
    ("LDO", "LDO stands for Low Dropout. Such a regulator still works when its input is only a little above its output.", "regulator"),
    ("ESD", "ESD stands for Electrostatic Discharge. It is the spark from your finger that can kill a chip.", ""),
    ("EMF", "EMF stands for Electromotive Force. A coil that is switched off pushes back with it, and the diode across the coil catches that.", "flyback"),
    ("TTL", "TTL stands for Transistor-Transistor Logic. Today it mostly means serial signals of 5 or of 3.3 volts.", ""),
    ("CMOS", "CMOS stands for Complementary Metal-Oxide-Semiconductor. Nearly every chip of today is made that way.", ""),
    ("FPGA", "FPGA stands for Field-Programmable Gate Array. You lay out its circuits yourself, instead of writing a program for a processor.", ""),
    ("ASIC", "ASIC stands for Application-Specific Integrated Circuit. It is a chip that is made for one job.", ""),
    ("PLC", "PLC stands for Programmable Logic Controller. It is the computer that runs machines in a factory.", ""),
    ("SPDT", "SPDT stands for Single Pole, Double Throw. One contact goes to either of two others.", ""),
    ("SMD", "SMD stands for Surface-Mounted Device. Such a part is soldered onto the face of a board, without holes.", "soldering"),
    ("DIP", "DIP stands for Dual In-line Package. Such a chip has two rows of legs and fits a breadboard.", "breadboard"),
    ("FR4|FR-4", "FR stands for flame retardant, and the 4 for the kind of glass and resin. Most circuit boards are made of it.", ""),
    ("JST", "JST stands for Japan Solderless Terminal, the company that makes these small plugs.", ""),
    ("AWG", "AWG stands for American Wire Gauge. The larger the number, the thinner the wire.", ""),
    ("RMS", "RMS stands for Root Mean Square. It is the steady voltage that would give the same heat.", ""),
    ("DMM", "DMM stands for Digital Multimeter. It measures voltage, current and resistance.", "multimeter"),
    ("KVL", "KVL stands for Kirchhoff's Voltage Law. Once round a loop, all the voltages add up to zero.", ""),
    ("KCL", "KCL stands for Kirchhoff's Current Law. What flows into a point flows out of it again.", ""),
    ("FFT", "FFT stands for Fast Fourier Transform. It tells which frequencies are in a signal.", ""),
    ("DSP", "DSP stands for Digital Signal Processing. It is arithmetic on a stream of samples, such as sound.", ""),
    ("LiPo", "LiPo stands for lithium polymer. Such a battery is light and strong, and needs a charger that is made for it.", "battery"),
    ("mAh", "mAh stands for milliamp hours. It tells how much a battery holds. 1,000 of them give 100 milliamps for ten hours.", "battery-life"),
    ("IoT", "IoT stands for Internet of Things. Things that are no computers send what they measure, and take orders.", "iot"),
    ("MQTT", "MQTT once stood for MQ Telemetry Transport. Today it is only a name, for short messages that go through a broker.", "mqtt"),
    ("QoS", "QoS stands for Quality of Service. In MQTT it sets how surely a message arrives.", "mqtt-more"),
    ("HTTP", "HTTP stands for Hypertext Transfer Protocol. It is how a browser asks for a page.", "http"),
    ("HTTPS", "HTTPS stands for Hypertext Transfer Protocol Secure. It is HTTP that nobody on the way can read.", "https"),
    ("HTML", "HTML stands for Hypertext Markup Language. Web pages are written in it.", "page-in-program"),
    ("CSS", "CSS stands for Cascading Style Sheets. It says how a web page looks.", "page-in-program"),
    ("JSON", "JSON stands for JavaScript Object Notation. It writes data as text, with names and values.", "json"),
    ("CSV", "CSV stands for Comma-Separated Values. Every line is a row, and a comma stands between two values.", "readings-to-excel"),
    ("TOML", "TOML stands for Tom's Obvious Minimal Language. The file Cargo.toml is written in it.", "cargo-toml"),
    ("URL", "URL stands for Uniform Resource Locator. It is the address of a page.", "http"),
    ("TCP", "TCP stands for Transmission Control Protocol. What is sent arrives whole and in order, or you are told.", "tcp-udp"),
    ("UDP", "UDP stands for User Datagram Protocol. It sends single packets and promises nothing.", "tcp-udp"),
    ("IP", "IP stands for Internet Protocol. An IP address is the number by which a device is reached.", "ip-address"),
    ("DHCP", "DHCP stands for Dynamic Host Configuration Protocol. With it the router hands out the addresses.", "ip-address"),
    ("DNS", "DNS stands for Domain Name System. It turns the name of a server into its number.", "dns"),
    ("mDNS", "mDNS stands for Multicast DNS. With it the board tells the network its name.", "mdns"),
    ("NTP", "NTP stands for Network Time Protocol. With it a board asks for the time of day.", "ntp"),
    ("LAN", "LAN stands for Local Area Network. It is everything behind your router.", ""),
    ("SSID", "SSID stands for Service Set Identifier. It is the name of a Wi-Fi network.", "ssid-password"),
    ("WPA|WPA2|WPA3", "WPA stands for Wi-Fi Protected Access. It keeps strangers out of a Wi-Fi network.", "ssid-password"),
    ("AP", "AP stands for Access Point. The board makes a Wi-Fi network of its own, and your phone joins it.", "access-point"),
    ("STA", "STA stands for station. The board joins a Wi-Fi network that is already there.", "ssid-password"),
    ("WiFi|Wi-Fi", "Wi-Fi is a made-up name. It does not stand for Wireless Fidelity, though many people think so.", "ble-or-wifi"),
    ("TLS", "TLS stands for Transport Layer Security. It is the encryption under HTTPS.", "https"),
    ("SSL", "SSL stands for Secure Sockets Layer. It is the old name of what is called TLS today.", "https"),
    ("MAC", "MAC stands for Media Access Control. A MAC address is the number that a radio gets in the factory.", "mac-address"),
    ("RSSI", "RSSI stands for Received Signal Strength Indicator. It tells how strongly a radio hears the other side.", "rssi"),
    ("OTA", "OTA stands for Over the Air. The board takes a new program through Wi-Fi, without a cable.", "ota"),
    ("BLE", "BLE stands for Bluetooth Low Energy. It sends little, and a small battery lasts for months.", "ble"),
    ("GATT", "GATT stands for Generic Attribute Profile. It is the list of values that a Bluetooth device offers.", "ble-gap-gatt"),
    ("GAP", "GAP stands for Generic Access Profile. It says who advertises and who connects.", "ble-gap-gatt"),
    ("UUID", "UUID stands for Universally Unique Identifier. It is a number so long that nobody else has the same.", "ble-uuid"),
    ("LoRa", "LoRa stands for long range. Small messages go for kilometers with little power.", "lora"),
    ("RF", "RF stands for radio frequency. It is what an antenna sends and hears.", ""),
    ("fn", "fn stands for function. With it a function of your own begins.", "how-function"),
    ("mut", "mut stands for mutable. A value may change only when you say so.", "mutability"),
    ("impl", "impl stands for implementation. In that block stand the functions that belong to a type.", "methods"),
    ("pub", "pub stands for public. What is marked with it may be used from other files.", "visibility"),
    ("mod", "mod stands for module. It is a part of your program with a name of its own.", "modules"),
    ("dyn", "dyn stands for dynamic. Which type it is, is found out while the program runs.", "monomorphization"),
    ("enum", "enum stands for enumeration. A value of it is exactly one of the kinds you list.", "enum-or-struct"),
    ("struct", "struct stands for structure. It holds several values that belong together.", "enum-or-struct"),
    ("str", "str stands for string, the word for text in a program.", "strings"),
    ("Vec", "Vec stands for vector. It is a list that can grow.", "vec"),
    ("const", "const stands for constant. Its value is fixed when the program is built.", "constants"),
    ("u8", "u8 stands for an unsigned integer of 8 bits. It holds whole numbers from 0 to 255.", "which-integer"),
    ("u16", "u16 stands for an unsigned integer of 16 bits. It holds whole numbers from 0 to 65,535.", "which-integer"),
    ("u32", "u32 stands for an unsigned integer of 32 bits. It holds whole numbers from 0 to a little over four billion.", "which-integer"),
    ("i32", "i32 stands for an integer of 32 bits with a sign. It holds whole numbers from about minus two billion to two billion.", "which-integer"),
    ("usize", "usize stands for an unsigned integer of the size of an address. Places in a list are counted with it.", "integers"),
    ("f32", "f32 stands for a floating-point number of 32 bits. It holds decimals, to about seven figures.", "floats"),
    ("bool", "bool is short for Boolean, after George Boole. It is either true or false.", "bool"),
    ("char", "char is short for character. It holds one letter.", "char"),
    ("cfg", "cfg stands for configuration. A line marked with it is built only where that fits.", ""),
    ("std", "std stands for standard library. A small chip does without it.", "no-std"),
    ("no_std|no-std", "no_std says that the program does without the standard library. It brings along only what works without an operating system.", "no-std"),
    ("Rc", "RC has two meanings. In Rust it stands for Reference Counted, a value that several owners share. In electronics it is a resistor with a capacitor.", ""),
    ("Arc", "Arc stands for Atomically Reference Counted. It is an Rc that several threads may share.", ""),
    ("init", "init is short for initialize. A Liyab sketch gets the board ready with it.", "how-frame"),
    ("hex", "hex is short for hexadecimal. It counts with sixteen figures, 0 to 9 and A to F.", "hex-binary"),
    ("bin", "bin is short for binary. It counts with two figures, 0 and 1.", "hex-binary"),
    ("oct", "oct is short for octal. It counts with eight figures, 0 to 7.", "hex-binary"),
    ("dec", "dec is short for decimal. It counts with ten figures, the way we do.", "hex-binary"),
];

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Short {
    /// As it is usually written.
    written: &'static str,
    says: &'static str,
    note: &'static str,
}

/// What a question wants to know of a short form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wants {
    /// The words behind the letters: "what does SPI stand for".
    Letters,
    /// What the thing is: "what is SPI".
    Thing,
}

/// The words that such a question is made of, beside the letters themselves.
const AROUND: &str = "what whats wat wht does do did is are was were the a an letters letter initials abbreviation abbreviations \
    acronym acronyms abbreviated term terms word words name names called it its true that this can could you tell me us please pls i \
    we know want to wonder forgot actually really even exactly originally so and or by way pin pins part parts chip chips bus \
    wire wires sensor sensors module modules protocol cable memory thing in of on for my your board boards electronics programming \
    arduino rust embedded english something anything official just again quick question hey";

/// Short forms that are words of English as well. Only "what does CAN stand for" asks about the bus.
const PLAIN_WORDS: &[&str] = &["can", "no", "gap"];

/// Every way to write a short form, in small letters and figures.
fn known() -> &'static BTreeMap<String, Short> {
    static READ: OnceLock<BTreeMap<String, Short>> = OnceLock::new();
    READ.get_or_init(|| {
        let mut known = BTreeMap::new();
        for (written, says, note) in LETTERS {
            let short = Short { written: written.split('|').next().unwrap_or(written), says, note };
            for way in written.split('|') {
                known.insert(plain(&way.replace('\u{b2}', "2")), short);
            }
        }
        known
    })
}

/// The words of a question as they were written, with what belongs into a name left in it: RISC-V, I/O, no_std.
fn written_words(question: &str) -> Vec<String> {
    let belongs = |letter: char| letter.is_alphanumeric() || matches!(letter, '-' | '_' | '/' | '\'' | '\u{2019}');
    question
        .replace('\u{b2}', "2")
        .split(|letter: char| !belongs(letter))
        .map(|word| word.replace(['\'', '\u{2019}'], ""))
        .map(|word| word.trim_matches(|letter: char| !letter.is_alphanumeric()).to_string())
        .filter(|word| !word.is_empty())
        .collect()
}

/// The short forms among these words. Nothing when there is any other word that tells something.
fn shorts_in(words: &[String]) -> Option<Vec<Short>> {
    let mut found: Vec<Short> = Vec::new();
    for (at, word) in words.iter().enumerate() {
        let small = plain(word);
        let is_asked_for = at > 0
            && ["does", "do", "of", "letters", "acronym", "abbreviation", "term", "word"].contains(&plain(&words[at - 1]).as_str());
        let is_only_a_word = PLAIN_WORDS.contains(&small.as_str())
            && !is_asked_for
            && !(word.len() > 1 && word.chars().all(|letter| letter.is_ascii_uppercase()));
        if let Some(short) = known().get(&small).filter(|_| !is_only_a_word) {
            if !found.contains(short) {
                found.push(*short);
            }
        } else if !AROUND.split_ascii_whitespace().any(|around| around == small) {
            // "What does DHT in DHT22 stand for": the part is named after it.
            let bare = small.trim_end_matches(|letter: char| letter.is_ascii_digit());
            if !found.iter().any(|short| plain(short.written) == bare) {
                return None;
            }
        }
    }
    Some(found).filter(|found| !found.is_empty())
}

/// What a question wants to know, and of which short forms. Nothing when it asks something else.
fn asked(question: &str) -> Option<(Wants, Vec<Short>)> {
    if question.len() > 140 || question.contains(['`', '{', '(', '=', ';']) {
        return None;
    }
    let words = written_words(question);
    let small: Vec<String> = words.iter().map(|word| plain(word)).collect();
    let is = |at: usize, any: &[&str]| small.get(at).is_some_and(|word| any.contains(&word.as_str()));
    // "What does X stand for", "X stands for", "what is X short for", "is X an acronym for something".
    let until = (1..small.len()).find(|&at| {
        is(at + 1, &["for"]) && is(at, &["stand", "stands", "stood", "standing", "short", "acronym", "abbreviation", "abbreviated"])
    });
    if let Some(until) = until {
        let more = &small[until + 2..];
        let goes_on = more.len() > 8
            || more.iter().any(|word| ["how", "why", "where", "when", "which", "work", "works", "use", "used", "does", "do"].contains(&word.as_str()));
        let found = shorts_in(&words[..until])?;
        return Some((if goes_on { Wants::Thing } else { Wants::Letters }, found));
    }
    // "Full form of X", "X in full", "what is the acronym X".
    const IN_FULL: &[&str] = &["full", "form", "long", "whole", "meaning", "meanings", "mean", "means", "spelled", "written", "out", "define", "definition"];
    let rest: Vec<String> = words.iter().zip(&small).filter(|(_, word)| !IN_FULL.contains(&word.as_str())).map(|(word, _)| word.clone()).collect();
    let says = |any: &[&str]| small.iter().any(|word| any.contains(&word.as_str()));
    // Side by side: "is RAM full" asks about something else.
    let is_in_full = small.windows(2).any(|two| {
        matches!(
            (two[0].as_str(), two[1].as_str()),
            ("full" | "long" | "whole", "form" | "name" | "meaning") | ("in", "full") | ("spelled" | "written", "out")
        )
    });
    if is_in_full || says(&["acronym", "abbreviation", "letters", "initials"]) {
        return shorts_in(&rest).map(|found| (Wants::Letters, found));
    }
    let asks_what_it_is = is(0, &["what", "whats", "wat", "wht", "define"]) || says(&["meaning", "mean", "means", "definition"]);
    if asks_what_it_is && small.len() <= 9 {
        return shorts_in(&rest).filter(|found| found.len() == 1).map(|found| (Wants::Thing, found));
    }
    None
}

/// The name of the recording of one of them.
fn voice_of(short: &Short) -> String {
    format!("ask/stands-{}", plain(short.written))
}

/// What the letters stand for, when that is asked. Of a thing no note speaks of, also when it is asked what it is.
pub(super) fn reply(question: &str) -> Option<Answer> {
    let (wants, found) = asked(question)?;
    if found.len() > 2 || (wants == Wants::Thing && !found.first()?.note.is_empty()) {
        return None;
    }
    told(wants, &found)
}

/// "What is SRAM?", when none of the notes is a sure answer: the sentence on the thing, and the note it leads to.
pub(super) fn of_the_thing(question: &str) -> Option<Answer> {
    let (wants, found) = asked(question)?;
    told(wants, &found).filter(|_| wants == Wants::Thing && found.len() == 1)
}

fn told(wants: Wants, found: &[Short]) -> Option<Answer> {
    let first = found.first()?;
    let title = if wants == Wants::Letters && found.len() == 1 && first.says.contains("stand") {
        format!("What {} stands for", first.written)
    } else {
        found.iter().map(|short| short.written).collect::<Vec<_>>().join(" and ")
    };
    Some(Answer {
        also: found.get(1).map(|short| short.says.to_string()).unwrap_or_default(),
        related: found
            .iter()
            .filter_map(|short| answers::find(short.note))
            .map(|note| (note.title.clone(), note.title.clone()))
            .fold(Vec::new(), |mut notes, note| {
                if !notes.contains(&note) {
                    notes.push(note);
                }
                notes
            }),
        ..Answer::new(title, first.says).said_as(voice_of(first))
    })
}

/// "What is SPI?" is answered by its note, and the words behind the letters stand below it.
pub(super) fn below(answer: &mut Answer, question: &str) {
    let Some(note) = answer.voice.as_deref().and_then(|voice| voice.strip_prefix("ask/")) else { return };
    if !answer.also.is_empty() {
        return;
    }
    if let Some((_, found)) = asked(question) {
        if let Some(short) = found.first().filter(|short| found.len() == 1 && short.note == note) {
            let first = short.says.split_inclusive(". ").next().unwrap_or(short.says).trim_end();
            // Where the note begins with the very words, nothing is said twice.
            let long = first.split_once("stands for ").map_or(first, |(_, long)| long).trim_end_matches('.');
            if !answer.text.to_ascii_lowercase().replace('-', " ").contains(&long.to_ascii_lowercase().replace('-', " ")) {
                answer.also = first.to_string();
            }
        }
    }
}

/// The note that tells more about what was answered here: what "how do I use it" leans on.
pub(super) fn note_behind(recording: &str) -> Option<&'static Note> {
    let letters = recording.strip_prefix("stands-")?;
    known().get(letters).and_then(|short| answers::find(short.note))
}

/// Everything she says here, for the recorder: the name of each recording and its words.
pub(super) fn spoken() -> impl Iterator<Item = (String, String)> {
    LETTERS.iter().map(|(written, says, note)| {
        let short = Short { written: written.split('|').next().unwrap_or(written), says, note };
        (voice_of(&short), says.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters_of(question: &str) -> Option<&'static str> {
        reply(question).map(|answer| known()[answer.voice.unwrap().strip_prefix("ask/stands-").unwrap()].written)
    }

    #[test]
    fn who_asks_for_the_letters_gets_the_words_behind_them() {
        for (question, wanted) in [
            ("What does SPI stand for?", "SPI"),
            ("what does i2c stand for", "I2C"),
            ("What does I\u{b2}C stand for?", "I2C"),
            ("what does the word LED actually stand for", "LED"),
            ("PWM stands for?", "PWM"),
            ("what is ADC short for", "ADC"),
            ("full form of UART", "UART"),
            ("gpio full form", "GPIO"),
            ("what is PWM in full", "PWM"),
            ("what does CAN stand for", "CAN"),
            ("what does can stand for", "CAN"),
            ("can you tell me what PIR stands for", "PIR"),
            ("what does the SDA pin stand for", "SDA"),
            ("what does DHT in DHT22 stand for", "DHT"),
            ("does avr stand for alf and vegard", "AVR"),
            ("is wifi an acronym for wireless fidelity", "WiFi"),
            ("what does fn stand for in rust", "fn"),
            ("what does RS-232 stand for", "RS232"),
            ("what is the abbreviation RISC-V", "RISC-V"),
        ] {
            assert_eq!(letters_of(question), Some(wanted), "{question}");
        }
        let both = reply("what do SDA and SCL stand for").unwrap();
        assert!(both.text.contains("serial data") && both.also.contains("serial clock"), "{both:?}");
    }

    #[test]
    fn who_asks_for_the_thing_gets_its_note_or_the_sentence_where_there_is_none() {
        // There is a note on these.
        for question in ["what is SPI", "what does PWM mean", "what is an LED", "whats i2c"] {
            assert_eq!(letters_of(question), None, "{question}");
        }
        // And none on these.
        for (question, wanted) in [("what does VCC mean", "VCC"), ("what is a plc", "PLC"), ("what is an RTOS?", "RTOS"), ("fpga meaning", "FPGA")] {
            assert_eq!(letters_of(question), Some(wanted), "{question}");
        }
    }

    #[test]
    fn nothing_else_is_taken_for_such_a_question() {
        for question in [
            "what can i use as a stand for my board",
            "what can stand for a resistor",
            "how do i make an LED stand for a status",
            "what does this symbol stand for",
            "what does error E0382 stand for",
            "what is the full scale of the adc",
            "what is the adc value for 2 volts",
            "what does spi stand for and how do i use it",
            "what is no",
            "what is the long leg of the LED",
            "the led is on for a short time",
            "is i2c short for distance use only",
            "is ram full",
            "ram is full",
            "what does the long leg of an led mean",
        ] {
            assert_eq!(letters_of(question), None, "{question}");
        }
    }

    #[test]
    fn every_short_form_is_written_once_and_leads_to_a_note_there_is() {
        let ways: Vec<String> = LETTERS.iter().flat_map(|(written, _, _)| written.split('|')).map(|way| plain(&way.replace('\u{b2}', "2"))).collect();
        assert_eq!(ways.iter().collect::<BTreeSet<_>>().len(), known().len());
        for (written, says, note) in LETTERS {
            assert!(note.is_empty() || answers::find(note).is_some(), "{written} leads to {note}");
            assert!(says.len() < 230 && says.ends_with('.') && !says.contains([';', '\u{2014}']), "{written}: {says}");
        }
    }
}
