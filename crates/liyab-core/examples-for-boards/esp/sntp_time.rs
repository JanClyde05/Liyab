//! The time from the internet: SNTP, a 48-byte question and a 48-byte answer.
//!
//! Put the real name (SSID) and password of your network in the two lines below.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_net::{
    dns::DnsQueryType,
    udp::{PacketMetadata, UdpSocket},
    Runner, Stack, StackResources,
};
use embassy_time::{with_timeout, Duration, Timer};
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
/// A pool of public time servers.
const SERVER: &str = "pool.ntp.org";
/// The seconds between 1900, where network time starts, and 1970, where computer time starts.
const FROM_1900_TO_1970: u32 = 2_208_988_800;
/// Hours ahead of world time. 8 for the Philippines.
const ZONE_HOURS: u32 = 8;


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

    loop {
        match ask_the_time(stack).await {
            Ok(seconds) => {
                let (year, month, day, hour, minute, second) = date_and_time(seconds + ZONE_HOURS * 3600);
                println!("{}-{:02}-{:02} {:02}:{:02}:{:02}", year, month, day, hour, minute, second);
            }
            Err(problem) => println!("No time: {}", problem),
        }
        Timer::after(Duration::from_secs(60)).await;
    }
}

/// Asks a time server, and gives the seconds since the start of 1970.
async fn ask_the_time(stack: Stack<'static>) -> Result<u32, &'static str> {
    let addresses = stack.dns_query(SERVER, DnsQueryType::A).await.map_err(|_| "the name was not found")?;
    let address = *addresses.first().ok_or("the name has no address")?;

    let mut notes_in = [PacketMetadata::EMPTY; 2];
    let mut room_in = [0u8; 128];
    let mut notes_out = [PacketMetadata::EMPTY; 2];
    let mut room_out = [0u8; 128];
    let mut socket = UdpSocket::new(stack, &mut notes_in, &mut room_in, &mut notes_out, &mut room_out);
    socket.bind(50123).map_err(|_| "the port was taken")?;

    // The question is 48 bytes, nearly all zero. The first says: version 4, and I am a client.
    let mut packet = [0u8; 48];
    packet[0] = 0x23;
    socket.send_to(&packet, (address, 123)).await.map_err(|_| "the question could not be sent")?;

    let (length, _) = with_timeout(Duration::from_secs(5), socket.recv_from(&mut packet))
        .await
        .map_err(|_| "no answer in five seconds")?
        .map_err(|_| "the answer was damaged")?;
    if length < 48 {
        return Err("the answer was too short");
    }

    // Bytes 40 to 43 hold the seconds since 1900 at which the server answered, high byte first.
    let since_1900 = u32::from_be_bytes([packet[40], packet[41], packet[42], packet[43]]);
    Ok(since_1900.wrapping_sub(FROM_1900_TO_1970))
}

/// From seconds since 1970 to year, month, day, hour, minute and second.
fn date_and_time(seconds: u32) -> (u32, u32, u32, u32, u32, u32) {
    let days = seconds / 86_400;
    let rest = seconds % 86_400;

    // The sum of Howard Hinnant for turning a count of days into a date, leap years and all.
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };

    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60)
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
