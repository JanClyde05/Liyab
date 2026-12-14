//! MQTT: a light that listens to a topic, with every packet read by hand.
//!
//! Put the real name (SSID) and password of your network in the two lines below. Then send the
//! word on or off to the topic from anywhere, for example with the Mosquitto tools:
//! mosquitto_pub -h test.mosquitto.org -t liyab/demo/light -m on

#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_net::{dns::DnsQueryType, tcp::TcpSocket, Runner, Stack, StackResources};
use embassy_time::{Duration, Ticker, Timer};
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
use heapless::Vec;
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const SSID: &str = "YOUR_WIFI_NAME"; // put the real name of your network here
const PASSWORD: &str = "YOUR_WIFI_PASSWORD"; // and its real password here
/// The broker: the post office of MQTT.
const BROKER: &str = "test.mosquitto.org";
/// A name for this device. Two devices with one name throw each other out.
const CLIENT: &str = "liyab-light-1";
/// The topic this light listens to.
const TOPIC: &str = "liyab/demo/light";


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
    loop {
        if let Err(problem) = listen(stack, &mut led).await {
            println!("The session ended: {}", problem);
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

/// Connects, subscribes, and then does what the messages say for as long as it can.
async fn listen(stack: Stack<'static>, led: &mut Output<'static>) -> Result<(), &'static str> {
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

    // Ask for everything that is sent to the topic.
    send_all(&mut socket, &subscribe_packet(TOPIC)).await?;

    // The broker hangs up on a client it has not heard from. A ping every 30 seconds says: still here.
    let mut ping = Ticker::every(Duration::from_secs(30));
    loop {
        match select(socket.wait_read_ready(), ping.next()).await {
            Either::First(_) => {}
            Either::Second(_) => {
                send_all(&mut socket, &[0xC0, 0x00]).await?;
                continue;
            }
        }

        // Every packet begins with its kind, and then how many bytes follow.
        let mut head = [0u8; 2];
        read_all(&mut socket, &mut head).await?;
        let length = head[1] as usize;
        let mut body = [0u8; 127];
        if length > body.len() {
            return Err("a packet was too long for this small program");
        }
        read_all(&mut socket, &mut body[..length]).await?;

        // A kind of 3 is PUBLISH: two bytes of topic length, the topic, and then the message.
        if head[0] >> 4 == 3 && length >= 2 {
            let topic_length = u16::from_be_bytes([body[0], body[1]]) as usize;
            let message = body.get(2 + topic_length..length).unwrap_or(&[]);
            match message {
                b"on" => led.set_level({{LED_ON}}),
                b"off" => led.set_level({{LED_OFF}}),
                _ => println!("Neither on nor off."),
            }
            println!("Heard: {}", core::str::from_utf8(message).unwrap_or("(not text)"));
        }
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

/// The packet that asks for every message sent to a topic.
fn subscribe_packet(topic: &str) -> Vec<u8, 128> {
    let mut packet = Vec::new();
    // 0x82 says SUBSCRIBE. Then the length, and a number of our own for this request.
    let _ = packet.extend_from_slice(&[0x82, (2 + 2 + topic.len() + 1) as u8, 0x00, 0x01]);
    put_text(&mut packet, topic);
    // The last byte: deliver at most once, with no confirmation.
    let _ = packet.push(0x00);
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
