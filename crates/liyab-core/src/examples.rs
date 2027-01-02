//! Programs that already work, to start from.
//!
//! "An empty page" is where beginners stop (`docs/RESEARCH.md`, section 9). So a new sketch
//! is never empty: it is the blink of the chosen board, with that board's own pin for the
//! light. Every example here is built for every chip Liyab builds for before it is given
//! out (`liyab-check examples`): an example that does not compile teaches the wrong thing.

use crate::boards::{Board, Family};
use crate::data::Files;

pub struct Example {
    pub id: &'static str,
    /// The heading it stands under in the list.
    pub group: &'static str,
    pub title: &'static str,
    /// What it shows, in a sentence.
    pub about: &'static str,
    /// Whether it needs the chip's radio.
    pub radio: bool,
    source: &'static str,
}

impl Example {
    /// The program for a board: its pins put in where the example leaves them open.
    pub fn for_board(&self, board: &Board) -> String {
        board.fill(self.source)
    }

    /// Whether parts have to be wired to the board before it does anything: what is
    /// written over the program then says where each wire goes, after the word `Wiring`.
    /// An example without it runs on the board alone.
    pub fn wiring(&self) -> bool {
        self.source
            .lines()
            .take_while(|line| line.starts_with("//!"))
            .any(|line| line.contains("Wiring"))
    }
}

/// One line of the list: the heading, the name, the title, what it shows, whether it needs
/// the radio, and the file under `examples-for-boards/esp`.
macro_rules! example {
    ($group:literal, $id:literal, $title:literal, $about:literal, $radio:literal, $file:literal) => {
        Example {
            id: $id,
            group: $group,
            title: $title,
            about: $about,
            radio: $radio,
            source: include_str!(concat!("../examples-for-boards/esp/", $file, ".rs")),
        }
    };
}

/// An example written with the Liyab kit. It is the same program for every board the kit
/// is written for: the file is under `examples-for-boards/kit`.
macro_rules! kit_example {
    ($group:literal, $id:literal, $title:literal, $about:literal, $file:literal) => {
        Example {
            id: $id,
            group: $group,
            title: $title,
            about: $about,
            radio: false,
            source: include_str!(concat!("../examples-for-boards/kit/", $file, ".rs")),
        }
    };
}

/// An example for the RP2040 with the crates of the chip themselves, under
/// `examples-for-boards/rp`.
macro_rules! rp_example {
    ($group:literal, $id:literal, $title:literal, $about:literal, $file:literal) => {
        Example {
            id: $id,
            group: $group,
            title: $title,
            about: $about,
            radio: false,
            source: include_str!(concat!("../examples-for-boards/rp/", $file, ".rs")),
        }
    };
}

/// The examples written with the kit, for every board that has it.
static KIT: &[Example] = &[
    kit_example!("First steps", "kit-blink", "Blink, the short way",
        "The light of the board, on and off, in six lines.",
        "kit_blink"),
    kit_example!("First steps", "kit-hello", "Hello, the short way",
        "The board writes a line to the computer every second.",
        "kit_hello"),
    kit_example!("First steps", "kit-first-light", "First light: is the board alive?",
        "Red, green, blue and dark, each named in the serial monitor as it is shown.",
        "kit_first_light"),
    kit_example!("First steps", "kit-button", "The button of the board",
        "The light is on while the button is held, and each press is counted.",
        "kit_button"),
    kit_example!("First steps", "kit-two-things", "Two things at once",
        "The light blinks to its own rhythm while the button is watched: nothing waits.",
        "kit_two_things"),
    kit_example!("First steps", "kit-listen", "The board listens",
        "Type on, off or blink 200 in the serial monitor, and the light does it.",
        "kit_listen"),
    kit_example!("First steps", "kit-colors", "Colors",
        "The light of the board goes through the colors, if it is a colored one.",
        "kit_colors"),
    kit_example!("First steps", "kit-own-led", "An LED and a button of your own",
        "A light and a button on the breadboard: each press switches the light.",
        "kit_own_led"),
    kit_example!("First steps", "kit-dim", "A light that breathes",
        "An LED grows brighter and darker: a pin that is on for a part of the time.",
        "kit_dim"),
    kit_example!("First steps", "kit-sleep", "Sleep between two readings",
        "The board measures, tells, and sleeps for ten seconds: how a battery lasts for months.",
        "kit_sleep"),
    kit_example!("First steps", "kit-knob", "A knob",
        "A potentiometer is read as a voltage, and sets how fast the light blinks.",
        "kit_knob"),
    kit_example!("First steps", "kit-traffic-light", "A traffic light",
        "Three lights take turns, each for its own time.",
        "kit_traffic_light"),
    kit_example!("First steps", "kit-dice", "A dice",
        "Press the button and the light blinks a number from one to six.",
        "kit_dice"),
    kit_example!("First steps", "kit-empty", "The frame of a sketch",
        "What a new sketch begins as: a place for what runs once, a place for what runs again and again, and no program yet.",
        "kit_empty"),
    kit_example!("Sensors", "kit-ultrasonic", "Distance with an HC-SR04",
        "A ping of sound and its echo give the distance to what is in front.",
        "kit_ultrasonic"),
    kit_example!("Sensors", "kit-dht22", "Temperature and humidity with a DHT22",
        "One wire carries both, as pulses of two lengths.",
        "kit_dht22"),
    kit_example!("Sensors", "kit-ds18b20", "Temperature with a DS18B20",
        "A sensor that answers with a number, over one wire, and checks what it sent.",
        "kit_ds18b20"),
    kit_example!("Sensors", "kit-i2c-scan", "Which parts are on the bus",
        "Every address of the I2C bus is asked whether a part is there.",
        "kit_i2c_scan"),
    kit_example!("Sensors", "kit-bh1750", "Light with a BH1750",
        "How bright it is, in lux, from a sensor on the bus.",
        "kit_bh1750"),
    kit_example!("Sensors", "kit-sht31", "Climate with an SHT31",
        "Temperature and humidity, each checked as it arrives.",
        "kit_sht31"),
    kit_example!("Sensors", "kit-aht20", "Climate with an AHT20",
        "Temperature and humidity from the small sensor of many modules.",
        "kit_aht20"),
    kit_example!("Sensors", "kit-bme280", "Weather with a BME280",
        "Temperature, humidity and the pressure of the air, from one sensor.",
        "kit_bme280"),
    kit_example!("Sensors", "kit-mpu6050", "Tilt with an MPU6050",
        "Which way is down, and how fast the board is turned.",
        "kit_mpu6050"),
    kit_example!("Sensors", "kit-clock", "The time from a DS3231",
        "A clock with its own battery keeps the time while the board is off.",
        "kit_clock"),
    kit_example!("Sensors", "kit-hx711", "Weight with an HX711",
        "A load cell and its amplifier make a kitchen scale.",
        "kit_hx711"),
    kit_example!("Sensors", "kit-ir-remote", "A remote control",
        "The buttons of an infrared remote arrive as numbers.",
        "kit_ir_remote"),
    kit_example!("Sensors", "kit-encoder", "A rotary encoder",
        "A knob that turns for ever, and counts its clicks both ways.",
        "kit_encoder"),
    kit_example!("Sensors", "kit-keypad", "A keypad",
        "Sixteen keys on eight pins, read a row at a time.",
        "kit_keypad"),
    kit_example!("Sensors", "kit-ads1115", "Four more analog pins",
        "An ADS1115 on the bus measures four voltages to sixteen bits.",
        "kit_ads1115"),
    kit_example!("Sensors", "kit-ina219", "Voltage and current with an INA219",
        "What a circuit takes from its supply, measured on the way through.",
        "kit_ina219"),
    kit_example!("Sensors", "kit-lm75", "Temperature with an LM75",
        "A small sensor on the bus that says the temperature to half a degree.",
        "kit_lm75"),
    kit_example!("Sensors", "kit-pir", "A motion sensor",
        "A PIR sensor says when something warm moves in front of it.",
        "kit_pir"),
    kit_example!("Sensors", "kit-soil", "Soil moisture and other analog sensors",
        "Any sensor that answers with a voltage is read the same way.",
        "kit_soil"),
    kit_example!("Sensors", "kit-gps", "Where am I? A GPS",
        "A NEO-6M says where the board is, to a few meters, once it has seen the sky.",
        "kit_gps"),
    kit_example!("Displays, sound and motion", "kit-oled", "Text on an OLED",
        "Words and numbers on a small screen, written as to the serial monitor.",
        "kit_oled"),
    kit_example!("Displays, sound and motion", "kit-drawing", "Drawing on an OLED",
        "A ball that bounces in a frame. Lines, circles and logos are drawn in a picture first, and go to the screen at once.",
        "kit_drawing"),
    kit_example!("Displays, sound and motion", "kit-lcd", "Text on an LCD",
        "Two rows of sixteen letters, behind the small adapter most are sold with.",
        "kit_lcd"),
    kit_example!("Displays, sound and motion", "kit-tm1637", "Four digits",
        "A number, and then a clock with a blinking colon, on a TM1637 display.",
        "kit_tm1637"),
    kit_example!("Displays, sound and motion", "kit-matrix", "A square of lights",
        "Pictures of eight by eight dots on a MAX7219 module.",
        "kit_matrix"),
    kit_example!("Displays, sound and motion", "kit-strip", "A strip of colored lights",
        "One light after the other, and then a rainbow that runs along a WS2812 strip.",
        "kit_strip"),
    kit_example!("Displays, sound and motion", "kit-buzzer", "A tune on a buzzer",
        "Notes by name, each a pin switched on and off at its pitch.",
        "kit_buzzer"),
    kit_example!("Displays, sound and motion", "kit-servo", "A servo",
        "A small motor that turns to an angle and holds it.",
        "kit_servo"),
    kit_example!("Displays, sound and motion", "kit-motor", "A DC motor, fast and slow",
        "A motor on a driver turns faster and faster, then the other way.",
        "kit_motor"),
    kit_example!("Displays, sound and motion", "kit-stepper", "A stepper motor",
        "A motor that turns by exact steps: a quarter turn, and back.",
        "kit_stepper"),
    kit_example!("Displays, sound and motion", "kit-shift-register", "Eight outputs from three pins",
        "A 74HC595 turns three pins into eight, and a light runs along them.",
        "kit_shift_register"),
    kit_example!("Displays, sound and motion", "kit-pcf8574", "Eight more pins over the bus",
        "A PCF8574 gives eight pins for two wires: a light on one, a button on another.",
        "kit_pcf8574"),
    kit_example!("Displays, sound and motion", "kit-relay", "A relay",
        "A pin switches something that a pin could never drive itself.",
        "kit_relay"),
    kit_example!("Displays, sound and motion", "kit-serial", "A module on a serial port",
        "What you type goes to a Bluetooth module or a modem, and what it says is shown.",
        "kit_serial"),
    kit_example!("Small projects", "kit-thermometer", "A thermometer with a screen",
        "A DHT22 measures and an OLED shows it: two parts in one program.",
        "kit_thermometer"),
    kit_example!("Small projects", "kit-parking", "A parking sensor",
        "The nearer the wall, the faster the beeps.",
        "kit_parking"),
    kit_example!("Small projects", "kit-night-light", "A night light",
        "A light that comes on by itself when it gets dark.",
        "kit_night_light"),
    kit_example!("Small projects", "kit-reaction", "A reaction game",
        "The light comes on after a wait nobody can guess, and the press is timed.",
        "kit_reaction"),
    kit_example!("Small projects", "kit-desk-clock", "A desk clock",
        "A clock module keeps the time and four digits show it.",
        "kit_desk_clock"),
    kit_example!("Small projects", "kit-weather-station", "A weather station",
        "Two parts share one bus: a BME280 measures and an LCD shows it.",
        "kit_weather_station"),
    kit_example!("Small projects", "kit-knob-servo", "A knob that turns a servo",
        "What a knob reads becomes the angle of a motor.",
        "kit_knob_servo"),
    kit_example!("Small projects", "kit-plant-watcher", "A plant that asks for water",
        "A probe in the soil, and a beep when it is dry.",
        "kit_plant_watcher"),
];

/// The examples for the RP2040 alone.
static RP: &[Example] = &[
    rp_example!("Without the kit: the crates of the RP2040", "rp-blink", "Blink with embassy itself",
        "The same blink with nothing between the sketch and the crates of the chip.",
        "rp_blink"),
    rp_example!("Without the kit: the crates of the RP2040", "rp-two-tasks", "Two tasks at once",
        "Two lights blink at their own pace, each in a task of its own.",
        "rp_two_tasks"),
];

/// An example for an STM32 with the crates of the chip themselves, under
/// `examples-for-boards/stm`.
macro_rules! stm_example {
    ($group:literal, $id:literal, $title:literal, $about:literal, $file:literal) => {
        Example {
            id: $id,
            group: $group,
            title: $title,
            about: $about,
            radio: false,
            source: include_str!(concat!("../examples-for-boards/stm/", $file, ".rs")),
        }
    };
}

static STM: &[Example] = &[
    stm_example!("Without the kit: the crates of the STM32", "stm-blink", "Blink with embassy itself",
        "The same blink with nothing between the sketch and the crates of the chip.",
        "stm_blink"),
];

/// The examples for the ESP32 family, in the order of the list: heading by heading.
static ESP: &[Example] = &[
    example!("Without the libraries: first steps", "blink", "Blink",
        "A light that goes on and off. The first program for any board.",
        false, "blink"),
    example!("Without the libraries: first steps", "hello", "Hello",
        "The chip writes a line to the computer every second.",
        false, "hello"),
    example!("Without the libraries: first steps", "button", "Button",
        "The light is on while the button is held.",
        false, "button"),
    example!("Lights and sound", "led-resistor", "An LED of your own",
        "A light on the breadboard, with the resistor that keeps it and the pin alive.",
        false, "led_resistor"),
    example!("Lights and sound", "pwm-fade", "Fading a light",
        "The light grows bright and dim again: a pin that is on for part of the time.",
        false, "pwm_fade"),
    example!("Lights and sound", "pwm-by-hand", "PWM by hand",
        "A light made dim by switching it on and off faster than the eye can follow.",
        false, "pwm_by_hand"),
    example!("Lights and sound", "rgb-led", "An RGB LED",
        "Three lights in one case, each dimmed on its own, make any color.",
        false, "rgb_led"),
    example!("Lights and sound", "buzzer", "A buzzer and a tune",
        "A note is a pin switched on and off so many times a second.",
        false, "buzzer"),
    example!("Buttons and switches", "debounce", "Debouncing",
        "One press of a button is many quick touches. This counts it as one.",
        false, "debounce"),
    example!("Buttons and switches", "button-interrupt", "A button by interrupt",
        "The chip is tapped on the shoulder when the button is pressed, and does not have to keep asking.",
        false, "button_interrupt"),
    example!("Buttons and switches", "rotary-encoder", "A rotary encoder",
        "A knob that turns for ever and says which way it went, click by click.",
        false, "rotary_encoder"),
    example!("Buttons and switches", "keypad", "A keypad",
        "Buttons in rows and columns: four pins read four keys, eight read sixteen.",
        false, "keypad"),
    example!("Analog", "adc-read", "Measuring a voltage",
        "The chip reads how high the voltage on a pin is, as a number.",
        false, "adc_read"),
    example!("Analog", "potentiometer", "A knob",
        "A potentiometer sets how fast the light blinks.",
        false, "potentiometer"),
    example!("Analog", "millivolts", "Millivolts, and a battery",
        "A reading in millivolts, corrected by what the factory measured, and a battery read through two resistors.",
        false, "millivolts"),
    example!("Analog", "ldr", "A light sensor",
        "The light of the board comes on when the room goes dark.",
        false, "ldr"),
    example!("Analog", "thermistor", "A thermistor",
        "A resistor that changes with heat, and the sum that turns it into degrees.",
        false, "thermistor"),
    example!("Analog", "joystick", "A joystick",
        "Two knobs under one stick and a button: left and right, up and down, pressed.",
        false, "joystick"),
    example!("Analog", "soil-moisture", "Soil moisture",
        "How wet the soil is, from 0 to 100, after you have measured dry and wet yourself.",
        false, "soil_moisture"),
    example!("Analog", "gas-sensor", "A gas sensor",
        "An MQ-2 warms up, takes the clean air as its measure, and raises an alarm above it.",
        false, "gas_sensor"),
    example!("Motors", "servo", "A servo",
        "The width of a pulse, fifty times a second, says where the arm should point.",
        false, "servo"),
    example!("Motors", "dc-motor", "A DC motor",
        "An H-bridge turns a motor both ways, and a pulsed pin sets how fast.",
        false, "dc_motor"),
    example!("Motors", "stepper", "A stepper motor",
        "Four coils switched in order turn a motor by exact small steps.",
        false, "stepper"),
    example!("Motors", "relay", "A relay",
        "A small pin switches a large load: press the button, and the relay clicks over.",
        false, "relay"),
    example!("Sensors that say yes or no", "pir", "A motion sensor",
        "A PIR sensor notices a warm body moving, and the light follows it.",
        false, "pir"),
    example!("Sensors that say yes or no", "switch-sensors", "Switches of other kinds",
        "A reed switch, a tilt switch, a hall sensor or a touch pad: each is read like a button.",
        false, "switch_sensors"),
    example!("Sensors that say yes or no", "comparator-modules", "Modules with a threshold",
        "Flame, obstacle, line, sound and rain modules: a screw sets the limit, one wire says yes or no.",
        false, "comparator_modules"),
    example!("Sensors that say yes or no", "ir-receiver", "An infrared remote",
        "The pulses of a TV remote, timed and read as the number of the key.",
        false, "ir_receiver"),
    example!("Distance and movement", "ultrasonic", "Distance by sound",
        "An HC-SR04 sends a click and times its echo: the time is the distance.",
        false, "ultrasonic"),
    example!("Distance and movement", "mpu6050", "An accelerometer and gyroscope",
        "An MPU-6050 says which way is down and how fast the board is turning.",
        false, "mpu6050"),
    example!("Distance and movement", "compass", "A compass",
        "A QMC5883L feels the magnetic field of the earth and says where north is.",
        false, "compass"),
    example!("Distance and movement", "gps", "Where am I: a GPS module",
        "A NEO-6M sends lines of text. One of them holds the position and the time.",
        false, "gps"),
    example!("Temperature and air", "dht22", "A DHT22",
        "Temperature and humidity over one wire, read by timing forty pulses.",
        false, "dht22"),
    example!("Temperature and air", "ds18b20", "A DS18B20 thermometer",
        "A waterproof thermometer on one wire, with the 1-Wire protocol written out.",
        false, "ds18b20"),
    example!("Temperature and air", "sht31", "Temperature and humidity (SHT31)",
        "An SHT31 gives both with a check on every number it sends.",
        false, "sht31"),
    example!("Temperature and air", "aht20", "Temperature and humidity (AHT20)",
        "An AHT20 packs two twenty-bit readings into five bytes.",
        false, "aht20"),
    example!("Temperature and air", "bme280", "Temperature, humidity and pressure (BME280)",
        "A BME280, read with a crate somebody else wrote: a library at work.",
        false, "bme280"),
    example!("Temperature and air", "ir-thermometer", "A thermometer that does not touch",
        "An MLX90614 reads the temperature of what it points at from its heat glow.",
        false, "ir_thermometer"),
    example!("Temperature and air", "co2", "Carbon dioxide",
        "An SCD40 measures the carbon dioxide of a room: the number that says open a window.",
        false, "co2"),
    example!("Temperature and air", "thermocouple", "A thermocouple",
        "A MAX6675 reads a thermocouple: up to a thousand degrees, over three wires.",
        false, "thermocouple"),
    example!("Temperature and air", "dust", "Dust in the air",
        "A PMS5003 counts fine dust and reports it in frames of thirty-two bytes.",
        false, "dust"),
    example!("Temperature and air", "co2-uart", "Carbon dioxide by infrared",
        "An MH-Z19 is asked for a reading with nine bytes and answers with nine.",
        false, "co2_uart"),
    example!("Weight, current and voltage", "hx711", "A load cell",
        "An HX711 reads a load cell twenty-four bits at a time: a kitchen scale.",
        false, "hx711"),
    example!("Weight, current and voltage", "ina219", "Current and power",
        "An INA219 measures the voltage of a supply and the current drawn from it.",
        false, "ina219"),
    example!("Weight, current and voltage", "ads1115", "A sixteen-bit converter",
        "An ADS1115 measures four voltages far more finely than the chip's own converter.",
        false, "ads1115"),
    example!("Light and color", "bh1750", "A light meter",
        "A BH1750 measures the light in lux, the unit a photographer uses.",
        false, "bh1750"),
    example!("Light and color", "tcs34725", "A color sensor",
        "A TCS34725 says how much red, green and blue is in the light it sees.",
        false, "tcs34725"),
    example!("Displays", "tm1637", "A four-digit display",
        "A TM1637 shows minutes and seconds on four red digits, over two wires.",
        false, "tm1637"),
    example!("Displays", "shift-register", "More outputs with a shift register",
        "A 74HC595 turns three pins into eight: a light that runs along a row of LEDs.",
        false, "shift_register"),
    example!("Displays", "oled-text", "An OLED display: text",
        "Words and a counter on a small SSD1306 screen.",
        false, "oled_text"),
    example!("Displays", "oled-shapes", "An OLED display: drawing",
        "A frame, a line and a ball that bounces: drawing with embedded-graphics.",
        false, "oled_shapes"),
    example!("Displays", "lcd1602", "A character LCD",
        "Two lines of sixteen letters, through the small I2C board on its back.",
        false, "lcd1602"),
    example!("Displays", "led-matrix", "An LED matrix",
        "A MAX7219 drives sixty-four LEDs: a face that winks, sent row by row.",
        false, "led_matrix"),
    example!("I2C: two wires, many parts", "i2c-scan", "Scanning the I2C bus",
        "Asks every address in turn, and lists the devices that answer.",
        false, "i2c_scan"),
    example!("I2C: two wires, many parts", "i2c-register", "Reading a register",
        "Asks a sensor who it is, then writes one of its registers and reads it back.",
        false, "i2c_register"),
    example!("I2C: two wires, many parts", "pcf8574", "More pins over I2C",
        "A PCF8574 gives eight more pins for two wires: four buttons light four LEDs.",
        false, "pcf8574"),
    example!("SPI: four wires, fast", "spi-loopback", "SPI loopback",
        "The board talks to itself over SPI: what goes out on one wire comes back on another.",
        false, "spi_loopback"),
    example!("SPI: four wires, fast", "rfid", "An RFID reader",
        "An RC522 reads the number of a card or a key fob held against it.",
        false, "rfid"),
    example!("Serial: two wires", "uart-echo", "A serial port of your own",
        "The board sends bytes out of one pin and reads them back on another.",
        false, "uart_echo"),
    example!("Serial: two wires", "uart-line", "Reading a line",
        "Bytes are gathered until the end of a line, and only then acted on.",
        false, "uart_line"),
    example!("Time and memory", "ds3231", "A real-time clock",
        "A DS3231 keeps the date and the time on a coin cell while the board is off.",
        false, "ds3231"),
    example!("Time and memory", "eeprom", "Memory that survives",
        "A small EEPROM keeps a number through power off: it counts how often the board started.",
        false, "eeprom"),
    example!("Async: many things at once", "two-tasks", "Two things at once",
        "A light blinks while a counter counts, each as a task of its own.",
        false, "two_tasks"),
    example!("Async: many things at once", "async-future", "What a future is",
        "An async function is called, and nothing happens until it is awaited.",
        false, "async_future"),
    example!("Async: many things at once", "async-ticker", "Timers and tickers",
        "A Timer waits a while from now. A Ticker keeps a steady beat, however long the work takes.",
        false, "async_ticker"),
    example!("Async: many things at once", "async-join-select", "join and select",
        "join waits for two jobs to finish. select goes on with whichever finishes first.",
        false, "async_join_select"),
    example!("Async: many things at once", "async-timeout", "Timeouts",
        "A job that takes too long is given up, and the program goes on.",
        false, "async_timeout"),
    example!("Async: many things at once", "async-channel", "A channel between tasks",
        "Two tasks send events into a queue, and a third takes them out in order.",
        false, "async_channel"),
    example!("Async: many things at once", "async-signal", "A signal: only the newest value",
        "A fast task hands the newest reading to a slow one. Older readings are replaced.",
        false, "async_signal"),
    example!("Async: many things at once", "async-mutex", "A mutex that waits",
        "Two tasks share one light, and each waits its turn without stopping the other.",
        false, "async_mutex"),
    example!("Async: many things at once", "async-button", "Async pins: wait for the edge",
        "The task sleeps until the button is pressed. No polling, and no handler to write.",
        false, "async_button"),
    example!("Async: many things at once", "async-blocking", "The mistake: blocking in a task",
        "One wait that does not give way freezes every other task. See it, and mend it.",
        false, "async_blocking"),
    example!("The internet of things", "wifi-join", "Joining Wi-Fi",
        "The board joins your network and says which address it got.",
        true, "wifi_join"),
    example!("The internet of things", "wifi-scan", "Scanning for networks",
        "The board lists the networks it can hear, the strongest first.",
        true, "wifi_scan"),
    example!("The internet of things", "http-get", "Fetching a web page by hand",
        "A name is looked up, a connection is made, and a request is sent as plain text.",
        true, "http_get"),
    example!("The internet of things", "web-server", "A web server on the board",
        "A browser on the same network asks the board for a page, and gets one.",
        true, "web_server"),
    example!("The internet of things", "web-led", "A light switched from a phone",
        "The board serves a page with two links, and the links switch its light.",
        true, "web_led"),
    example!("The internet of things", "web-page", "A web page from files of its own",
        "What is on the page, how it looks and what it does are three files beside the sketch.",
        true, "web_page"),
    example!("The internet of things", "web-socket", "A live page: WebSocket",
        "One open connection, both ways: the page changes in the moment a button is pressed.",
        true, "web_socket"),
    example!("The internet of things", "wifi-portal", "A setup page that opens by itself",
        "The board makes a network, a phone opens its page, and you choose which network it joins.",
        true, "wifi_portal"),
    example!("The internet of things", "udp-messages", "Messages by UDP",
        "The board calls out to everybody on the network, and prints what it hears.",
        true, "udp_messages"),
    example!("The internet of things", "sntp-time", "The time, from the internet",
        "One small question to a time server, and the board knows the date and the time.",
        true, "sntp_time"),
    example!("The internet of things", "mqtt-publish", "MQTT: a sensor that reports",
        "The board sends a reading to a broker every ten seconds, with packets built by hand.",
        true, "mqtt_publish"),
    example!("The internet of things", "mqtt-light", "MQTT: a light that listens",
        "The board subscribes to a topic, and switches its light when it reads on or off there.",
        true, "mqtt_light"),
    example!("ESP-NOW: board to board", "esp-now", "Boards that talk",
        "Two boards call out to each other with no router between them.",
        true, "esp_now"),
    example!("ESP-NOW: board to board", "esp-now-peer", "ESP-NOW: to one board only",
        "A message is sent to one address, and the sender learns whether it arrived.",
        true, "esp_now_peer"),
    example!("ESP-NOW: board to board", "esp-now-sensor", "ESP-NOW: a sensor that calls out",
        "A board sends a small report every five seconds. Put it on as many boards as you like.",
        true, "esp_now_sensor"),
    example!("ESP-NOW: board to board", "esp-now-hub", "ESP-NOW: the receiver of many sensors",
        "One board listens, and prints the report of every sensor it hears.",
        true, "esp_now_hub"),
    example!("Power and sleep", "deep-sleep", "Deep sleep, and a timer to wake",
        "The chip does its work, switches nearly everything off for ten seconds, and starts again.",
        false, "deep_sleep"),
];

/// The examples there are for a board, in the order of the list.
pub fn for_family(family: Family) -> Vec<&'static Example> {
    match family {
        // Everything starts with the Liyab libraries (the owner, 13 December 2026). The
        // same programs in the words of the chip's own crates come after them.
        Family::EspRiscv | Family::EspXtensa => KIT.iter().chain(ESP).collect(),
        Family::Rp => KIT.iter().chain(RP).collect(),
        Family::Stm32 => KIT.iter().chain(STM).collect(),
        _ => Vec::new(),
    }
}

pub fn find(family: Family, id: &str) -> Option<&'static Example> {
    for_family(family).into_iter().find(|example| example.id == id)
}

/// The other files of an example, by its name: a page lies beside the program that serves it, in
/// a folder named as the folder of a sketch is (`data::folder_of`).
const FILES: &[(&str, &[(&str, &str)])] = &[
    (
        "web-page",
        &[
            ("index.html", include_str!("../examples-for-boards/esp/web_page-data/index.html")),
            ("style.css", include_str!("../examples-for-boards/esp/web_page-data/style.css")),
            ("app.js", include_str!("../examples-for-boards/esp/web_page-data/app.js")),
        ],
    ),
    ("web-socket", &[("index.html", include_str!("../examples-for-boards/esp/web_socket-data/index.html"))]),
    ("wifi-portal", &[("index.html", include_str!("../examples-for-boards/esp/wifi_portal-data/index.html"))]),
];

/// The files that come with an example, as the data folder of a sketch would hold them.
pub fn files_of(family: Family, id: &str) -> Files {
    let files = FILES.iter().find(|(name, _)| *name == id && find(family, id).is_some());
    files.map_or(Files::None, |(_, files)| {
        Files::With(files.iter().map(|(name, holds)| (name.to_string(), holds.to_string())).collect())
    })
}

/// The headings of the list for a family, in order, each with its examples.
pub fn groups(family: Family) -> Vec<(&'static str, Vec<&'static Example>)> {
    let mut found: Vec<(&'static str, Vec<&'static Example>)> = Vec::new();
    for example in for_family(family) {
        match found.iter_mut().find(|(group, _)| *group == example.group) {
            Some((_, members)) => members.push(example),
            None => found.push((example.group, vec![example])),
        }
    }
    found
}

/// What a new sketch holds: the blink of the board, written with the Liyab libraries
/// where the board has them.
pub fn first(board: &Board) -> Option<String> {
    find(board.family, "kit-blink")
        .or_else(|| find(board.family, "blink"))
        .map(|example| example.for_board(board))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_example_leaves_nothing_open_once_it_is_for_a_board() {
        for board in crate::boards::all()
            .iter()
            .filter(|board| board.can_build())
        {
            for example in for_family(board.family) {
                let text = example.for_board(board);
                let gap = crate::boards::gap_in(&text);
                assert_eq!(gap, None, "{} for {} still has a gap", example.id, board.id);
                assert!(
                    text.starts_with("//!"),
                    "{} does not begin by saying what it is",
                    example.id
                );
                assert!(text.contains("#![no_std]") && text.contains("#![no_main]"), "{}", example.id);
                // A program for an ESP32 says what it is to the loader of the chip: itself,
                // or through the kit.
                let with_kit = crate::project::uses_kit(&text);
                assert_eq!(with_kit, example.id.starts_with("kit-"), "{}", example.id);
                if matches!(board.family, Family::EspRiscv | Family::EspXtensa) && !with_kit {
                    assert!(text.contains("esp_app_desc!"), "{}", example.id);
                }
            }
        }
    }

    #[test]
    fn an_example_says_whether_parts_have_to_be_wired() {
        let esp = Family::EspRiscv;
        for (id, wired) in [
            ("kit-blink", false),
            ("kit-dice", false),
            ("hello", false),
            ("wifi-scan", false),
            ("kit-dht22", true),
            ("dc-motor", true),
            ("keypad", true),
            ("comparator-modules", true),
            ("millivolts", true),
        ] {
            assert_eq!(find(esp, id).unwrap().wiring(), wired, "{id}");
        }
        // More than half of them want parts, and the first steps want none: the list
        // marks the ones that do, so that nobody opens one without the parts for it.
        let all = for_family(esp);
        let wired = all.iter().filter(|example| example.wiring()).count();
        assert!(wired * 2 > all.len() && wired < all.len(), "{wired} of {}", all.len());
        assert!(all.iter().take(7).all(|example| !example.wiring()));
    }

    #[test]
    fn a_new_sketch_is_the_blink_of_its_board() {
        // Every board that has the Liyab libraries begins with them.
        for id in ["esp32-c3-supermini", "esp32-s3-devkitc-1", "rp2040-zero", "pico", "bluepill"] {
            let text = first(crate::boards::find(id).unwrap()).unwrap();
            assert!(text.contains("use liyab::prelude::*;") && text.contains("board.led.toggle()"), "{id}");
        }
        assert!(first(crate::boards::find("arduino-uno").unwrap()).is_none());
        // The blink in the words of the chip's own crates is still there, by its name.
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let raw = find(board.family, "blink").unwrap().for_board(board);
        assert!(raw.contains("peripherals.GPIO8, Level::High"));
    }

    #[test]
    fn the_examples_of_the_kit_are_the_same_for_every_board_that_has_it() {
        let esp = for_family(Family::EspRiscv);
        let rp = for_family(Family::Rp);
        let kit = |list: &[&'static Example]| -> Vec<&'static str> {
            list.iter().filter(|example| example.id.starts_with("kit-")).map(|example| example.id).collect()
        };
        assert_eq!(kit(&esp), kit(&rp));
        assert!(kit(&rp).len() >= 40, "only {} examples with the kit", kit(&rp).len());
        // The kit comes first, and its own first is the blink.
        assert_eq!(groups(Family::EspRiscv)[0].1[0].id, "kit-blink");
        assert_eq!(rp[0].id, "kit-blink");
        // An example without the kit names the pins as the crates of its chip do.
        let zero = crate::boards::find("rp2040-zero").unwrap();
        assert!(find(Family::Rp, "rp-blink").unwrap().for_board(zero).contains("p.PIN_2,"));
    }

    #[test]
    fn no_two_examples_share_a_name_and_each_says_what_it_is() {
        let all = for_family(Family::EspRiscv);
        assert!(all.len() >= 80, "only {} examples", all.len());
        for (index, example) in all.iter().enumerate() {
            assert!(
                all[..index].iter().all(|other| other.id != example.id),
                "two examples are called {}",
                example.id
            );
            assert!(example.about.ends_with('.'), "{}", example.id);
            assert!(!example.title.ends_with('.'), "{}", example.id);
            assert!(!example.source.contains('\u{2014}'), "{} has a long dash", example.id);
        }
    }

    #[test]
    fn the_list_is_in_headings_and_each_heading_comes_once() {
        let groups = groups(Family::EspRiscv);
        assert_eq!(groups[0].0, "First steps");
        assert_eq!(groups[0].1[0].id, "kit-blink");
        // After the four headings of the Liyab libraries, the same first steps without them.
        assert_eq!(groups[4].0, "Without the libraries: first steps");
        assert_eq!(groups[4].1[0].id, "blink");
        let total: usize = groups.iter().map(|(_, members)| members.len()).sum();
        assert_eq!(total, for_family(Family::EspRiscv).len());
        // An example of a heading never stands apart from the others of that heading.
        let mut seen: Vec<&str> = Vec::new();
        let mut last = "";
        for example in for_family(Family::EspRiscv) {
            if example.group != last {
                assert!(!seen.contains(&example.group), "{} is split", example.group);
                seen.push(example.group);
                last = example.group;
            }
        }
    }

    #[test]
    fn the_radio_examples_say_so_and_name_the_radio() {
        for example in for_family(Family::EspRiscv) {
            assert_eq!(
                example.radio,
                example.source.contains("esp_radio"),
                "{}",
                example.id
            );
        }
    }
}
