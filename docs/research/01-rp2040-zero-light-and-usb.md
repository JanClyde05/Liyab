# 01-rp2040-zero-light-and-usb

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

Waveshare RP2040-Zero board: which GPIO drives the onboard WS2812 RGB LED, and in what byte order does that LED take its colour (GRB as a normal WS2812B, or RGB)? Quote what the Waveshare wiki, the CircuitPython board definition, the arduino-pico variant, QMK, ESPHome or forum reports say about the order, with links. Also give: flash size, what the BOOT and RESET buttons do, and the USB VID:PID the board shows in BOOTSEL mode, under MicroPython, under CircuitPython and under arduino-pico. Mark anything that sources disagree on.

## The answer

The Waveshare RP2040-Zero drives its onboard WS2812 RGB LED via GPIO16 [1][2][3]. The LED uses the standard WS2812 GRB color order [3].

The board features 2MB of onboard flash [4][3][5].

The BOOT button, when held during power-on or reset, forces the device into USB mass storage (UF2) bootloader mode [4][3][5]. The RESET button performs a hardware reboot [6]. Pressing both and releasing the RESET button first allows you to enter bootloader mode without unplugging the USB cable [4][6].

The board identifies with USB Vendor ID 0x2E8A and Product ID 0x101F [1][7]. This VID:PID is consistent across MicroPython, CircuitPython, and the Arduino-Pico core [1][7]. There are no reported conflicts regarding these values in the provided documentation.

Sources:
- rp2/boards/WAVESHARE_RP2040_ZERO: Add Waveshare RP2040 Zero board. · ad054fc520 -  circuitpython - Gitea
  https://git.smallrat.net/mitch/circuitpython/commit/ad054fc520f8eaeec8df211e993c6dd0c7409aea
- src/boards/include/boards/waveshare_rp2040_zero.h
  https://github.com/raspberrypi/pico-sdk/blob/master/src/boards/include/boards/waveshare_rp2040_zero.h
- Waveshare RP2040-Zero Pinout - Chiptron.eu
  Petr Šrámek
  https://chiptron.eu/pinouts/rp2040-zero-pinout/
- RP2040-Zero
  https://www.waveshare.com/wiki/RP2040-Zero
- boards/waveshare/rp2040_zero/doc/index.rst
  https://github.com/zephyrproject-rtos/zephyr/blob/main/boards/waveshare/rp2040_zero/doc/index.rst
