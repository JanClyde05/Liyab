//! ESP-NOW: boards that talk to each other with no router.
//!
//! Put this same program on two boards. Every three seconds each one calls out a number
//! to whoever is listening, and prints what it hears from the other.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_time::{Duration, Ticker};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::esp_now::BROADCAST_ADDRESS;

esp_bootloader_esp_idf::esp_app_desc!();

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
    // Both boards must be on the same channel, 1 to 13.
    esp_now.set_channel(11).unwrap();

    let mut every = Ticker::every(Duration::from_secs(3));
    let mut count: u32 = 0;
    loop {
        let event = select(every.next(), esp_now.receive_async()).await;
        match event {
            Either::First(_) => {
                count += 1;
                let status = esp_now.send_async(&BROADCAST_ADDRESS, &count.to_le_bytes()).await;
                println!("Called out {}: {:?}", count, status);
            }
            Either::Second(heard) => {
                println!("Heard {:?} from {:?}", heard.data(), heard.info.src_address);
            }
        }
    }
}
