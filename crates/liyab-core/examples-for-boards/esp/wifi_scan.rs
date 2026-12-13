//! Scanning for networks: what the board can hear.
//!
//! No wiring and no password. The board lists the 2.4 GHz networks in range.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::wifi::{scan::ScanConfig, WifiController};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // The radio needs memory that it can ask for while it runs.
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 36 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let mut controller = WifiController::new(peripherals.WIFI, Default::default()).unwrap();

    loop {
        println!("Listening on every channel...");
        match controller.scan_async(&ScanConfig::default()).await {
            Ok(mut networks) => {
                // Strength is in dBm, and always below zero. Nearer to zero is stronger.
                networks.sort_by_key(|network| core::cmp::Reverse(network.signal_strength));
                for network in networks.iter() {
                    println!(
                        "{:>4} dBm  channel {:>2}  {}",
                        network.signal_strength,
                        network.channel,
                        network.ssid.as_str()
                    );
                }
                println!("{} networks in range", networks.len());
            }
            Err(error) => println!("The scan failed: {:?}", error),
        }
        Timer::after(Duration::from_secs(10)).await;
    }
}
