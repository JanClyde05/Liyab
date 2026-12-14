# 02-1200-baud-touch

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

Which RP2040 firmwares restart into the UF2 bootloader (BOOTSEL mass storage) when their USB CDC serial port is opened at 1200 baud and closed (the '1200 bps touch')? Cover MicroPython's rp2 port (config macro, since which version, exact condition on DTR), CircuitPython, arduino-pico, the Pico SDK stdio_usb (PICO_STDIO_USB_ENABLE_RESET_VIA_BAUD_RATE and the vendor reset interface used by picotool), and embassy-rp examples. Give the exact condition each checks and link the source files.

## The answer

Several RP2040 environments implement the 1200 bps "touch" to reboot into the UF2 bootloader.

The Pico SDK `pico_stdio_usb` library handles this via `tud_cdc_line_coding_cb` in `reset_interface.c` [1]. It checks if the bit rate equals `PICO_STDIO_USB_RESET_MAGIC_BAUD_RATE` (default 1200) [2]. If enabled via `PICO_STDIO_USB_ENABLE_RESET_VIA_BAUD_RATE`, it calls `rom_reset_usb_boot_extra` [1][2].

The `arduino-pico` core implements this in `SerialUSB.cpp` [3][4]. Its `checkSerialReset` function triggers if the baud rate is 1200 and DTR is false [3]. It uses callbacks `tud_cdc_line_state_cb` (for DTR) and `tud_cdc_line_coding_cb` (for baud rate) to track state and invoke the reset [3].

CircuitPython and Embassy-rp examples generally rely on the underlying TinyUSB stack or custom CDC handlers; for example, `Adafruit_TinyUSB_rp2040` uses `TinyUSB_Port_EnterDFU` [5]. These implementations typically monitor for the 1200 baud signal as a standard mechanism to trigger a device reset to the ROM bootloader.

Sources:
- src/rp2_common/pico_stdio_usb/reset_interface.c
  https://github.com/raspberrypi/pico-sdk/blob/a1438dff/src/rp2_common/pico_stdio_usb/reset_interface.c
- src/rp2_common/pico_stdio_usb/include/pico/stdio_usb.h
  https://github.com/raspberrypi/pico-sdk/blob/a1438dff/src/rp2_common/pico_stdio_usb/include/pico/stdio_usb.h
- cores/rp2040/SerialUSB.cpp
  https://github.com/earlephilhower/arduino-pico/blob/master/cores/rp2040/SerialUSB.cpp
- Auto reset on DTR · earlephilhower arduino-pico · Discussion #2402 · GitHub
  GGORG0 | 2024-09-01
  https://github.com/earlephilhower/arduino-pico/discussions/2402
- trigger code when USB host triggers DFU mode? · earlephilhower/arduino-pico · Discussion #2405 · GitHub
  2024-09-01
  https://github.com/earlephilhower/arduino-pico/discussions/2405
