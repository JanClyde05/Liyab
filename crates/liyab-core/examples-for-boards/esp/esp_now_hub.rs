//! ESP-NOW: one receiver for many sensors. It prints every report it hears.
//!
//! Put the example "ESP-NOW: a sensor that calls out" on the other boards.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, timer::timg::TimerGroup};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

/// What a sensor sends: eight bytes, laid out the same way on every board.
struct Report {
    /// Which sensor it is.
    sensor: u8,
    /// How many reports it has sent, so that a lost one can be noticed.
    count: u16,
    /// The reading, in tenths of a degree.
    tenths: i32,
}

impl Report {
    /// Reads a report out of bytes, if they are one. Anything else on the air gives None.
    fn from_bytes(bytes: &[u8]) -> Option<Report> {
        if bytes.len() != 8 || bytes[0] != 0x4C {
            return None;
        }
        Some(Report {
            sensor: bytes[1],
            count: u16::from_le_bytes([bytes[2], bytes[3]]),
            tenths: i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]),
        })
    }
}

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // The radio needs memory that it can ask for while it runs.
    esp_alloc::heap_allocator!(size: 72 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let controller = esp_radio::wifi::WifiController::new(peripherals.WIFI, Default::default()).unwrap();
    let mut esp_now = controller.esp_now();
    // Every board that is to hear another must be on the same channel, 1 to 13.
    esp_now.set_channel(11).unwrap();

    println!("Listening for sensors...");
    loop {
        let heard = esp_now.receive_async().await;
        match Report::from_bytes(heard.data()) {
            Some(report) => println!(
                "sensor {} report {}: {}.{} degrees, from {:02x?}",
                report.sensor,
                report.count,
                report.tenths / 10,
                report.tenths % 10,
                heard.info.src_address
            ),
            None => println!("Something that is not a report, from {:02x?}", heard.info.src_address),
        }
    }
}
