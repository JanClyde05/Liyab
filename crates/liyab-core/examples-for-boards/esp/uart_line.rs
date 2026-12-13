//! Reading a line: gather bytes until the end of the line.
//!
//! Wiring: the TX of another device (a GPS, a second board, a USB-to-serial cable at 3.3 V)
//! on {{RX}}, and its GND on GND. To try it with nothing else, put a wire from {{TX}} to
//! {{RX}}: the board then reads the lines it sends itself.

#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    main,
    time::Instant,
    uart::{Config, Uart},
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let mut uart = Uart::new(peripherals.UART1, Config::default().with_baudrate(9600))
        .unwrap()
        .with_rx(peripherals.{{RX}})
        .with_tx(peripherals.{{TX}});

    // A line is kept here while it grows. Eighty letters is as long as one may be.
    let mut line: heapless::Vec<u8, 80> = heapless::Vec::new();
    let mut last_sent = Instant::now();
    let mut count: u32 = 0;

    loop {
        // Something to read, for when TX is wired to RX.
        if last_sent.elapsed().as_millis() >= 1000 {
            last_sent = Instant::now();
            count += 1;
            let _ = uart.write(b"line number ");
            let _ = uart.write(&[b'0' + (count % 10) as u8, b'\r', b'\n']);
        }

        // Take whatever has arrived, a byte at a time.
        while uart.read_ready() {
            let mut byte = [0u8];
            if uart.read(&mut byte).is_err() {
                break;
            }
            match byte[0] {
                // The end of the line: now it is whole, and can be used.
                b'\n' => {
                    let text = core::str::from_utf8(&line).unwrap_or("(not text)");
                    println!("a line of {} letters: {}", line.len(), text);
                    line.clear();
                }
                b'\r' => {}
                // A line too long for the buffer loses its end rather than its start.
                other => {
                    let _ = line.push(other);
                }
            }
        }
    }
}
