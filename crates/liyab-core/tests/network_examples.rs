//! What the network examples say on the air, held against the standards, on this computer.
//!
//! A phone that joins the setup network of `wifi_portal.rs` asks for an address (DHCP), for a
//! name (DNS) and for a page, and a browser opens a WebSocket with a key (RFC 6455). None of that
//! can be seen by building the examples for a chip. The functions that read and write those
//! messages are plain Rust and touch no radio, so they are cut out of the examples as they stand,
//! put into a program for this computer with what they are asked, and run.

use std::path::Path;
use std::process::Command;

const PORTAL: &str = include_str!("../examples-for-boards/esp/wifi_portal.rs");
const SOCKET: &str = include_str!("../examples-for-boards/esp/web_socket.rs");

/// One item of a program, from the line it begins on to the brace that ends it.
fn cut<'a>(program: &'a str, begins: &str) -> &'a str {
    let from = program.find(&format!("\n{begins}")).unwrap_or_else(|| panic!("`{begins}` is not in the example")) + 1;
    let long = program[from..].find("\n}\n").expect("it ends with a brace of its own") + 3;
    &program[from..from + long]
}

/// As much of `heapless` as the functions use, over the lists of the computer.
const HEAPLESS: &str = r#"
mod small {
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct String<const N: usize>(std::string::String);
    impl<const N: usize> String<N> {
        pub fn new() -> Self { Self(std::string::String::new()) }
        pub fn push(&mut self, letter: char) -> Result<(), ()> {
            if self.0.len() + letter.len_utf8() > N { return Err(()); }
            self.0.push(letter);
            Ok(())
        }
        pub fn push_str(&mut self, text: &str) -> Result<(), ()> {
            if self.0.len() + text.len() > N { return Err(()); }
            self.0.push_str(text);
            Ok(())
        }
        pub fn from_utf8(bytes: Vec<u8, N>) -> Result<Self, ()> {
            std::string::String::from_utf8(bytes.0).map(Self).map_err(|_| ())
        }
    }
    impl<const N: usize> std::fmt::Write for String<N> {
        fn write_str(&mut self, text: &str) -> std::fmt::Result { self.push_str(text).map_err(|_| std::fmt::Error) }
    }
    impl<const N: usize> std::ops::Deref for String<N> {
        type Target = str;
        fn deref(&self) -> &str { &self.0 }
    }
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Vec<T, const N: usize>(std::vec::Vec<T>);
    impl<T, const N: usize> Vec<T, N> {
        pub fn new() -> Self { Self(std::vec::Vec::new()) }
        pub fn push(&mut self, one: T) -> Result<(), T> {
            if self.0.len() == N { return Err(one); }
            self.0.push(one);
            Ok(())
        }
        pub fn is_full(&self) -> bool { self.0.len() == N }
        pub fn remove(&mut self, at: usize) -> T { self.0.remove(at) }
    }
    impl<T, const N: usize> std::ops::Deref for Vec<T, N> {
        type Target = [T];
        fn deref(&self) -> &[T] { &self.0 }
    }
}
use small::{String, Vec};
use std::fmt::Write;
"#;

const ASKED: &str = r##"
fn text<const N: usize>(words: &str) -> String<N> {
    let mut made = String::new();
    made.push_str(words).unwrap();
    made
}

/// Numbers that look like chance and are the same every time.
fn chance(state: &mut u64) -> u8 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (*state >> 40) as u8
}

#[test]
fn the_key_of_a_browser_gets_the_answer_of_the_standard() {
    // RFC 6455, section 1.3.
    assert_eq!(&*accept_key("dGhlIHNhbXBsZSBub25jZQ=="), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    // FIPS 180, the two-block message.
    let hash = sha1(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq");
    assert_eq!(hash[..8], [0x84, 0x98, 0x3E, 0x44, 0x1C, 0x3B, 0xD2, 0x6E]);
    assert_eq!(hash[12..], [0xF9, 0x51, 0x29, 0xE5, 0xE5, 0x46, 0x70, 0xF1]);
}

#[test]
fn a_frame_is_read_when_all_of_it_is_there() {
    // RFC 6455, section 5.7: a masked "Hello".
    let hello = [0x81, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58];
    for long in 0..hello.len() {
        assert_eq!(first_frame(&mut hello[..long].to_vec()), None, "{long} bytes of it");
    }
    let mut twice = [hello, hello].concat();
    assert_eq!(first_frame(&mut twice), Some((1, 6, 11)));
    assert_eq!(&twice[6..11], b"Hello");
    assert_eq!(first_frame(&mut twice[11..]), Some((1, 6, 11)));
    assert_eq!(&twice[17..], b"Hello");
    // An unmasked one, and one with nothing in it: the end of a connection.
    assert_eq!(first_frame(&mut [0x81, 0x02, b'h', b'i']), Some((1, 2, 4)));
    assert_eq!(first_frame(&mut [0x88, 0x80, 1, 2, 3, 4]), Some((8, 6, 6)));
    // A long one is not read here.
    assert_eq!(first_frame(&mut [0x81, 0xFE, 0, 200, 1, 2, 3, 4]), None);
}

#[test]
fn a_header_is_found_whatever_its_letters() {
    let request = "GET /live HTTP/1.1\r\nHost: 192.168.1.5\r\nsec-websocket-KEY:  abc== \r\n\r\n";
    assert_eq!(header(request, "sec-websocket-key"), Some("abc=="));
    assert_eq!(header(request, "origin"), None);
}

#[test]
fn a_form_is_read_as_a_browser_writes_it() {
    let form = "name=Caf%C3%A9%20%26%20net&password=a%2Bb+c%26%3D%25";
    let name: String<32> = field(form, "name");
    let password: String<64> = field(form, "password");
    assert_eq!((&*name, &*password), ("Caf\u{e9} & net", "a+b c&=%"));
    let nothing: String<64> = field("name=Home&password=", "password");
    assert_eq!(&*nothing, "");
    // Longer than there is room for, and half a letter: never a stop.
    let _: String<4> = field("name=%C3%A9%C3%A9%C3", "name");
    let _: String<8> = field("name=%", "name");
}

#[test]
fn the_networks_are_json_whatever_they_are_called() {
    let networks = [
        Heard { name: text("Home"), strength: -48, open: false },
        Heard { name: text("a \"b\" \\ c"), strength: -80, open: true },
    ];
    let mut made = String::new();
    write_networks(&networks, &mut made);
    assert_eq!(
        &*made,
        r#"[{"name": "Home", "strength": -48, "open": false}, {"name": "a \"b\" \\ c", "strength": -80, "open": true}]"#
    );
    let mut none = String::new();
    write_networks(&[], &mut none);
    assert_eq!(&*none, "[]");
}

/// A request for an address as a phone sends it.
fn request(kind: u8, guest: u8, asked: Option<[u8; 4]>) -> std::vec::Vec<u8> {
    let mut bytes = vec![0u8; 240];
    bytes[..4].copy_from_slice(&[1, 1, 6, 0]);
    bytes[4..8].copy_from_slice(&[9, 8, 7, 6]);
    bytes[28..34].copy_from_slice(&[2, 0, 0, 0, 0, guest]);
    bytes[236..240].copy_from_slice(&[99, 130, 83, 99]);
    bytes.extend([53, 1, kind]);
    if let Some(asked) = asked {
        bytes.extend([50, 4]);
        bytes.extend(asked);
    }
    bytes.extend([55, 3, 1, 3, 6, 255]);
    bytes.resize(300, 0);
    bytes
}

#[test]
fn a_phone_gets_an_address_and_keeps_it() {
    let mut guests = Vec::new();
    let mut reply = [0u8; 300];
    // "Who has an address?" An offer.
    assert!(give_address(&request(1, 1, None), &mut reply, &mut guests));
    assert_eq!((reply[0], &reply[4..8], &reply[16..20]), (2, &[9, 8, 7, 6][..], &[192, 168, 4, 10][..]));
    assert_eq!(option(&reply, 53), Some(&[2][..]));
    assert_eq!(option(&reply, 54), Some(&SETUP_ADDRESS[..]));
    assert_eq!(option(&reply, 1), Some(&[255, 255, 255, 0][..]));
    assert_eq!(option(&reply, 3), Some(&SETUP_ADDRESS[..]));
    assert_eq!(option(&reply, 6), Some(&SETUP_ADDRESS[..]));
    assert_eq!(option(&reply, 51), Some(&[0, 0, 14, 16][..]));
    // "I take that one." A yes.
    assert!(give_address(&request(3, 1, Some([192, 168, 4, 10])), &mut reply, &mut guests));
    assert_eq!(option(&reply, 53), Some(&[5][..]));
    assert_eq!(&reply[28..34], &[2, 0, 0, 0, 0, 1]);
    // Another phone gets another, and the first one keeps its own.
    assert!(give_address(&request(1, 2, None), &mut reply, &mut guests));
    assert_eq!(reply[19], 11);
    assert!(give_address(&request(1, 1, None), &mut reply, &mut guests));
    assert_eq!(reply[19], 10);
    // The address it had at home is none of this network.
    assert!(give_address(&request(3, 1, Some([10, 0, 0, 7])), &mut reply, &mut guests));
    assert_eq!((option(&reply, 53), &reply[16..20]), (Some(&[6][..]), &[0, 0, 0, 0][..]));
    // The ninth guest takes the place of the first.
    for guest in 3..=9 {
        assert!(give_address(&request(1, guest, None), &mut reply, &mut guests));
        assert!((10..18).contains(&reply[19]), "guest {guest}: {}", reply[19]);
    }
    // A phone that leaves wants no answer.
    assert!(!give_address(&request(7, 1, None), &mut reply, &mut guests));
}

#[test]
fn every_name_is_this_board() {
    let mut question = vec![0xAB, 0xCD, 1, 0, 0, 1, 0, 0, 0, 0, 0, 1];
    question.extend(b"\x07captive\x05apple\x03com\x00");
    question.extend([0, 1, 0, 1]);
    let end = question.len();
    // What an Android phone puts behind it is not sent back.
    question.extend([0, 0, 41, 5, 0, 0, 0, 0, 0, 0, 0]);
    let mut answer = [0u8; 272];
    let long = answer_name(&question, &mut answer).unwrap();
    assert_eq!(long, end + 16);
    assert_eq!(answer[..12], [0xAB, 0xCD, 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0]);
    assert_eq!(answer[12..end], question[12..end]);
    assert_eq!(answer[end..long], [0xC0, 12, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 192, 168, 4, 1]);
    // An address of the longer kind: there is none, and that is an answer too.
    question[end - 3] = 28;
    assert_eq!(answer_name(&question, &mut answer), Some(end));
    assert_eq!(answer[6..8], [0, 0]);
    // An answer is no question.
    question[2] = 0x81;
    assert_eq!(answer_name(&question, &mut answer), None);
}

/// Anybody near can send anything. Nothing of it may stop the board.
#[test]
fn nothing_that_comes_in_stops_the_board() {
    let mut state = 20_261_224;
    let mut guests = Vec::new();
    for _ in 0..200_000 {
        let long = chance(&mut state) as usize + chance(&mut state) as usize;
        let mut bytes: std::vec::Vec<u8> = (0..long).map(|_| chance(&mut state)).collect();
        let mut reply = [0u8; 300];
        let mut answer = [0u8; 272];
        if long >= 244 {
            bytes[0] = 1;
            bytes[236..240].copy_from_slice(&[99, 130, 83, 99]);
            if chance(&mut state) > 60 {
                bytes[240..243].copy_from_slice(&[53, 1, 1 + chance(&mut state) % 4]);
            }
        }
        let _ = give_address(&bytes, &mut reply, &mut guests);
        if long > 3 {
            bytes[2] &= 0x7F;
        }
        let _ = answer_name(&bytes, &mut answer);
        let _ = first_frame(&mut bytes);
        let words = std::string::String::from_utf8_lossy(&bytes).to_string();
        let _: String<16> = field(&words, "name");
        let _ = header(&words, "host");
    }
}
"##;

#[test]
fn what_the_network_examples_say_is_what_a_phone_expects() {
    let mut program = String::from("#![allow(dead_code)]\n");
    program.push_str(HEAPLESS);
    program.push_str("const SETUP_ADDRESS: [u8; 4] = [192, 168, 4, 1];\n");
    assert!(PORTAL.contains("const SETUP_ADDRESS: [u8; 4] = [192, 168, 4, 1];"));
    for (example, begins) in [
        (PORTAL, "struct Heard {"),
        (PORTAL, "fn write_networks("),
        (PORTAL, "fn write_quoted("),
        (PORTAL, "fn field<"),
        (PORTAL, "fn give_address("),
        (PORTAL, "fn option("),
        (PORTAL, "fn answer_name("),
        (SOCKET, "fn first_frame("),
        (SOCKET, "fn accept_key("),
        (SOCKET, "fn sha1("),
        (SOCKET, "fn base64("),
        (SOCKET, "fn header<"),
    ] {
        program.push_str(cut(example, begins));
        program.push('\n');
    }
    program.push_str(ASKED);

    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scratch/tests")
        .join(format!("network-examples-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("asked.rs");
    std::fs::write(&file, &program).unwrap();
    let built = folder.join(if cfg!(windows) { "asked.exe" } else { "asked" });
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let compiled = Command::new(rustc)
        .args(["--edition", "2024", "--test", "-O", "-o"])
        .arg(&built)
        .arg(&file)
        .output()
        .expect("rustc runs, since it built this test");
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    let ran = Command::new(&built).output().unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success(), "{said}{}", String::from_utf8_lossy(&ran.stderr));
    assert!(said.contains("8 passed"), "{said}");
    let _ = std::fs::remove_dir_all(&folder);
}
