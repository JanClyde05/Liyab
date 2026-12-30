# Parts and sensors: what Liyab has a sample for

Written on 13 December 2026 from the examples and lessons themselves, and brought up to date on
27 December: every name of an example or a lesson below was checked against the files.

The request was: "research all sensors, list them all, so we can make samples for it. specially
IoT for the ESP32." This page is that list. It has 53 kinds of part, and for each one
it says how it is wired, what to take care of, and where its sample is.

There are three kinds of sample.

- **Example**: a sketch written with the library of the chip, with nothing hidden. There are
  89 of these, for the ESP32 family. They are what the lessons explain line by line.
- **With the kit**: the same part in a few lines, written with the Liyab kit. There are
  53 of these, and each builds unchanged for the ESP32, the RP2040 and the STM32.
- **Kit word**: the name of the part in the kit, as in `Dht::dht22(board.pin(PIN_A))`.

Where a cell is empty there is nothing of that kind yet. Section 13 lists parts with no
sample at all.

## 1. A voltage on a pin

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| Knob (potentiometer) | a position | its middle leg to an analog pin |  |  | `potentiometer` | `kit-knob`, `kit-knob-servo` | `Analog` | `a-knob` |
| A voltage, or a battery through a divider | millivolts | an analog pin |  | Never more than 3.3 V on the pin: halve a battery with two resistors. | `adc-read`, `millivolts` |  | `Analog` | `measuring-a-voltage`, `reading-a-battery`, `the-adc-of-an-esp32` |
| Light-dependent resistor (LDR) | how bright it is | a divider with 10 kΩ to an analog pin |  |  | `ldr` | `kit-night-light` | `Analog` | `a-light-sensor` |
| NTC thermistor, 10 kΩ | temperature | a divider with 10 kΩ to an analog pin |  |  | `thermistor` |  | `Analog` | `a-thermistor` |
| Joystick module | two positions and a press | two analog pins and one digital |  | Feed it from 3.3 V, not 5 V. | `joystick` |  |  | `a-joystick` |
| Capacitive soil moisture probe | how wet the soil is | an analog pin |  |  | `soil-moisture` | `kit-soil`, `kit-plant-watcher` | `Analog` | `soil-moisture` |
| MQ-2, MQ-135 gas sensor | gas in the air, roughly | an analog pin, through a divider |  | Its heater wants 5 V and its output can reach 5 V: divide it before the pin. | `gas-sensor` |  |  | `a-gas-sensor` |

## 2. Yes or no on a pin

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| Push button | pressed or not | a pin and ground, pulled up from inside |  |  | `button`, `debounce`, `button-interrupt` | `kit-button`, `kit-reaction`, `kit-dice` | `Button` | `a-button`, `debouncing`, `a-button-by-interrupt` |
| PIR motion sensor HC-SR501 | somebody moved | one pin |  | Supply 5 V. Its output is 3.3 V and safe. | `pir` | `kit-pir` | `Pin` | `a-motion-sensor` |
| Reed, tilt, limit and Hall switches | open or closed | a pin and ground |  |  | `switch-sensors` |  |  | `switches-of-other-kinds` |
| Modules with a threshold screw (sound, flame, rain, obstacle) | over the threshold or not | the DO pin of the module to a pin |  | Most pull DO low when they see what they look for. | `comparator-modules` |  |  | `modules-with-a-threshold` |
| Infrared receiver VS1838B, with a remote | which key was pressed | one pin | NEC code |  | `ir-receiver` | `kit-ir-remote` | `IrRemote` | `an-infrared-remote` |
| Rotary encoder KY-040 | turns, and which way | two pins, and a third for its button |  |  | `rotary-encoder` | `kit-encoder` | `RotaryEncoder` | `a-rotary-encoder` |
| Keypad, 4 by 4 | which key is down | the example reads four keys on four pins; the kit example reads all sixteen on eight |  |  | `keypad` | `kit-keypad` | `Keypad` | `a-keypad` |

## 3. Distance, movement and place

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| Ultrasonic HC-SR04 | distance, 2 cm to 4 m | a trigger pin and an echo pin |  | Its echo is 5 V: divide it with two resistors before the pin. | `ultrasonic` | `kit-ultrasonic`, `kit-parking` | `Ultrasonic` | `distance-by-sound` |
| MPU6050 | acceleration and turning, three axes each | I2C | 0x68, or 0x69 |  | `mpu6050` | `kit-mpu6050` | `Mpu6050` | `mpu6050` |
| Compass QMC5883L | the direction of north | I2C | 0x0D | Boards sold as HMC5883L (GY-271) mostly carry this chip. | `compass` |  |  | `a-compass` |
| GPS module NEO-6M | place, time, speed | serial, 9600 baud | NMEA sentences | It has to see the sky, and the first place takes minutes. | `gps` | `kit-gps` | `Gps` | `a-gps-module`, `a-part-that-talks` |

## 4. Temperature and air

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| DHT22 (and DHT11) | temperature and humidity | one pin of its own, with a 10 kΩ pull-up |  | Not more often than every two seconds. | `dht22` | `kit-dht22`, `kit-thermometer` | `Dht` | `a-dht22`, `a-sensor-in-three-lines` |
| DS18B20 | temperature, to a sixteenth of a degree | one wire, with a 4.7 kΩ pull-up |  |  | `ds18b20` | `kit-ds18b20` | `Ds18b20` | `one-wire` |
| SHT31 | temperature and humidity | I2C | 0x44, or 0x45 |  | `sht31` | `kit-sht31` | `Sht31` | `sht31` |
| AHT20 | temperature and humidity | I2C | 0x38 |  | `aht20` | `kit-aht20` | `Aht20` | `aht20` |
| BME280 (and BMP280, without humidity) | temperature, humidity, pressure | I2C | 0x76, or 0x77 |  | `bme280` | `kit-bme280`, `kit-weather-station` | `Bme280` | `bme280`, `many-parts-one-bus` |
| LM75 | temperature | I2C | 0x48 |  |  | `kit-lm75` | `Lm75` |  |
| Infrared thermometer MLX90614 | the temperature of what it looks at | I2C | 0x5A |  | `ir-thermometer` |  |  | `a-thermometer-that-does-not-touch` |
| Carbon dioxide SCD40, SCD41 | CO2, temperature, humidity | I2C | 0x62 |  | `co2` |  |  | `carbon-dioxide` |
| Carbon dioxide MH-Z19 | CO2 | serial, 9600 baud | nine-byte question and answer | Supply 5 V. Its data is 3.3 V. | `co2-uart` |  |  | `question-and-answer` |
| Thermocouple with MAX6675 | temperature up to 1000 °C | SPI, read only |  |  | `thermocouple` |  |  | `spi` |
| Dust sensor PMS5003 | fine dust in the air | serial, 9600 baud | 32-byte frames | Supply 5 V. Its data is 3.3 V. | `dust` |  |  | `dust-in-the-air` |

## 5. Weight, current and finer voltage

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| Load cell with HX711 | weight | a clock pin and a data pin |  |  | `hx711` | `kit-hx711` | `Hx711` | `a-load-cell` |
| INA219 | current, voltage and power of a load | I2C | 0x40 | `milAmps()` or `microAmps()` with a 0.1 ohm shunt. | `ina219` | `kit-ina219` | `Ina219` | `current-and-power` |
| ADS1115 | four voltages, sixteen bits | I2C | 0x48 | `milVolts(input)` or `microVolts(input)`. Keep inputs between 0 V and 3.3 V on a 3.3 V supply. | `ads1115` | `kit-ads1115` | `Ads1115` | `a-finer-converter` |

## 6. Light and color

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| BH1750 | light, in lux | I2C | 0x23, or 0x5C |  | `bh1750` | `kit-bh1750` | `Bh1750` | `i2c` |
| TCS34725 | color: red, green, blue, clear | I2C | 0x29 |  | `tcs34725` |  |  | `a-color-sensor` |

## 7. Displays

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| OLED SSD1306, 128 by 64 | text and drawings | I2C | 0x3C |  | `oled-text`, `oled-shapes` | `kit-oled`, `kit-desk-clock`, `kit-weather-station` | `Oled` | `an-oled-display`, `drawing-on-a-display` |
| Character LCD 1602 with an I2C backpack | two lines of sixteen letters | I2C | 0x27, or 0x3F | It wants 5 V, and then pulls the bus to 5 V: use a level shifter, or a 3.3 V kind. | `lcd1602` | `kit-lcd` | `Lcd` | `a-character-lcd` |
| Four-digit display TM1637 | four digits and a colon | a clock pin and a data pin |  |  | `tm1637` | `kit-tm1637` | `Tm1637` | `a-four-digit-display` |
| LED matrix 8 by 8 with MAX7219 | 64 lights | data, clock, load |  | Supply 5 V. | `led-matrix` | `kit-matrix` | `Max7219` | `an-led-matrix` |
| Shift register 74HC595 | eight more outputs | data, clock, latch |  |  | `shift-register` | `kit-shift-register` | `ShiftRegister` | `a-shift-register` |
| Colored light WS2812 (on the RP2040-Zero) | any color | one data pin | 24 timed bits |  |  | `kit-colors` | `Light` | `the-rp2040` |
| Strip, ring or panel of WS2812 (NeoPixel) | each light its own color | DIN, 5V, GND | 24 timed bits a light | More than ten lights want a supply of 5 V of their own. Never tried on a real strip. |  | `kit-strip` | `Strip` | `a-strip-of-lights` |

## 8. Lights, sound and motion

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| LED with a resistor | on, off, and dimmed | a pin, 220 Ω, the LED, ground |  |  | `led-resistor`, `pwm-fade`, `pwm-by-hand` | `kit-own-led`, `kit-traffic-light`, `kit-dim` | `Light`, `Pwm` | `an-led-of-your-own`, `pwm`, `fading-an-led`, `pins-by-number`, `part-of-the-time` |
| RGB LED | mixed colors | three pins, each with a resistor |  |  | `rgb-led` |  |  | `an-rgb-led` |
| Passive buzzer | notes and tunes | one pin |  |  | `buzzer` | `kit-buzzer` | `Buzzer` | `a-buzzer` |
| Servo SG90 | an angle, 0 to 180 degrees | one pin | a pulse every 20 ms | Feed it from 5 V of its own, not from the 3.3 V pin. | `servo` | `kit-servo`, `kit-knob-servo` | `Servo` | `a-servo` |
| DC motor with a driver (L298N, TB6612) | speed and direction | two pins and a PWM pin; with the kit two pins |  | Never a motor straight on a pin. | `dc-motor` | `kit-motor` | `Motor` | `a-dc-motor`, `part-of-the-time` |
| Stepper 28BYJ-48 with ULN2003 | exact steps | four pins |  | Supply 5 V. | `stepper` | `kit-stepper` | `Stepper` | `a-stepper-motor` |
| Relay module | a switch for a larger load | one pin |  | Mains voltage kills. Learn on a lamp of 12 V or less. | `relay` | `kit-relay` | `Pin` | `a-relay` |

## 9. Time, memory and more pins

| Part | It tells or does | Wiring | Address or setting | Take care | Example | With the kit | Kit word | Lesson |
|---|---|---|---|---|---|---|---|---|
| Real-time clock DS3231 | the time and the date, kept by a coin cell | I2C | 0x68 |  | `ds3231` | `kit-clock`, `kit-desk-clock` | `Ds3231` | `a-real-time-clock` |
| EEPROM AT24C32 (on the DS3231 board) | 4 kB that survive power off | I2C | 0x57; a chip on its own answers at 0x50 |  | `eeprom` |  |  | `memory-that-survives` |
| I/O expander PCF8574 | eight more pins | I2C | 0x20 |  | `pcf8574` | `kit-pcf8574` | `Pcf8574` | `more-pins` |
| Any I2C part: finding and reading it | what is on the bus | I2C |  |  | `i2c-scan`, `i2c-register` | `kit-i2c-scan` | `I2c` | `scanning-the-bus`, `reading-a-register` |
| RFID reader RC522 | the number of a card | SPI |  | 3.3 V only. 5 V destroys it. | `rfid` |  |  | `an-rfid-reader` |
| SPI and serial themselves | the buses, with a wire from out to in | SPI; serial |  |  | `spi-loopback`, `uart-echo`, `uart-line` | `kit-serial` | `Serial` | `spi-loopback`, `uart`, `reading-a-line`, `a-part-that-talks` |

## 10. The internet of things, on the ESP32 only

These need the radio of the chip, so they are for the ESP32 family and not for the others.

| Example | What it shows | Lessons that use it |
|---|---|---|
| `wifi-join` | The board joins your network and says which address it got. | `joining-wifi` |
| `wifi-scan` | The board lists the networks it can hear, the strongest first. | `scanning-for-networks` |
| `http-get` | A name is looked up, a connection is made, and a request is sent as plain text. | `dns`, `tcp-by-hand`, `http-by-hand` |
| `web-server` | A browser on the same network asks the board for a page, and gets one. | `a-web-server` |
| `web-led` | The board serves a page with two links, and the links switch its light. | `a-light-from-a-phone` |
| `web-page` | What is on the page, how it looks and what it does are three files beside the sketch. | `a-page-of-its-own` |
| `web-socket` | One open connection, both ways: the page changes in the moment a button is pressed. | `a-live-page` |
| `wifi-portal` | The board makes a network, a phone opens its page, and you choose which network it joins. | `a-setup-page` |
| `udp-messages` | The board calls out to everybody on the network, and prints what it hears. | `udp` |
| `sntp-time` | One small question to a time server, and the board knows the date and the time. | `time-from-the-internet` |
| `mqtt-publish` | The board sends a reading to a broker every ten seconds, with packets built by hand. | `mqtt-a-sensor-that-reports` |
| `mqtt-light` | The board subscribes to a topic, and switches its light when it reads on or off there. | `mqtt-a-light-that-listens` |
| `esp-now` | Two boards call out to each other with no router between them. | `boards-that-talk` |
| `esp-now-peer` | A message is sent to one address, and the sender learns whether it arrived. | `esp-now-to-one-board` |
| `esp-now-sensor` | A board sends a small report every five seconds. Put it on as many boards as you like. | `esp-now-many-sensors` |
| `esp-now-hub` | One board listens, and prints the report of every sensor it hears. | `esp-now-many-sensors` |
| `deep-sleep` | The chip does its work, switches nearly everything off for ten seconds, and starts again. With the kit it is one word: `kit-sleep`. | `deep-sleep` |

## 11. Many things at once

| Example | What it shows | Lessons that use it |
|---|---|---|
| `two-tasks` | A light blinks while a counter counts, each as a task of its own. | `two-things-at-once` |
| `async-future` | An async function is called, and nothing happens until it is awaited. | `what-a-future-is` |
| `async-ticker` | A Timer waits a while from now. A Ticker keeps a steady beat, however long the work takes. | `timers-and-tickers` |
| `async-join-select` | join waits for two jobs to finish. select goes on with whichever finishes first. | `join-and-select` |
| `async-timeout` | A job that takes too long is given up, and the program goes on. | `timeouts` |
| `async-channel` | Two tasks send events into a queue, and a third takes them out in order. | `channels` |
| `async-signal` | A fast task hands the newest reading to a slow one. Older readings are replaced. | `signals` |
| `async-mutex` | Two tasks share one light, and each waits its turn without stopping the other. | `a-mutex-that-waits` |
| `async-button` | The task sleeps until the button is pressed. No polling, and no handler to write. | `async-pins` |
| `async-blocking` | One wait that does not give way freezes every other task. See it, and mend it. | `blocking-in-async` |

## 12. Where the parts go on each board

An example never names a pin of its own. It names a job, and Liyab puts in the pin that has that job on the board that is chosen. These are the pins, read from `crates/liyab-core/src/boards.rs`.

| Job | `esp32-c3-supermini` | `esp32-c3-devkitm-1` | `esp32-c6-devkitc-1` | `esp32-devkit-v1` | `esp32-s3-devkitc-1` | `esp32-s2-mini` | `rp2040-zero` | `pico` | `bluepill` | `blackpill-f411` |
|---|---|---|---|---|---|---|---|---|---|---|
| The light | GPIO8 | GPIO4 | GPIO10 | GPIO2 | GPIO4 | GPIO15 | GP16 | GP25 | PC13 | PC13 |
| The button | GPIO9 | GPIO9 | GPIO9 | GPIO0 | GPIO0 | GPIO0 | BOOT | BOOT | PA0 | PA0 |
| `SDA` | GPIO6 | GPIO6 | GPIO6 | GPIO21 | GPIO8 | GPIO33 | GP4 | GP4 | PB7 | PB7 |
| `SCL` | GPIO7 | GPIO7 | GPIO7 | GPIO22 | GPIO9 | GPIO35 | GP5 | GP5 | PB6 | PB6 |
| `ANALOG` | GPIO3 | GPIO3 | GPIO3 | GPIO34 | GPIO1 | GPIO3 | GP26 | GP26 | PA1 | PA1 |
| `ANALOG_B` | GPIO1 | GPIO1 | GPIO2 | GPIO35 | GPIO2 | GPIO5 | GP27 | GP27 | PB0 | PB0 |
| `PIN_A` | GPIO5 | GPIO5 | GPIO18 | GPIO25 | GPIO5 | GPIO16 | GP2 | GP2 | PB12 | PB12 |
| `PIN_B` | GPIO10 | GPIO10 | GPIO19 | GPIO26 | GPIO6 | GPIO17 | GP3 | GP3 | PB13 | PB13 |
| `PIN_C` | GPIO0 | GPIO0 | GPIO20 | GPIO27 | GPIO7 | GPIO18 | GP6 | GP6 | PB14 | PB14 |
| `PIN_D` | GPIO1 | GPIO1 | GPIO21 | GPIO33 | GPIO15 | GPIO21 | GP7 | GP7 | PB15 | PB15 |
| `SCK` | GPIO6 | GPIO6 | GPIO22 | GPIO18 | GPIO12 | GPIO7 | GP10 | GP10 | PA5 | PA5 |
| `MOSI` | GPIO7 | GPIO7 | GPIO23 | GPIO23 | GPIO11 | GPIO11 | GP11 | GP11 | PA7 | PA7 |
| `MISO` | GPIO20 | GPIO18 | GPIO0 | GPIO19 | GPIO13 | GPIO9 | GP12 | GP12 | PA6 | PA6 |
| `CS` | GPIO21 | GPIO19 | GPIO1 | GPIO5 | GPIO10 | GPIO12 | GP13 | GP13 | PA4 | PA4 |
| `RX` | GPIO20 | GPIO18 | GPIO11 | GPIO16 | GPIO18 | GPIO37 | GP1 | GP1 | PA3 | PA3 |
| `TX` | GPIO21 | GPIO19 | GPIO1 | GPIO17 | GPIO17 | GPIO39 | GP0 | GP0 | PA2 | PA2 |

On the RP2040-Zero and the Pico the button is the BOOT button, which is not on a pin: the kit reads it another way. The Blue Pill has no button at all, so `board.button` reads A0 there, and a button goes from A0 to ground.

Two jobs may share a pin on a small board. No example uses both of them.

## 13. Parts with no sample yet

These are common in kits and shops and have no example in Liyab yet. They are listed so that
the next samples are chosen from here and nothing is forgotten.

| Kind | Parts |
|---|---|
| Temperature and air | BMP180, BME680, MCP9808, TMP102, SGP30, CCS811, ENS160, a rain gauge, an anemometer |
| Distance and movement | VL53L0X and VL53L1X (distance by light), ADXL345, LIS3DH, MPU9250, BNO055, APDS-9960 (gestures) |
| Light | TSL2561, VEML7700, a UV sensor (GUVA-S12SD, VEML6075) |
| The body | MAX30102 (pulse and oxygen), AD8232 (heart signal), a fingerprint reader (R307) |
| Water | pH, TDS and turbidity probes, a flow meter (YF-S201), a water level strip |
| Current and power | INA226, ACS712, PZEM-004T (mains: only with a teacher) |
| Time and memory | DS1307, a micro SD card, W25Q flash, FRAM |
| More pins and outputs | MCP23017, PCA9685 (sixteen servos), MCP4725 (a voltage out), a digital potentiometer |
| Displays | ST7735 and ILI9341 color screens, an e-paper screen |
| Radio | NRF24L01, LoRa (SX1276, RFM95), HC-05 and HC-06 Bluetooth, SIM800L, PN532 (NFC) |
| Sound | a microphone on I2S (INMP441), an amplifier on I2S (MAX98357), a DFPlayer Mini |

Every word of the kit has an example written with it.

## 14. What was checked, and what was not

- Every example named on this page was built by `liyab-check examples` for every board it is
  offered on. `docs/TESTS.md` has the runs. None of the examples that join a network has run on a board.
- The words of the kit that turn bytes into a reading were tested on this computer against the
  worked numbers of the data sheets: the DHT22, the DS18B20 and its checksum, the SHT31 and its
  checksum, the BMP280 worked example, the humidity of the BME280, and the rest of the 21 tests
  in `crates/liyab-core/kit`.
- **No example was run on a real part.** Nothing was uploaded and no sensor was wired during this
  work. A sample that builds can still be wrong about a delay or a level. The first run on a
  bench decides.
- The cautions about voltage are the ones in the head of each example. Read the head of an
  example before wiring it.

## Choosing a unit without losing a small reading

- **INA219.** With a 0.1 ohm shunt, one count of the signed shunt register corresponds to
  100 microamps. `meter.microAmps()` reads that count directly, not a rounded milliamp value.
  `meter.milAmps()` rounds toward zero. The bus voltage register is unsigned: discard its
  three low bits. Its step is four millivolts. Changing to `microVolts()` does not shrink that
  step. A failed read gives `None`, not zero. [TI INA219 data sheet, registers 01 and 02](https://www.ti.com/lit/ds/symlink/ina219.pdf).
- **ADS1115.** The kit selects a range of plus or minus 4.096 V. At that setting one count
  is 125 microvolts. `converter.microVolts(0)` keeps the steps that would be lost in whole
  millivolts. The range setting is not permission to exceed the supply rails.
  [TI ADS1115 data sheet, full scale range and LSB size](https://www.ti.com/lit/ds/symlink/ads1115.pdf).
- **Analog pin.** The board driver gives whole millivolts. `knob.microVolts()` expresses
  those readings in another unit, not with more precision. Use `knob.kilo()` when only
  the position matters: zero at one end, 500 halfway, 1000 at the other end.
