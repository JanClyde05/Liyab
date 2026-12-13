//! A button by interrupt: the chip is told, and does not have to ask.
//!
//! The button is the one marked BOOT, on {{BUTTON}}.

#![no_std]
#![no_main]

use core::cell::{Cell, RefCell};

use critical_section::Mutex;
use esp_backtrace as _;
use esp_hal::{
    delay::Delay,
    gpio::{Event, Input, InputConfig, Io, Level, Output, OutputConfig, Pull},
    handler, main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

// What the main program and the interrupt both use. A Mutex lets only one of them at it
// at a time.
static BUTTON: Mutex<RefCell<Option<Input>>> = Mutex::new(RefCell::new(None));
static PRESSES: Mutex<Cell<u32>> = Mutex::new(Cell::new(0));

/// Runs by itself the moment the button goes low, whatever the main program is doing.
#[handler]
fn pressed() {
    critical_section::with(|cs| {
        // Say that the event was seen, or the handler would be called again at once.
        if let Some(button) = BUTTON.borrow_ref_mut(cs).as_mut() {
            button.clear_interrupt();
        }
        let presses = PRESSES.borrow(cs);
        presses.set(presses.get() + 1);
    });
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();
    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());

    // Tell the chip which function to call for the pins, and for which event on this pin.
    let mut io = Io::new(peripherals.IO_MUX);
    io.set_interrupt_handler(pressed);
    let mut button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));
    button.listen(Event::FallingEdge);
    critical_section::with(|cs| BUTTON.borrow_ref_mut(cs).replace(button));

    let mut shown = 0;
    loop {
        // The main program is free to do slow things. It misses no press.
        led.toggle();
        delay.delay_millis(500);

        let presses = critical_section::with(|cs| PRESSES.borrow(cs).get());
        if presses != shown {
            println!("pressed {} times so far", presses);
            shown = presses;
        }
    }
}
