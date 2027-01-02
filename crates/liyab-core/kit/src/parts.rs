//! Parts: the sensors, displays and motors of a beginner's box, each as a few short words.
//!
//! Every part here but one is written over nothing but [`Pin`], the I2C bus and the clock of
//! the kit, so the same part works on every board Liyab builds for. The [`Strip`] of lights
//! wants pulses that no loop keeps, and each chip has its own way to make them. None is
//! hidden: each is short enough to read, and the lessons take several of them apart.
//!
//! A reading that could not be taken is `None`. It is never a made-up number.

use core::fmt;

use embedded_hal::i2c::I2c as Bus;

use crate::{four, microsec, wait_ms, wait_us, Pin, PinOrNumber, Pwm, Serial, Tenths};

/// Divides and rounds to the nearest whole number.
fn round_div(number: i64, by: i64) -> i64 {
    if (number < 0) != (by < 0) {
        (number - by / 2) / by
    } else {
        (number + by / 2) / by
    }
}

/// Temperature and humidity together, as most such sensors give them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Climate {
    /// Degrees Celsius.
    pub temperature: Tenths,
    /// Percent of relative humidity.
    pub humidity: Tenths,
}

impl fmt::Display for Climate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} C, {} %", self.temperature, self.humidity)
    }
}

// ---------------------------------------------------------------------------------------
// Parts on plain pins
// ---------------------------------------------------------------------------------------

/// An HC-SR04: distance by the echo of a ping.
///
/// The echo pin of the sensor gives 5 V. A pin of these boards takes 3.3 V: put two
/// resistors between them (1 kilohm from echo to the pin, 2 kilohm from the pin to GND).
pub struct Ultrasonic {
    trigger: Pin,
    echo: Pin,
}

impl Ultrasonic {
    /// The sensor on two pins: the one that starts a ping (Trig), and the one the echo
    /// comes back on (Echo).
    #[track_caller]
    pub fn new(trigger: impl PinOrNumber, echo: impl PinOrNumber) -> Ultrasonic {
        let (mut trigger, mut echo) = (trigger.taken(), echo.taken());
        trigger.low();
        trigger.as_output();
        echo.as_input();
        Ultrasonic { trigger, echo }
    }

    /// How long the ping took to come back, in microseconds. Nothing if none came back.
    pub fn echo_us(&mut self) -> Option<u32> {
        // An echo of the last ping may still be coming in. Let it end first.
        self.echo.wait_for(false, 40_000)?;
        self.trigger.high();
        wait_us(10);
        self.trigger.low();
        self.echo.pulse_us(true, 30_000)
    }

    /// The distance in millimeters. Sound goes 0.343 mm in a microsecond, there and back.
    pub fn distance_mm(&mut self) -> Option<u32> {
        Some(self.echo_us()? * 343 / 2000)
    }

    /// The distance in whole centimeters. Nothing if no echo came back.
    pub fn distance_cm(&mut self) -> Option<u32> {
        Some(self.distance_mm()? / 10)
    }
}

/// A DHT22 or a DHT11: temperature and humidity over one wire, by the length of pulses.
///
/// The wire wants a 10 kilohm resistor to 3V3. A sensor on a small board has it already.
/// Ask no more often than every two seconds.
pub struct Dht {
    pin: Pin,
    eleven: bool,
}

impl Dht {
    /// A DHT22 on a pin: the white one, also sold as AM2302.
    #[track_caller]
    pub fn dht22(pin: impl PinOrNumber) -> Dht {
        let mut pin = pin.taken();
        pin.as_open_drain();
        Dht { pin, eleven: false }
    }

    /// A DHT11 on a pin: the blue one, which measures to a whole degree.
    #[track_caller]
    pub fn dht11(pin: impl PinOrNumber) -> Dht {
        let mut pin = pin.taken();
        pin.as_open_drain();
        Dht { pin, eleven: true }
    }

    /// Measures, and gives the temperature and the humidity. Nothing if the sensor did not
    /// answer or what it sent did not add up: wait two seconds and ask again.
    pub fn read(&mut self) -> Option<Climate> {
        // Ask: hold the wire low for a moment, then let it go.
        self.pin.low();
        wait_ms(if self.eleven { 20 } else { 2 });
        // The pulses that follow are tens of microseconds long. Nothing may interrupt.
        let bytes = critical_section::with(|_| {
            self.pin.high();
            self.pin.wait_for(true, 100)?;
            // The sensor answers low, then high, then sends forty bits.
            self.pin.wait_for(false, 200)?;
            self.pin.wait_for(true, 200)?;
            self.pin.wait_for(false, 200)?;
            let mut bytes = [0u8; 5];
            for bit in 0..40 {
                self.pin.wait_for(true, 200)?;
                // The length of the high part is the bit: about 27 for a 0, 70 for a 1.
                let high_for = self.pin.wait_for(false, 200)?;
                bytes[bit / 8] <<= 1;
                if high_for > 48 {
                    bytes[bit / 8] |= 1;
                }
            }
            Some(bytes)
        })?;
        dht_decode(bytes, self.eleven)
    }
}

/// The five bytes of a DHT as numbers. The fifth is the sum of the other four.
fn dht_decode(bytes: [u8; 5], eleven: bool) -> Option<Climate> {
    let sum = bytes[0].wrapping_add(bytes[1]).wrapping_add(bytes[2]).wrapping_add(bytes[3]);
    if sum != bytes[4] {
        return None;
    }
    let (humidity, mut temperature) = if eleven {
        (
            i32::from(bytes[0]) * 10 + i32::from(bytes[1]),
            i32::from(bytes[2]) * 10 + i32::from(bytes[3] & 0x7F),
        )
    } else {
        (
            i32::from(u16::from_be_bytes([bytes[0], bytes[1]])),
            i32::from(u16::from_be_bytes([bytes[2] & 0x7F, bytes[3]])),
        )
    };
    let below_zero = if eleven { bytes[3] & 0x80 != 0 } else { bytes[2] & 0x80 != 0 };
    if below_zero {
        temperature = -temperature;
    }
    Some(Climate { temperature: Tenths(temperature), humidity: Tenths(humidity) })
}

/// The check of the 1-Wire bus over a run of bytes.
fn crc8_dallas(bytes: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &byte in bytes {
        let mut byte = byte;
        for _ in 0..8 {
            let mix = (crc ^ byte) & 1;
            crc >>= 1;
            if mix != 0 {
                crc ^= 0x8C;
            }
            byte >>= 1;
        }
    }
    crc
}

/// What a DS18B20 gives, sixteenths of a degree, as tenths.
fn ds18b20_tenths(raw: i16) -> Tenths {
    Tenths(round_div(i64::from(raw) * 10, 16) as i32)
}

/// A DS18B20: temperature over one wire, as a number and not as a voltage.
///
/// Its data leg wants a 4.7 kilohm resistor to 3V3. One sensor on the wire.
pub struct Ds18b20 {
    pin: Pin,
}

impl Ds18b20 {
    /// The sensor, with its data leg on a pin.
    #[track_caller]
    pub fn new(pin: impl PinOrNumber) -> Ds18b20 {
        let mut pin = pin.taken();
        pin.as_open_drain();
        Ds18b20 { pin }
    }

    /// A long low pulse wakes every part on the wire. A part answers by pulling low.
    fn reset(&mut self) -> bool {
        self.pin.low();
        wait_us(480);
        let answered = critical_section::with(|_| {
            self.pin.high();
            wait_us(70);
            self.pin.is_low()
        });
        wait_us(410);
        // A wire that is still low now is not an answer. It is a wire stuck low.
        answered && self.pin.is_high()
    }

    fn write_bit(&mut self, bit: bool) {
        critical_section::with(|_| {
            self.pin.low();
            wait_us(if bit { 6 } else { 60 });
            self.pin.high();
            wait_us(if bit { 64 } else { 10 });
        });
    }

    fn read_bit(&mut self) -> bool {
        critical_section::with(|_| {
            self.pin.low();
            wait_us(2);
            self.pin.high();
            wait_us(9);
            let bit = self.pin.is_high();
            wait_us(55);
            bit
        })
    }

    fn write_byte(&mut self, byte: u8) {
        for bit in 0..8 {
            self.write_bit(byte & (1 << bit) != 0);
        }
    }

    fn read_byte(&mut self) -> u8 {
        let mut byte = 0;
        for bit in 0..8 {
            if self.read_bit() {
                byte |= 1 << bit;
            }
        }
        byte
    }

    /// Measures, and gives the temperature. It takes three quarters of a second.
    pub fn read(&mut self) -> Option<Tenths> {
        if !self.reset() {
            return None;
        }
        self.write_byte(0xCC); // to whichever sensor is there
        self.write_byte(0x44); // measure
        wait_ms(750);
        if !self.reset() {
            return None;
        }
        self.write_byte(0xCC);
        self.write_byte(0xBE); // send what you measured
        let mut scratch = [0u8; 9];
        for byte in scratch.iter_mut() {
            *byte = self.read_byte();
        }
        if crc8_dallas(&scratch[..8]) != scratch[8] {
            return None;
        }
        Some(ds18b20_tenths(i16::from_le_bytes([scratch[0], scratch[1]])))
    }
}

/// The pitch of notes, in hertz, for a [`Buzzer`].
pub mod notes {
    pub const C4: u32 = 262;
    pub const D4: u32 = 294;
    pub const E4: u32 = 330;
    pub const F4: u32 = 349;
    pub const G4: u32 = 392;
    pub const A4: u32 = 440;
    pub const B4: u32 = 494;
    pub const C5: u32 = 523;
    pub const D5: u32 = 587;
    pub const E5: u32 = 659;
    pub const F5: u32 = 698;
    pub const G5: u32 = 784;
    pub const A5: u32 = 880;
    pub const B5: u32 = 988;
    pub const C6: u32 = 1047;
}

/// A passive buzzer: a tone is the pin switched on and off at the pitch of the note.
pub struct Buzzer {
    pin: Pin,
}

impl Buzzer {
    /// The buzzer on a pin.
    #[track_caller]
    pub fn new(pin: impl PinOrNumber) -> Buzzer {
        let mut pin = pin.taken();
        pin.low();
        pin.as_output();
        Buzzer { pin }
    }

    /// Sounds a pitch for so many milliseconds. Nothing else happens meanwhile.
    pub fn tone(&mut self, hertz: u32, milliseconds: u32) {
        let half = 500_000 / hertz.clamp(20, 20_000);
        let until = microsec() + u64::from(milliseconds) * 1000;
        while microsec() < until {
            self.pin.high();
            wait_us(half);
            self.pin.low();
            wait_us(half);
        }
    }

    /// A short high beep: 2000 hertz for 80 milliseconds.
    pub fn beep(&mut self) {
        self.tone(2000, 80);
    }
}

/// A hobby servo, such as the SG90. It turns to an angle and holds it.
///
/// A servo takes more current than a pin of the board or its 3V3 gives: power it from 5 V,
/// with its ground joined to the board's ground.
pub struct Servo {
    pin: Pin,
    shortest_us: u32,
    longest_us: u32,
}

impl Servo {
    /// The servo, with its signal wire on a pin.
    #[track_caller]
    pub fn new(pin: impl PinOrNumber) -> Servo {
        let mut pin = pin.taken();
        pin.low();
        pin.as_output();
        Servo { pin, shortest_us: 500, longest_us: 2400 }
    }

    /// The length of the pulse at 0 and at 180 degrees, if this servo wants others than
    /// 500 and 2400 microseconds.
    pub fn pulses(&mut self, shortest_us: u32, longest_us: u32) {
        self.shortest_us = shortest_us;
        self.longest_us = longest_us.max(shortest_us);
    }

    /// Turns to an angle from 0 to 180 and holds it for so many milliseconds. A servo is
    /// told its angle fifty times a second, by the length of a pulse.
    pub fn turn_to(&mut self, degrees: u32, hold_ms: u32) {
        let span = self.longest_us - self.shortest_us;
        let pulse = self.shortest_us + span * degrees.min(180) / 180;
        for _ in 0..(hold_ms / 20).max(1) {
            self.pin.high();
            wait_us(pulse);
            self.pin.low();
            wait_us(20_000 - pulse.min(19_000));
        }
    }
}

/// A DC motor on a driver that has two inputs for it: an L298N with the jumper left on ENA, a
/// DRV8833, an L9110S, an MX1508, or a TB6612 with its PWMA held high.
///
/// A motor takes far more current than the board gives: it has a supply of its own, joined
/// to the board only at GND.
pub struct Motor {
    ahead: Pwm,
    back: Pwm,
    speed: i32,
}

impl Motor {
    /// The motor, with the two inputs of its driver on two pins. If it turns the wrong way,
    /// swap the two.
    #[track_caller]
    pub fn new(ahead: impl PinOrNumber, back: impl PinOrNumber) -> Motor {
        Motor { ahead: Pwm::at(ahead), back: Pwm::at(back), speed: 0 }
    }

    /// How fast it turns, from -100 to 100. Below zero it turns the other way, and at 0
    /// both inputs are off. A small motor only begins to turn at 30 or so.
    pub fn speed(&mut self, percent: i32) {
        self.speed = percent.clamp(-100, 100);
        let share = self.speed.unsigned_abs();
        // The side that is let go comes first, so that the two are never on together.
        if self.speed >= 0 {
            self.back.off();
            self.ahead.percent(share);
        } else {
            self.ahead.off();
            self.back.percent(share);
        }
    }

    /// Goes to a speed little by little, over so many milliseconds. It spares the gears, and
    /// a supply that a sudden start would pull down.
    pub fn ramp_to(&mut self, percent: i32, milliseconds: u32) {
        let (from, to) = (self.speed, percent.clamp(-100, 100));
        let steps = from.abs_diff(to);
        for step in 1..=steps as i32 {
            self.speed(if to > from { from + step } else { from - step });
            wait_ms(milliseconds / steps);
        }
    }

    /// Switches it off: both inputs off.
    pub fn stop(&mut self) {
        self.speed(0);
    }

    /// Holds it still: both inputs on, which joins the two wires of the motor inside the
    /// driver.
    pub fn brake(&mut self) {
        self.speed = 0;
        self.ahead.percent(100);
        self.back.percent(100);
    }
}

const DIGITS: [u8; 10] = [0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F];

/// Which segments show a number on four digits, right-aligned, with a minus if it has one.
fn number_segments(number: i32) -> [u8; 4] {
    let mut segments = [0u8; 4];
    let number = number.clamp(-999, 9999);
    let mut left = number.unsigned_abs();
    let mut at = 3;
    loop {
        segments[at] = DIGITS[(left % 10) as usize];
        left /= 10;
        if left == 0 || at == 0 {
            break;
        }
        at -= 1;
    }
    if number < 0 && at > 0 {
        segments[at - 1] = 0x40;
    }
    segments
}

/// A TM1637 display: four digits of seven segments, with a colon in the middle.
pub struct Tm1637 {
    clock: Pin,
    data: Pin,
    level: u8,
}

impl Tm1637 {
    /// The display on two pins: clock (CLK) and data (DIO).
    #[track_caller]
    pub fn new(clock: impl PinOrNumber, data: impl PinOrNumber) -> Tm1637 {
        let (mut clock, mut data) = (clock.taken(), data.taken());
        clock.as_open_drain();
        data.as_open_drain();
        Tm1637 { clock, data, level: 4 }
    }

    fn start(&mut self) {
        self.data.high();
        self.clock.high();
        wait_us(50);
        self.data.low();
        wait_us(50);
        self.clock.low();
        wait_us(50);
    }

    fn stop(&mut self) {
        self.data.low();
        wait_us(50);
        self.clock.high();
        wait_us(50);
        self.data.high();
        wait_us(50);
    }

    fn send(&mut self, byte: u8) {
        // The lowest bit goes first, which is the other way round from I2C.
        for bit in 0..8 {
            self.data.set(byte & (1 << bit) != 0);
            wait_us(50);
            self.clock.high();
            wait_us(50);
            self.clock.low();
        }
        // A ninth tick, on which the display says "heard" by pulling the data low.
        self.data.high();
        wait_us(50);
        self.clock.high();
        wait_us(50);
        self.clock.low();
        wait_us(50);
    }

    /// Lights segments directly: one byte for each digit, one bit for each segment.
    pub fn show_segments(&mut self, segments: [u8; 4]) {
        self.start();
        self.send(0x40);
        self.stop();
        self.start();
        self.send(0xC0);
        for byte in segments {
            self.send(byte);
        }
        self.stop();
        self.start();
        self.send(0x88 | self.level);
        self.stop();
    }

    /// Shows a number from -999 to 9999.
    pub fn show_number(&mut self, number: i32) {
        self.show_segments(number_segments(number));
    }

    /// Shows two numbers of two digits, as a clock does, with or without the colon.
    pub fn show_time(&mut self, left: u8, right: u8, colon: bool) {
        let (left, right) = (usize::from(left % 100), usize::from(right % 100));
        let dots = if colon { 0x80 } else { 0 };
        self.show_segments([
            DIGITS[left / 10],
            DIGITS[left % 10] | dots,
            DIGITS[right / 10],
            DIGITS[right % 10],
        ]);
    }

    /// How bright, from 0 to 7. It counts from the next thing shown.
    pub fn brightness(&mut self, level: u8) {
        self.level = level.min(7);
    }

    /// Switches every segment off.
    pub fn clear(&mut self) {
        self.show_segments([0; 4]);
    }
}

/// Makes a number of 24 bits, as the HX711 sends it, a number of 32 with the same sign.
fn sign_extend_24(value: u32) -> i32 {
    ((value << 8) as i32) >> 8
}

/// An HX711 with a load cell: weight, as a number that grows with it.
pub struct Hx711 {
    data: Pin,
    clock: Pin,
    zero: i32,
}

impl Hx711 {
    /// The amplifier on two pins: data (DT) and clock (SCK).
    #[track_caller]
    pub fn new(data: impl PinOrNumber, clock: impl PinOrNumber) -> Hx711 {
        let (mut data, mut clock) = (data.taken(), clock.taken());
        clock.low();
        clock.as_output();
        data.as_input();
        Hx711 { data, clock, zero: 0 }
    }

    /// One raw reading. The chip measures ten times a second, so this may wait a tenth.
    pub fn read(&mut self) -> Option<i32> {
        // The chip holds its data pin low when a reading is ready.
        self.data.wait_for(false, 300_000)?;
        // A clock pulse that stays high longer than 60 microseconds puts the chip to
        // sleep, so nothing may interrupt between the pulses.
        let value = critical_section::with(|_| {
            let mut value = 0u32;
            for _ in 0..24 {
                self.clock.high();
                wait_us(1);
                value = (value << 1) | u32::from(self.data.is_high());
                self.clock.low();
                wait_us(1);
            }
            // One pulse more: the next reading is of channel A again, at a gain of 128.
            self.clock.high();
            wait_us(1);
            self.clock.low();
            value
        });
        Some(sign_extend_24(value))
    }

    /// Takes what the scale reads now as nothing: call it with the scale empty.
    pub fn tare(&mut self) -> bool {
        let mut sum = 0i64;
        for _ in 0..8 {
            match self.read() {
                Some(value) => sum += i64::from(value),
                None => return false,
            }
        }
        self.zero = (sum / 8) as i32;
        true
    }

    /// The reading above the empty scale.
    pub fn value(&mut self) -> Option<i32> {
        Some(self.read()? - self.zero)
    }

    /// The weight in grams, when you know how many counts one gram is. Find it once, with
    /// a weight you know: the value it reads, divided by its grams.
    pub fn grams(&mut self, counts_per_gram: i32) -> Option<i32> {
        Some(self.value()? / counts_per_gram.max(1))
    }
}

/// A 74HC595: eight outputs from three pins. Several in a row give sixteen, or more.
pub struct ShiftRegister {
    data: Pin,
    clock: Pin,
    latch: Pin,
}

impl ShiftRegister {
    /// The chip on three pins: data (SER), clock (SRCLK) and latch (RCLK).
    #[track_caller]
    pub fn new(
        data: impl PinOrNumber,
        clock: impl PinOrNumber,
        latch: impl PinOrNumber,
    ) -> ShiftRegister {
        let (mut data, mut clock, mut latch) = (data.taken(), clock.taken(), latch.taken());
        for pin in [&mut data, &mut clock, &mut latch] {
            pin.low();
            pin.as_output();
        }
        ShiftRegister { data, clock, latch }
    }

    fn shift(&mut self, byte: u8) {
        for bit in (0..8).rev() {
            self.data.set(byte & (1 << bit) != 0);
            self.clock.high();
            wait_us(1);
            self.clock.low();
            wait_us(1);
        }
    }

    /// Sets the eight outputs: bit 0 is output QA, bit 7 is QH.
    pub fn write(&mut self, byte: u8) {
        self.write_many(&[byte]);
    }

    /// Sets the outputs of several chips in a row. The first byte ends in the last chip.
    pub fn write_many(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.shift(byte);
        }
        // The outputs change all at once, when the latch goes high.
        self.latch.high();
        wait_us(1);
        self.latch.low();
    }
}

const HALF_STEPS: [u8; 8] = [0b0001, 0b0011, 0b0010, 0b0110, 0b0100, 0b1100, 0b1000, 0b1001];

/// A 28BYJ-48 stepper motor on its ULN2003 driver board: IN1 to IN4.
///
/// The motor is powered from 5 V, not from a pin, with the grounds joined.
pub struct Stepper {
    coils: [Pin; 4],
    at: usize,
}

impl Stepper {
    /// How many steps turn the shaft once round.
    pub const STEPS_PER_TURN: i32 = 4096;

    /// The driver board on four pins: IN1 to IN4, in that order.
    #[track_caller]
    pub fn new(coils: [impl PinOrNumber; 4]) -> Stepper {
        let mut coils = four(coils);
        for coil in coils.iter_mut() {
            coil.low();
            coil.as_output();
        }
        Stepper { coils, at: 0 }
    }

    /// Takes steps: forward if the number is above nothing, back if below. A step takes
    /// so many microseconds, and no less than 900: faster, and this motor only hums.
    pub fn step(&mut self, steps: i32, us_per_step: u32) {
        for _ in 0..steps.unsigned_abs() {
            self.at = if steps > 0 { (self.at + 1) % 8 } else { (self.at + 7) % 8 };
            let pattern = HALF_STEPS[self.at];
            for (index, coil) in self.coils.iter_mut().enumerate() {
                coil.set(pattern & (1 << index) != 0);
            }
            wait_us(us_per_step.max(900));
        }
    }

    /// Turns by an angle in degrees.
    pub fn turn(&mut self, degrees: i32) {
        self.step(degrees * Self::STEPS_PER_TURN / 360, 1200);
    }

    /// Switches the coils off. The shaft then turns freely and the motor stays cool.
    pub fn release(&mut self) {
        for coil in self.coils.iter_mut() {
            coil.low();
        }
    }
}

/// A rotary encoder, such as the KY-040: a knob that turns for ever and counts clicks.
pub struct RotaryEncoder {
    clock: Pin,
    data: Pin,
    was_high: bool,
    position: i32,
}

impl RotaryEncoder {
    /// The knob on two pins: CLK and DT.
    #[track_caller]
    pub fn new(clock: impl PinOrNumber, data: impl PinOrNumber) -> RotaryEncoder {
        let (mut clock, mut data) = (clock.taken(), data.taken());
        clock.as_input_pullup();
        data.as_input_pullup();
        let was_high = clock.is_high();
        RotaryEncoder { clock, data, was_high, position: 0 }
    }

    /// Looks at the knob. Call it often, a thousand times a second or so. Gives +1 for a
    /// click one way, -1 for a click the other way, 0 for none.
    pub fn poll(&mut self) -> i32 {
        let is_high = self.clock.is_high();
        let mut click = 0;
        // On the falling edge of one wire, the other says which way the knob went.
        if self.was_high && !is_high {
            click = if self.data.is_high() { 1 } else { -1 };
        }
        self.was_high = is_high;
        self.position += click;
        click
    }

    /// The clicks counted since the start, one way less the other.
    pub fn position(&self) -> i32 {
        self.position
    }
}

const KEYS: [[char; 4]; 4] =
    [['1', '2', '3', 'A'], ['4', '5', '6', 'B'], ['7', '8', '9', 'C'], ['*', '0', '#', 'D']];

/// A keypad of four rows and four columns, read by pulling one row low at a time.
pub struct Keypad {
    rows: [Pin; 4],
    columns: [Pin; 4],
}

impl Keypad {
    /// The keypad on eight pins: its four rows, then its four columns.
    #[track_caller]
    pub fn new(rows: [impl PinOrNumber; 4], columns: [impl PinOrNumber; 4]) -> Keypad {
        let (mut rows, mut columns) = (four(rows), four(columns));
        for row in rows.iter_mut() {
            row.as_open_drain();
        }
        for column in columns.iter_mut() {
            column.as_input_pullup();
        }
        Keypad { rows, columns }
    }

    /// The key that is held down at this moment, if one is.
    pub fn key(&mut self) -> Option<char> {
        let mut found = None;
        for (r, row) in self.rows.iter_mut().enumerate() {
            row.low();
            wait_us(50);
            for (c, column) in self.columns.iter().enumerate() {
                if column.is_low() && found.is_none() {
                    found = Some(KEYS[r][c]);
                }
            }
            row.high();
        }
        found
    }

    /// Waits for a key to be pressed and let go, and gives it.
    pub fn wait_for_key(&mut self) -> char {
        loop {
            if let Some(key) = self.key() {
                wait_ms(20);
                while self.key().is_some() {
                    wait_ms(5);
                }
                wait_ms(20);
                return key;
            }
            wait_ms(5);
        }
    }
}

/// A MAX7219 with a square of 8 by 8 lights, or eight digits of seven segments.
pub struct Max7219 {
    data: Pin,
    clock: Pin,
    load: Pin,
}

impl Max7219 {
    /// The module on three pins: data (DIN), clock (CLK) and load (CS).
    #[track_caller]
    pub fn new(
        data: impl PinOrNumber,
        clock: impl PinOrNumber,
        load: impl PinOrNumber,
    ) -> Max7219 {
        let (mut data, mut clock, mut load) = (data.taken(), clock.taken(), load.taken());
        data.low();
        clock.low();
        load.high();
        for pin in [&mut data, &mut clock, &mut load] {
            pin.as_output();
        }
        let mut chip = Max7219 { data, clock, load };
        chip.send(0x0F, 0x00); // not the test that lights everything
        chip.send(0x0B, 0x07); // all eight rows
        chip.send(0x09, 0x00); // bits are lights, not digits
        chip.send(0x0A, 0x04); // a mild brightness
        chip.clear();
        chip.send(0x0C, 0x01); // awake
        chip
    }

    fn send(&mut self, register: u8, value: u8) {
        let word = u16::from(register) << 8 | u16::from(value);
        self.load.low();
        for bit in (0..16).rev() {
            self.data.set(word & (1 << bit) != 0);
            self.clock.high();
            wait_us(1);
            self.clock.low();
        }
        self.load.high();
    }

    /// Sets one row, from 0 to 7: one bit for each light in it.
    pub fn row(&mut self, row: u8, bits: u8) {
        self.send(1 + (row & 7), bits);
    }

    /// Shows a picture of eight rows.
    pub fn show(&mut self, rows: [u8; 8]) {
        for (row, bits) in rows.into_iter().enumerate() {
            self.row(row as u8, bits);
        }
    }

    /// How bright, from 0 to 15.
    pub fn brightness(&mut self, level: u8) {
        self.send(0x0A, level.min(15));
    }

    /// Switches every light off.
    pub fn clear(&mut self) {
        self.show([0; 8]);
    }
}

/// What a remote control sent: which device it is for, and which button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrCode {
    /// Which device the remote is for.
    pub address: u8,
    /// Which button was pressed.
    pub command: u8,
}

/// The 32 bits of the NEC code as an address and a command. The fourth byte is the third
/// with every bit turned over, which is how a misread code is found.
fn nec_decode(bits: u32) -> Option<IrCode> {
    let [address, _, command, check] = bits.to_le_bytes();
    if command ^ check != 0xFF {
        return None;
    }
    Some(IrCode { address, command })
}

/// An infrared receiver, such as the VS1838B, for the remotes that speak the NEC code.
pub struct IrRemote {
    pin: Pin,
}

impl IrRemote {
    /// The receiver, with its output leg on a pin.
    #[track_caller]
    pub fn new(pin: impl PinOrNumber) -> IrRemote {
        let mut pin = pin.taken();
        pin.as_input_pullup();
        IrRemote { pin }
    }

    /// Waits up to so many milliseconds for a button. Nothing if none came, or if what
    /// came was not a whole code.
    pub fn code(&mut self, at_most_ms: u32) -> Option<IrCode> {
        // The receiver is high at rest. A code begins with 9 ms low and 4.5 ms high.
        self.pin.wait_for(false, at_most_ms.saturating_mul(1000))?;
        let mark = self.pin.wait_for(true, 12_000)?;
        if !(8000..=10_000).contains(&mark) {
            return None;
        }
        // A gap half as long means "the same button is still down", with no bits after it.
        if self.pin.wait_for(false, 6000)? < 3500 {
            return None;
        }
        let mut bits = 0u32;
        for bit in 0..32 {
            self.pin.wait_for(true, 1200)?;
            // After each short low, the length of the high is the bit: 0.56 ms or 1.69 ms.
            if self.pin.wait_for(false, 2500)? > 1100 {
                bits |= 1 << bit;
            }
        }
        nec_decode(bits)
    }
}

/// How many lights a `Strip` can have: a whole roll of five meters with 60 to the meter, or a panel of 16 by 16.
/// Each takes three bytes here.
pub(crate) const MOST_LIGHTS: usize = 300;

/// Lights that share one wire and still have a color each: a strip, a ring or a panel of WS2812, also sold
/// as NeoPixel. Follow the arrows on it: DIN goes to the pin, best through 330 ohms, and GND to GND. Up to ten
/// lights can live on the 5V pin of the board, and more want a supply of 5 volts of their own.
///
/// What a light is told is kept here first. `show` sends all of it down the wire at once.
pub struct Strip {
    raw: crate::sys::RawStrip,
    colors: [(u8, u8, u8); MOST_LIGHTS],
    lights: usize,
    percent: u8,
    red_first: bool,
}

impl Strip {
    /// Lights on a pin, and how many there are, up to 300. All of them are dark to begin with.
    #[track_caller]
    pub fn new(pin: impl PinOrNumber, lights: usize) -> Strip {
        let mut pin = pin.taken();
        pin.low();
        pin.as_output();
        let number = pin.number();
        // The pin is handed on to what makes the pulses.
        core::mem::forget(pin);
        match crate::sys::RawStrip::take(number) {
            Ok(raw) => {
                let mut strip = Strip {
                    raw,
                    colors: [(0, 0, 0); MOST_LIGHTS],
                    lights: lights.min(MOST_LIGHTS),
                    percent: 100,
                    red_first: false,
                };
                strip.show();
                strip
            }
            Err(why) => panic!("Pin {} cannot drive a strip: {}.", number, why),
        }
    }

    /// Gives one light a color: how much red, green and blue, each from 0 to 255. Counting begins at 0, so the
    /// first light is 0. It is seen at the next `show`.
    pub fn color(&mut self, light: usize, red: u8, green: u8, blue: u8) {
        if light < self.lights {
            self.colors[light] = (red, green, blue);
        }
    }

    /// Gives every light the same color.
    pub fn fill(&mut self, red: u8, green: u8, blue: u8) {
        self.colors[..self.lights].fill((red, green, blue));
    }

    /// Makes every light dark, at the next `show`.
    pub fn clear(&mut self) {
        self.fill(0, 0, 0);
    }

    /// Moves every color one light on, and the last one to the front. In a loop with a short wait the colors
    /// run along the strip.
    pub fn turn(&mut self) {
        if self.lights > 0 {
            self.colors[..self.lights].rotate_right(1);
        }
    }

    /// How bright all of them are, from 0 to 100, from the next `show` on. They are strong lights: 20 is
    /// plenty on a table, and a white one at 100 takes 60 milliamps.
    pub fn brightness(&mut self, percent: u32) {
        self.percent = percent.min(100) as u8;
    }

    /// How many lights it has.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.lights
    }

    /// For lights that want their red first. Most want green first, and with the wrong one red and green change
    /// places: `Strip::new(PIN_A, 8).red_first()`.
    pub fn red_first(mut self) -> Strip {
        self.red_first = true;
        self
    }

    /// Sends the colors down the wire. Only now they are seen.
    pub fn show(&mut self) {
        let part_of = |color: u8| (u32::from(color) * u32::from(self.percent) / 100) as u8;
        let red_first = self.red_first;
        let lights = self.colors[..self.lights].iter().map(|&(red, green, blue)| {
            let (red, green, blue) = (part_of(red), part_of(green), part_of(blue));
            if red_first { [red, green, blue] } else { [green, red, blue] }
        });
        self.raw.send(lights);
    }
}

/// A color of the rainbow by its place on the circle of colors, in degrees: 0 is red, 60 yellow, 120 green, 240
/// blue, and at 360 it is red again. Gives how much red, green and blue.
pub fn rainbow(degrees: u32) -> (u8, u8, u8) {
    let degrees = degrees % 360;
    let rising = (degrees % 60 * 255 / 60) as u8;
    let falling = 255 - rising;
    match degrees / 60 {
        0 => (255, rising, 0),
        1 => (falling, 255, 0),
        2 => (0, 255, rising),
        3 => (0, falling, 255),
        4 => (rising, 0, 255),
        _ => (255, 0, falling),
    }
}

// ---------------------------------------------------------------------------------------
// Parts on the I2C bus
// ---------------------------------------------------------------------------------------

/// A BH1750: how bright it is, in lux.
pub struct Bh1750<B> {
    bus: B,
    address: u8,
    started: bool,
}

impl<B: Bus> Bh1750<B> {
    /// At the usual address, 0x23.
    pub fn new(bus: B) -> Bh1750<B> {
        Bh1750::at(bus, 0x23)
    }

    /// At another address: 0x5C when the ADDR pin of the sensor is high.
    pub fn at(bus: B, address: u8) -> Bh1750<B> {
        Bh1750 { bus, address, started: false }
    }

    /// Measures, and gives the brightness in lux. Nothing if the sensor did not answer.
    pub fn lux(&mut self) -> Option<u32> {
        if !self.started {
            // Measure all the time, at one lux a step.
            self.bus.write(self.address, &[0x10]).ok()?;
            wait_ms(180);
            self.started = true;
        }
        let mut raw = [0u8; 2];
        self.bus.read(self.address, &mut raw).ok()?;
        Some(u32::from(u16::from_be_bytes(raw)) * 10 / 12)
    }
}

/// The check of the Sensirion sensors over two bytes.
fn crc8_sensirion(bytes: &[u8]) -> u8 {
    let mut crc = 0xFFu8;
    for &byte in bytes {
        crc ^= byte;
        for _ in 0..8 {
            crc = if crc & 0x80 != 0 { (crc << 1) ^ 0x31 } else { crc << 1 };
        }
    }
    crc
}

/// What an SHT31 measured, from its two numbers of sixteen bits.
fn sht31_climate(raw_temperature: u16, raw_humidity: u16) -> Climate {
    Climate {
        temperature: Tenths(round_div(i64::from(raw_temperature) * 1750, 65535) as i32 - 450),
        humidity: Tenths(round_div(i64::from(raw_humidity) * 1000, 65535) as i32),
    }
}

/// An SHT31 (or SHT30, SHT35): temperature and humidity, each checked as it arrives.
pub struct Sht31<B> {
    bus: B,
    address: u8,
}

impl<B: Bus> Sht31<B> {
    /// At the usual address, 0x44.
    pub fn new(bus: B) -> Sht31<B> {
        Sht31::at(bus, 0x44)
    }

    /// At another address: 0x45 when the ADDR pin of the sensor is high.
    pub fn at(bus: B, address: u8) -> Sht31<B> {
        Sht31 { bus, address }
    }

    /// Measures, and gives the temperature and the humidity. Nothing if the sensor did not
    /// answer or a check did not hold.
    pub fn read(&mut self) -> Option<Climate> {
        // One measurement, at the best the sensor can do.
        self.bus.write(self.address, &[0x24, 0x00]).ok()?;
        wait_ms(16);
        let mut raw = [0u8; 6];
        self.bus.read(self.address, &mut raw).ok()?;
        if crc8_sensirion(&raw[0..2]) != raw[2] || crc8_sensirion(&raw[3..5]) != raw[5] {
            return None;
        }
        Some(sht31_climate(
            u16::from_be_bytes([raw[0], raw[1]]),
            u16::from_be_bytes([raw[3], raw[4]]),
        ))
    }
}

/// What an AHT20 measured, from the six bytes of its answer.
fn aht20_climate(raw: [u8; 6]) -> Climate {
    let humidity = (u64::from(raw[1]) << 12) | (u64::from(raw[2]) << 4) | u64::from(raw[3] >> 4);
    let temperature =
        (u64::from(raw[3] & 0x0F) << 16) | (u64::from(raw[4]) << 8) | u64::from(raw[5]);
    Climate {
        temperature: Tenths(((temperature * 2000) >> 20) as i32 - 500),
        humidity: Tenths(((humidity * 1000) >> 20) as i32),
    }
}

/// An AHT20 (or AHT10): temperature and humidity.
pub struct Aht20<B> {
    bus: B,
    started: bool,
}

impl<B: Bus> Aht20<B> {
    /// The sensor has one address only, 0x38.
    pub fn new(bus: B) -> Aht20<B> {
        Aht20 { bus, started: false }
    }

    /// Measures, and gives the temperature and the humidity. Nothing if the sensor did not
    /// answer.
    pub fn read(&mut self) -> Option<Climate> {
        if !self.started {
            wait_ms(40);
            self.bus.write(0x38, &[0xBE, 0x08, 0x00]).ok()?;
            wait_ms(10);
            self.started = true;
        }
        self.bus.write(0x38, &[0xAC, 0x33, 0x00]).ok()?;
        wait_ms(80);
        let mut raw = [0u8; 6];
        self.bus.read(0x38, &mut raw).ok()?;
        // The highest bit of the first byte says "still measuring".
        if raw[0] & 0x80 != 0 {
            return None;
        }
        Some(aht20_climate(raw))
    }
}

fn from_bcd(byte: u8) -> u8 {
    (byte >> 4) * 10 + (byte & 0x0F)
}

fn to_bcd(number: u8) -> u8 {
    ((number / 10) << 4) | (number % 10)
}

/// A time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    /// From 0 to 23.
    pub hour: u8,
    /// From 0 to 59.
    pub minute: u8,
    /// From 0 to 59.
    pub second: u8,
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
    }
}

/// A day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Date {
    /// The whole year, as 2026.
    pub year: u16,
    /// From 1 to 12.
    pub month: u8,
    /// From 1 to 31.
    pub day: u8,
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// The hour register of the clock chips, which may count to 12 twice or to 24 once.
fn hour_from_register(byte: u8) -> u8 {
    if byte & 0x40 != 0 {
        let hour = from_bcd(byte & 0x1F) % 12;
        if byte & 0x20 != 0 { hour + 12 } else { hour }
    } else {
        from_bcd(byte & 0x3F)
    }
}

/// A DS3231 (or DS1307): a clock with its own battery, which goes on when the board is off.
pub struct Ds3231<B> {
    bus: B,
}

impl<B: Bus> Ds3231<B> {
    /// The clock has one address only, 0x68.
    pub fn new(bus: B) -> Ds3231<B> {
        Ds3231 { bus }
    }

    /// The time of day the clock has. Nothing if it did not answer.
    pub fn time(&mut self) -> Option<Time> {
        let mut raw = [0u8; 3];
        self.bus.write_read(0x68, &[0x00], &mut raw).ok()?;
        Some(Time {
            hour: hour_from_register(raw[2]),
            minute: from_bcd(raw[1] & 0x7F),
            second: from_bcd(raw[0] & 0x7F),
        })
    }

    /// The day the clock has. Nothing if it did not answer.
    pub fn date(&mut self) -> Option<Date> {
        let mut raw = [0u8; 3];
        self.bus.write_read(0x68, &[0x04], &mut raw).ok()?;
        Some(Date {
            year: 2000 + u16::from(from_bcd(raw[2])),
            month: from_bcd(raw[1] & 0x1F),
            day: from_bcd(raw[0] & 0x3F),
        })
    }

    /// Sets the time. Gives whether the clock took it.
    pub fn set_time(&mut self, hour: u8, minute: u8, second: u8) -> bool {
        let bytes = [0x00, to_bcd(second % 60), to_bcd(minute % 60), to_bcd(hour % 24)];
        self.bus.write(0x68, &bytes).is_ok()
    }

    /// Sets the day. Gives whether the clock took it.
    pub fn set_date(&mut self, year: u16, month: u8, day: u8) -> bool {
        let bytes = [0x04, to_bcd(day), to_bcd(month), to_bcd((year % 100) as u8)];
        self.bus.write(0x68, &bytes).is_ok()
    }

    /// The temperature of the clock chip itself, to a quarter of a degree. A DS1307 has
    /// no such thing.
    pub fn temperature(&mut self) -> Option<Tenths> {
        let mut raw = [0u8; 2];
        self.bus.write_read(0x68, &[0x11], &mut raw).ok()?;
        let quarters = i64::from(i16::from_be_bytes(raw) >> 6);
        Some(Tenths(round_div(quarters * 10, 4) as i32))
    }
}

/// What an MPU6050 feels at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Motion {
    /// The pull along x, y and z, in thousandths of the pull of the Earth. Lying flat and
    /// still, z reads about 1000.
    pub pull: [i32; 3],
    /// How fast it turns round x, y and z, in degrees a second.
    pub turn: [i32; 3],
    /// The temperature of the chip itself, in degrees Celsius.
    pub temperature: Tenths,
}

/// The fourteen bytes of an MPU6050 as a [`Motion`], at the ranges the chip starts with.
fn mpu6050_motion(raw: [u8; 14]) -> Motion {
    let word = |at: usize| i32::from(i16::from_be_bytes([raw[at], raw[at + 1]]));
    Motion {
        pull: [word(0) * 1000 / 16384, word(2) * 1000 / 16384, word(4) * 1000 / 16384],
        turn: [word(8) / 131, word(10) / 131, word(12) / 131],
        temperature: Tenths(word(6) * 10 / 340 + 365),
    }
}

/// An MPU6050: which way is down, and how fast the board turns.
pub struct Mpu6050<B> {
    bus: B,
    address: u8,
    awake: bool,
}

impl<B: Bus> Mpu6050<B> {
    /// At the usual address, 0x68.
    pub fn new(bus: B) -> Mpu6050<B> {
        Mpu6050::at(bus, 0x68)
    }

    /// At another address: 0x69 when the AD0 pin of the sensor is high.
    pub fn at(bus: B, address: u8) -> Mpu6050<B> {
        Mpu6050 { bus, address, awake: false }
    }

    /// What the sensor feels at this moment. Nothing if it did not answer.
    pub fn read(&mut self) -> Option<Motion> {
        if !self.awake {
            // The chip starts asleep. This register wakes it.
            self.bus.write(self.address, &[0x6B, 0x00]).ok()?;
            wait_ms(50);
            self.awake = true;
        }
        let mut raw = [0u8; 14];
        self.bus.write_read(self.address, &[0x3B], &mut raw).ok()?;
        Some(mpu6050_motion(raw))
    }
}

/// An LCD of 16 by 2 (or 20 by 4) letters, behind the small I2C adapter most are sold with.
///
/// Text goes onto it with `print`, or with `write!` as onto any writer.
pub struct Lcd<B> {
    bus: B,
    address: u8,
    light: u8,
}

impl<B: Bus> Lcd<B> {
    /// At the usual address, 0x27. Nothing if no part answers there: try `Lcd::at(bus, 0x3F)`.
    pub fn new(bus: B) -> Option<Lcd<B>> {
        Lcd::at(bus, 0x27)
    }

    /// At another address: 0x3F on some adapters. Nothing if no part answers there.
    pub fn at(bus: B, address: u8) -> Option<Lcd<B>> {
        let mut lcd = Lcd { bus, address, light: 0x08 };
        lcd.bus.write(address, &[lcd.light]).ok()?;
        wait_ms(50);
        // Three times "eight wires", then "four wires": the way out of any state the
        // screen may have been left in.
        lcd.half(0x30, false)?;
        wait_ms(5);
        lcd.half(0x30, false)?;
        wait_ms(5);
        lcd.half(0x30, false)?;
        wait_ms(1);
        lcd.half(0x20, false)?;
        lcd.byte(0x28, false)?; // two lines of letters, each 5 by 8 dots
        lcd.byte(0x0C, false)?; // on, with no cursor
        lcd.byte(0x06, false)?; // write from left to right
        lcd.clear();
        Some(lcd)
    }

    /// Hands the screen four wires at once. It takes them in when "enable" falls.
    fn half(&mut self, high_bits: u8, text: bool) -> Option<()> {
        let wires = (high_bits & 0xF0) | self.light | u8::from(text);
        self.bus.write(self.address, &[wires | 0x04]).ok()?;
        self.bus.write(self.address, &[wires]).ok()?;
        wait_us(50);
        Some(())
    }

    fn byte(&mut self, value: u8, text: bool) -> Option<()> {
        self.half(value, text)?;
        self.half(value << 4, text)
    }

    /// Wipes the screen and goes back to its first place.
    pub fn clear(&mut self) {
        let _ = self.byte(0x01, false);
        wait_ms(2);
    }

    /// Moves to a column and a row, both counted from 0.
    pub fn go_to(&mut self, column: u8, row: u8) {
        const STARTS: [u8; 4] = [0x00, 0x40, 0x14, 0x54];
        let _ = self.byte(0x80 | (STARTS[usize::from(row & 3)] + column), false);
    }

    /// Writes text from where the screen is. It has the letters of plain English and the
    /// degree sign, and shows a question mark for any other.
    pub fn print(&mut self, text: &str) {
        for letter in text.chars() {
            let _ = self.byte(lcd_code(letter), true);
        }
    }

    /// Switches the light behind the letters on or off.
    pub fn backlight(&mut self, on: bool) {
        self.light = if on { 0x08 } else { 0x00 };
        let _ = self.bus.write(self.address, &[self.light]);
    }
}

/// The number an LCD knows a letter by. Its degree sign has one of its own.
fn lcd_code(letter: char) -> u8 {
    match letter {
        ' '..='~' => letter as u8,
        '\u{b0}' => 0xDF,
        _ => b'?',
    }
}

impl<B: Bus> fmt::Write for Lcd<B> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.print(text);
        Ok(())
    }
}

/// Letters of 5 by 7 dots, from the space to the tilde. Each is five columns, and in each
/// column the lowest bit is the top dot.
const FONT: [[u8; 5]; 95] = [
    [0x00, 0x00, 0x00, 0x00, 0x00], [0x00, 0x00, 0x5F, 0x00, 0x00], [0x00, 0x07, 0x00, 0x07, 0x00], [0x14, 0x7F, 0x14, 0x7F, 0x14],
    [0x24, 0x2A, 0x7F, 0x2A, 0x12], [0x23, 0x13, 0x08, 0x64, 0x62], [0x36, 0x49, 0x55, 0x22, 0x50], [0x00, 0x05, 0x03, 0x00, 0x00],
    [0x00, 0x1C, 0x22, 0x41, 0x00], [0x00, 0x41, 0x22, 0x1C, 0x00], [0x14, 0x08, 0x3E, 0x08, 0x14], [0x08, 0x08, 0x3E, 0x08, 0x08],
    [0x00, 0x50, 0x30, 0x00, 0x00], [0x08, 0x08, 0x08, 0x08, 0x08], [0x00, 0x60, 0x60, 0x00, 0x00], [0x20, 0x10, 0x08, 0x04, 0x02],
    [0x3E, 0x51, 0x49, 0x45, 0x3E], [0x00, 0x42, 0x7F, 0x40, 0x00], [0x42, 0x61, 0x51, 0x49, 0x46], [0x21, 0x41, 0x45, 0x4B, 0x31],
    [0x18, 0x14, 0x12, 0x7F, 0x10], [0x27, 0x45, 0x45, 0x45, 0x39], [0x3C, 0x4A, 0x49, 0x49, 0x30], [0x01, 0x71, 0x09, 0x05, 0x03],
    [0x36, 0x49, 0x49, 0x49, 0x36], [0x06, 0x49, 0x49, 0x29, 0x1E], [0x00, 0x36, 0x36, 0x00, 0x00], [0x00, 0x56, 0x36, 0x00, 0x00],
    [0x08, 0x14, 0x22, 0x41, 0x00], [0x14, 0x14, 0x14, 0x14, 0x14], [0x00, 0x41, 0x22, 0x14, 0x08], [0x02, 0x01, 0x51, 0x09, 0x06],
    [0x32, 0x49, 0x79, 0x41, 0x3E], [0x7E, 0x11, 0x11, 0x11, 0x7E], [0x7F, 0x49, 0x49, 0x49, 0x36], [0x3E, 0x41, 0x41, 0x41, 0x22],
    [0x7F, 0x41, 0x41, 0x22, 0x1C], [0x7F, 0x49, 0x49, 0x49, 0x41], [0x7F, 0x09, 0x09, 0x09, 0x01], [0x3E, 0x41, 0x49, 0x49, 0x7A],
    [0x7F, 0x08, 0x08, 0x08, 0x7F], [0x00, 0x41, 0x7F, 0x41, 0x00], [0x20, 0x40, 0x41, 0x3F, 0x01], [0x7F, 0x08, 0x14, 0x22, 0x41],
    [0x7F, 0x40, 0x40, 0x40, 0x40], [0x7F, 0x02, 0x0C, 0x02, 0x7F], [0x7F, 0x04, 0x08, 0x10, 0x7F], [0x3E, 0x41, 0x41, 0x41, 0x3E],
    [0x7F, 0x09, 0x09, 0x09, 0x06], [0x3E, 0x41, 0x51, 0x21, 0x5E], [0x7F, 0x09, 0x19, 0x29, 0x46], [0x46, 0x49, 0x49, 0x49, 0x31],
    [0x01, 0x01, 0x7F, 0x01, 0x01], [0x3F, 0x40, 0x40, 0x40, 0x3F], [0x1F, 0x20, 0x40, 0x20, 0x1F], [0x3F, 0x40, 0x38, 0x40, 0x3F],
    [0x63, 0x14, 0x08, 0x14, 0x63], [0x07, 0x08, 0x70, 0x08, 0x07], [0x61, 0x51, 0x49, 0x45, 0x43], [0x00, 0x7F, 0x41, 0x41, 0x00],
    [0x02, 0x04, 0x08, 0x10, 0x20], [0x00, 0x41, 0x41, 0x7F, 0x00], [0x04, 0x02, 0x01, 0x02, 0x04], [0x40, 0x40, 0x40, 0x40, 0x40],
    [0x00, 0x01, 0x02, 0x04, 0x00], [0x20, 0x54, 0x54, 0x54, 0x78], [0x7F, 0x48, 0x44, 0x44, 0x38], [0x38, 0x44, 0x44, 0x44, 0x20],
    [0x38, 0x44, 0x44, 0x48, 0x7F], [0x38, 0x54, 0x54, 0x54, 0x18], [0x08, 0x7E, 0x09, 0x01, 0x02], [0x0C, 0x52, 0x52, 0x52, 0x3E],
    [0x7F, 0x08, 0x04, 0x04, 0x78], [0x00, 0x44, 0x7D, 0x40, 0x00], [0x20, 0x40, 0x44, 0x3D, 0x00], [0x7F, 0x10, 0x28, 0x44, 0x00],
    [0x00, 0x41, 0x7F, 0x40, 0x00], [0x7C, 0x04, 0x18, 0x04, 0x78], [0x7C, 0x08, 0x04, 0x04, 0x78], [0x38, 0x44, 0x44, 0x44, 0x38],
    [0x7C, 0x14, 0x14, 0x14, 0x08], [0x08, 0x14, 0x14, 0x18, 0x7C], [0x7C, 0x08, 0x04, 0x04, 0x08], [0x48, 0x54, 0x54, 0x54, 0x20],
    [0x04, 0x3F, 0x44, 0x40, 0x20], [0x3C, 0x40, 0x40, 0x20, 0x7C], [0x1C, 0x20, 0x40, 0x20, 0x1C], [0x3C, 0x40, 0x30, 0x40, 0x3C],
    [0x44, 0x28, 0x10, 0x28, 0x44], [0x0C, 0x50, 0x50, 0x50, 0x3C], [0x44, 0x64, 0x54, 0x4C, 0x44], [0x00, 0x08, 0x36, 0x41, 0x00],
    [0x00, 0x00, 0x7F, 0x00, 0x00], [0x00, 0x41, 0x36, 0x08, 0x00], [0x08, 0x04, 0x08, 0x10, 0x08],
];

/// An OLED screen of 128 by 64 dots with an SSD1306, for text: 21 letters on 8 rows.
///
/// Text goes onto it with `print`, or with `write!` as onto any writer. Lines, circles and
/// logos are drawn in a `Picture`, and `show` puts it on the screen.
pub struct Oled<B> {
    bus: B,
    address: u8,
    column: u8,
    row: u8,
}

impl<B: Bus> Oled<B> {
    /// At the usual address, 0x3C. Nothing if no screen answers there.
    pub fn new(bus: B) -> Option<Oled<B>> {
        Oled::at(bus, 0x3C)
    }

    /// At another address: 0x3D on some screens. Nothing if no screen answers there.
    pub fn at(bus: B, address: u8) -> Option<Oled<B>> {
        // What the chip is told once: how the glass is wired to it, and to switch on.
        const START: [u8; 26] = [
            0x00, 0xAE, 0xD5, 0x80, 0xA8, 0x3F, 0xD3, 0x00, 0x40, 0x8D, 0x14, 0x20, 0x00, 0xA1,
            0xC8, 0xDA, 0x12, 0x81, 0xCF, 0xD9, 0xF1, 0xDB, 0x40, 0xA4, 0xA6, 0xAF,
        ];
        let mut oled = Oled { bus, address, column: 0, row: 0 };
        oled.bus.write(address, &START).ok()?;
        oled.clear();
        Some(oled)
    }

    /// Says which dots the bytes that follow are for: from a column, on one row of letters.
    fn window(&mut self, first: u8, last: u8, first_row: u8, last_row: u8) {
        let _ = self.bus.write(self.address, &[0x00, 0x21, first, last, 0x22, first_row, last_row]);
    }

    /// Wipes the screen and goes back to its first place.
    pub fn clear(&mut self) {
        self.window(0, 127, 0, 7);
        let mut dark = [0u8; 33];
        dark[0] = 0x40;
        for _ in 0..32 {
            let _ = self.bus.write(self.address, &dark);
        }
        self.column = 0;
        self.row = 0;
    }

    /// Moves to a column from 0 to 20 and a row from 0 to 7.
    pub fn go_to(&mut self, column: u8, row: u8) {
        self.column = column.min(20);
        self.row = row.min(7);
    }

    fn letter(&mut self, letter: char) {
        if letter == '\n' {
            self.column = 0;
            self.row = (self.row + 1) % 8;
            return;
        }
        if self.column > 20 {
            self.column = 0;
            self.row = (self.row + 1) % 8;
        }
        let shape = shape_of(letter);
        let dots = [0x40, shape[0], shape[1], shape[2], shape[3], shape[4], 0x00];
        self.window(self.column * 6, self.column * 6 + 5, self.row, self.row);
        let _ = self.bus.write(self.address, &dots);
        self.column += 1;
    }

    /// A letter twice as wide and twice as high: two columns and two rows of the small ones.
    fn big_letter(&mut self, letter: char) {
        if letter == '\n' || self.column > 19 {
            self.column = 0;
            self.row = (self.row + 2) % 8;
            if letter == '\n' {
                return;
            }
        }
        let row = self.row.min(6);
        self.window(self.column * 6, self.column * 6 + 11, row, row + 1);
        let _ = self.bus.write(self.address, &big_dots(shape_of(letter)));
        self.column += 2;
    }

    /// Writes text from where the screen is. A new line goes to the start of the next row. It
    /// has the letters of plain English and the degree sign, and a question mark for any other.
    pub fn print(&mut self, text: &str) {
        for letter in text.chars() {
            self.letter(letter);
        }
    }

    /// The same in letters twice as wide and twice as high: ten of them on a line, and four
    /// lines. It takes whatever `println!` takes: a text, a number, a reading.
    pub fn print_big(&mut self, what: impl fmt::Display) {
        struct Big<'a, B>(&'a mut Oled<B>);
        impl<B: Bus> fmt::Write for Big<'_, B> {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                text.chars().for_each(|letter| self.0.big_letter(letter));
                Ok(())
            }
        }
        let _ = fmt::Write::write_fmt(&mut Big(self), format_args!("{what}"));
    }

    /// Puts a picture on the whole screen, in place of what stood there.
    pub fn show(&mut self, picture: &Picture) {
        self.window(0, 127, 0, 7);
        let mut part = [0x40u8; 33];
        for row in &picture.dots {
            for dots in row.chunks(32) {
                part[1..].copy_from_slice(dots);
                let _ = self.bus.write(self.address, &part);
            }
        }
    }

    /// With true, dark letters on a lit screen. With false, lit letters on a dark one again.
    pub fn invert(&mut self, on: bool) {
        let _ = self.bus.write(self.address, &[0x00, if on { 0xA7 } else { 0xA6 }]);
    }

    /// How bright the dots are, from 0 to 100. At 0 they can still be seen: `off` makes it dark.
    pub fn brightness(&mut self, percent: u32) {
        let _ = self.bus.write(self.address, &[0x00, 0x81, (percent.min(100) * 255 / 100) as u8]);
    }

    /// Switches the screen off. What stands on it is kept, and `on` shows it again.
    pub fn off(&mut self) {
        let _ = self.bus.write(self.address, &[0x00, 0xAE]);
    }

    /// Switches the screen on again, with what stood there.
    pub fn on(&mut self) {
        let _ = self.bus.write(self.address, &[0x00, 0xAF]);
    }
}

/// A picture for an OLED screen, 128 dots wide and 64 high. You draw it in the memory of the
/// board, and `show` of the screen puts it there at once.
///
/// The dot 0, 0 is the upper left one, and 127, 63 the lower right one. What lies outside is
/// left out. A picture takes 1 KB of memory.
pub struct Picture {
    /// Eight rows of 128 columns, as the screen wants them: the lowest bit is the top dot.
    dots: [[u8; 128]; 8],
}

impl Picture {
    /// A dark picture.
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Picture {
        Picture { dots: [[0; 128]; 8] }
    }

    /// Makes all of it dark again.
    pub fn clear(&mut self) {
        self.dots = [[0; 128]; 8];
    }

    /// Lights one dot: how far it is to the right, and how far down.
    pub fn dot(&mut self, x: i32, y: i32) {
        if (0..128).contains(&x) && (0..64).contains(&y) {
            self.dots[y as usize / 8][x as usize] |= 1 << (y % 8);
        }
    }

    /// A line from one dot to another.
    pub fn line(&mut self, x: i32, y: i32, to_x: i32, to_y: i32) {
        let (right, down) = ((to_x - x).abs(), (to_y - y).abs());
        let (step_x, step_y) = ((to_x - x).signum(), (to_y - y).signum());
        let (mut at_x, mut at_y, mut rest) = (x, y, right - down);
        loop {
            self.dot(at_x, at_y);
            if at_x == to_x && at_y == to_y {
                return;
            }
            let twice = 2 * rest;
            if twice > -down {
                rest -= down;
                at_x += step_x;
            }
            if twice < right {
                rest += right;
                at_y += step_y;
            }
        }
    }

    /// The outline of a rectangle: its upper left corner, its width and its height.
    pub fn rectangle(&mut self, x: i32, y: i32, width: i32, height: i32) {
        if width < 1 || height < 1 {
            return;
        }
        let (right, bottom) = (x + width - 1, y + height - 1);
        self.line(x, y, right, y);
        self.line(x, bottom, right, bottom);
        self.line(x, y, x, bottom);
        self.line(right, y, right, bottom);
    }

    /// A rectangle that is filled: for a bar, its width says how much.
    pub fn block(&mut self, x: i32, y: i32, width: i32, height: i32) {
        for down in y.max(0)..(y + height).min(64) {
            for across in x.max(0)..(x + width).min(128) {
                self.dot(across, down);
            }
        }
    }

    /// Every dot that is no farther from the middle than the radius, or only those at its edge.
    fn round(&mut self, x: i32, y: i32, radius: i32, is_filled: bool) {
        let twice = 2 * i64::from(radius.max(0));
        let (outer, inner) = ((twice + 1) * (twice + 1), (twice - 1) * (twice - 1));
        for down in 0..64 {
            for across in 0..128 {
                let (right, low) = (i64::from(across) - i64::from(x), i64::from(down) - i64::from(y));
                let far = 4 * (right * right + low * low);
                if far < outer && (is_filled || far >= inner) {
                    self.dot(across, down);
                }
            }
        }
    }

    /// The outline of a circle: its middle and its radius.
    pub fn circle(&mut self, x: i32, y: i32, radius: i32) {
        self.round(x, y, radius, false);
    }

    /// A circle that is filled: a ball, or an eye.
    pub fn disc(&mut self, x: i32, y: i32, radius: i32) {
        self.round(x, y, radius, true);
    }

    /// Letters of 5 by 7 dots, with the upper left corner of the first at a dot. It takes
    /// whatever `println!` takes: a text, a number, a reading.
    pub fn text(&mut self, x: i32, y: i32, what: impl fmt::Display) {
        struct Pen<'a> {
            picture: &'a mut Picture,
            start: i32,
            x: i32,
            y: i32,
        }
        impl fmt::Write for Pen<'_> {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                for letter in text.chars() {
                    if letter == '\n' {
                        self.x = self.start;
                        self.y += 8;
                        continue;
                    }
                    for (across, column) in (0..).zip(shape_of(letter)) {
                        for down in (0..8).filter(|down| column & (1 << down) != 0) {
                            self.picture.dot(self.x + across, self.y + down);
                        }
                    }
                    self.x += 6;
                }
                Ok(())
            }
        }
        let _ = fmt::Write::write_fmt(&mut Pen { picture: self, start: x, x, y }, format_args!("{what}"));
    }

    /// A small drawing, row by row as on squared paper: every `#` is a lit dot, and every other
    /// sign a dark one.
    pub fn stamp(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (down, row) in (0..).zip(rows) {
            for (across, _) in (0..).zip(row.chars()).filter(|(_, sign)| *sign == '#') {
                self.dot(x + across, y + down);
            }
        }
    }

    /// A logo as a converter such as image2cpp writes it, "horizontal, 1 bit per pixel": its
    /// corner, its width in dots, and its bytes.
    pub fn bitmap(&mut self, x: i32, y: i32, width: i32, bytes: &[u8]) {
        let in_a_row = ((width.max(1) + 7) / 8) as usize;
        for (down, row) in (0..).zip(bytes.chunks(in_a_row)) {
            for (at, byte) in (0..).zip(row) {
                for bit in (0..8).filter(|bit| byte & (0x80 >> bit) != 0 && at * 8 + bit < width) {
                    self.dot(x + at * 8 + bit, y + down);
                }
            }
        }
    }
}

/// The five columns of a letter. What the screen has no shape for is a question mark.
fn shape_of(letter: char) -> [u8; 5] {
    match letter {
        ' '..='~' => FONT[letter as usize - 0x20],
        '\u{b0}' => [0x00, 0x06, 0x09, 0x09, 0x06],
        _ => FONT[31],
    }
}

/// Every dot of a letter as four: first the upper half, then the lower, behind the byte that
/// says that dots follow.
fn big_dots(shape: [u8; 5]) -> [u8; 25] {
    let mut dots = [0; 25];
    dots[0] = 0x40;
    for (at, column) in shape.into_iter().enumerate() {
        let tall = (0..8).filter(|bit| column & (1 << bit) != 0).fold(0u16, |tall, bit| tall | 0b11 << (2 * bit));
        let [upper, lower] = tall.to_le_bytes();
        dots[1 + 2 * at] = upper;
        dots[2 + 2 * at] = upper;
        dots[13 + 2 * at] = lower;
        dots[14 + 2 * at] = lower;
    }
    dots
}

impl<B: Bus> fmt::Write for Oled<B> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.print(text);
        Ok(())
    }
}

/// The temperature of a BME280 from its raw number and the three numbers the factory
/// stored in it. Gives the "fine" temperature the other formulas want, and hundredths of a
/// degree. The formulas are Bosch's, from the data sheet.
fn bme_temperature(adc: i32, t: &[i64; 3]) -> (i64, i32) {
    let adc = i64::from(adc);
    let one = (((adc >> 3) - (t[0] << 1)) * t[1]) >> 11;
    let two = (((((adc >> 4) - t[0]) * ((adc >> 4) - t[0])) >> 12) * t[2]) >> 14;
    let fine = one + two;
    (fine, ((fine * 5 + 128) >> 8) as i32)
}

/// The pressure, in 256ths of a pascal.
fn bme_pressure(adc: i32, fine: i64, p: &[i64; 9]) -> u32 {
    let mut one = fine - 128_000;
    let mut two = one * one * p[5];
    two += (one * p[4]) << 17;
    two += p[3] << 35;
    one = ((one * one * p[2]) >> 8) + ((one * p[1]) << 12);
    one = (((1i64 << 47) + one) * p[0]) >> 33;
    if one == 0 {
        return 0;
    }
    let mut pressure = 1_048_576 - i64::from(adc);
    pressure = (((pressure << 31) - two) * 3125) / one;
    one = (p[8] * (pressure >> 13) * (pressure >> 13)) >> 25;
    two = (p[7] * pressure) >> 19;
    pressure = ((pressure + one + two) >> 8) + (p[6] << 4);
    pressure as u32
}

/// The humidity, in 1024ths of a percent.
fn bme_humidity(adc: i32, fine: i64, h: &[i64; 6]) -> u32 {
    let mut v = fine - 76_800;
    v = ((((i64::from(adc) << 14) - (h[3] << 20) - (h[4] * v)) + 16_384) >> 15)
        * (((((((v * h[5]) >> 10) * (((v * h[2]) >> 11) + 32_768)) >> 10) + 2_097_152) * h[1]
            + 8192)
            >> 14);
    v -= ((((v >> 15) * (v >> 15)) >> 7) * h[0]) >> 4;
    (v.clamp(0, 419_430_400) >> 12) as u32
}

/// What a BME280 measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weather {
    /// Degrees Celsius.
    pub temperature: Tenths,
    /// Percent of relative humidity. A BMP280 has no such sensor and gives 0.
    pub humidity: Tenths,
    /// The pressure of the air in pascals. At sea level it is about 101 325.
    pub pressure: u32,
}

/// A BME280 or a BMP280: temperature, the pressure of the air, and on the BME humidity.
pub struct Bme280<B> {
    bus: B,
    address: u8,
    humid: bool,
    t: [i64; 3],
    p: [i64; 9],
    h: [i64; 6],
}

impl<B: Bus> Bme280<B> {
    /// At the usual address, 0x76. Nothing if no such sensor answers: try `Bme280::at(bus, 0x77)`.
    pub fn new(bus: B) -> Option<Bme280<B>> {
        Bme280::at(bus, 0x76)
    }

    /// At another address: 0x77 on some boards. Nothing if no such sensor answers there.
    pub fn at(mut bus: B, address: u8) -> Option<Bme280<B>> {
        let mut id = [0u8];
        bus.write_read(address, &[0xD0], &mut id).ok()?;
        let humid = match id[0] {
            0x60 => true,
            0x56..=0x58 => false,
            _ => return None,
        };
        // The numbers the factory measured for this very sensor.
        let mut c = [0u8; 26];
        bus.write_read(address, &[0x88], &mut c).ok()?;
        let unsigned = |at: usize| i64::from(u16::from_le_bytes([c[at], c[at + 1]]));
        let signed = |at: usize| i64::from(i16::from_le_bytes([c[at], c[at + 1]]));
        let t = [unsigned(0), signed(2), signed(4)];
        let mut p = [0i64; 9];
        p[0] = unsigned(6);
        for (index, slot) in p.iter_mut().enumerate().skip(1) {
            *slot = signed(6 + index * 2);
        }
        let mut h = [0i64; 6];
        if humid {
            let mut e = [0u8; 7];
            bus.write_read(address, &[0xE1], &mut e).ok()?;
            h = [
                i64::from(c[25]),
                i64::from(i16::from_le_bytes([e[0], e[1]])),
                i64::from(e[2]),
                (i64::from(e[3] as i8) << 4) | i64::from(e[4] & 0x0F),
                (i64::from(e[5] as i8) << 4) | i64::from(e[4] >> 4),
                i64::from(e[6] as i8),
            ];
        }
        Some(Bme280 { bus, address, humid, t, p, h })
    }

    /// Measures, and gives temperature, pressure and humidity. Nothing if the sensor did
    /// not answer.
    pub fn read(&mut self) -> Option<Weather> {
        if self.humid {
            self.bus.write(self.address, &[0xF2, 0x01]).ok()?;
        }
        // One measurement of each, then sleep again.
        self.bus.write(self.address, &[0xF4, 0x25]).ok()?;
        wait_ms(12);
        let mut raw = [0u8; 8];
        self.bus.write_read(self.address, &[0xF7], &mut raw).ok()?;
        let twenty = |at: usize| {
            (i32::from(raw[at]) << 12) | (i32::from(raw[at + 1]) << 4) | (i32::from(raw[at + 2]) >> 4)
        };
        let (fine, hundredths) = bme_temperature(twenty(3), &self.t);
        let humidity = if self.humid {
            let raw_humidity = (i32::from(raw[6]) << 8) | i32::from(raw[7]);
            (u64::from(bme_humidity(raw_humidity, fine, &self.h)) * 10 / 1024) as i32
        } else {
            0
        };
        Some(Weather {
            temperature: Tenths(round_div(i64::from(hundredths), 10) as i32),
            humidity: Tenths(humidity),
            pressure: bme_pressure(twenty(0), fine, &self.p) / 256,
        })
    }
}

/// An ADS1115: four more pins that measure a voltage, each to sixteen bits.
pub struct Ads1115<B> {
    bus: B,
    address: u8,
}

impl<B: Bus> Ads1115<B> {
    /// At the usual address, 0x48.
    pub fn new(bus: B) -> Ads1115<B> {
        Ads1115::at(bus, 0x48)
    }

    /// At another address: 0x49 to 0x4B, set by the ADDR pin of the chip.
    pub fn at(bus: B, address: u8) -> Ads1115<B> {
        Ads1115 { bus, address }
    }

    /// The voltage at input A0 to A3 in whole millivolts, rounded toward zero.
    #[allow(non_snake_case)]
    pub fn milVolts(&mut self, input: u8) -> Option<i32> {
        Some(self.microVolts(input)? / 1000)
    }

    /// The voltage at input A0 to A3 in microvolts. Each step is 125 microvolts.
    #[allow(non_snake_case)]
    pub fn microVolts(&mut self, input: u8) -> Option<i32> {
        // Measure once: this input against ground, on the range of 4.096 V.
        let high = 0xC3 | ((input & 3) << 4);
        self.bus.write(self.address, &[0x01, high, 0x83]).ok()?;
        wait_ms(10);
        let mut raw = [0u8; 2];
        self.bus.write_read(self.address, &[0x00], &mut raw).ok()?;
        Some(i32::from(i16::from_be_bytes(raw)) * 125)
    }

    /// As `milVolts`. The word was `millivolts` through build 14.
    #[doc(hidden)]
    pub fn millivolts(&mut self, input: u8) -> Option<i32> {
        self.milVolts(input)
    }
}

/// An INA219: the voltage of a supply and the current that flows from it.
pub struct Ina219<B> {
    bus: B,
    address: u8,
}

impl<B: Bus> Ina219<B> {
    /// At the usual address, 0x40.
    pub fn new(bus: B) -> Ina219<B> {
        Ina219::at(bus, 0x40)
    }

    /// At another address: 0x41, 0x44 or 0x45, set by the two address pads of the module.
    pub fn at(bus: B, address: u8) -> Ina219<B> {
        Ina219 { bus, address }
    }

    fn word(&mut self, register: u8) -> Option<u16> {
        let mut raw = [0u8; 2];
        self.bus.write_read(self.address, &[register], &mut raw).ok()?;
        Some(u16::from_be_bytes(raw))
    }

    /// The supply voltage in millivolts. Each step is four millivolts.
    #[allow(non_snake_case)]
    pub fn milVolts(&mut self) -> Option<i32> {
        // Bits 15 to 3 of the bus register are an unsigned count, even above 16 volts.
        Some(i32::from(self.word(0x02)? >> 3) * 4)
    }

    /// The supply voltage in microvolts. The meter still measures in steps of 4000 microvolts.
    #[allow(non_snake_case)]
    pub fn microVolts(&mut self) -> Option<i32> {
        Some(self.milVolts()? * 1000)
    }

    /// Current in whole milliamps with a 0.1 ohm shunt. For small currents use microamps.
    #[allow(non_snake_case)]
    pub fn milAmps(&mut self) -> Option<i32> {
        Some(self.microAmps()? / 1000)
    }

    /// Current in microamps with a 0.1 ohm shunt. Each step is 100 microamps. A negative
    /// reading means that current flows the other way.
    #[allow(non_snake_case)]
    pub fn microAmps(&mut self) -> Option<i32> {
        // Unlike the bus register, the shunt register is signed. Read before rounding:
        // 10 microvolts across 0.1 ohm gives 100 microamps per count.
        Some(i32::from(self.word(0x01)? as i16) * 100)
    }

    /// As `milVolts`. The word was `millivolts` through build 14.
    #[doc(hidden)]
    pub fn millivolts(&mut self) -> Option<i32> {
        self.milVolts()
    }

    /// As `milAmps`. The word was `milliamps` in build 14.
    #[doc(hidden)]
    pub fn milliamps(&mut self) -> Option<i32> {
        self.milAmps()
    }

    /// As `milAmps`. The word was `milliamperes` before 15 December 2026.
    #[doc(hidden)]
    pub fn milliamperes(&mut self) -> Option<i32> {
        self.milAmps()
    }
}

/// An LM75: temperature, to half a degree.
pub struct Lm75<B> {
    bus: B,
    address: u8,
}

impl<B: Bus> Lm75<B> {
    /// At the usual address, 0x48.
    pub fn new(bus: B) -> Lm75<B> {
        Lm75 { bus, address: 0x48 }
    }

    /// At another address: 0x49 to 0x4F, set by the three address pins of the chip.
    pub fn at(bus: B, address: u8) -> Lm75<B> {
        Lm75 { bus, address }
    }

    /// The temperature. Nothing if the sensor did not answer.
    pub fn read(&mut self) -> Option<Tenths> {
        let mut raw = [0u8; 2];
        self.bus.write_read(self.address, &[0x00], &mut raw).ok()?;
        Some(Tenths(i32::from(i16::from_be_bytes(raw) >> 7) * 5))
    }
}

/// A PCF8574: eight more pins, over the bus. A pin written high can also be read.
pub struct Pcf8574<B> {
    bus: B,
    address: u8,
}

impl<B: Bus> Pcf8574<B> {
    /// At the usual address, 0x20.
    pub fn new(bus: B) -> Pcf8574<B> {
        Pcf8574 { bus, address: 0x20 }
    }

    /// At another address: 0x21 to 0x27, set by the three address pins. A PCF8574A starts
    /// at 0x38.
    pub fn at(bus: B, address: u8) -> Pcf8574<B> {
        Pcf8574 { bus, address }
    }

    /// Sets the eight pins at once, one bit for each. Gives whether the chip took it.
    pub fn write(&mut self, bits: u8) -> bool {
        self.bus.write(self.address, &[bits]).is_ok()
    }

    /// Reads the eight pins at once.
    pub fn read(&mut self) -> Option<u8> {
        let mut bits = [0u8];
        self.bus.read(self.address, &mut bits).ok()?;
        Some(bits[0])
    }
}

// ---------------------------------------------------------------------------------------
// Parts on a serial port
// ---------------------------------------------------------------------------------------

/// A latitude or a longitude, kept as a whole number of millionths of a degree: 10.3157 is
/// `Degrees(10_315_700)`. One millionth is about eleven centimeters on the ground. It
/// prints as `10.315700`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Degrees(pub i32);

impl Degrees {
    /// The number of degrees as a decimal number for math.
    pub fn dec(self) -> f64 {
        f64::from(self.0) / 1_000_000.0
    }
}

impl fmt::Display for Degrees {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let size = self.0.unsigned_abs();
        write!(f, "{}{}.{:06}", sign, size / 1_000_000, size % 1_000_000)
    }
}

/// Where a GPS says it is. It prints as two numbers that a map finds when they are pasted
/// into its search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// How far north of the equator, or below zero south of it.
    pub latitude: Degrees,
    /// How far east of Greenwich, or below zero west of it.
    pub longitude: Degrees,
    /// Meters above the sea.
    pub height: Tenths,
    /// How many satellites it was worked out from. With four or fewer it is rough.
    pub satellites: u8,
    /// The time in Greenwich (UTC). In the Philippines it is eight hours later.
    pub time: Time,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.latitude, self.longitude)
    }
}

/// A GPS module, such as the NEO-6M: where it is, by the satellites it sees.
///
/// It has to see the sky. Indoors it may never find its place, and outdoors the first time
/// takes it a minute or more.
pub struct Gps {
    port: Serial,
    satellites: u8,
    speed: Option<Tenths>,
}

impl Gps {
    /// The module, on a serial port: `Gps::new(board.serial(RX, TX, 9600))`.
    pub fn new(port: Serial) -> Gps {
        Gps { port, satellites: 0, speed: None }
    }

    /// Where it is, each time the module says so, which is once a second. Nothing until it
    /// has found its place. Ask every time round the loop.
    pub fn place(&mut self) -> Option<Place> {
        while let Some(line) = self.port.heard() {
            let Some(words) = gps_words(line.text()) else {
                continue;
            };
            // The first two letters say whose satellites they are: GP, GL, GA, or GN for
            // several together. The next three say what the sentence tells.
            match words[0].get(2..) {
                Some("GGA") => {
                    self.satellites = words[7].parse().unwrap_or(0);
                    let place = gps_place(&words);
                    if place.is_some() {
                        return place;
                    }
                }
                Some("RMC") => self.speed = gps_speed(&words),
                _ => {}
            }
        }
        None
    }

    /// How many satellites it uses now. It is 0 while it is still looking for them.
    pub fn satellites(&self) -> u8 {
        self.satellites
    }

    /// How fast it moves, in kilometers an hour. Nothing until it has found its place.
    pub fn speed(&self) -> Option<Tenths> {
        self.speed
    }
}

/// The words of a sentence of a GPS, if it came whole. The two digits after the star are
/// all of its letters, put together with exclusive or.
fn gps_words(sentence: &str) -> Option<[&str; 12]> {
    let (said, check) = sentence.strip_prefix('$')?.split_once('*')?;
    let sum = said.bytes().fold(0, |sum, letter| sum ^ letter);
    if u8::from_str_radix(check, 16) != Ok(sum) {
        return None;
    }
    let mut words = [""; 12];
    for (place, word) in words.iter_mut().zip(said.split(',')) {
        *place = word;
    }
    Some(words)
}

/// A number with a point in it, as a whole number of its parts: "22.45" with one digit
/// after the point is 224.
fn in_parts(word: &str, digits: u32) -> Option<i64> {
    let size = word.strip_prefix('-').unwrap_or(word);
    let (whole, rest) = size.split_once('.').unwrap_or((size, ""));
    let mut parts = i64::from(whole.parse::<u32>().ok()?);
    let mut rest = rest.bytes();
    for _ in 0..digits {
        let digit = rest.next().unwrap_or(b'0');
        parts = parts * 10 + i64::from(char::from(digit).to_digit(10)?);
    }
    Some(if size.len() < word.len() { -parts } else { parts })
}

/// "4807.038" and "N" are 48 degrees and 7.038 minutes, and sixty minutes are a degree.
fn gps_degrees(word: &str, side: &str) -> Option<Degrees> {
    let parts = in_parts(word, 5)?;
    let (degrees, minutes) = (parts / 10_000_000, parts % 10_000_000);
    let size = i32::try_from(degrees * 1_000_000 + round_div(minutes, 6)).ok()?;
    match side {
        "N" | "E" => Some(Degrees(size)),
        "S" | "W" => Some(Degrees(-size)),
        _ => None,
    }
}

/// What a GGA sentence says: the time, the place, how it was found and from how many
/// satellites, and the height.
fn gps_place(words: &[&str; 12]) -> Option<Place> {
    if matches!(words[6], "" | "0") {
        return None;
    }
    let clock = in_parts(words[1], 0)?;
    Some(Place {
        latitude: gps_degrees(words[2], words[3])?,
        longitude: gps_degrees(words[4], words[5])?,
        height: Tenths(i32::try_from(in_parts(words[9], 1)?).ok()?),
        satellites: words[7].parse().ok()?,
        time: Time {
            hour: (clock / 10_000) as u8,
            minute: (clock / 100 % 100) as u8,
            second: (clock % 100) as u8,
        },
    })
}

/// What an RMC sentence says of the speed. It counts in knots, and a knot is 1.852
/// kilometers an hour.
fn gps_speed(words: &[&str; 12]) -> Option<Tenths> {
    if words[2] != "A" {
        return None;
    }
    let knots = in_parts(words[7], 3)?;
    Some(Tenths(i32::try_from(round_div(knots * 1852, 100_000)).ok()?))
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::format;

    use super::*;

    // A bus that answers one register. Check the addresses and the order of the bytes,
    // not just the math that follows a read.
    struct Register(u8, u8, u16);

    impl embedded_hal::i2c::ErrorType for Register {
        type Error = embedded_hal::i2c::ErrorKind;
    }

    impl Bus for Register {
        fn transaction(
            &mut self,
            address: u8,
            operations: &mut [embedded_hal::i2c::Operation<'_>],
        ) -> Result<(), Self::Error> {
            use embedded_hal::i2c::Operation::{Read, Write};
            if address != self.0 {
                return Err(embedded_hal::i2c::ErrorKind::Other);
            }
            match operations {
                [Write(config)] => assert_eq!(*config, &[0x01, 0xE3, 0x83]), // ADS1115 input A2
                [Write(index), Read(bytes)] => {
                    assert_eq!(*index, &[self.1]);
                    bytes.copy_from_slice(&self.2.to_be_bytes());
                }
                _ => panic!("unexpected bus operation"),
            }
            Ok(())
        }
    }

    #[test]
    fn a_strip_sends_every_color_in_the_order_the_lights_want() {
        let mut strip = Strip::new(Pin::take(40), 3);
        assert_eq!(strip.len(), 3);
        // All of them are dark from the start, and what they are told is not seen before it is shown.
        assert_eq!(crate::sys::on_the_wire(40), [[0, 0, 0]; 3]);
        strip.color(0, 255, 0, 0);
        strip.color(2, 10, 20, 30);
        // A light past the end is none.
        strip.color(3, 9, 9, 9);
        assert_eq!(crate::sys::on_the_wire(40), [[0, 0, 0]; 3]);
        strip.show();
        // Green goes first.
        assert_eq!(crate::sys::on_the_wire(40), [[0, 255, 0], [0, 0, 0], [20, 10, 30]]);
        // The last color comes to the front.
        strip.turn();
        strip.show();
        assert_eq!(crate::sys::on_the_wire(40), [[20, 10, 30], [0, 255, 0], [0, 0, 0]]);
        // Half as bright, and the colors themselves are kept.
        strip.brightness(50);
        strip.show();
        assert_eq!(crate::sys::on_the_wire(40), [[10, 5, 15], [0, 127, 0], [0, 0, 0]]);
        strip.brightness(400);
        strip.fill(1, 2, 3);
        strip.show();
        assert_eq!(crate::sys::on_the_wire(40), [[2, 1, 3]; 3]);
        strip.clear();
        strip.show();
        assert_eq!(crate::sys::on_the_wire(40), [[0, 0, 0]; 3]);
        // Some lights want their red first.
        let mut other = Strip::new(Pin::take(41), 1).red_first();
        other.color(0, 1, 2, 3);
        other.show();
        assert_eq!(crate::sys::on_the_wire(41), [[1, 2, 3]]);
        // There is room for 300, and a strip of none goes on as well.
        assert_eq!(Strip::new(Pin::take(42), 5000).len(), 300);
        let mut none = Strip::new(Pin::take(43), 0);
        none.turn();
        none.show();
        assert!(crate::sys::on_the_wire(43).is_empty());
    }

    #[test]
    fn the_rainbow_goes_round_and_comes_back_to_red() {
        for (degrees, wanted) in [
            (0, (255, 0, 0)),
            (60, (255, 255, 0)),
            (120, (0, 255, 0)),
            (180, (0, 255, 255)),
            (240, (0, 0, 255)),
            (300, (255, 0, 255)),
            (360, (255, 0, 0)),
        ] {
            assert_eq!(rainbow(degrees), wanted, "{degrees}");
        }
        // One degree changes a color by little: no step in it is seen.
        for degrees in 0..720 {
            let (one, next) = (rainbow(degrees), rainbow(degrees + 1));
            let far = |one: u8, other: u8| one.abs_diff(other);
            assert!(far(one.0, next.0) <= 5 && far(one.1, next.1) <= 5 && far(one.2, next.2) <= 5, "{degrees}");
        }
    }

    #[test]
    fn a_display_knows_the_degree_sign_and_owns_up_to_what_it_does_not_know() {
        assert_eq!([lcd_code('A'), lcd_code('\u{b0}'), lcd_code('\u{e9}')], [b'A', 0xDF, b'?']);
        assert_eq!(shape_of('\u{b0}'), [0x00, 0x06, 0x09, 0x09, 0x06]);
        assert_eq!(shape_of('\u{e9}'), shape_of('?'));
        assert_eq!((shape_of(' '), shape_of('~')), (FONT[0], FONT[94]));
    }

    /// What an OLED was told, one line for each time.
    struct Screen(std::rc::Rc<core::cell::RefCell<std::vec::Vec<std::vec::Vec<u8>>>>);

    impl embedded_hal::i2c::ErrorType for Screen {
        type Error = embedded_hal::i2c::ErrorKind;
    }

    impl Bus for Screen {
        fn transaction(&mut self, _: u8, operations: &mut [embedded_hal::i2c::Operation<'_>]) -> Result<(), Self::Error> {
            for operation in operations {
                if let embedded_hal::i2c::Operation::Write(bytes) = operation {
                    self.0.borrow_mut().push(bytes.to_vec());
                }
            }
            Ok(())
        }
    }

    #[test]
    fn a_big_letter_is_the_small_one_with_every_dot_four_times() {
        let told = std::rc::Rc::new(core::cell::RefCell::new(std::vec::Vec::new()));
        let mut screen = Oled { bus: Screen(told.clone()), address: 0x3C, column: 0, row: 2 };
        // The l of FONT: a column with its feet on the line, and one dot to each side.
        screen.print_big(1);
        let small = shape_of('1');
        let told = told.borrow();
        assert_eq!(told[0], [0x00, 0x21, 0, 11, 0x22, 2, 3], "two columns and two rows of the small letters");
        assert_eq!(told[1].len(), 25);
        for (at, column) in small.into_iter().enumerate() {
            let tall = u16::from(told[1][1 + 2 * at]) | u16::from(told[1][13 + 2 * at]) << 8;
            for bit in 0..8 {
                let wanted = if column & (1 << bit) == 0 { 0 } else { 0b11 };
                assert_eq!(tall >> (2 * bit) & 0b11, wanted, "column {at}, dot {bit}");
            }
            assert_eq!(told[1][1 + 2 * at], told[1][2 + 2 * at], "it is twice as wide as well");
        }
        assert_eq!((screen.column, screen.row), (2, 2));
    }

    /// A part of a picture as rows of signs.
    fn drawn(picture: &Picture, width: usize, height: usize) -> std::vec::Vec<std::string::String> {
        let is_lit = |x: usize, y: usize| picture.dots[y / 8][x] & (1 << (y % 8)) != 0;
        (0..height).map(|y| (0..width).map(|x| if is_lit(x, y) { '#' } else { '.' }).collect()).collect()
    }

    #[test]
    fn a_picture_has_the_shapes_that_were_drawn() {
        let mut picture = Picture::new();
        picture.circle(3, 3, 3);
        assert_eq!(drawn(&picture, 7, 7), ["..###..", ".#...#.", "#.....#", "#.....#", "#.....#", ".#...#.", "..###.."]);
        picture.clear();
        picture.disc(2, 2, 2);
        assert_eq!(drawn(&picture, 5, 5), [".###.", "#####", "#####", "#####", ".###."]);
        picture.clear();
        picture.rectangle(1, 1, 4, 3);
        picture.line(0, 4, 5, 4);
        assert_eq!(drawn(&picture, 6, 5), ["......", ".####.", ".#..#.", ".####.", "######"]);
        picture.clear();
        picture.line(4, 4, 0, 0);
        picture.block(3, 0, 2, 2);
        assert_eq!(drawn(&picture, 5, 5), ["#..##", ".#.##", "..#..", "...#.", "....#"]);
        picture.clear();
        picture.stamp(1, 0, &["#.#", " # "]);
        assert_eq!(drawn(&picture, 5, 3), [".#.#.", "..#..", "....."]);
        picture.clear();
        // Ten dots wide: two bytes for each row, and what is behind the tenth is not drawn.
        picture.bitmap(0, 0, 10, &[0b1000_0001, 0b1111_1111, 0b0000_0000, 0b0100_0000]);
        assert_eq!(drawn(&picture, 12, 2), ["#......###..", ".........#.."]);
        picture.clear();
        picture.text(0, 0, 1);
        let one = shape_of('1');
        assert!((0..5).all(|x| picture.dots[0][x] == one[x]));
    }

    #[test]
    fn what_lies_outside_is_left_out() {
        let mut picture = Picture::new();
        picture.dot(-1, 5);
        picture.dot(128, 5);
        picture.dot(5, 64);
        picture.rectangle(-10, -10, 200, 200);
        picture.block(200, 10, 20, 20);
        picture.circle(-500, 30, 20);
        picture.text(124, 60, "");
        picture.stamp(126, 62, &["...#", "", "####"]);
        assert!(picture.dots.iter().flatten().all(|dots| *dots == 0));
        picture.disc(127, 63, 1);
        assert_eq!((picture.dots[7][127], picture.dots[7][126]), (0b1100_0000, 0b1100_0000));
    }

    #[test]
    fn a_picture_goes_to_the_screen_in_its_own_order() {
        let told = std::rc::Rc::new(core::cell::RefCell::new(std::vec::Vec::new()));
        let mut screen = Oled { bus: Screen(told.clone()), address: 0x3C, column: 0, row: 0 };
        let mut picture = Picture::new();
        picture.dot(33, 9);
        screen.show(&picture);
        screen.invert(true);
        screen.brightness(100);
        screen.off();
        let told = told.borrow();
        assert_eq!(told[0], [0x00, 0x21, 0, 127, 0x22, 0, 7], "the whole screen");
        assert_eq!(told.len(), 1 + 32 + 3, "1024 bytes, 32 at a time");
        assert!(told[1..33].iter().all(|part| part.len() == 33 && part[0] == 0x40));
        // The second row of eight dots begins with the fifth part, and dot 33 is the second of the next one.
        assert_eq!(told[6][2], 0b10);
        assert_eq!(told[1..33].iter().flat_map(|part| &part[1..]).filter(|dots| **dots != 0).count(), 1);
        assert_eq!(told[33..], [[0x00, 0xA7].to_vec(), [0x00, 0x81, 255].to_vec(), [0x00, 0xAE].to_vec()]);
    }

    #[test]
    fn ten_big_letters_fill_a_line() {
        let told = std::rc::Rc::new(core::cell::RefCell::new(std::vec::Vec::new()));
        let mut screen = Oled { bus: Screen(told.clone()), address: 0x3C, column: 0, row: 0 };
        screen.print_big(format_args!("{} \u{b0}C 12345", Tenths(235)));
        assert_eq!((screen.column, screen.row), (6, 2), "thirteen letters: three of them stand on the next line");
        screen.go_to(0, 6);
        screen.print_big("ab\nc");
        assert_eq!((screen.column, screen.row), (2, 0), "and behind the last line comes the first");
    }

    #[test]
    fn a_motor_turns_one_way_or_the_other_and_never_both() {
        critical_section::with(|cs| crate::STARTED.borrow(cs).set(true));
        let mut motor = Motor::new(8, 9);
        let pins = |motor: &Motor| (motor.ahead.raw.on, motor.back.raw.on);
        assert_eq!(pins(&motor), (0, 0));
        motor.speed(60);
        assert_eq!(pins(&motor), (600_000, 0));
        motor.speed(-30);
        assert_eq!(pins(&motor), (0, 300_000));
        motor.speed(-500);
        assert_eq!(pins(&motor), (0, 1_000_000));
        motor.brake();
        assert_eq!(pins(&motor), (1_000_000, 1_000_000));
        // From standing still, one percent at a time.
        let began = microsec();
        motor.ramp_to(20, 40);
        assert_eq!(pins(&motor), (200_000, 0));
        assert!(microsec() - began >= 40_000);
        motor.ramp_to(20, 40);
        motor.ramp_to(-5, 0);
        assert_eq!(pins(&motor), (0, 50_000));
        motor.stop();
        assert_eq!(pins(&motor), (0, 0));
    }

    #[test]
    fn a_gps_says_where_it_is_and_nothing_until_it_knows() {
        let mut gps = Gps::new(Serial::of_the_tests(2));
        let says = |sentences: &str| sentences.bytes().for_each(|letter| crate::serial::came(2, letter));
        // Still looking: the sentences come, and there is no place in them.
        says("$GPGGA,,,,,,0,00,99.99,,,,,,*48\r\n$GPRMC,,V,,,,,,,,,,N*53\r\n");
        assert_eq!((gps.place(), gps.satellites(), gps.speed()), (None, 0, None));
        // The two sentences that every book on it shows.
        says("$GPRMC,123519,A,4807.038,N,01131.000,E,022.4,084.4,230394,003.1,W*6A\r\n");
        says("$GPGGA,123519,4807.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47\r\n");
        let place = gps.place().expect("a whole sentence with a place in it");
        assert_eq!(format!("{place}"), "48.117300, 11.516667");
        assert_eq!((place.height, place.satellites), (Tenths(5454), 8));
        assert_eq!(format!("{}", place.time), "12:35:19");
        assert_eq!((gps.speed(), gps.satellites()), (Some(Tenths(415)), 8));
        assert_eq!(gps.place(), None, "the same place was given twice");
        // One letter that was spoiled on the way, and the sentence is not believed.
        says("$GPGGA,123519,4907.038,N,01131.000,E,1,08,0.9,545.4,M,46.9,M,,*47\r\n");
        assert_eq!(gps.place(), None);
        // South, west, and below the sea.
        assert_eq!(gps_degrees("0010.5000", "S"), Some(Degrees(-175_000)));
        assert_eq!(gps_degrees("12353.1262", "W"), Some(Degrees(-123_885_437)));
        assert_eq!(format!("{}", Degrees(-175_000)), "-0.175000");
        assert_eq!(Degrees(-175_000).dec(), -0.175);
        assert_eq!((in_parts("-3.45", 1), in_parts("7", 2), in_parts("", 1)), (Some(-34), Some(700), None));
    }

    #[test]
    fn the_current_keeps_its_sign_and_its_tenths_of_a_milliamp() {
        for (raw, microamps, milliamps) in [(0_i16, 0, 0), (7, 700, 0), (-17, -1700, -1), (123, 12300, 12)] {
            let mut meter = Ina219::new(Register(0x40, 0x01, raw as u16));
            assert_eq!(meter.microAmps(), Some(microamps));
            assert_eq!(meter.milAmps(), Some(milliamps));
            assert_eq!(meter.milliamps(), meter.milAmps());
            assert_eq!(meter.milliamperes(), meter.milAmps());
        }
        let mut missing = Ina219::new(Register(0x41, 0x01, 0));
        assert_eq!(missing.microAmps(), None);
        assert_eq!(missing.milAmps(), None);
        assert_eq!(missing.milVolts(), None);
        assert_eq!(missing.microVolts(), None);
    }

    #[test]
    fn supply_volts_are_unsigned_and_ignore_the_status_bits() {
        let mut meter = Ina219::new(Register(0x40, 0x02, (6000 << 3) | 3));
        assert_eq!(meter.milVolts(), Some(24_000));
        assert_eq!(meter.microVolts(), Some(24_000_000));
        assert_eq!(meter.millivolts(), meter.milVolts());
    }

    #[test]
    fn the_converter_does_not_throw_away_fractions_of_a_millivolt() {
        let mut adc = Ads1115::new(Register(0x48, 0x00, 11));
        assert_eq!(adc.microVolts(2), Some(1375));
        assert_eq!(adc.milVolts(2), Some(1));
        assert_eq!(adc.millivolts(2), adc.milVolts(2));
        let mut below_zero = Ads1115::new(Register(0x48, 0x00, (-3_i16) as u16));
        assert_eq!(below_zero.microVolts(2), Some(-375));
        assert_eq!(below_zero.milVolts(2), Some(0));
        let mut missing = Ads1115::new(Register(0x49, 0x00, 0));
        assert_eq!(missing.microVolts(2), None);
        assert_eq!(missing.milVolts(2), None);
    }

    #[test]
    fn a_dht22_is_read_as_its_data_sheet_reads_it() {
        // 65.8 % and 26.9 degrees, the example of the data sheet.
        let climate = dht_decode([0x02, 0x92, 0x01, 0x0D, 0xA2], false).unwrap();
        assert_eq!(climate.humidity, Tenths(658));
        assert_eq!(climate.temperature, Tenths(269));
        assert_eq!(format!("{climate}"), "26.9 C, 65.8 %");
        // Below zero, the highest bit of the temperature is set: -10.1 degrees.
        let cold = dht_decode([0x01, 0x90, 0x80, 0x65, 0x76], false).unwrap();
        assert_eq!(cold.temperature, Tenths(-101));
        // A sum that does not add up is no reading.
        assert_eq!(dht_decode([0x02, 0x92, 0x01, 0x0D, 0xA3], false), None);
    }

    #[test]
    fn a_dht11_keeps_whole_numbers_and_tenths_apart() {
        let climate = dht_decode([55, 0, 24, 3, 82], true).unwrap();
        assert_eq!(climate.humidity, Tenths(550));
        assert_eq!(climate.temperature, Tenths(243));
    }

    #[test]
    fn the_check_of_one_wire_is_the_one_of_the_application_note() {
        // Maxim's application note 27: the serial number 02 1C B8 01 00 00 00 has A2.
        assert_eq!(crc8_dallas(&[0x02, 0x1C, 0xB8, 0x01, 0x00, 0x00, 0x00]), 0xA2);
    }

    #[test]
    fn a_ds18b20_counts_in_sixteenths() {
        // The table of the data sheet.
        assert_eq!(ds18b20_tenths(0x07D0), Tenths(1250));
        assert_eq!(ds18b20_tenths(0x0191), Tenths(251));
        assert_eq!(ds18b20_tenths(0x0008), Tenths(5));
        assert_eq!(ds18b20_tenths(0x0000), Tenths(0));
        assert_eq!(ds18b20_tenths(0xFFF8u16 as i16), Tenths(-5));
        assert_eq!(ds18b20_tenths(0xFF5Eu16 as i16), Tenths(-101));
        assert_eq!(ds18b20_tenths(0xFC90u16 as i16), Tenths(-550));
    }

    #[test]
    fn four_digits_show_a_number_from_the_right() {
        assert_eq!(number_segments(0), [0, 0, 0, 0x3F]);
        assert_eq!(number_segments(42), [0, 0, 0x66, 0x5B]);
        assert_eq!(number_segments(-7), [0, 0, 0x40, 0x07]);
        assert_eq!(number_segments(-999), [0x40, 0x6F, 0x6F, 0x6F]);
        assert_eq!(number_segments(123_456), [0x6F, 0x6F, 0x6F, 0x6F]);
    }

    #[test]
    fn a_number_of_24_bits_keeps_its_sign() {
        assert_eq!(sign_extend_24(0x00_0001), 1);
        assert_eq!(sign_extend_24(0x7F_FFFF), 8_388_607);
        assert_eq!(sign_extend_24(0xFF_FFFF), -1);
        assert_eq!(sign_extend_24(0x80_0000), -8_388_608);
    }

    #[test]
    fn a_remote_is_believed_only_when_its_check_fits() {
        // Address 0x00, command 0x45: the power button of the small remotes in the kits.
        assert_eq!(nec_decode(0xBA45_FF00), Some(IrCode { address: 0x00, command: 0x45 }));
        assert_eq!(nec_decode(0xBA44_FF00), None);
    }

    #[test]
    fn the_check_of_an_sht31_is_the_one_of_its_data_sheet() {
        assert_eq!(crc8_sensirion(&[0xBE, 0xEF]), 0x92);
    }

    #[test]
    fn an_sht31_spans_its_whole_range() {
        assert_eq!(sht31_climate(0, 0), Climate { temperature: Tenths(-450), humidity: Tenths(0) });
        let top = sht31_climate(0xFFFF, 0xFFFF);
        assert_eq!(top, Climate { temperature: Tenths(1300), humidity: Tenths(1000) });
        // The middle of the range is 42.5 degrees and half the humidity.
        let middle = sht31_climate(0x8000, 0x8000);
        assert_eq!(middle, Climate { temperature: Tenths(425), humidity: Tenths(500) });
    }

    #[test]
    fn an_aht20_packs_two_numbers_of_twenty_bits() {
        // Half of each range: 50 % and 50 degrees.
        let climate = aht20_climate([0x1C, 0x80, 0x00, 0x08, 0x00, 0x00]);
        assert_eq!(climate, Climate { temperature: Tenths(500), humidity: Tenths(500) });
        let lowest = aht20_climate([0x1C, 0, 0, 0, 0, 0]);
        assert_eq!(lowest, Climate { temperature: Tenths(-500), humidity: Tenths(0) });
    }

    #[test]
    fn a_clock_counts_in_tens_and_ones() {
        assert_eq!(from_bcd(0x59), 59);
        assert_eq!(to_bcd(59), 0x59);
        for number in 0..100 {
            assert_eq!(from_bcd(to_bcd(number)), number);
        }
        // An hour of 24, and the same hours counted to 12 twice.
        assert_eq!(hour_from_register(0x23), 23);
        assert_eq!(hour_from_register(0x40 | 0x20 | 0x11), 23);
        assert_eq!(hour_from_register(0x40 | 0x12), 0);
        assert_eq!(hour_from_register(0x40 | 0x20 | 0x12), 12);
        let time = Time { hour: 9, minute: 5, second: 3 };
        assert_eq!(format!("{time}"), "09:05:03");
        let date = Date { year: 2026, month: 12, day: 13 };
        assert_eq!(format!("{date}"), "2026-12-13");
    }

    #[test]
    fn an_mpu6050_lying_flat_feels_the_earth_on_one_axis() {
        let mut raw = [0u8; 14];
        raw[4..6].copy_from_slice(&16384i16.to_be_bytes());
        raw[8..10].copy_from_slice(&(-131i16).to_be_bytes());
        // The data sheet: degrees = raw / 340 + 36.53. A raw 0 is 36.5.
        let motion = mpu6050_motion(raw);
        assert_eq!(motion.pull, [0, 0, 1000]);
        assert_eq!(motion.turn, [-1, 0, 0]);
        assert_eq!(motion.temperature, Tenths(365));
    }

    #[test]
    fn a_bme280_computes_as_the_data_sheet_of_bosch_does() {
        // The worked example of the BMP280 data sheet, section 3.12.
        let t = [27504, 26435, -1000];
        let p = [36477, -10685, 3024, 2855, 140, -7, 15500, -14600, 6000];
        let (fine, hundredths) = bme_temperature(519_888, &t);
        assert_eq!(fine, 128_422);
        assert_eq!(hundredths, 2508);
        // 100 653 pascals.
        assert_eq!(bme_pressure(415_148, fine, &p) / 256, 100_653);
    }

    #[test]
    fn the_humidity_in_whole_numbers_agrees_with_the_formula_in_fractions() {
        // The same inputs through the formula with fractions of the data sheet give
        // 56.206 % and 33.400 %.
        let h = [75, 370, 0, 313, 50, 30];
        let percent = |adc: i32| f64::from(bme_humidity(adc, 128_422, &h)) / 1024.0;
        assert!((percent(30_000) - 56.206).abs() < 0.05, "{}", percent(30_000));
        assert!((percent(26_000) - 33.400).abs() < 0.05, "{}", percent(26_000));
    }

    #[test]
    fn the_font_has_every_letter_a_keyboard_has() {
        assert_eq!(FONT.len(), 95);
        // A space is empty and nothing else is.
        assert!(FONT[0].iter().all(|&column| column == 0));
        assert!(FONT[1..].iter().all(|shape| shape.iter().any(|&column| column != 0)));
        // No letter uses the eighth dot, which is the gap to the row below.
        assert!(FONT.iter().flatten().all(|&column| column & 0x80 == 0));
    }

    #[test]
    fn rounding_goes_to_the_nearest_on_both_sides_of_nothing() {
        assert_eq!(round_div(250, 100), 3);
        assert_eq!(round_div(249, 100), 2);
        assert_eq!(round_div(-250, 100), -3);
        assert_eq!(round_div(-249, 100), -2);
    }
}
