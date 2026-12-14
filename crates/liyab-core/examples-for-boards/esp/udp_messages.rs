//! UDP: short messages with no connection.
//!
//! Put the real name (SSID) and password of your network in the two lines below. Put the program
//! on two boards, and each prints what the other calls out.

#![no_std]
#![no_main]

use core::fmt::Write;

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_net::{
    udp::{PacketMetadata, UdpSocket},
    Ipv4Address, Runner, StackResources,
};
use embassy_time::{Duration, Ticker, Timer};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, rng::Rng, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::wifi::{
    sta::StationConfig, AuthenticationMethodConfig, Config, ControllerConfig, Interface, WifiController,
};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const SSID: &str = "YOUR_WIFI_NAME"; // put the real name of your network here
const PASSWORD: &str = "YOUR_WIFI_PASSWORD"; // and its real password here
/// Any number from 1024 to 65535 that both sides agree on.
const PORT: u16 = 4210;


// What the network keeps for its connections. It must live as long as the program.
static RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // The radio needs memory that it can ask for while it runs.
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 36 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    let station = Config::Station(
        StationConfig::default()
            .with_ssid(SSID.try_into().unwrap())
            .with_authentication(AuthenticationMethodConfig::Wpa2Personal(PASSWORD.try_into().unwrap())),
    );
    let interface = Interface::station();
    let controller =
        WifiController::new(peripherals.WIFI, ControllerConfig::default().with_initial_config(station)).unwrap();

    let rng = Rng::new();
    let seed = (rng.random() as u64) << 32 | rng.random() as u64;
    let (stack, runner) = embassy_net::new(
        interface,
        embassy_net::Config::dhcpv4(Default::default()),
        RESOURCES.init(StackResources::new()),
        seed,
    );
    spawner.spawn(connection(controller).unwrap());
    spawner.spawn(network(runner).unwrap());

    println!("Waiting for an address...");
    stack.wait_config_up().await;
    if let Some(config) = stack.config_v4() {
        println!("Joined. This board is {}", config.address);
    }

    // A UDP socket keeps whole messages, so it wants room for them and notes about each.
    let mut notes_in = [PacketMetadata::EMPTY; 4];
    let mut room_in = [0u8; 512];
    let mut notes_out = [PacketMetadata::EMPTY; 4];
    let mut room_out = [0u8; 512];
    let mut socket = UdpSocket::new(stack, &mut notes_in, &mut room_in, &mut notes_out, &mut room_out);
    socket.bind(PORT).unwrap();

    // This address means: everybody on this network.
    let everybody = (Ipv4Address::BROADCAST, PORT);

    let mut every = Ticker::every(Duration::from_secs(5));
    let mut count: u32 = 0;
    let mut heard = [0u8; 128];
    loop {
        match select(every.next(), socket.recv_from(&mut heard)).await {
            Either::First(_) => {
                count += 1;
                let mut message: heapless::String<64> = heapless::String::new();
                let _ = write!(message, "hello number {} from a board", count);
                if socket.send_to(message.as_bytes(), everybody).await.is_err() {
                    println!("That one could not be sent.");
                }
            }
            Either::Second(Ok((length, from))) => {
                let text = core::str::from_utf8(&heard[..length]).unwrap_or("(not text)");
                println!("{} says: {}", from.endpoint, text);
            }
            Either::Second(Err(_)) => println!("A message was too long for the buffer."),
        }
    }
}

/// Joins the network, and joins it again whenever the connection is lost.
#[embassy_executor::task]
async fn connection(mut controller: WifiController<'static>) {
    loop {
        match controller.connect_async().await {
            Ok(_) => {
                let _ = controller.wait_for_disconnect_async().await;
                println!("The connection was lost.");
            }
            Err(error) => println!("Could not join: {:?}", error),
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

/// Keeps the network running: it moves what arrives and what leaves.
#[embassy_executor::task]
async fn network(mut runner: Runner<'static, Interface>) {
    runner.run().await
}
