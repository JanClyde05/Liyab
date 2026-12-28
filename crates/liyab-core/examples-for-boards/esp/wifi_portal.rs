//! A setup page that opens by itself: the board asks which network it shall join.
//!
//! No name and no password stand in this program. After the upload, join the open network
//! "Liyab setup" with a phone. The page opens by itself, and where it does not, type 192.168.4.1
//! into the browser. It lists the networks the board hears. Tap yours, type its password, and the
//! board joins it. The page lies beside this program, and its tab is over the editor.

#![no_std]
#![no_main]

use core::{
    cell::RefCell,
    fmt::Write,
    sync::atomic::{AtomicBool, Ordering},
};

use embassy_executor::Spawner;
use embassy_net::{
    tcp::TcpSocket,
    udp::{PacketMetadata, UdpSocket},
    Config as NetConfig, Ipv4Address, Ipv4Cidr, Runner, Stack, StackResources, StaticConfigV4,
};
use embassy_sync::{
    blocking_mutex::{raw::CriticalSectionRawMutex, Mutex},
    signal::Signal,
};
use embassy_time::{with_timeout, Duration, Timer};
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::{clock::CpuClock, rng::Rng, timer::timg::TimerGroup};
use esp_println::println;
use esp_radio::wifi::{
    ap::AccessPointConfig, scan::ScanConfig, sta::StationConfig, AuthenticationMethod, AuthenticationMethodConfig,
    Config, ControllerConfig, Interface, WifiController,
};
use heapless::{String, Vec};
use static_cell::StaticCell;

esp_bootloader_esp_idf::esp_app_desc!();

/// The name of the network the board makes. Anybody near can join it: it has no password.
const SETUP_NAME: &str = "Liyab setup";
/// The address of the board in that network.
const SETUP_ADDRESS: [u8; 4] = [192, 168, 4, 1];
/// The page.
const INDEX_HTML: &str = include_str!("../data/index.html");

/// A network the board hears.
struct Heard {
    name: String<32>,
    strength: i8,
    open: bool,
}

/// What was chosen on the page.
struct Chosen {
    name: String<32>,
    password: String<64>,
}

// What the parts of the program tell each other. The radio writes the list and the words, the
// page reads them. The page sends what was chosen, or nothing for "listen again".
static NETWORKS: Mutex<CriticalSectionRawMutex, RefCell<Vec<Heard, 12>>> = Mutex::new(RefCell::new(Vec::new()));
static WORDS: Mutex<CriticalSectionRawMutex, RefCell<String<160>>> = Mutex::new(RefCell::new(String::new()));
static CHOSEN: Signal<CriticalSectionRawMutex, Option<Chosen>> = Signal::new();
static JOINED: AtomicBool = AtomicBool::new(false);

// What the two networks keep for their connections: the one the board makes, and yours.
static SETUP: StaticCell<StackResources<7>> = StaticCell::new();
static HOME: StaticCell<StackResources<3>> = StaticCell::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // The radio needs memory that it can ask for while it runs.
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: 64 * 1024);
    esp_alloc::heap_allocator!(size: 36 * 1024);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0, peripherals.FROM_CPU_INTR0);

    // One radio, two parts to play: a network of its own, and a guest in yours.
    let both = Config::AccessPointStation(StationConfig::default(), setup_network());
    let (own_side, home_side) = (Interface::access_point(), Interface::station());
    let controller =
        WifiController::new(peripherals.WIFI, ControllerConfig::default().with_initial_config(both)).unwrap();

    let rng = Rng::new();
    let seed = || (rng.random() as u64) << 32 | rng.random() as u64;
    let [a, b, c, d] = SETUP_ADDRESS;
    let address = Ipv4Address::new(a, b, c, d);
    let own_config = NetConfig::ipv4_static(StaticConfigV4 {
        address: Ipv4Cidr::new(address, 24),
        gateway: Some(address),
        dns_servers: Default::default(),
    });
    let (setup, setup_runner) =
        embassy_net::new(own_side, own_config, SETUP.init(StackResources::new()), seed());
    let (home, home_runner) =
        embassy_net::new(home_side, NetConfig::dhcpv4(Default::default()), HOME.init(StackResources::new()), seed());

    spawner.spawn(network(setup_runner).unwrap());
    spawner.spawn(network(home_runner).unwrap());
    spawner.spawn(give_addresses(setup).unwrap());
    spawner.spawn(answer_names(setup).unwrap());
    spawner.spawn(serve(setup).unwrap());
    spawner.spawn(serve(setup).unwrap());
    spawner.spawn(radio(controller, home).unwrap());

    println!("Join the network \"{}\" with a phone.", SETUP_NAME);
    loop {
        // Here goes what your board does once it is on your network.
        if JOINED.load(Ordering::Relaxed) {
            println!("on the network");
        }
        Timer::after(Duration::from_secs(10)).await;
    }
}

/// The network the board makes: open, so that nobody needs a password to give it one.
fn setup_network() -> AccessPointConfig {
    AccessPointConfig::default()
        .with_ssid(SETUP_NAME.try_into().unwrap())
        .with_authentication(AuthenticationMethodConfig::Open)
}

// ---------------------------------------------------------------------------- the radio

/// Listens for networks, waits for a choice, and joins what was chosen.
#[embassy_executor::task]
async fn radio(mut controller: WifiController<'static>, home: Stack<'static>) {
    loop {
        say("Listening for networks...");
        match controller.scan_async(&ScanConfig::default().with_max(20)).await {
            Ok(mut found) => {
                // Nearer to zero is stronger, so the strongest comes first.
                found.sort_by_key(|network| core::cmp::Reverse(network.signal_strength));
                NETWORKS.lock(|networks| {
                    let mut networks = networks.borrow_mut();
                    networks.clear();
                    for network in &found {
                        let name = network.ssid.as_str();
                        // A house with two stations sends one name twice, and a hidden one none.
                        if name.is_empty() || networks.iter().any(|known| known.name == name) {
                            continue;
                        }
                        let _ = networks.push(Heard {
                            name: name.try_into().unwrap_or_default(),
                            strength: network.signal_strength,
                            open: network.auth_method == Some(AuthenticationMethod::None),
                        });
                    }
                });
                say("Tap your network.");
            }
            Err(error) => {
                println!("The scan failed: {:?}", error);
                say("I could not listen. Tap Listen again.");
            }
        }
        // The page can choose again when a password was wrong.
        while let Some(chosen) = CHOSEN.wait().await {
            if join(&mut controller, home, &chosen).await {
                // On your network now, until the connection is lost.
                let _ = controller.wait_for_disconnect_async().await;
                JOINED.store(false, Ordering::Relaxed);
                say("The connection was lost. Tap your network to join it again.");
            }
        }
    }
}

/// Joins a network. Says how it went, and gives whether the board is on it.
async fn join(controller: &mut WifiController<'static>, home: Stack<'static>, chosen: &Chosen) -> bool {
    let mut words: String<160> = String::new();
    let _ = write!(words, "Joining {}...", chosen.name);
    say(&words);
    let key = if chosen.password.is_empty() {
        AuthenticationMethodConfig::Open
    } else {
        AuthenticationMethodConfig::Wpa2Personal(chosen.password.as_str().try_into().unwrap())
    };
    let station = StationConfig::default()
        .with_ssid(chosen.name.as_str().try_into().unwrap())
        .with_authentication(key);
    let is_set = controller.set_config(&Config::AccessPointStation(station, setup_network()));
    if is_set.is_err() || controller.connect_async().await.is_err() {
        words.clear();
        let _ = write!(words, "{} did not let me in. Is the password right?", chosen.name);
        say(&words);
        return false;
    }
    // Let in. The network gives the board an address now, the way this one gives one to a phone.
    let has_address = with_timeout(Duration::from_secs(15), home.wait_config_up()).await.is_ok();
    words.clear();
    match home.config_v4().filter(|_| has_address) {
        Some(config) => {
            let _ = write!(words, "Joined {}. This board is {} there.", chosen.name, config.address.address());
            JOINED.store(true, Ordering::Relaxed);
            say(&words);
            true
        }
        None => {
            let _ = write!(words, "{} let me in and gave me no address.", chosen.name);
            say(&words);
            let _ = controller.disconnect_async().await;
            false
        }
    }
}

/// What the page shows, and the monitor.
fn say(words: &str) {
    println!("{}", words);
    WORDS.lock(|shown| {
        let mut shown = shown.borrow_mut();
        shown.clear();
        let _ = shown.push_str(words);
    });
}

// ----------------------------------------------------------------------------- the page

/// Serves one request after another. Two of these run side by side.
#[embassy_executor::task(pool_size = 2)]
async fn serve(stack: Stack<'static>) {
    let mut incoming = [0u8; 1024];
    let mut outgoing = [0u8; 1024];
    loop {
        let mut socket = TcpSocket::new(stack, &mut incoming, &mut outgoing);
        socket.set_timeout(Some(Duration::from_secs(10)));
        if socket.accept(80).await.is_err() {
            continue;
        }
        let mut request = [0u8; 1024];
        let count = read_request(&mut socket, &mut request).await;
        let text = core::str::from_utf8(&request[..count]).unwrap_or("");
        let path = text.split(' ').nth(1).unwrap_or("/");
        let body = text.split_once("\r\n\r\n").map_or("", |(_, body)| body);

        let mut made: String<1536> = String::new();
        let (status, kind, answer) = match path {
            "/" => ("200 OK", "text/html", INDEX_HTML),
            "/networks" => {
                NETWORKS.lock(|networks| write_networks(&networks.borrow(), &mut made));
                ("200 OK", "application/json", made.as_str())
            }
            "/state" => {
                let joined = JOINED.load(Ordering::Relaxed);
                let _ = write!(made, "{{\"joined\": {}, \"words\": ", joined);
                WORDS.lock(|words| write_quoted(&words.borrow(), &mut made));
                let _ = made.push('}');
                ("200 OK", "application/json", made.as_str())
            }
            "/join" => {
                let name = field(body, "name");
                CHOSEN.signal(Some(Chosen { name, password: field(body, "password") }));
                ("200 OK", "text/plain", "joining")
            }
            "/again" => {
                CHOSEN.signal(None);
                ("200 OK", "text/plain", "listening")
            }
            // A phone that has just joined asks for a page of its maker, to see whether the
            // internet is there. It is sent to the setup page instead, and opens it.
            _ => ("302 Found", "text/plain", "The setup page is at http://192.168.4.1/"),
        };
        let to = if status == "302 Found" { "Location: http://192.168.4.1/\r\n" } else { "" };
        let mut head: String<224> = String::new();
        let _ = write!(
            head,
            "HTTP/1.0 {}\r\n{}Content-Type: {}; charset=utf-8\r\nContent-Length: {}\r\n\
             Cache-Control: no-store\r\nConnection: close\r\n\r\n",
            status,
            to,
            kind,
            answer.len()
        );
        if send_all(&mut socket, head.as_bytes()).await.is_ok() {
            let _ = send_all(&mut socket, answer.as_bytes()).await;
        }
        let _ = socket.flush().await;
        socket.close();
        Timer::after(Duration::from_millis(50)).await;
        socket.abort();
    }
}

/// Reads a request: its lines up to the empty one, and as many bytes after it as it announces.
async fn read_request(socket: &mut TcpSocket<'_>, request: &mut [u8]) -> usize {
    let mut count = 0;
    while count < request.len() {
        match socket.read(&mut request[count..]).await {
            Ok(more) if more > 0 => count += more,
            _ => break,
        }
        let text = core::str::from_utf8(&request[..count]).unwrap_or("");
        let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
        let announced = head
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        if body.len() >= announced {
            break;
        }
    }
    count
}

/// The networks as JSON: `[{"name": "Home", "strength": -48, "open": false}]`.
fn write_networks(networks: &[Heard], out: &mut String<1536>) {
    let _ = out.push('[');
    for (at, network) in networks.iter().enumerate() {
        let _ = out.push_str(if at == 0 { "{\"name\": " } else { ", {\"name\": " });
        write_quoted(&network.name, out);
        let _ = write!(out, ", \"strength\": {}, \"open\": {}}}", network.strength, network.open);
    }
    let _ = out.push(']');
}

/// A text between quotation marks. A mark in it would end it too soon, so it gets a stroke.
fn write_quoted(text: &str, out: &mut String<1536>) {
    let _ = out.push('"');
    for letter in text.chars() {
        if letter == '"' || letter == '\\' {
            let _ = out.push('\\');
        }
        if !letter.is_control() {
            let _ = out.push(letter);
        }
    }
    let _ = out.push('"');
}

/// One field of a form: `Home net` for `name` in `name=Home%20net&password=...`. A
/// browser writes every letter with a meaning of its own as `%` and two digits.
fn field<const LONG: usize>(form: &str, name: &str) -> String<LONG> {
    let written = form
        .split('&')
        .filter_map(|part| part.split_once('='))
        .find(|(found, _)| *found == name)
        .map_or("", |(_, value)| value);
    let mut bytes: Vec<u8, LONG> = Vec::new();
    let mut rest = written.bytes();
    while let Some(byte) = rest.next() {
        let byte = match byte {
            b'+' => b' ',
            b'%' => {
                let digit = |byte: Option<u8>| byte.and_then(|byte| (byte as char).to_digit(16)).unwrap_or(0) as u8;
                digit(rest.next()) * 16 + digit(rest.next())
            }
            _ => byte,
        };
        let _ = bytes.push(byte);
    }
    String::from_utf8(bytes).unwrap_or_default()
}

/// Sends all of it. One write may take only a part, so this goes on until none is left.
async fn send_all(socket: &mut TcpSocket<'_>, mut data: &[u8]) -> Result<(), &'static str> {
    while !data.is_empty() {
        let sent = socket.write(data).await.map_err(|_| "sending failed")?;
        data = &data[sent..];
    }
    Ok(())
}

// ------------------------------------------------- what a phone asks for when it joins

/// DHCP: a phone calls out "I need an address", and this gives it one.
#[embassy_executor::task]
async fn give_addresses(stack: Stack<'static>) {
    let (mut heard, mut said) = ([0u8; 1200], [0u8; 700]);
    let (mut heard_about, mut said_about) = ([PacketMetadata::EMPTY; 2], [PacketMetadata::EMPTY; 2]);
    let mut socket = UdpSocket::new(stack, &mut heard_about, &mut heard, &mut said_about, &mut said);
    socket.bind(67).unwrap();
    let mut guests: Vec<[u8; 6], 8> = Vec::new();
    let mut request = [0u8; 600];
    let mut reply = [0u8; 300];
    loop {
        let Ok((count, _)) = socket.recv_from(&mut request).await else { continue };
        if give_address(&request[..count], &mut reply, &mut guests) {
            // The phone has no address yet, so the answer goes to everybody.
            let _ = socket.send_to(&reply, (Ipv4Address::BROADCAST, 68)).await;
        }
    }
}

/// Writes the answer to a request for an address. Gives whether there is one to send.
fn give_address(request: &[u8], reply: &mut [u8; 300], guests: &mut Vec<[u8; 6], 8>) -> bool {
    const COOKIE: [u8; 4] = [99, 130, 83, 99];
    if request.len() < 244 || request[0] != 1 || request[236..240] != COOKIE {
        return false;
    }
    // Two steps: "who has an address?" gets an offer, and "I take that one" gets a yes.
    let answer = match option(request, 53) {
        Some([1]) => 2,
        Some([3]) => 5,
        _ => return false,
    };
    let mut guest = [0u8; 6];
    guest.copy_from_slice(&request[28..34]);
    let place = match guests.iter().position(|known| *known == guest) {
        Some(place) => place,
        None => {
            if guests.is_full() {
                guests.remove(0);
            }
            let _ = guests.push(guest);
            guests.len() - 1
        }
    };
    let mut address = SETUP_ADDRESS;
    address[3] = 10 + place as u8;
    // A phone may ask for the address it had in another network. The answer to that is no.
    let answer = match option(request, 50) {
        Some(asked) if answer == 5 && asked != address => 6,
        _ => answer,
    };

    reply.fill(0);
    reply[0] = 2;
    reply[1..3].copy_from_slice(&request[1..3]);
    reply[4..8].copy_from_slice(&request[4..8]); // the number of this conversation
    reply[10..12].copy_from_slice(&request[10..12]);
    if answer != 6 {
        reply[16..20].copy_from_slice(&address);
    }
    reply[20..24].copy_from_slice(&SETUP_ADDRESS);
    reply[28..44].copy_from_slice(&request[28..44]);
    reply[236..240].copy_from_slice(&COOKIE);
    let mut at = 240;
    let mut put = |number: u8, holds: &[u8]| {
        reply[at] = number;
        reply[at + 1] = holds.len() as u8;
        reply[at + 2..at + 2 + holds.len()].copy_from_slice(holds);
        at += 2 + holds.len();
    };
    put(53, &[answer]);
    put(54, &SETUP_ADDRESS); // who answers
    if answer != 6 {
        put(51, &3600_u32.to_be_bytes()); // for how many seconds
        put(1, &[255, 255, 255, 0]);
        put(3, &SETUP_ADDRESS); // the way out of this network
        put(6, &SETUP_ADDRESS); // who knows the names
    }
    put(255, &[]);
    true
}

/// One option of such a request, by its number.
fn option(request: &[u8], number: u8) -> Option<&[u8]> {
    let mut at = 240;
    while at + 1 < request.len() && request[at] != 255 {
        if request[at] == 0 {
            at += 1;
            continue;
        }
        let (from, to) = (at + 2, at + 2 + request[at + 1] as usize);
        if request[at] == number {
            return request.get(from..to);
        }
        at = to;
    }
    None
}

/// DNS: whatever name a phone asks for, the answer is this board. So the page its maker lets it
/// ask for comes from here, and the phone sees that there is a page to open first.
#[embassy_executor::task]
async fn answer_names(stack: Stack<'static>) {
    let (mut heard, mut said) = ([0u8; 1024], [0u8; 1024]);
    let (mut heard_about, mut said_about) = ([PacketMetadata::EMPTY; 4], [PacketMetadata::EMPTY; 4]);
    let mut socket = UdpSocket::new(stack, &mut heard_about, &mut heard, &mut said_about, &mut said);
    socket.bind(53).unwrap();
    let mut question = [0u8; 256];
    let mut answer = [0u8; 272];
    loop {
        let Ok((count, from)) = socket.recv_from(&mut question).await else { continue };
        if let Some(long) = answer_name(&question[..count], &mut answer) {
            let _ = socket.send_to(&answer[..long], from).await;
        }
    }
}

/// Writes the answer to a question for a name. Gives how long it is.
fn answer_name(question: &[u8], answer: &mut [u8; 272]) -> Option<usize> {
    // Twelve bytes of numbers, and the name in parts, each with its length before it.
    if question.len() < 17 || question[2] & 0x80 != 0 {
        return None;
    }
    let mut end = 12;
    while *question.get(end)? != 0 {
        end += 1 + question[end] as usize;
    }
    let (kind, end) = (*question.get(end + 2)?, end + 5);
    if end > question.len() || end + 16 > answer.len() {
        return None;
    }
    answer[..end].copy_from_slice(&question[..end]);
    // An answer, and nothing went wrong. One question, one answer, and nothing more.
    // Asked for an address of the longer kind, there is none.
    let has_one = kind == 1;
    answer[2..12].copy_from_slice(&[0x81, 0x80, 0, 1, 0, has_one as u8, 0, 0, 0, 0]);
    if !has_one {
        return Some(end);
    }
    // The name again (it stands at 12), an address, good for a minute, of four bytes.
    answer[end..end + 12].copy_from_slice(&[0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4]);
    answer[end + 12..end + 16].copy_from_slice(&SETUP_ADDRESS);
    Some(end + 16)
}

/// Keeps a network running: it moves what arrives and what leaves.
#[embassy_executor::task(pool_size = 2)]
async fn network(mut runner: Runner<'static, Interface>) {
    runner.run().await
}
