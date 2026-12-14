//! MQTT: a sensor that reports to a broker, with every packet built by hand.
//!
//! Put the real name (SSID) and password of your network in the two lines below. The broker here
//! is a public one for trying things out: anybody can read what you send to it.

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
use heapless::{String, Vec};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const SSID: &str = "YOUR_WIFI_NAME"; // put the real name of your network here
const PASSWORD: &str = "YOUR_WIFI_PASSWORD"; // and its real password here
/// The broker: the post office of MQTT.
const BROKER: &str = "test.mosquitto.org";
/// A name for this device. Two devices with one name throw each other out.
const CLIENT: &str = "liyab-sensor-1";
/// Where the readings go. Whoever subscribes to this topic gets them.
const TOPIC: &str = "liyab/demo/temperature";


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
        if let Err(problem) = report(stack).await {
            println!("The session ended: {}", problem);
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

/// Connects to the broker, and then reports a reading every ten seconds for as long as it can.
async fn report(stack: Stack<'static>) -> Result<(), &'static str> {
    let addresses = stack.dns_query(BROKER, DnsQueryType::A).await.map_err(|_| "the name was not found")?;
    let address = *addresses.first().ok_or("the name has no address")?;

    let mut incoming = [0u8; 512];
    let mut outgoing = [0u8; 512];
    let mut socket = TcpSocket::new(stack, &mut incoming, &mut outgoing);
    socket.connect((address, 1883)).await.map_err(|_| "the broker did not answer")?;

    // Ask to be let in. The broker answers with four bytes, and the last is zero for yes.
    send_all(&mut socket, &connect_packet(CLIENT)).await?;
    let mut answer = [0u8; 4];
    read_all(&mut socket, &mut answer).await?;
    if answer[0] != 0x20 || answer[3] != 0 {
        return Err("the broker refused");
    }
    println!("The broker let us in.");

    // Stands in for a thermometer: tenths of a degree, creeping up.
    let mut tenths: u32 = 215;
    loop {
        tenths += 1;
        let mut reading: String<16> = String::new();
        let _ = write!(reading, "{}.{}", tenths / 10, tenths % 10);

        send_all(&mut socket, &publish_packet(TOPIC, reading.as_bytes())).await?;
        println!("Sent {} to {}", reading, TOPIC);
        Timer::after(Duration::from_secs(10)).await;
    }
}

/// Puts a piece of text into a packet the way MQTT wants it: two bytes of length, then the text.
fn put_text(packet: &mut Vec<u8, 128>, text: &str) {
    let _ = packet.extend_from_slice(&(text.len() as u16).to_be_bytes());
    let _ = packet.extend_from_slice(text.as_bytes());
}

/// The packet that asks the broker to let us in.
fn connect_packet(client: &str) -> Vec<u8, 128> {
    let mut packet = Vec::new();
    // 0x10 says CONNECT. The second byte is how many bytes follow it.
    let _ = packet.extend_from_slice(&[0x10, (10 + 2 + client.len()) as u8]);
    // The name of the protocol, and its level: 4 is MQTT 3.1.1.
    put_text(&mut packet, "MQTT");
    let _ = packet.push(0x04);
    // Start a clean session. And: expect to hear from me at least every 60 seconds.
    let _ = packet.extend_from_slice(&[0x02, 0x00, 60]);
    put_text(&mut packet, client);
    packet
}

/// The packet that hands the broker a message for a topic. No confirmation is asked for.
fn publish_packet(topic: &str, message: &[u8]) -> Vec<u8, 128> {
    let mut packet = Vec::new();
    // 0x30 says PUBLISH. One byte of length is enough for packets shorter than 128 bytes.
    let _ = packet.extend_from_slice(&[0x30, (2 + topic.len() + message.len()) as u8]);
    put_text(&mut packet, topic);
    let _ = packet.extend_from_slice(message);
    packet
}

/// Sends all of it. One write may take only a part, so this goes on until none is left.
async fn send_all(socket: &mut TcpSocket<'_>, mut data: &[u8]) -> Result<(), &'static str> {
    while !data.is_empty() {
        let sent = socket.write(data).await.map_err(|_| "sending failed")?;
        data = &data[sent..];
    }
    Ok(())
}

/// Reads until the buffer is full. One read may bring only a part.
async fn read_all(socket: &mut TcpSocket<'_>, buffer: &mut [u8]) -> Result<(), &'static str> {
    let mut filled = 0;
    while filled < buffer.len() {
        let count = socket.read(&mut buffer[filled..]).await.map_err(|_| "reading failed")?;
        if count == 0 {
            return Err("the other side closed the connection");
        }
        filled += count;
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
