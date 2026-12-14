# 13-where-the-rows-of-the-pins-are

Asked on 14 December 2026, 14:05, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1. This one was asked after the addresses had been read from the crates that name the registers of each chip and tried on a real ESP32-C3, to find the sections of the manufacturers' documents that the lessons name.

## The question

RP2040 datasheet section number for "SIO: List of Registers" (GPIO_OUT offset 0x010, GPIO_OUT_SET 0x014, GPIO_OUT_CLR 0x018, SIO_BASE 0xd0000000) and the section number and title of the "Address Map" section. Also: ESP32-C3 Technical Reference Manual register names and addresses for GPIO_OUT_REG, GPIO_OUT_W1TS_REG, GPIO_OUT_W1TC_REG (base 0x60004000) and the chapter title they are in. Quote section numbers exactly from the official Raspberry Pi and Espressif documents.

## The answer

In the RP2040 datasheet, the section titled Address Map is 2.2 [1][2]. The list of SIO registers is found in section 2.3.1.7 [1][3].

For the ESP32-C3, the requested registers are located in Chapter 5, titled IO MUX and GPIO Matrix (GPIO, IO MUX) [4]. The register names and addresses (relative to the GPIO base 0x60004000) are:

GPIO_OUT_REG: 0x0004 [4]
GPIO_OUT_W1TS_REG: 0x0008 [4]
GPIO_OUT_W1TC_REG: 0x000C [4]

## Its sources

1. RP2040 Datasheet: A microcontroller by Raspberry Pi. https://pip-assets.raspberrypi.com/categories/814-rp2040/documents/RP-008371-DS-1-rp2040-datasheet.pdf?disposition=inline
2. RP2040 | Docs. https://docs.dirba.io/rp2040/
3. 2.3. Processor subsystem | Docs. https://docs.dirba.io/rp2040/02-03-processor-subsystem/
4. ESP32-C3 Technical Reference Manual. https://documentation.espressif.com/esp32-c3_technical_reference_manual_en.pdf
5. 2.2. Address Map | Docs. https://docs.dirba.io/rp2040/02-02-address-map/

## What was made of it

It agrees with the crates and with the chip. The question named the numbers it asked about, so the answer could hardly have differed in them: what it adds is the two section numbers of the RP2040 datasheet and the title of the chapter of Espressif's manual. The documents themselves were not opened.
