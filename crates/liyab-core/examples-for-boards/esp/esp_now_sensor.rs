//! ESP-NOW: one of many sensors. It calls out a small report every five seconds.
//!
//! Give each board its own number in SENSOR. The board with the example "ESP-NOW: the
//! receiver of many sensors" prints what they all send.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Ticker};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::esp_now::BROADCAST_ADDRESS;

esp_bootloader_esp_idf::esp_app_desc!();

/// Which sensor this board is. Give every board a number of its own.
const SENSOR: u8 = 1;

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
    /// Lays the report out as bytes: a mark, the sensor, the count, and the reading.
    fn to_bytes(&self) -> [u8; 8] {
        let count = self.count.to_le_bytes();
        let tenths = self.tenths.to_le_bytes();
        [0x4C, self.sensor, count[0], count[1], tenths[0], tenths[1], tenths[2], tenths[3]]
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

    let mut every = Ticker::every(Duration::from_secs(5));
    let mut report = Report { sensor: SENSOR, count: 0, tenths: 215 };
    loop {
        every.next().await;

        // Stands in for a thermometer: the reading creeps up and starts again.
        report.count = report.count.wrapping_add(1);
        report.tenths = 215 + i32::from(report.count % 40);

        let status = esp_now.send_async(&BROADCAST_ADDRESS, &report.to_bytes()).await;
        println!("Sensor {} sent report {}: {:?}", report.sensor, report.count, status);
    }
}
