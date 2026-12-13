//! I2C on any two pins, by switching them in the program.
//!
//! A chip has I2C hardware, and it is faster. This one is here because it works on every
//! pin of every board in the same way, and because every step of the bus can be read below.
//! Two wires, each pulled high by a resistor: a part pulls a wire low to say something and
//! lets it go again. Nothing ever drives a wire high, so two parts can never fight.

use core::cell::RefCell;

use embedded_hal::i2c::{ErrorKind, ErrorType, NoAcknowledgeSource, Operation};

use crate::{wait_us, Pin};

/// What can go wrong on the bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum I2cError {
    /// No part answered at the address. The wiring, the power, or the address is wrong.
    NoAnswer,
    /// A part answered, then stopped taking what was sent.
    Refused,
    /// A wire stays low and never comes back up: a pull-up resistor is missing, the two
    /// wires are swapped, or a part is stuck.
    BusStuck,
}

impl embedded_hal::i2c::Error for I2cError {
    fn kind(&self) -> ErrorKind {
        match self {
            I2cError::NoAnswer => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address),
            I2cError::Refused => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Data),
            I2cError::BusStuck => ErrorKind::Bus,
        }
    }
}

/// The two wires and how long half a tick of the clock lasts.
struct Lines {
    sda: Pin,
    scl: Pin,
    half_us: u32,
}

impl Lines {
    /// Lets the clock go high and waits until it is. A part may hold it low while it
    /// thinks, which is allowed, but not for ever.
    fn clock_high(&mut self) -> Result<(), I2cError> {
        self.scl.high();
        match self.scl.wait_for(true, 25_000) {
            Some(_) => Ok(()),
            None => Err(I2cError::BusStuck),
        }
    }

    /// The start of a message: data goes low while the clock is high.
    fn start(&mut self) -> Result<(), I2cError> {
        self.sda.high();
        wait_us(self.half_us);
        self.clock_high()?;
        wait_us(self.half_us);
        if self.sda.is_low() {
            return Err(I2cError::BusStuck);
        }
        self.sda.low();
        wait_us(self.half_us);
        self.scl.low();
        wait_us(self.half_us);
        Ok(())
    }

    /// The end of a message: data goes high while the clock is high.
    fn stop(&mut self) {
        self.sda.low();
        wait_us(self.half_us);
        self.scl.high();
        let _ = self.scl.wait_for(true, 25_000);
        wait_us(self.half_us);
        self.sda.high();
        wait_us(self.half_us);
    }

    fn send_bit(&mut self, bit: bool) -> Result<(), I2cError> {
        self.sda.set(bit);
        wait_us(self.half_us);
        self.clock_high()?;
        wait_us(self.half_us);
        self.scl.low();
        Ok(())
    }

    fn take_bit(&mut self) -> Result<bool, I2cError> {
        // Let go of the wire, so that the part can speak.
        self.sda.high();
        wait_us(self.half_us);
        self.clock_high()?;
        let bit = self.sda.is_high();
        wait_us(self.half_us);
        self.scl.low();
        Ok(bit)
    }

    /// Sends eight bits, the highest first. Gives whether the part said "heard".
    fn send_byte(&mut self, byte: u8) -> Result<bool, I2cError> {
        for bit in (0..8).rev() {
            self.send_bit(byte & (1 << bit) != 0)?;
        }
        // The ninth bit is the part's: low means heard.
        Ok(!self.take_bit()?)
    }

    /// Takes eight bits. `more` says whether another byte is wanted after this one.
    fn take_byte(&mut self, more: bool) -> Result<u8, I2cError> {
        let mut byte = 0;
        for _ in 0..8 {
            byte = (byte << 1) | u8::from(self.take_bit()?);
        }
        self.send_bit(!more)?;
        Ok(byte)
    }

    fn run(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), I2cError> {
        let mut was_a_read: Option<bool> = None;
        for index in 0..operations.len() {
            let next_is_a_read = matches!(operations.get(index + 1), Some(Operation::Read(_)));
            let is_a_read = matches!(operations[index], Operation::Read(_));
            // A start, and the address with the direction, whenever the direction changes.
            if was_a_read != Some(is_a_read) {
                self.start()?;
                if !self.send_byte((address << 1) | u8::from(is_a_read))? {
                    return Err(I2cError::NoAnswer);
                }
            }
            match &mut operations[index] {
                Operation::Write(bytes) => {
                    for &byte in bytes.iter() {
                        if !self.send_byte(byte)? {
                            return Err(I2cError::Refused);
                        }
                    }
                }
                Operation::Read(buffer) => {
                    let count = buffer.len();
                    for (place, slot) in buffer.iter_mut().enumerate() {
                        *slot = self.take_byte(place + 1 < count || next_is_a_read)?;
                    }
                }
            }
            was_a_read = Some(is_a_read);
        }
        Ok(())
    }

    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), I2cError> {
        let result = self.run(address, operations);
        self.stop();
        result
    }
}

/// An I2C bus on two pins. Many parts share one bus: hand each of them `&bus`.
pub struct I2c {
    lines: RefCell<Lines>,
}

impl I2c {
    pub(crate) fn new(mut sda: Pin, mut scl: Pin) -> I2c {
        sda.as_open_drain();
        scl.as_open_drain();
        I2c { lines: RefCell::new(Lines { sda, scl, half_us: 5 }) }
    }

    /// Sets how fast the bus runs, in kilohertz. 100 is what it starts with and what every
    /// part can follow. Long wires want less: try 20.
    pub fn speed(&self, kilohertz: u32) {
        self.lines.borrow_mut().half_us = (500 / kilohertz.clamp(1, 400)).max(1);
    }

    /// Sends bytes to the part at an address.
    pub fn write(&self, address: u8, bytes: &[u8]) -> Result<(), I2cError> {
        self.lines.borrow_mut().transaction(address, &mut [Operation::Write(bytes)])
    }

    /// Fills the buffer with bytes from the part at an address.
    pub fn read(&self, address: u8, buffer: &mut [u8]) -> Result<(), I2cError> {
        self.lines.borrow_mut().transaction(address, &mut [Operation::Read(buffer)])
    }

    /// Sends bytes, then reads the answer, without letting go of the bus in between.
    pub fn write_read(&self, address: u8, bytes: &[u8], buffer: &mut [u8]) -> Result<(), I2cError> {
        self.lines
            .borrow_mut()
            .transaction(address, &mut [Operation::Write(bytes), Operation::Read(buffer)])
    }

    /// Reads one register of a part: the most common question on this bus.
    pub fn register(&self, address: u8, register: u8) -> Result<u8, I2cError> {
        let mut value = [0u8];
        self.write_read(address, &[register], &mut value)?;
        Ok(value[0])
    }

    /// Writes one register of a part.
    pub fn set_register(&self, address: u8, register: u8, value: u8) -> Result<(), I2cError> {
        self.write(address, &[register, value])
    }

    /// Whether a part answers at an address.
    pub fn is_there(&self, address: u8) -> bool {
        self.write(address, &[]).is_ok()
    }

    /// Every address at which a part answers, from 0x08 to 0x77.
    pub fn scan(&self) -> impl Iterator<Item = u8> + '_ {
        (0x08..0x78u8).filter(move |&address| self.is_there(address))
    }
}

impl ErrorType for I2c {
    type Error = I2cError;
}

impl embedded_hal::i2c::I2c for I2c {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), I2cError> {
        self.lines.get_mut().transaction(address, operations)
    }
}

// A part that is handed `&bus` shares the bus with the other parts that were.
impl ErrorType for &I2c {
    type Error = I2cError;
}

impl embedded_hal::i2c::I2c for &I2c {
    fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), I2cError> {
        self.lines.borrow_mut().transaction(address, operations)
    }
}
