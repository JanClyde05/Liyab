//! A web page, fetched by hand: DNS, then TCP, then HTTP as plain text.
//!
//! Put the real name (SSID) and password of your network in the two lines below.

#![no_std]
#![no_main]

use core::fmt::Write;

use embassy_executor::Spawner;
use embassy_net::{dns::DnsQueryType, tcp::TcpSocket, Runner, Stack, StackResources};
use embassy_time::{Duration, Timer};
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
/// The server to ask. Plain HTTP only: no encryption.
const HOST: &str = "example.com";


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
        if let Err(problem) = fetch(stack).await {
            println!("That did not work: {}", problem);
        }
        Timer::after(Duration::from_secs(30)).await;
    }
}

/// Asks the server for its front page, and prints the first line of the answer.
async fn fetch(stack: Stack<'static>) -> Result<(), &'static str> {
    // 1. DNS: from a name to an address.
    let addresses = stack.dns_query(HOST, DnsQueryType::A).await.map_err(|_| "the name was not found")?;
    let address = *addresses.first().ok_or("the name has no address")?;
    println!("{} is at {}", HOST, address);

    // 2. TCP: a connection. Each direction has a buffer of its own.
    let mut incoming = [0u8; 1536];
    let mut outgoing = [0u8; 512];
    let mut socket = TcpSocket::new(stack, &mut incoming, &mut outgoing);
    socket.set_timeout(Some(Duration::from_secs(10)));
    socket.connect((address, 80)).await.map_err(|_| "the server did not answer")?;

    // 3. HTTP: the request is text. Each line ends with \r\n, and an empty line ends it.
    let mut request: heapless::String<128> = heapless::String::new();
    write!(request, "GET / HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", HOST)
        .map_err(|_| "the request did not fit")?;
    send_all(&mut socket, request.as_bytes()).await?;

    // 4. The answer comes in pieces. A piece of zero bytes means the server has hung up.
    let mut piece = [0u8; 256];
    let mut total = 0;
    loop {
        let count = socket.read(&mut piece).await.map_err(|_| "reading failed")?;
        if count == 0 {
            break;
        }
        if total == 0 {
            // The first line is the status, such as: HTTP/1.0 200 OK
            let text = core::str::from_utf8(&piece[..count]).unwrap_or("");
            println!("{}", text.lines().next().unwrap_or(""));
        }
        total += count;
    }
    println!("{} bytes in all", total);
    socket.close();
    Ok(())
}

/// Sends all of it. One write may take only a part, so this goes on until none is left.
async fn send_all(socket: &mut TcpSocket<'_>, mut data: &[u8]) -> Result<(), &'static str> {
    while !data.is_empty() {
        let sent = socket.write(data).await.map_err(|_| "sending failed")?;
        data = &data[sent..];
    }
    Ok(())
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
