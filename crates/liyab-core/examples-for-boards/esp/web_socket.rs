//! A live page: the browser and the board keep one connection open and talk both ways.
//!
//! Hold the button marked BOOT and watch the page: it changes in the same moment, without
//! asking. The button on the page switches the light. The page lies beside this program, and its
//! tab is over the editor. Put the real name (SSID) and password of your network in the two
//! lines below. When the board has joined, type the address it prints into a browser.

#![no_std]
#![no_main]

use core::{
    fmt::Write,
    sync::atomic::{AtomicBool, Ordering},
};

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_net::{tcp::TcpSocket, Runner, Stack, StackResources};
use embassy_time::{Duration, Instant, Ticker, Timer};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{
    clock::CpuClock,
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    rng::Rng,
    timer::timg::TimerGroup,
};
use esp_println::println;
use esp_radio::wifi::{
    sta::StationConfig, AuthenticationMethodConfig, Config, ControllerConfig, Interface, WifiController,
};
use heapless::String;
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

const SSID: &str = "YOUR_WIFI_NAME"; // put the real name of your network here
const PASSWORD: &str = "YOUR_WIFI_PASSWORD"; // and its real password here

/// The page. Its script opens the connection to `/live`.
const INDEX_HTML: &str = include_str!("../data/index.html");

/// What every browser is shown: whether the light is on, and whether BOOT is held.
static LIT: AtomicBool = AtomicBool::new(false);
static HELD: AtomicBool = AtomicBool::new(false);

// What the network keeps for its connections. It must live as long as the program.
static RESOURCES: StaticCell<StackResources<6>> = StaticCell::new();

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

    // Three at a time: a live page keeps its connection, and another browser still gets in.
    for _ in 0..3 {
        spawner.spawn(serve(stack).unwrap());
    }

    let mut led = Output::new(peripherals.{{LED}}, {{LED_OFF}}, OutputConfig::default());
    let button = Input::new(peripherals.{{BUTTON}}, InputConfig::default().with_pull(Pull::Up));
    loop {
        led.set_level(if LIT.load(Ordering::Relaxed) { {{LED_ON}} } else { {{LED_OFF}} });
        HELD.store(button.is_low(), Ordering::Relaxed);
        Timer::after(Duration::from_millis(10)).await;
    }
}

/// Serves one browser after another: the page, or a live connection.
#[embassy_executor::task(pool_size = 3)]
async fn serve(stack: Stack<'static>) {
    let mut incoming = [0u8; 1024];
    let mut outgoing = [0u8; 1024];
    loop {
        let mut socket = TcpSocket::new(stack, &mut incoming, &mut outgoing);
        if socket.accept(80).await.is_err() {
            continue;
        }
        let mut request = [0u8; 768];
        let count = read_request(&mut socket, &mut request).await;
        let text = core::str::from_utf8(&request[..count]).unwrap_or("");

        // A browser that wants to talk both ways sends a key. Any other wants the page.
        match header(text, "sec-websocket-key") {
            Some(key) => {
                println!("a page is live");
                let _ = live(&mut socket, key).await;
                println!("a page has left");
            }
            None => {
                let mut head: String<128> = String::new();
                let _ = write!(
                    head,
                    "HTTP/1.0 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    INDEX_HTML.len()
                );
                if send_all(&mut socket, head.as_bytes()).await.is_ok() {
                    let _ = send_all(&mut socket, INDEX_HTML.as_bytes()).await;
                }
            }
        }
        let _ = socket.flush().await;
        socket.close();
        Timer::after(Duration::from_millis(50)).await;
        socket.abort();
    }
}

/// The live part. It begins with the handshake, and then each side speaks when it wants to.
async fn live(socket: &mut TcpSocket<'_>, key: &str) -> Result<(), &'static str> {
    let mut hello: String<160> = String::new();
    let _ = write!(
        hello,
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {}\r\n\r\n",
        accept_key(key)
    );
    send_all(socket, hello.as_bytes()).await?;

    let mut ticker = Ticker::every(Duration::from_millis(50));
    let mut shown = (!LIT.load(Ordering::Relaxed), false, 0);
    let mut buffer = [0u8; 256];
    let mut filled = 0;
    loop {
        // Whichever comes first: something from the page, or the next look at the board.
        match select(socket.read(&mut buffer[filled..]), ticker.next()).await {
            Either::First(Ok(count)) if count > 0 => {
                filled += count;
                while let Some((kind, from, to)) = first_frame(&mut buffer[..filled]) {
                    match kind {
                        TEXT if &buffer[from..to] == b"switch" => {
                            let lit = LIT.load(Ordering::Relaxed);
                            LIT.store(!lit, Ordering::Relaxed);
                        }
                        PING => send_frame(socket, PONG, &buffer[from..to]).await?,
                        CLOSE => return send_frame(socket, CLOSE, &[]).await,
                        _ => {}
                    }
                    // What was read goes, and what came after it moves to the front.
                    buffer.copy_within(to..filled, 0);
                    filled -= to;
                }
                if filled == buffer.len() {
                    return Err("a message is longer than there is room for");
                }
            }
            Either::First(_) => return Err("the page has gone"),
            Either::Second(()) => {
                let seconds = Instant::now().as_secs();
                let now = (LIT.load(Ordering::Relaxed), HELD.load(Ordering::Relaxed), seconds);
                if now != shown {
                    shown = now;
                    let mut state: String<80> = String::new();
                    let _ = write!(state, "{{\"lit\": {}, \"held\": {}, \"seconds\": {}}}", now.0, now.1, now.2);
                    send_frame(socket, TEXT, state.as_bytes()).await?;
                }
            }
        }
    }
}

// The kinds of frame that are used here.
const TEXT: u8 = 1;
const CLOSE: u8 = 8;
const PING: u8 = 9;
const PONG: u8 = 10;

/// Sends one frame: its kind, how long it is, and the message. Up to 125 bytes.
async fn send_frame(socket: &mut TcpSocket<'_>, kind: u8, message: &[u8]) -> Result<(), &'static str> {
    let long = message.len().min(125);
    // 0x80 says that the message ends with this frame.
    send_all(socket, &[0x80 | kind, long as u8]).await?;
    send_all(socket, &message[..long]).await
}

/// The first whole frame of what has arrived: its kind, and where its message begins and ends.
/// Nothing while a part of it is still on its way.
fn first_frame(bytes: &mut [u8]) -> Option<(u8, usize, usize)> {
    let (&first, &second) = (bytes.first()?, bytes.get(1)?);
    let long = (second & 0x7F) as usize;
    // 126 and 127 announce a longer message. The page here never sends one, and the buffer
    // fills up and ends the connection if somebody else does.
    if long > 125 {
        return None;
    }
    // A browser mixes every message with four bytes of its own, the mask.
    let from = if second & 0x80 != 0 { 6 } else { 2 };
    let to = from + long;
    if bytes.len() < to {
        return None;
    }
    if from == 6 {
        let mask = [bytes[2], bytes[3], bytes[4], bytes[5]];
        for (at, byte) in bytes[from..to].iter_mut().enumerate() {
            *byte ^= mask[at % 4];
        }
    }
    Some((first & 0x0F, from, to))
}

/// The answer to the key of a browser: the key with a fixed text behind it, hashed with SHA-1
/// and written in base64. It proves that the board speaks WebSocket. It hides nothing.
fn accept_key(key: &str) -> String<28> {
    let mut whole: String<64> = String::new();
    let _ = whole.push_str(key);
    let _ = whole.push_str("258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    base64(&sha1(whole.as_bytes()))
}

/// SHA-1 of a text of 56 to 119 bytes, which is two blocks. The key and the fixed text are 60.
fn sha1(text: &[u8]) -> [u8; 20] {
    let mut sums = [0x6745_2301_u32, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
    // The text, one bit that is set, noughts, and at the end how many bits the text had.
    let mut blocks = [0u8; 128];
    blocks[..text.len()].copy_from_slice(text);
    blocks[text.len()] = 0x80;
    blocks[120..].copy_from_slice(&(text.len() as u64 * 8).to_be_bytes());
    for block in blocks.chunks(64) {
        let mut words = [0u32; 80];
        for (word, four) in words.iter_mut().zip(block.chunks(4)) {
            *word = u32::from_be_bytes([four[0], four[1], four[2], four[3]]);
        }
        for at in 16..80 {
            words[at] = (words[at - 3] ^ words[at - 8] ^ words[at - 14] ^ words[at - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = sums;
        for (at, word) in words.iter().enumerate() {
            let (mixed, round) = match at / 20 {
                0 => (b & c | !b & d, 0x5A82_7999),
                1 => (b ^ c ^ d, 0x6ED9_EBA1),
                2 => (b & c | b & d | c & d, 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let next = a.rotate_left(5).wrapping_add(mixed).wrapping_add(e).wrapping_add(round).wrapping_add(*word);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, next);
        }
        for (sum, part) in sums.iter_mut().zip([a, b, c, d, e]) {
            *sum = sum.wrapping_add(part);
        }
    }
    let mut hash = [0u8; 20];
    for (four, sum) in hash.chunks_mut(4).zip(sums) {
        four.copy_from_slice(&sum.to_be_bytes());
    }
    hash
}

/// Twenty bytes as 28 letters: every three bytes are four letters of six bits.
fn base64(bytes: &[u8; 20]) -> String<28> {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let byte = |at: usize| three.get(at).copied().unwrap_or(0) as u32;
        let number = byte(0) << 16 | byte(1) << 8 | byte(2);
        for place in 0..4 {
            let letter = LETTERS[(number >> (18 - 6 * place)) as usize & 63];
            // The last group has one byte too few: a `=` says so.
            let _ = text.push(if place <= three.len() { letter as char } else { '=' });
        }
    }
    text
}

/// Reads until the empty line that ends a request. Gives how many bytes there are.
async fn read_request(socket: &mut TcpSocket<'_>, request: &mut [u8]) -> usize {
    let mut count = 0;
    while count < request.len() && !request[..count].ends_with(b"\r\n\r\n") {
        match socket.read(&mut request[count..]).await {
            Ok(more) if more > 0 => count += more,
            _ => break,
        }
    }
    count
}

/// What stands behind the name of a header. The size of the letters does not matter there.
fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(found, _)| found.trim().eq_ignore_ascii_case(name))
        .map(|(_, value)| value.trim())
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
