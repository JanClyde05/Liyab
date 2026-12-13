//! ESP-NOW to one board only, and knowing that it arrived.
//!
//! Put the address of the other board in OTHER. To learn an address, run the example
//! "Boards that talk" on both boards: each prints the address of the one it hears.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_time::{Duration, Ticker};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::esp_now::{EspNowWifiInterface, PeerInfo};

esp_bootloader_esp_idf::esp_app_desc!();

/// The address of the other board: six bytes that were given to its radio at the factory.
const OTHER: [u8; 6] = [0x24, 0x6F, 0x28, 0x00, 0x00, 0x01];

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

    // Tell the radio about the other board. Only then can a message be sent to it alone.
    esp_now
        .add_peer(PeerInfo {
            interface: EspNowWifiInterface::Station,
            peer_address: OTHER,
            lmk: None,
            channel: None,
            encrypt: false,
        })
        .unwrap();

    let mut every = Ticker::every(Duration::from_secs(3));
    let mut count: u32 = 0;
    loop {
        match select(every.next(), esp_now.receive_async()).await {
            Either::First(_) => {
                count += 1;
                // A message to one address is confirmed by the radio of the board that got it.
                match esp_now.send_async(&OTHER, &count.to_le_bytes()).await {
                    Ok(_) => println!("{} arrived", count),
                    Err(_) => println!("{} was not confirmed. Is the other board on?", count),
                }
            }
            Either::Second(heard) => {
                println!("Heard {:?} from {:02x?}", heard.data(), heard.info.src_address);
            }
        }
    }
}
