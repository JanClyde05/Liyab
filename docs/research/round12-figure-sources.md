# Round 12 figures: where each number comes from

Checked 18 December 2026, 12:55 to 14:00, before any figure was shown by a build. Every figure in
`crates/liyab-core/answers/embedded.toml` (`[[note.figures]]`) names its source in its own `source`
field, which the answer shows after it. This file keeps the addresses read.

| Note | Chip | Number | Source read |
|---|---|---|---|
| output-current | ESP32-C3 | 40 mA source (IOH, strongest drive), 28 mA sink (IOL); 20 mA default drive, 10 mA on GPIO2, 3, MTMS, MTDI, 40 mA on GPIO18, 19 | Espressif, ESP32-C3 Series Datasheet, DC characteristics and pin overview, https://documentation.espressif.com/esp32-c3_datasheet_en.pdf; ESP-IDF GPIO drive capability, https://docs.espressif.com/projects/esp-idf/en/stable/esp32c3/api-reference/peripherals/gpio.html |
| output-current | RP2040 | 2, 4, 8 or 12 mA per pad, 4 mA after reset; 50 mA total IOVDD | Raspberry Pi, RP2040 Datasheet 2.19.4 and 5.5.3, https://pip-assets.raspberrypi.com/categories/814-rp2040/documents/RP-008371-DS-1-rp2040-datasheet.pdf |
| output-current | STM32F103 | 8 mA standard, 20 mA relaxed, 25 mA absolute; PC13 to PC15 sink 3 mA; 150 mA total | STMicroelectronics, DS5319 (STM32F103x8/xB), https://www.st.com/resource/en/datasheet/stm32f103c8.pdf |
| pull-up | ESP32-C3 | RPU, RPD 45 kilohms | ESP32-C3 datasheet, DC characteristics (as above) |
| pull-up | RP2040 | 50 to 80 kilohms | RP2040 datasheet, GPIO electrical characteristics (as above) |
| pull-up | STM32F103 | 30, 40, 50 kilohms (min, typ, max) | DS5319, I/O static characteristics (as above) |
| pull-up | none | 10 kilohms usual; 3.3 V / 10 kilohms = 0.33 mA | Arduino, Digital Pins, https://docs.arduino.cc/learn/microcontrollers/digital-pins/ ("A 10 kΩ resistor is a good value for a pull-up or pull-down resistor"); Ohm's law |
| i2c | none | Rp(min) = (VDD − VOL)/IOL = (3.3 − 0.4)/3 mA, about 0.97 kilohm; Rp(max) = tr/(0.8473 Cb): 1000 ns, 100 pF gives 11.8 kilohms; 300 ns gives 3.54 kilohms | NXP UM10204, https://www.nxp.com/docs/en/user-guide/UM10204.pdf; TI SLVA689, https://www.ti.com/lit/an/slva689a/slva689a.pdf |
| flyback | none | diode reverse rating 10 times the circuit voltage, or 2 to 3 times in low-voltage electronics; forward rating above the coil current; a diode lengthens release time; 1N4007 is 1 A, 1,000 V | Omron relay precautions, https://www.ia.omron.com/product/cautions/36/safety_precautions.html; TE Connectivity coil suppression note, https://www.te.com/en/products/relays-and-contactors/electromechanical-relays/intersection/relay-coil-suppression-dc-relays.html |
| adc | ESP32-C3 | 0 to 750, 1,050, 1,300, 2,500 mV by attenuation; the kit uses 11 dB, full scale 2,500 mV (`kit/src/esp.rs`, ANALOG_FULL_MV) | ESP32-C3 datasheet ADC characteristics; ESP-IDF ADC oneshot, https://docs.espressif.com/projects/esp-idf/en/stable/esp32c3/api-reference/peripherals/adc/adc_oneshot.html |
| adc | ESP32 | ADC2 used by Wi-Fi on ESP32; ADC2 oneshot unsupported on ESP32-C3 (unstable, errata); ADC1 = GPIO32 to 39 (ESP32), GPIO0 to 4 (ESP32-C3); the kit reads only those (`kit/src/esp.rs`, analog_pins) | ESP-IDF ADC documentation (v4.4 and stable) |
| adc | RP2040 | 12 bits, GPIO26 to GPIO29 | RP2040 datasheet, ADC |
| adc | STM32F103 | 12 bits, ADC12_IN0 to IN9 on PA0 to PA7, PB0, PB1 | DS5319 pin definitions |
| interrupts | ESP32-C3 | 22 GPIOs, each with GPIO_PINn_INT_TYPE rising, falling, any edge, low or high level | ESP32-C3 Technical Reference Manual, https://documentation.espressif.com/esp32-c3_technical_reference_manual_en.pdf |
| interrupts | RP2040 | 30 GPIOs, each level high, level low, edge high, edge low | RP2040 datasheet 2.19.3 |
| interrupts | STM32F103 | 16 EXTI lines, each one port per pin number (AFIO_EXTICR) | RM0008, https://www.st.com/resource/en/reference_manual/rm0008-stm32f103xx-advanced-armbased-32bit-mcus-stmicroelectronics.pdf |
| eeprom | none | AT24C256C 1,000,000 write cycles; W25Q16JV 100,000 program/erase cycles; the Pico carries a W25Q16JVUXIQ | Microchip AT24C256C datasheet DS20006042; Winbond W25Q16JV datasheet; Raspberry Pi Pico datasheet, https://pip-assets.raspberrypi.com/categories/610-raspberry-pi-pico/documents/RP-008307-DS-2-pico-datasheet.pdf |
| eeprom | STM32F103 | flash endurance 10 kcycles | DS5319, flash memory characteristics |

Not given, because no source states it: the endurance of the flash inside an ESP32-C3FH4 (the
datasheet does not state one), and any figure for the ESP32-S2, S3, C6 or STM32F411, whose
datasheets were not read for this round. Those boards get the figure for no chip in particular,
or none, and a question that wants a number Lia cannot show stops.
