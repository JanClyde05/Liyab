//! A web page made of files of its own: what is on it, how it looks, and what it does.
//!
//! The three files lie beside this program: their tabs are over the editor. One line
//! for each takes it into the program, and it goes to the board with it. Put the real
//! name (SSID) and password of your network in the two lines below. When the board has
//! joined, type the address it prints into a browser on the same network.

#![no_std]
#![no_main]

use core::fmt::Write;

use embassy_executor::Spawner;
use embassy_net::{tcp::TcpSocket, Runner, StackResources};
use embassy_time::{Duration, Instant, Timer};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Level, Output, OutputConfig},
    rng::Rng,
    timer::timg::TimerGroup,
};
use esp_println::println;
use esp_radio::wifi::{
    sta::StationConfig, AuthenticationMethodConfig, Config, ControllerConfig, Interface, WifiController,
};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const SSID: &str = "YOUR_WIFI_NAME"; // put the real name of your network here
const PASSWORD: &str = "YOUR_WIFI_PASSWORD"; // and its real password here

// The files beside this program. The compiler reads each of them and puts its text here.
const INDEX_HTML: &str = include_str!("../data/index.html");
const STYLE_CSS: &str = include_str!("../data/style.css");
const APP_JS: &str = include_str!("../data/app.js");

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

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let mut lit = false;

    let mut incoming = [0u8; 1024];
    let mut outgoing = [0u8; 1024];
    loop {
        let mut socket = TcpSocket::new(stack, &mut incoming, &mut outgoing);
        socket.set_timeout(Some(Duration::from_secs(10)));
        if socket.accept(80).await.is_err() {
            continue;
        }

        // The first line reads: GET /style.css HTTP/1.1. The middle word is what is asked for.
        let mut request = [0u8; 512];
        let count = socket.read(&mut request).await.unwrap_or(0);
        let text = core::str::from_utf8(&request[..count]).unwrap_or("");
        let path = text.split(' ').nth(1).unwrap_or("/");
        println!("asked for {}", path);

        if path == "/light" {
            lit = !lit;
            led.set_level(if lit { {{LED_ON}} } else { {{LED_OFF}} });
        }

        // What the page asks for every second: two values with their names, as JSON.
        let mut state: heapless::String<64> = heapless::String::new();
        let _ = write!(state, "{{\"lit\": {}, \"seconds\": {}}}", lit, Instant::now().as_secs());

        // The browser believes the type it is told, and not the end of the name.
        let (kind, body) = match path {
            "/" => ("text/html", INDEX_HTML),
            "/style.css" => ("text/css", STYLE_CSS),
            "/app.js" => ("text/javascript", APP_JS),
            "/state" | "/light" => ("application/json", state.as_str()),
            _ => ("text/plain", "There is nothing here."),
        };
        let status = if kind == "text/plain" { "404 Not Found" } else { "200 OK" };
        let mut head: heapless::String<160> = heapless::String::new();
        let _ = write!(
            head,
            "HTTP/1.0 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            status,
            kind,
            body.len()
        );
        if send_all(&mut socket, head.as_bytes()).await.is_ok() {
            let _ = send_all(&mut socket, body.as_bytes()).await;
        }

        let _ = socket.flush().await;
        socket.close();
        Timer::after(Duration::from_millis(50)).await;
        socket.abort();
    }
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
