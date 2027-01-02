# The Liyab libraries

Liyab IDE: Embedded Rust, made simple.

This is the guide to the libraries that come with Liyab: what there is, how each part
is wired, the few lines that use it, and every word a sketch can call.

A program writes this page from the source of the libraries themselves
(`liyab-check library-guide docs/LIBRARIES.md`), so it says what the code says. A test
fails when the page and the source differ.

In the application the same things are in three places:

- the **Libraries** list at the left: a card for each library, with its lines, its
  words and its example;
- the shelf of lessons called **The Liyab libraries**, where Lia takes them one at a
  time;
- **Ask**, which answers a question that names a part or a word, as "servo" or
  "what does turn_to do".

## Contents

1. What they are
2. A sketch, line by line
3. The libraries, one at a time
4. Values the parts give back
5. Pins by name
6. When a part says nothing
7. What the libraries do not do
8. The lessons

## 1. What they are

Rust for a microcontroller usually begins with a page of setup that is different for
every chip. The Liyab libraries are short words for what a first program does: start the
board, switch its light, read its button, wait, print, and talk to common parts. One line
at the top of a sketch brings all of them in, as an include does in the Arduino IDE:

    use liyab::prelude::*;

There are 39 of them: 11 for the board itself and 28 for parts you wire to it. The
same sketch builds for an ESP32, an RP2040 or an STM32, because what differs between the
chips is inside the libraries and not in the sketch.

Nothing in them is hidden. They are a crate called `liyab` that Liyab writes into a
folder beside your sketch when it builds, so you can open it and read it. Each word is a
few lines over the chip's own library (esp-hal on an ESP32, embassy-rp on an RP2040). When
a program outgrows them, the libraries underneath are still there to use.

And what you build with them is yours. The application may not be sold, but the libraries
have a license of their own, the MIT License, which is in that folder as `LICENSE`: a
program made with them, and the examples and the programs of the lessons with it, may be
used, shared and sold.

## 2. A sketch, line by line

    #![no_std]
    #![no_main]
    
    use liyab::prelude::*;
    
    #[entry]
    fn main() -> ! {
        let mut board = Board::start();
        loop {
            board.led.toggle();
            wait_ms(500);
        }
    }

| Line | What it is for |
|---|---|
| `#![no_std]` | There is no operating system on the chip, so the part of Rust that needs one is left out. |
| `#![no_main]` | The program does not start the way a program on a computer does. `#[entry]` says where it starts. |
| `use liyab::prelude::*;` | Brings in every word on this page. |
| `#[entry]` | Marks the function the chip starts in. |
| `fn main() -> !` | The `!` says that `main` never ends. A chip has nothing to go back to. |
| `let mut board = Board::start();` | Starts the chip and hands over the board: its light, its button and its pins. Once, first thing. |
| `loop { }` | What the chip does for as long as it has power. |
| `board.led.toggle();` | A word of the library Light, asked of the light of the board. |
| `wait_ms(500);` | A word that stands alone: wait half a second. |

How a word is written tells you what it is:

- `Servo::new(pin)` makes a part. It is written with the name of the part and two colons.
- `servo.turn_to(90, 500)` is asked of a part that exists. It is written with the name
  you gave the part, and a dot.
- `reading.temperature` is a value a part holds. No brackets.
- `wait_ms(500)` stands alone.

In the tables below a word is shown with what goes in and what comes out, as the source
has it: `turn_to(degrees: u32, hold_ms: u32)` takes two whole numbers, and
`distance_cm() -> Option<u32>` gives a whole number, or nothing when the part did not
answer. Section 6 says what to do with nothing.

## 3. The libraries, one at a time

### The board

#### The board (`Board`)

Starts the chip. Its light and button.

- Wiring: nothing to wire.
- Example: **Blink, the short way** (`kit-blink`), in the Examples list.

The board: its light, its button, and its pins.

    let mut board = Board::start();
    board.led.toggle();
    wait_ms(500);

| Written | What it does |
|---|---|
| `board.led: Light` | The light on the board. Where a board has no light of its own, an LED you put on the pin `LED`. |
| `board.button: Button` | The button on the board: the one marked BOOT on most. |
| `Board::start() -> Board` | Starts the chip and hands over the board. Call it once, first thing in `main`. |
| `board.pin(number: u8) -> Pin` | Takes a pin by its number. A pin can be taken once: two parts on one pin is a mistake in the wiring or in the program, and it is better to hear of it at once. A part takes the number as well: `Servo::new(PIN_A)` is `Servo::new(board.pin(PIN_A))`. |
| `board.output(number: u8) -> Pin` | A pin that drives its wire, low to begin with. |
| `board.input(number: u8) -> Pin` | A pin that listens. |
| `board.input_pullup(number: u8) -> Pin` | A pin that listens and is held high from inside the chip: for a button to ground. |
| `board.analog(number: u8) -> Analog` | A pin that measures a voltage. Only some pins of a chip can. |
| `board.pwm(number: u8) -> Pwm` | A pin that the chip switches on and off by itself, many times a second: to dim an LED or to slow a motor down. |
| `board.serial(rx: u8, tx: u8, baud: u32) -> Serial` | A serial port for a part that talks that way: a GPS, a Bluetooth module, a modem. First the pin that listens, then the pin that sends, then the baud rate of the part. |
| `board.i2c(sda: u8, scl: u8) -> I2c` | An I2C bus on two pins: data and clock. Many parts can share the two wires: hand each of them `&bus`. |

#### Pins (`Pin`)

A pin as an output or an input.

- Wiring: any pin.
- Example: **A relay** (`kit-relay`), in the Examples list.

One pin of the board, by its number. What it does is set as the program runs: it can be an output now and an input a moment later, which some parts need.

    let mut relay = board.output(PIN_A);
    relay.high();
    let door = board.input_pullup(PIN_B);
    println!("door open: {}", door.is_high());

| Written | What it does |
|---|---|
| `pin.number() -> u8` | The number of the pin. |
| `pin.as_output()` | Makes the pin drive its wire high or low. |
| `pin.as_input()` | Makes the pin listen, with nothing pulling it either way. |
| `pin.as_input_pullup()` | Makes the pin listen, held high by a resistor inside the chip. A button to ground then reads low when pressed. |
| `pin.as_input_pulldown()` | Makes the pin listen, held low by a resistor inside the chip. |
| `pin.as_open_drain()` | Makes the pin able only to pull its wire low or to let it go, which is how wires are shared by several parts. A resistor inside the chip pulls it high. |
| `pin.high()` | Drives the wire high: 3.3 V on these boards. |
| `pin.low()` | Drives the wire low: 0 V. |
| `pin.set(high: bool)` | Drives the wire high for `true` and low for `false`. |
| `pin.toggle()` | Changes the wire to the other level: high if it was driven low, low if it was driven high. |
| `pin.is_high() -> bool` | Whether the wire is high at this moment. |
| `pin.is_low() -> bool` | Whether the wire is low at this moment. |
| `pin.wait_for(high: bool, at_most_us: u32) -> Option<u32>` | Waits until the pin reads high (or low), but no longer than so many microseconds. Gives how long it took, or nothing if the time ran out. |
| `pin.pulse_us(high: bool, at_most_us: u32) -> Option<u32>` | Measures one pulse: waits for the pin to go to the level, then times how long it stays there. Nothing if either took longer than `at_most_us`. |

#### Light (`Light`)

The light on the board, or an LED.

- Wiring: one pin.
- Example: **An LED and a button of your own** (`kit-own-led`), in the Examples list.

A light: the one on the board, or an LED of your own on a pin. On a board whose light is a colored one, it can show colors.

    let mut lamp = Light::at(board.pin(PIN_A));
    lamp.on();

| Written | What it does |
|---|---|
| `Light::at(pin: Pin) -> Light` | An LED of your own: from the pin, through a resistor of 220 to 1000 ohm, to ground. |
| `light.on()` | Switches the light on. |
| `light.off()` | Switches the light off. |
| `light.set(lit: bool)` | Switches the light on for `true` and off for `false`. |
| `light.toggle()` | Changes the light to the other state: on if it was off, off if it was on. |
| `light.is_on() -> bool` | Whether the light is on. |
| `light.brightness(percent: u32)` | How bright it is, from 0 to 100, and switches it on. It stays that bright until it is told another. The eye takes little for a lot: 20 looks about half as bright as 100. |
| `light.has_color() -> bool` | Whether the light of this board can show colors. |
| `light.color(red: u8, green: u8, blue: u8)` | Shows a color: how much red, green and blue, each from 0 to 255. On a board with a plain light, anything but black switches it on. |

#### Button (`Button`)

Each press counted once.

- Wiring: one pin, to ground.
- Example: **The button of the board** (`kit-button`), in the Examples list.

A button: the one on the board, or one of your own between a pin and ground.

    let mut button = Button::at(board.pin(PIN_A));
    if button.was_pressed() {
        println!("pressed");
    }

| Written | What it does |
|---|---|
| `Button::at(pin: Pin) -> Button` | A button of your own, from the pin to ground. The pin is held high from inside the chip, so it reads low while the button is down, and no resistor is needed. |
| `button.was_pressed() -> bool` | Whether it has been pressed since this was last asked: true once for each press, however long the button is held. Ask it every few milliseconds. |
| `button.is_pressed() -> bool` | Whether it is held down at this moment. |
| `button.wait_for_press()` | Waits for one press: down, and up again. The short waits let the contacts settle. |

#### Analog input (`Analog`)

A voltage on a pin, in millivolts.

- Wiring: one analog pin.
- Example: **A knob** (`kit-knob`), in the Examples list.

A pin that measures a voltage.

    let mut knob = board.analog(ANALOG);
    println!("{} mV", knob.milVolts());

| Written | What it does |
|---|---|
| `knob.milVolts() -> u32` | The voltage at the pin in millivolts. One volt is 1000 millivolts. |
| `knob.microVolts() -> u32` | The pin voltage in microvolts. This changes the unit, not the precision of the pin. |
| `knob.kilo() -> u32` | The reading on a scale of 0 to 1000. Half of the full range gives 500. |

`knob.kilo()` is a scale, not a voltage. A reading of `500` is halfway. Use `knob.milVolts()` for the voltage itself. Each call takes a new reading.

#### Dimming and speed (`Pwm`)

A pin that is on part of the time.

- Wiring: one pin.
- Example: **A light that breathes** (`kit-dim`), in the Examples list.

A pin that the chip switches on and off by itself, many times a second. The longer it is on in each beat, the brighter an LED looks and the faster a motor turns. This is PWM, pulse width modulation.

The program says how much, once, and goes on with something else: the chip keeps the beat.

    let mut lamp = board.pwm(PIN_A);
    lamp.percent(30);

| Written | What it does |
|---|---|
| `Pwm::at(pin: Pin) -> Pwm` | A pin of your own, off to begin with. It beats 1000 times a second. |
| `lamp.percent(share: u32)` | How much of the time the pin is on, from 0 to 100. |
| `lamp.kilo(share: u32)` | How much of the time the pin is on, from 0 to 1000. It is the scale an `Analog` pin reads on, so a knob sets a light with `lamp.kilo(knob.kilo())`. |
| `lamp.off()` | Switches the pin off until it is told something else. |
| `lamp.hertz(beats: u32)` | How many times a second the pin goes on, from 10 to 40,000. A light wants 200 or more, a small motor about 1000, a servo exactly 50. Pins that keep one beat between them change together: on an RP2040 a pin and its neighbor (2 and 3, 4 and 5), on an STM32 all of them, up to 4000. |
| `lamp.pulse_us(microseconds: u32)` | Keeps the pin on for so many microseconds in each beat. A servo and the driver of a brushless motor go by that: 50 beats a second, and 1000 to 2000 microseconds. |

#### Time and printing (`println!`)

Waiting, the time, lines of text.

- Wiring: nothing to wire.
- Example: **Hello, the short way** (`kit-hello`), in the Examples list.

    println!("up for {} ms", milsec());
    wait_ms(1000);

| Written | What it does |
|---|---|
| `dec(number: impl Display) -> impl Display` | Show a number in decimal, base ten. For example, the answer for 42 is 42. |
| `hex(number: impl UpperHex) -> impl Display` | Show an integer in hexadecimal, base sixteen. For example, 42 prints as 2A. |
| `bin(number: impl Binary) -> impl Display` | Show an integer in binary, base two. For example, 42 prints as 101010. |
| `oct(number: impl Octal) -> impl Display` | Show an integer in octal, base eight. For example, 42 prints as 52. |
| `random(below: u32) -> u32` | A number from 0 up to, but not reaching, `below`. Good for a game, not for a secret. |
| `restart() -> !` | Starts the program again from its first line, as the reset button of the board does. What was in its variables is lost. |
| `deep_sleep(seconds: u32) -> !` | Switches nearly everything off for so many seconds, and then the program begins again at its first line, with nothing in its variables. So a battery lasts for months: measure, tell, sleep. An ESP32 truly sleeps. An RP2040 and an STM32 wait for that long with everything on and begin again as well: the program does the same there, and saves nothing yet. |
| `scale(value: i32, from: (i32, i32), to: (i32, i32)) -> i32` | Takes a number from one range to another: `scale(knob, (0, 1000), (0, 180))` makes a knob's share of full scale an angle for a servo. A number outside the first range is taken as its nearest end. |
| `microsec() -> u64` | Microseconds since the board started. |
| `milsec() -> u64` | Milliseconds since the board started. |
| `wait_us(microseconds: u32)` | Waits so many microseconds. A millionth of a second each. |
| `wait_ms(milliseconds: u32)` | Waits so many milliseconds. A thousandth of a second each. |
| `print!("words and {}", value)` | Writes to the serial monitor, with no new line at the end. |
| `println!("words and {}", value)` | Writes a line to the serial monitor. |

**Calculator keys.** Use the same `{}` for all four. Only the printed digits change.
    let n = 42_u8;
    println!("{} {} {} {}", dec(n), hex(n), bin(n), oct(n));
    // 42 2A 101010 52

`dec(n)` is for printing. A reading in tenths has its own `reading.dec()` for math. For example, `Tenths(234).dec()` gives `23.4` as an `f32`.

The helpers use Rust's number formats with no heap. For a signed negative number, hex, bin and oct show its bits: `hex(-1_i8)` prints `FF`.

#### Every so often (`Every`)

Two jobs at once, with no waiting.

- Wiring: nothing to wire.
- Example: **Two things at once** (`kit-two-things`), in the Examples list.

Something that is due every so often. Ask it each time round the loop: it says yes once when its time has come, and the loop is free to do other things in between. A wait does not let it: while a program waits, it does nothing else.

Nothing to wire: it reads the clock of the board. Make one for each thing that has a rhythm of its own.

    let mut blink = Every::ms(500);
    if blink.is_due() {
        board.led.toggle();
    }

| Written | What it does |
|---|---|
| `Every::ms(milliseconds: u32) -> Every` | Due every so many milliseconds, the first time that long from now. |
| `every.is_due() -> bool` | Whether its time has come round again. It says yes once each time, so ask it every time round the loop. It keeps its rhythm, and a loop that was held up for longer than that does not make it hurry afterwards. |
| `every.set_ms(milliseconds: u32)` | Changes how often it is due. The new rhythm counts from now. |

#### Typed lines (`Line`)

What you type, heard by the board.

- Wiring: nothing to wire.
- Example: **The board listens** (`kit-listen`), in the Examples list.

A line that was typed in the serial monitor and sent to the board, or that a part sent over a `Serial`. It holds 96 letters at most: what came beyond that is left out.

What is typed comes over the cable that `println!` goes out by, so there is nothing more to plug in.

    if let Some(line) = heard() {
        println!("you typed {}", line);
    }

| Written | What it does |
|---|---|
| `heard() -> Option<Line>` | A line that was typed in the serial monitor, once it was sent with Send or the Enter key. Ask every time round the loop: it gives each line once, and nothing while no whole line has come. A loop that waits long between asking hears late. |
| `line.text() -> &str` | The line as text, without the spaces at its two ends. |
| `line.is(word: &str) -> bool` | Whether the line is this word. Large and small letters are the same to it: "ON", "On" and "on" are all `line.is("on")`. |
| `line.number() -> Option<i32>` | The line as a whole number, if it is one: "250" gives 250 and "-4" gives -4. Nothing for a line that is not a number. |
| `line.number_after(word: &str) -> Option<i32>` | The number after a word: for the line "blink 200", `line.number_after("blink")` gives 200. Nothing if the line begins with another word, or no number follows. |

#### Serial port (`Serial`)

A part that talks over two wires.

- Wiring: RX and TX.
- Example: **A module on a serial port** (`kit-serial`), in the Examples list.

A serial port on two pins, for a part that talks that way: a GPS, a Bluetooth module, a modem, a sensor of dust. It is not the serial monitor, which `println!` writes to.

The wires cross: TX of the part goes to the RX pin here, and RX of the part to the TX pin here. A part that runs on 5 V needs two resistors on the wire it sends on.

    let mut module = board.serial(RX, TX, 9600);
    module.println("AT");
    if let Some(line) = module.heard() {
        println!("it says {}", line);
    }

| Written | What it does |
|---|---|
| `module.read() -> Option<u8>` | One byte the part sent, if one is waiting. |
| `module.waiting() -> usize` | How many bytes are waiting to be read. |
| `module.heard() -> Option<Line>` | A line the part sent, once it is whole. Ask every time round the loop: it gives each line once, and nothing while no whole line has come. |
| `module.fill(bytes: &mut [u8], at_most_ms: u32) -> bool` | Fills a row of bytes with what the part sends, for a part that talks in numbers and not in words. False if so many milliseconds went by and it is not full. |
| `module.clear()` | Forgets what the part sent so far. |
| `module.write(bytes: &[u8])` | Sends bytes as they are. |
| `module.print(what: impl fmt::Display)` | Sends a text, a number or a reading as text, with no line end after it. |
| `module.println(what: impl fmt::Display)` | Sends a line: what it is given as text, and the two letters that end a line. |
| `module.ask(line: &str, at_most_ms: u32) -> Option<Line>` | Sends a line and gives the line that answers it, or nothing if none came within so many milliseconds. A module that says every command back first is not taken at that. |

#### The bus (`I2c`)

Two wires that many parts share.

- Wiring: SDA and SCL.
- Example: **Which parts are on the bus** (`kit-i2c-scan`), in the Examples list.

An I2C bus on two pins. Many parts share one bus: hand each of them `&bus`.

    let bus = board.i2c(SDA, SCL);
    for address in bus.scan() {
        println!("a part answers at 0x{:02X}", address);
    }

| Written | What it does |
|---|---|
| `bus.speed(kilohertz: u32)` | Sets how fast the bus runs, in kilohertz. 100 is what it starts with and what every part can follow. Long wires want less: try 20. |
| `bus.write(address: u8, bytes: &[u8]) -> Result<(), I2cError>` | Sends bytes to the part at an address. |
| `bus.read(address: u8, buffer: &mut [u8]) -> Result<(), I2cError>` | Fills the buffer with bytes from the part at an address. |
| `bus.write_read(address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError>` | Sends bytes, then reads the answer, without letting go of the bus in between. |
| `bus.register(address: u8, register: u8) -> Result<u8, I2cError>` | Reads one register of a part: the most common question on this bus. |
| `bus.set_register(address: u8, register: u8, value: u8) -> Result<(), I2cError>` | Writes one register of a part. |
| `bus.is_there(address: u8) -> bool` | Whether a part answers at an address. |
| `bus.scan() -> impl Iterator<Item = u8>` | Every address at which a part answers, from 0x08 to 0x77. |

It gives a `I2cError`: see section 4.

### Sensors

#### Ultrasonic (`Ultrasonic`)

Distance by sound (HC-SR04).

- Wiring: two pins.
- Example: **Distance with an HC-SR04** (`kit-ultrasonic`), in the Examples list.

An HC-SR04: distance by the echo of a ping.

The echo pin of the sensor gives 5 V. A pin of these boards takes 3.3 V: put two resistors between them (1 kilohm from echo to the pin, 2 kilohm from the pin to GND).

    let mut sonar = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));
    if let Some(distance) = sonar.distance_mm() {
        println!("{} mm", distance);
    }

| Written | What it does |
|---|---|
| `Ultrasonic::new(trigger: Pin, echo: Pin) -> Ultrasonic` | The sensor on two pins: the one that starts a ping (Trig), and the one the echo comes back on (Echo). |
| `ultrasonic.echo_us() -> Option<u32>` | How long the ping took to come back, in microseconds. Nothing if none came back. |
| `ultrasonic.distance_mm() -> Option<u32>` | The distance in millimeters. Sound goes 0.343 mm in a microsecond, there and back. |
| `ultrasonic.distance_cm() -> Option<u32>` | The distance in whole centimeters. Nothing if no echo came back. |

#### Dht (`Dht`)

Temperature, humidity: DHT22.

- Wiring: one pin.
- Example: **Temperature and humidity with a DHT22** (`kit-dht22`), in the Examples list.

A DHT22 or a DHT11: temperature and humidity over one wire, by the length of pulses.

The wire wants a 10 kilohm resistor to 3V3. A sensor on a small board has it already. Ask no more often than every two seconds.

    let mut sensor = Dht::dht22(board.pin(PIN_A));
    if let Some(climate) = sensor.read() {
        println!("{}", climate);
    }

| Written | What it does |
|---|---|
| `Dht::dht22(pin: Pin) -> Dht` | A DHT22 on a pin: the white one, also sold as AM2302. |
| `Dht::dht11(pin: Pin) -> Dht` | A DHT11 on a pin: the blue one, which measures to a whole degree. |
| `dht.read() -> Option<Climate>` | Measures, and gives the temperature and the humidity. Nothing if the sensor did not answer or what it sent did not add up: wait two seconds and ask again. |

It gives a `Climate`: see section 4.

#### Ds18b20 (`Ds18b20`)

Temperature from a sealed probe.

- Wiring: one pin.
- Example: **Temperature with a DS18B20** (`kit-ds18b20`), in the Examples list.

A DS18B20: temperature over one wire, as a number and not as a voltage.

Its data leg wants a 4.7 kilohm resistor to 3V3. One sensor on the wire.

    let mut probe = Ds18b20::new(board.pin(PIN_A));
    if let Some(temperature) = probe.read() {
        println!("{} C", temperature);
    }

| Written | What it does |
|---|---|
| `Ds18b20::new(pin: Pin) -> Ds18b20` | The sensor, with its data leg on a pin. |
| `ds18b20.read() -> Option<Tenths>` | Measures, and gives the temperature. It takes three quarters of a second. |

It gives a `Tenths`: see section 4.

#### Bh1750 (`Bh1750`)

How bright it is, in lux.

- Wiring: SDA and SCL.
- Example: **Light with a BH1750** (`kit-bh1750`), in the Examples list.

A BH1750: how bright it is, in lux.

    let bus = board.i2c(SDA, SCL);
    let mut sensor = Bh1750::new(&bus);
    if let Some(lux) = sensor.lux() {
        println!("{} lux", lux);
    }

| Written | What it does |
|---|---|
| `Bh1750::new(bus: &I2c) -> Bh1750` | At the usual address, 0x23. |
| `Bh1750::at(bus: &I2c, address: u8) -> Bh1750` | At another address: 0x5C when the ADDR pin of the sensor is high. |
| `bh1750.lux() -> Option<u32>` | Measures, and gives the brightness in lux. Nothing if the sensor did not answer. |

#### Sht31 (`Sht31`)

Temperature and humidity.

- Wiring: SDA and SCL.
- Example: **Climate with an SHT31** (`kit-sht31`), in the Examples list.

An SHT31 (or SHT30, SHT35): temperature and humidity, each checked as it arrives.

    let bus = board.i2c(SDA, SCL);
    let mut sensor = Sht31::new(&bus);
    if let Some(climate) = sensor.read() {
        println!("{}", climate);
    }

| Written | What it does |
|---|---|
| `Sht31::new(bus: &I2c) -> Sht31` | At the usual address, 0x44. |
| `Sht31::at(bus: &I2c, address: u8) -> Sht31` | At another address: 0x45 when the ADDR pin of the sensor is high. |
| `sht31.read() -> Option<Climate>` | Measures, and gives the temperature and the humidity. Nothing if the sensor did not answer or a check did not hold. |

It gives a `Climate`: see section 4.

#### Aht20 (`Aht20`)

Temperature and humidity.

- Wiring: SDA and SCL.
- Example: **Climate with an AHT20** (`kit-aht20`), in the Examples list.

An AHT20 (or AHT10): temperature and humidity.

    let bus = board.i2c(SDA, SCL);
    let mut sensor = Aht20::new(&bus);
    if let Some(climate) = sensor.read() {
        println!("{}", climate);
    }

| Written | What it does |
|---|---|
| `Aht20::new(bus: &I2c) -> Aht20` | The sensor has one address only, 0x38. |
| `aht20.read() -> Option<Climate>` | Measures, and gives the temperature and the humidity. Nothing if the sensor did not answer. |

It gives a `Climate`: see section 4.

#### Bme280 (`Bme280`)

Temperature, humidity, pressure.

- Wiring: SDA and SCL.
- Example: **Weather with a BME280** (`kit-bme280`), in the Examples list.

A BME280 or a BMP280: temperature, the pressure of the air, and on the BME humidity.

    let bus = board.i2c(SDA, SCL);
    if let Some(mut sensor) = Bme280::new(&bus) {
        if let Some(weather) = sensor.read() {
            println!("{} hPa", weather.pressure / 100);
        }
    }

| Written | What it does |
|---|---|
| `Bme280::new(bus: &I2c) -> Option<Bme280>` | At the usual address, 0x76. Nothing if no such sensor answers: try `Bme280::at(bus, 0x77)`. |
| `Bme280::at(bus: &I2c, address: u8) -> Option<Bme280>` | At another address: 0x77 on some boards. Nothing if no such sensor answers there. |
| `bme280.read() -> Option<Weather>` | Measures, and gives temperature, pressure and humidity. Nothing if the sensor did not answer. |

It gives a `Weather`: see section 4.

#### Lm75 (`Lm75`)

Temperature, to half a degree.

- Wiring: SDA and SCL.
- Example: **Temperature with an LM75** (`kit-lm75`), in the Examples list.

An LM75: temperature, to half a degree.

    let bus = board.i2c(SDA, SCL);
    let mut sensor = Lm75::new(&bus);
    if let Some(temperature) = sensor.read() {
        println!("{} C", temperature);
    }

| Written | What it does |
|---|---|
| `Lm75::new(bus: &I2c) -> Lm75` | At the usual address, 0x48. |
| `Lm75::at(bus: &I2c, address: u8) -> Lm75` | At another address: 0x49 to 0x4F, set by the three address pins of the chip. |
| `lm75.read() -> Option<Tenths>` | The temperature. Nothing if the sensor did not answer. |

It gives a `Tenths`: see section 4.

#### Mpu6050 (`Mpu6050`)

Tilt and turning, on three axes.

- Wiring: SDA and SCL.
- Example: **Tilt with an MPU6050** (`kit-mpu6050`), in the Examples list.

An MPU6050: which way is down, and how fast the board turns.

    let bus = board.i2c(SDA, SCL);
    let mut sensor = Mpu6050::new(&bus);
    if let Some(motion) = sensor.read() {
        println!("pull {:?}", motion.pull);
    }

| Written | What it does |
|---|---|
| `Mpu6050::new(bus: &I2c) -> Mpu6050` | At the usual address, 0x68. |
| `Mpu6050::at(bus: &I2c, address: u8) -> Mpu6050` | At another address: 0x69 when the AD0 pin of the sensor is high. |
| `mpu6050.read() -> Option<Motion>` | What the sensor feels at this moment. Nothing if it did not answer. |

It gives a `Motion`: see section 4.

#### Ds3231 (`Ds3231`)

The time and date, on a battery.

- Wiring: SDA and SCL.
- Example: **The time from a DS3231** (`kit-clock`), in the Examples list.

A DS3231 (or DS1307): a clock with its own battery, which goes on when the board is off.

    let bus = board.i2c(SDA, SCL);
    let mut clock = Ds3231::new(&bus);
    if let Some(time) = clock.time() {
        println!("{}", time);
    }

| Written | What it does |
|---|---|
| `Ds3231::new(bus: &I2c) -> Ds3231` | The clock has one address only, 0x68. |
| `ds3231.time() -> Option<Time>` | The time of day the clock has. Nothing if it did not answer. |
| `ds3231.date() -> Option<Date>` | The day the clock has. Nothing if it did not answer. |
| `ds3231.set_time(hour: u8, minute: u8, second: u8) -> bool` | Sets the time. Gives whether the clock took it. |
| `ds3231.set_date(year: u16, month: u8, day: u8) -> bool` | Sets the day. Gives whether the clock took it. |
| `ds3231.temperature() -> Option<Tenths>` | The temperature of the clock chip itself, to a quarter of a degree. A DS1307 has no such thing. |

It gives a `Time`: see section 4.

It gives a `Date`: see section 4.

It gives a `Tenths`: see section 4.

#### Gps (`Gps`)

Where the board is, by satellite.

- Wiring: RX and TX.
- Example: **Where am I? A GPS** (`kit-gps`), in the Examples list.

A GPS module, such as the NEO-6M: where it is, by the satellites it sees.

It has to see the sky. Indoors it may never find its place, and outdoors the first time takes it a minute or more.

    let mut gps = Gps::new(board.serial(RX, TX, 9600));
    if let Some(place) = gps.place() {
        println!("{}", place);
    }

| Written | What it does |
|---|---|
| `Gps::new(port: Serial) -> Gps` | The module, on a serial port: `Gps::new(board.serial(RX, TX, 9600))`. |
| `gps.place() -> Option<Place>` | Where it is, each time the module says so, which is once a second. Nothing until it has found its place. Ask every time round the loop. |
| `gps.satellites() -> u8` | How many satellites it uses now. It is 0 while it is still looking for them. |
| `gps.speed() -> Option<Tenths>` | How fast it moves, in kilometers an hour. Nothing until it has found its place. |

It gives a `Place`: see section 4.

It gives a `Tenths`: see section 4.

#### Hx711 (`Hx711`)

Weight, from a load cell.

- Wiring: two pins.
- Example: **Weight with an HX711** (`kit-hx711`), in the Examples list.

An HX711 with a load cell: weight, as a number that grows with it.

    let mut cell = Hx711::new(board.pin(PIN_A), board.pin(PIN_B));
    cell.tare();
    if let Some(counts) = cell.value() {
        println!("{} counts", counts);
    }

| Written | What it does |
|---|---|
| `Hx711::new(data: Pin, clock: Pin) -> Hx711` | The amplifier on two pins: data (DT) and clock (SCK). |
| `hx711.read() -> Option<i32>` | One raw reading. The chip measures ten times a second, so this may wait a tenth. |
| `hx711.tare() -> bool` | Takes what the scale reads now as nothing: call it with the scale empty. |
| `hx711.value() -> Option<i32>` | The reading above the empty scale. |
| `hx711.grams(counts_per_gram: i32) -> Option<i32>` | The weight in grams, when you know how many counts one gram is. Find it once, with a weight you know: the value it reads, divided by its grams. |

#### IrRemote (`IrRemote`)

The buttons of an infrared remote.

- Wiring: one pin.
- Example: **A remote control** (`kit-ir-remote`), in the Examples list.

An infrared receiver, such as the VS1838B, for the remotes that speak the NEC code.

    let mut remote = IrRemote::new(board.pin(PIN_A));
    if let Some(code) = remote.code(1000) {
        println!("button {}", code.command);
    }

| Written | What it does |
|---|---|
| `IrRemote::new(pin: Pin) -> IrRemote` | The receiver, with its output leg on a pin. |
| `ir_remote.code(at_most_ms: u32) -> Option<IrCode>` | Waits up to so many milliseconds for a button. Nothing if none came, or if what came was not a whole code. |

It gives a `IrCode`: see section 4.

#### RotaryEncoder (`RotaryEncoder`)

A knob that turns without end.

- Wiring: two pins.
- Example: **A rotary encoder** (`kit-encoder`), in the Examples list.

A rotary encoder, such as the KY-040: a knob that turns for ever and counts clicks.

    let mut knob = RotaryEncoder::new(board.pin(PIN_A), board.pin(PIN_B));
    if knob.poll() != 0 {
        println!("at {}", knob.position());
    }

| Written | What it does |
|---|---|
| `RotaryEncoder::new(clock: Pin, data: Pin) -> RotaryEncoder` | The knob on two pins: CLK and DT. |
| `rotary_encoder.poll() -> i32` | Looks at the knob. Call it often, a thousand times a second or so. Gives +1 for a click one way, -1 for a click the other way, 0 for none. |
| `rotary_encoder.position() -> i32` | The clicks counted since the start, one way less the other. |

#### Keypad (`Keypad`)

Sixteen keys on eight pins.

- Wiring: eight pins.
- Example: **A keypad** (`kit-keypad`), in the Examples list.

A keypad of four rows and four columns, read by pulling one row low at a time.

    let mut keys = Keypad::new(
        [board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)],
        [board.pin(SCK), board.pin(MOSI), board.pin(MISO), board.pin(CS)],
    );
    println!("key {}", keys.wait_for_key());

| Written | What it does |
|---|---|
| `Keypad::new(rows: [Pin; 4], columns: [Pin; 4]) -> Keypad` | The keypad on eight pins: its four rows, then its four columns. |
| `keypad.key() -> Option<char>` | The key that is held down at this moment, if one is. |
| `keypad.wait_for_key() -> char` | Waits for a key to be pressed and let go, and gives it. |

#### Ads1115 (`Ads1115`)

Four voltages, to sixteen bits.

- Wiring: SDA and SCL.
- Example: **Four more analog pins** (`kit-ads1115`), in the Examples list.

An ADS1115: four more pins that measure a voltage, each to sixteen bits.

    let bus = board.i2c(SDA, SCL);
    let mut converter = Ads1115::new(&bus);
    if let Some(millivolts) = converter.milVolts(0) {
        println!("{} mV", millivolts);
    }

| Written | What it does |
|---|---|
| `Ads1115::new(bus: &I2c) -> Ads1115` | At the usual address, 0x48. |
| `Ads1115::at(bus: &I2c, address: u8) -> Ads1115` | At another address: 0x49 to 0x4B, set by the ADDR pin of the chip. |
| `converter.milVolts(input: u8) -> Option<i32>` | The voltage at input A0 to A3 in whole millivolts, rounded toward zero. |
| `converter.microVolts(input: u8) -> Option<i32>` | The voltage at input A0 to A3 in microvolts. Each step is 125 microvolts. |

#### Ina219 (`Ina219`)

Voltage and current of a circuit.

- Wiring: SDA and SCL.
- Example: **Voltage and current with an INA219** (`kit-ina219`), in the Examples list.

An INA219: the voltage of a supply and the current that flows from it.

    let bus = board.i2c(SDA, SCL);
    let mut meter = Ina219::new(&bus);
    if let Some(milliamps) = meter.milAmps() {
        println!("{} mA", milliamps);
    }

| Written | What it does |
|---|---|
| `Ina219::new(bus: &I2c) -> Ina219` | At the usual address, 0x40. |
| `Ina219::at(bus: &I2c, address: u8) -> Ina219` | At another address: 0x41, 0x44 or 0x45, set by the two address pads of the module. |
| `meter.milVolts() -> Option<i32>` | The supply voltage in millivolts. Each step is four millivolts. |
| `meter.microVolts() -> Option<i32>` | The supply voltage in microvolts. The meter still measures in steps of 4000 microvolts. |
| `meter.milAmps() -> Option<i32>` | Current in whole milliamps with a 0.1 ohm shunt. For small currents use microamps. |
| `meter.microAmps() -> Option<i32>` | Current in microamps with a 0.1 ohm shunt. Each step is 100 microamps. A negative reading means that current flows the other way. |

A reading of `700` microamps is `0` whole milliamps. To keep small currents, read `meter.microAmps()` directly. Do not multiply a rounded milliamp reading. With a 0.1 ohm shunt the step is 100 microamps, not one. `None` means no reading.

### Displays, sound and motion

#### Oled (`Oled`)

Text and drawings on a small screen.

- Wiring: SDA and SCL.
- Example: **Text on an OLED** (`kit-oled`), in the Examples list.

An OLED screen of 128 by 64 dots with an SSD1306, for text: 21 letters on 8 rows.

Text goes onto it with `print`, or with `write!` as onto any writer. Lines, circles and logos are drawn in a `Picture`, and `show` puts it on the screen.

    let bus = board.i2c(SDA, SCL);
    if let Some(mut screen) = Oled::new(&bus) {
        screen.print("Liyab");
    }

| Written | What it does |
|---|---|
| `Oled::new(bus: &I2c) -> Option<Oled>` | At the usual address, 0x3C. Nothing if no screen answers there. |
| `Oled::at(bus: &I2c, address: u8) -> Option<Oled>` | At another address: 0x3D on some screens. Nothing if no screen answers there. |
| `oled.clear()` | Wipes the screen and goes back to its first place. |
| `oled.go_to(column: u8, row: u8)` | Moves to a column from 0 to 20 and a row from 0 to 7. |
| `oled.print(text: &str)` | Writes text from where the screen is. A new line goes to the start of the next row. It has the letters of plain English and the degree sign, and a question mark for any other. |
| `oled.print_big(what: impl fmt::Display)` | The same in letters twice as wide and twice as high: ten of them on a line, and four lines. It takes whatever `println!` takes: a text, a number, a reading. |
| `oled.show(picture: &Picture)` | Puts a picture on the whole screen, in place of what stood there. |
| `oled.invert(on: bool)` | With true, dark letters on a lit screen. With false, lit letters on a dark one again. |
| `oled.brightness(percent: u32)` | How bright the dots are, from 0 to 100. At 0 they can still be seen: `off` makes it dark. |
| `oled.off()` | Switches the screen off. What stands on it is kept, and `on` shows it again. |
| `oled.on()` | Switches the screen on again, with what stood there. |

It gives a `Picture`: see section 4.

#### Lcd (`Lcd`)

Text on 16 by 2 letters.

- Wiring: SDA and SCL.
- Example: **Text on an LCD** (`kit-lcd`), in the Examples list.

An LCD of 16 by 2 (or 20 by 4) letters, behind the small I2C adapter most are sold with.

Text goes onto it with `print`, or with `write!` as onto any writer.

    let bus = board.i2c(SDA, SCL);
    if let Some(mut screen) = Lcd::new(&bus) {
        screen.print("Liyab");
    }

| Written | What it does |
|---|---|
| `Lcd::new(bus: &I2c) -> Option<Lcd>` | At the usual address, 0x27. Nothing if no part answers there: try `Lcd::at(bus, 0x3F)`. |
| `Lcd::at(bus: &I2c, address: u8) -> Option<Lcd>` | At another address: 0x3F on some adapters. Nothing if no part answers there. |
| `lcd.clear()` | Wipes the screen and goes back to its first place. |
| `lcd.go_to(column: u8, row: u8)` | Moves to a column and a row, both counted from 0. |
| `lcd.print(text: &str)` | Writes text from where the screen is. It has the letters of plain English and the degree sign, and shows a question mark for any other. |
| `lcd.backlight(on: bool)` | Switches the light behind the letters on or off. |

#### Tm1637 (`Tm1637`)

Four digits of seven segments.

- Wiring: two pins.
- Example: **Four digits** (`kit-tm1637`), in the Examples list.

A TM1637 display: four digits of seven segments, with a colon in the middle.

    let mut display = Tm1637::new(board.pin(PIN_A), board.pin(PIN_B));
    display.show_number(1234);

| Written | What it does |
|---|---|
| `Tm1637::new(clock: Pin, data: Pin) -> Tm1637` | The display on two pins: clock (CLK) and data (DIO). |
| `tm1637.show_segments(segments: [u8; 4])` | Lights segments directly: one byte for each digit, one bit for each segment. |
| `tm1637.show_number(number: i32)` | Shows a number from -999 to 9999. |
| `tm1637.show_time(left: u8, right: u8, colon: bool)` | Shows two numbers of two digits, as a clock does, with or without the colon. |
| `tm1637.brightness(level: u8)` | How bright, from 0 to 7. It counts from the next thing shown. |
| `tm1637.clear()` | Switches every segment off. |

#### Max7219 (`Max7219`)

A square of 8 by 8 lights.

- Wiring: three pins.
- Example: **A square of lights** (`kit-matrix`), in the Examples list.

A MAX7219 with a square of 8 by 8 lights, or eight digits of seven segments.

    let mut lights = Max7219::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));
    lights.row(0, 0b0011_1100);

| Written | What it does |
|---|---|
| `Max7219::new(data: Pin, clock: Pin, load: Pin) -> Max7219` | The module on three pins: data (DIN), clock (CLK) and load (CS). |
| `max7219.row(row: u8, bits: u8)` | Sets one row, from 0 to 7: one bit for each light in it. |
| `max7219.show(rows: [u8; 8])` | Shows a picture of eight rows. |
| `max7219.brightness(level: u8)` | How bright, from 0 to 15. |
| `max7219.clear()` | Switches every light off. |

#### Strip (`Strip`)

A row of colored lights on one wire.

- Wiring: one pin.
- Example: **A strip of colored lights** (`kit-strip`), in the Examples list.

Lights that share one wire and still have a color each: a strip, a ring or a panel of WS2812, also sold as NeoPixel. Follow the arrows on it: DIN goes to the pin, best through 330 ohms, and GND to GND. Up to ten lights can live on the 5V pin of the board, and more want a supply of 5 volts of their own.

What a light is told is kept here first. `show` sends all of it down the wire at once.

    let mut strip = Strip::new(board.pin(PIN_A), 8);
    strip.color(0, 0, 60, 0);
    strip.show();

| Written | What it does |
|---|---|
| `rainbow(degrees: u32) -> (u8, u8, u8)` | A color of the rainbow by its place on the circle of colors, in degrees: 0 is red, 60 yellow, 120 green, 240 blue, and at 360 it is red again. Gives how much red, green and blue. |
| `Strip::new(pin: Pin, lights: usize) -> Strip` | Lights on a pin, and how many there are, up to 300. All of them are dark to begin with. |
| `strip.color(light: usize, red: u8, green: u8, blue: u8)` | Gives one light a color: how much red, green and blue, each from 0 to 255. Counting begins at 0, so the first light is 0. It is seen at the next `show`. |
| `strip.fill(red: u8, green: u8, blue: u8)` | Gives every light the same color. |
| `strip.clear()` | Makes every light dark, at the next `show`. |
| `strip.turn()` | Moves every color one light on, and the last one to the front. In a loop with a short wait the colors run along the strip. |
| `strip.brightness(percent: u32)` | How bright all of them are, from 0 to 100, from the next `show` on. They are strong lights: 20 is plenty on a table, and a white one at 100 takes 60 milliamps. |
| `strip.len() -> usize` | How many lights it has. |
| `strip.red_first() -> Strip` | For lights that want their red first. Most want green first, and with the wrong one red and green change places: `Strip::new(PIN_A, 8).red_first()`. |
| `strip.show()` | Sends the colors down the wire. Only now they are seen. |

#### Buzzer (`Buzzer`)

A tone of a pitch, for a time.

- Wiring: one pin.
- Example: **A tune on a buzzer** (`kit-buzzer`), in the Examples list.

A passive buzzer: a tone is the pin switched on and off at the pitch of the note.

    let mut buzzer = Buzzer::new(board.pin(PIN_A));
    buzzer.tone(440, 200);

| Written | What it does |
|---|---|
| `Buzzer::new(pin: Pin) -> Buzzer` | The buzzer on a pin. |
| `buzzer.tone(hertz: u32, milliseconds: u32)` | Sounds a pitch for so many milliseconds. Nothing else happens meanwhile. |
| `buzzer.beep()` | A short high beep: 2000 hertz for 80 milliseconds. |

#### Servo (`Servo`)

A hobby servo, turned to an angle.

- Wiring: one pin.
- Example: **A servo** (`kit-servo`), in the Examples list.

A hobby servo, such as the SG90. It turns to an angle and holds it.

A servo takes more current than a pin of the board or its 3V3 gives: power it from 5 V, with its ground joined to the board's ground.

    let mut servo = Servo::new(board.pin(PIN_A));
    servo.turn_to(90, 700);

| Written | What it does |
|---|---|
| `Servo::new(pin: Pin) -> Servo` | The servo, with its signal wire on a pin. |
| `servo.pulses(shortest_us: u32, longest_us: u32)` | The length of the pulse at 0 and at 180 degrees, if this servo wants others than 500 and 2400 microseconds. |
| `servo.turn_to(degrees: u32, hold_ms: u32)` | Turns to an angle from 0 to 180 and holds it for so many milliseconds. A servo is told its angle fifty times a second, by the length of a pulse. |

#### Motor (`Motor`)

A DC motor: how fast, which way.

- Wiring: two pins, to a driver.
- Example: **A DC motor, fast and slow** (`kit-motor`), in the Examples list.

A DC motor on a driver that has two inputs for it: an L298N with the jumper left on ENA, a DRV8833, an L9110S, an MX1508, or a TB6612 with its PWMA held high.

A motor takes far more current than the board gives: it has a supply of its own, joined to the board only at GND.

    let mut motor = Motor::new(board.pin(PIN_A), board.pin(PIN_B));
    motor.speed(60);
    wait_ms(2000);
    motor.stop();

| Written | What it does |
|---|---|
| `Motor::new(ahead: Pin, back: Pin) -> Motor` | The motor, with the two inputs of its driver on two pins. If it turns the wrong way, swap the two. |
| `motor.speed(percent: i32)` | How fast it turns, from -100 to 100. Below zero it turns the other way, and at 0 both inputs are off. A small motor only begins to turn at 30 or so. |
| `motor.ramp_to(percent: i32, milliseconds: u32)` | Goes to a speed little by little, over so many milliseconds. It spares the gears, and a supply that a sudden start would pull down. |
| `motor.stop()` | Switches it off: both inputs off. |
| `motor.brake()` | Holds it still: both inputs on, which joins the two wires of the motor inside the driver. |

#### Stepper (`Stepper`)

A stepper, turned by degrees.

- Wiring: four pins.
- Example: **A stepper motor** (`kit-stepper`), in the Examples list.

A 28BYJ-48 stepper motor on its ULN2003 driver board: IN1 to IN4.

The motor is powered from 5 V, not from a pin, with the grounds joined.

    let mut motor = Stepper::new([board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)]);
    motor.turn(90);
    motor.release();

| Written | What it does |
|---|---|
| `Stepper::new(coils: [Pin; 4]) -> Stepper` | The driver board on four pins: IN1 to IN4, in that order. |
| `stepper.step(steps: i32, us_per_step: u32)` | Takes steps: forward if the number is above nothing, back if below. A step takes so many microseconds, and no less than 900: faster, and this motor only hums. |
| `stepper.turn(degrees: i32)` | Turns by an angle in degrees. |
| `stepper.release()` | Switches the coils off. The shaft then turns freely and the motor stays cool. |

#### ShiftRegister (`ShiftRegister`)

Eight outputs from three pins.

- Wiring: three pins.
- Example: **Eight outputs from three pins** (`kit-shift-register`), in the Examples list.

A 74HC595: eight outputs from three pins. Several in a row give sixteen, or more.

    let mut outputs = ShiftRegister::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));
    outputs.write(0b1010_1010);

| Written | What it does |
|---|---|
| `ShiftRegister::new(data: Pin, clock: Pin, latch: Pin) -> ShiftRegister` | The chip on three pins: data (SER), clock (SRCLK) and latch (RCLK). |
| `shift_register.write(byte: u8)` | Sets the eight outputs: bit 0 is output QA, bit 7 is QH. |
| `shift_register.write_many(bytes: &[u8])` | Sets the outputs of several chips in a row. The first byte ends in the last chip. |

#### Pcf8574 (`Pcf8574`)

Eight more pins over the bus.

- Wiring: SDA and SCL.
- Example: **Eight more pins over the bus** (`kit-pcf8574`), in the Examples list.

A PCF8574: eight more pins, over the bus. A pin written high can also be read.

    let bus = board.i2c(SDA, SCL);
    let mut pins = Pcf8574::new(&bus);
    if pins.write(0b1111_0000) {
        println!("{:?}", pins.read());
    }

| Written | What it does |
|---|---|
| `Pcf8574::new(bus: &I2c) -> Pcf8574` | At the usual address, 0x20. |
| `Pcf8574::at(bus: &I2c, address: u8) -> Pcf8574` | At another address: 0x21 to 0x27, set by the three address pins. A PCF8574A starts at 0x38. |
| `pcf8574.write(bits: u8) -> bool` | Sets the eight pins at once, one bit for each. Gives whether the chip took it. |
| `pcf8574.read() -> Option<u8>` | Reads the eight pins at once. |

## 4. Values the parts give back

Some words give back more than a number. These are the values, with what each holds.

#### `Tenths`

A number with one digit after the point, kept as a whole number of tenths: 23.4 is `Tenths(234)`. A chip counts in whole numbers quickly and in fractions slowly, and a sensor is rarely better than a tenth anyway. It prints as `23.4`.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `value.whole() -> i32` | The part before the point. |
| `value.dec() -> f32` | The reading as a decimal number for math. For example, 234 tenths gives 23.4. |

#### `I2cError`

What can go wrong on the bus.

| Written | What it does |
|---|---|
| `I2cError::NoAnswer` | No part answered at the address. The wiring, the power, or the address is wrong. |
| `I2cError::Refused` | A part answered, then stopped taking what was sent. |
| `I2cError::BusStuck` | A wire stays low and never comes back up: a pull-up resistor is missing, the two wires are swapped, or a part is stuck. |

#### `Climate`

Temperature and humidity together, as most such sensors give them.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `reading.temperature: Tenths` | Degrees Celsius. |
| `reading.humidity: Tenths` | Percent of relative humidity. |

#### `IrCode`

What a remote control sent: which device it is for, and which button.

| Written | What it does |
|---|---|
| `code.address: u8` | Which device the remote is for. |
| `code.command: u8` | Which button was pressed. |

#### `Time`

A time of day.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `time.hour: u8` | From 0 to 23. |
| `time.minute: u8` | From 0 to 59. |
| `time.second: u8` | From 0 to 59. |

#### `Date`

A day.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `date.year: u16` | The whole year, as 2026. |
| `date.month: u8` | From 1 to 12. |
| `date.day: u8` | From 1 to 31. |

#### `Motion`

What an MPU6050 feels at one moment.

| Written | What it does |
|---|---|
| `reading.pull: [i32; 3]` | The pull along x, y and z, in thousandths of the pull of the Earth. Lying flat and still, z reads about 1000. |
| `reading.turn: [i32; 3]` | How fast it turns round x, y and z, in degrees a second. |
| `reading.temperature: Tenths` | The temperature of the chip itself, in degrees Celsius. |

#### `Picture`

A picture for an OLED screen, 128 dots wide and 64 high. You draw it in the memory of the board, and `show` of the screen puts it there at once.

The dot 0, 0 is the upper left one, and 127, 63 the lower right one. What lies outside is left out. A picture takes 1 KB of memory.

| Written | What it does |
|---|---|
| `Picture::new() -> Picture` | A dark picture. |
| `picture.clear()` | Makes all of it dark again. |
| `picture.dot(x: i32, y: i32)` | Lights one dot: how far it is to the right, and how far down. |
| `picture.line(x: i32, y: i32, to_x: i32, to_y: i32)` | A line from one dot to another. |
| `picture.rectangle(x: i32, y: i32, width: i32, height: i32)` | The outline of a rectangle: its upper left corner, its width and its height. |
| `picture.block(x: i32, y: i32, width: i32, height: i32)` | A rectangle that is filled: for a bar, its width says how much. |
| `picture.circle(x: i32, y: i32, radius: i32)` | The outline of a circle: its middle and its radius. |
| `picture.disc(x: i32, y: i32, radius: i32)` | A circle that is filled: a ball, or an eye. |
| `picture.text(x: i32, y: i32, what: impl fmt::Display)` | Letters of 5 by 7 dots, with the upper left corner of the first at a dot. It takes whatever `println!` takes: a text, a number, a reading. |
| `picture.stamp(x: i32, y: i32, rows: &[&str])` | A small drawing, row by row as on squared paper: every `#` is a lit dot, and every other sign a dark one. |
| `picture.bitmap(x: i32, y: i32, width: i32, bytes: &[u8])` | A logo as a converter such as image2cpp writes it, "horizontal, 1 bit per pixel": its corner, its width in dots, and its bytes. |

#### `Weather`

What a BME280 measured.

| Written | What it does |
|---|---|
| `reading.temperature: Tenths` | Degrees Celsius. |
| `reading.humidity: Tenths` | Percent of relative humidity. A BMP280 has no such sensor and gives 0. |
| `reading.pressure: u32` | The pressure of the air in pascals. At sea level it is about 101 325. |

#### `Degrees`

A latitude or a longitude, kept as a whole number of millionths of a degree: 10.3157 is `Degrees(10_315_700)`. One millionth is about eleven centimeters on the ground. It prints as `10.315700`.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `degrees.dec() -> f64` | The number of degrees as a decimal number for math. |

#### `Place`

Where a GPS says it is. It prints as two numbers that a map finds when they are pasted into its search.

It can be printed as it is, with `{}`.

| Written | What it does |
|---|---|
| `place.latitude: Degrees` | How far north of the equator, or below zero south of it. |
| `place.longitude: Degrees` | How far east of Greenwich, or below zero west of it. |
| `place.height: Tenths` | Meters above the sea. |
| `place.satellites: u8` | How many satellites it was worked out from. With four or fewer it is rough. |
| `place.time: Time` | The time in Greenwich (UTC). In the Philippines it is eight hours later. |

## 5. Pins by name

An example never says a pin number. It says `PIN_A`, `SDA` or `ANALOG`, and each board
knows which of its pins that is. A part wired for one example is then wired for the next,
and the same sketch fits another board. The Board tab in the application shows the same
names on a drawing of your board.

| Board | LED | BUTTON | SDA | SCL | ANALOG | ANALOG_B | PIN_A | PIN_B | PIN_C | PIN_D | SCK | MOSI | MISO | CS | RX | TX |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ESP32-C3 Super Mini | GPIO8 | GPIO9 | GPIO6 | GPIO7 | GPIO3 | GPIO1 | GPIO5 | GPIO10 | GPIO0 | GPIO1 | GPIO6 | GPIO7 | GPIO20 | GPIO21 | GPIO20 | GPIO21 |
| ESP32-C3-DevKitM-1 | GPIO4, an LED of your own | GPIO9 | GPIO6 | GPIO7 | GPIO3 | GPIO1 | GPIO5 | GPIO10 | GPIO0 | GPIO1 | GPIO6 | GPIO7 | GPIO18 | GPIO19 | GPIO18 | GPIO19 |
| ESP32-C6-DevKitC-1 | GPIO10, an LED of your own | GPIO9 | GPIO6 | GPIO7 | GPIO3 | GPIO2 | GPIO18 | GPIO19 | GPIO20 | GPIO21 | GPIO22 | GPIO23 | GPIO0 | GPIO1 | GPIO11 | GPIO1 |
| ESP32 DevKit V1 (WROOM-32) | GPIO2 | GPIO0 | GPIO21 | GPIO22 | GPIO34 | GPIO35 | GPIO25 | GPIO26 | GPIO27 | GPIO33 | GPIO18 | GPIO23 | GPIO19 | GPIO5 | GPIO16 | GPIO17 |
| ESP32-S3-DevKitC-1 | GPIO4, an LED of your own | GPIO0 | GPIO8 | GPIO9 | GPIO1 | GPIO2 | GPIO5 | GPIO6 | GPIO7 | GPIO15 | GPIO12 | GPIO11 | GPIO13 | GPIO10 | GPIO18 | GPIO17 |
| ESP32-S2 Mini (Lolin) | GPIO15 | GPIO0 | GPIO33 | GPIO35 | GPIO3 | GPIO5 | GPIO16 | GPIO17 | GPIO18 | GPIO21 | GPIO7 | GPIO11 | GPIO9 | GPIO12 | GPIO37 | GPIO39 |
| Waveshare RP2040-Zero | GP16 | BOOTSEL, not a pin | GP4 | GP5 | GP26 | GP27 | GP2 | GP3 | GP6 | GP7 | GP10 | GP11 | GP12 | GP13 | GP1 | GP0 |
| Raspberry Pi Pico | GP25 | BOOTSEL, not a pin | GP4 | GP5 | GP26 | GP27 | GP2 | GP3 | GP6 | GP7 | GP10 | GP11 | GP12 | GP13 | GP1 | GP0 |
| STM32 Blue Pill (STM32F103C8) | PC13 | PA0 | PB7 | PB6 | PA1 | PB0 | PB12 | PB13 | PB14 | PB15 | PA5 | PA7 | PA6 | PA4 | PA3 | PA2 |
| STM32 Black Pill (STM32F411CE) | PC13 | PA0 | PB7 | PB6 | PA1 | PB0 | PB12 | PB13 | PB14 | PB15 | PA5 | PA7 | PA6 | PA4 | PA3 | PA2 |

On a small board some names share a pin, and no example uses two names that share. A pin
of your own choice is taken by its number: `board.pin(4)`, `board.output(4)`,
`board.analog(26)`. On an STM32 a pin has a letter and a number, and is written that way:
`board.output(PA5)`.

A part takes the number itself as well. `Servo::new(PIN_A)` and
`Servo::new(board.pin(PIN_A))` do the same, so use the one you find easier to read. The board
has to be started before the first part, with `Board::start()`, and one pin holds one part: the
second part on the same pin stops the program and says which pin it is.

## 6. When a part says nothing

A word that reads a part gives `Option`: either `Some` with the reading in it, or `None`,
which is nothing. Nothing means the part did not answer, or what it sent did not add up. A
sketch says what to do in both cases:

    match sensor.read() {
        Some(reading) => println!("{}", reading),
        None => println!("the sensor does not answer"),
    }

When it is nothing every time, look in this order:

1. Power. 3V3 to the part's VCC and GND to GND. A part with no power answers nothing.
2. The two wires of the bus, for a part on SDA and SCL. They are easy to swap.
3. Whether the part is there at all. The example **Which parts are on the bus**
   (`kit-i2c-scan`) asks every address and prints the ones that answer.
4. The address. A part that answers at another address than the usual one is made with
   `at`, as `Lcd::at(&bus, 0x3F)`.
5. The voltage. A pin of these boards takes 3.3 V. The notes in section 3 say which parts
   give 5 V and what to put in between.

The bus itself says what went wrong, in one of these words:

| Written | What it does |
|---|---|
| `I2cError::NoAnswer` | No part answered at the address. The wiring, the power, or the address is wrong. |
| `I2cError::Refused` | A part answered, then stopped taking what was sent. |
| `I2cError::BusStuck` | A wire stays low and never comes back up: a pull-up resistor is missing, the two wires are swapped, or a part is stuck. |

## 7. What the libraries do not do

They are for a first program and for the common parts. They do not do Wi-Fi, Bluetooth,
interrupts or tasks that run side by side. For those, the lessons go on to the chip's own
libraries, and the Libraries list has the crates from crates.io beside these. A sketch may
use both: the line at the top does not take anything away.

A typed line reaches a sketch over the cable that carries what it prints. An RP2040 hears
it over its own USB, and so do the ESP32-C3, the ESP32-C6 and the ESP32-S3 over theirs. An
ESP32 DevKit V1 hears through the serial adapter on the board, and an STM32 on pin A10, from
the TX of a USB-to-serial adapter. Two boards do not hear yet: the ESP32-S2 Mini, and an
ESP32-C3-DevKitM-1 through its socket, which is a serial adapter and not the USB of the
chip. On an ESP32-C6 or ESP32-S3 DevKitC, use the socket marked USB. It was run on a real
RP2040-Zero and on a real ESP32-C3 Super Mini. On the other boards it builds, and was
not run.

The simulator in the Debug tab knows the light, the button, waiting and printing. It does
not know the parts you wire, or what you type. Verify builds the whole sketch, and a board
runs it.

## 8. The lessons

The shelf **The Liyab libraries** in the Lessons list, in order:

| Lesson | Minutes | What it is about |
|---|---|---|
| One line at the top | 5 | What the Liyab libraries are, the one line that brings them into a sketch, and where to find every one of them. |
| The board: start it once | 5 | Board::start, what it hands over, why it is called once, and the names of the pins that are the same on every board. |
| The light | 5 | On, off, toggle, set and color: the light of the board, and an LED of your own on any pin. |
| The button | 5 | Is it pressed now, was it pressed since I last asked, and wait for a press: three words, with the bouncing of the contacts already dealt with. |
| Pins by their numbers | 7 | A lamp and a button of your own on two pins, asked for by number, and why the board hands each pin out only once. |
| Analog input: how much, not only whether | 5 | A pin that measures a voltage: millivolts, a share of full scale, and a number taken from one range to another. |
| Time and printing | 8 | Time a short wait, then print the same number in decimal, hex, binary and octal. |
| A sensor in three lines | 7 | A DHT22 read with the kit: one line to make the part, one to read it, and an honest answer when there is no reading. |
| Many parts on one bus | 7 | The I2C bus with the kit: finding what is on the two wires, and lending the bus to a sensor and a screen at once. |
| The sensors: make it, read it, check it | 8 | The sixteen sensor libraries read the same way. Read temperature and current, then check the other sensors on their cards. |
| Displays, sound and motion | 6 | The eleven libraries that make something happen: screens, colored lights, a buzzer, a servo, motors and more pins, and the one rule about power. |
| What the kit does for you, and what it costs | 6 | The kit taken apart: the file for your board, the file for your chip, and what short words cost in speed. |
| A part of your own | 6 | A struct, a way to make it from its pins, and a method that says what it does: how every Liyab library is written, and how to write one like them. |
| Two things at once: Every | 6 | A light that blinks to its own rhythm while a button is watched: the loop asks whether it is time yet, and waits nowhere. |
| The board listens: heard | 6 | What you type in the serial monitor reaches the sketch a whole line at a time. The sketch compares it with a word, or reads it as a number, and answers. |
| Part of the time: Pwm | 6 | A pin that the chip switches on and off by itself, a thousand times a second. How bright a light is and how fast a motor turns, in one word each. |
| A part that talks: Serial | 7 | GPS, Bluetooth and GSM modules talk over two wires, whenever they want to. How a sketch hears them a line at a time, and tells them things. |
| A strip of lights: Strip | 6 | Colored lights that share one wire: a strip, a ring or a panel. Each gets its own color, all of them change at once, and a rainbow runs along them. |
| The sound of a buzzer: notes, tunes and silence | 5 | A passive buzzer needs a changing signal. Frequency sets the pitch and duration sets how long it lasts. An active buzzer already has an oscillator. |
| Numbers on a display: four digits and a square of lights | 5 | A segmented digit selects strokes. A matrix selects dots. The same byte can mean a number, a pattern of strokes, or one row of an image. |
| Weight, current and the finer converter | 5 | A load cell needs a zero and a reference mass. A current sensor needs the shunt value. A voltage converter needs its selected range. |
