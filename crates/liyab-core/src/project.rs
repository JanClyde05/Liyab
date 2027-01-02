//! The project around a sketch, which the student does not have to write.
//!
//! "Manual cargo building something for microcontrollers are super difficult" (the owner).
//! What makes it so is in this file, as plain text that anybody can read: the five files a
//! program for a chip wants before it builds, each with the pinned versions and the flags
//! that were found to work (`docs/RESEARCH.md`, section 2).
//!
//! A sketch is one file of ordinary Rust. Liyab reads which crates it names and writes the
//! project that has them, in a folder of its own, then builds there. Nothing is hidden for
//! good: the folder is a normal Cargo project, and "Show the project Liyab wrote" in Tools
//! opens it: the step from Liyab to working without it.

use crate::boards::{pin_number, Board, Family, PinKind};
use crate::data::Files;
use crate::paths::{package_name, Paths};
use crate::toolchain::Found;
use std::path::PathBuf;

/// The set of crates for the ESP32 family that builds with Rust 1.95. One name, so that
/// what the compiler keeps is shared by every sketch that uses the set.
pub const ESP_PACK: &str = "esp-2026-11";

/// The set of crates for the RP2040 that was built together, on 13 December 2026.
pub const RP_PACK: &str = "rp-2026-12";
/// The set of versions the sketches for an STM32 are built with.
pub const STM_PACK: &str = "stm-2026-12";

/// A project that is written and ready to build.
#[derive(Clone, Debug)]
pub struct Project {
    pub dir: PathBuf,
    /// The copy of the sketch that is compiled.
    pub main_rs: PathBuf,
    pub target_dir: PathBuf,
    /// Where the finished program will be.
    pub elf: PathBuf,
    pub package: String,
    /// The toolchain to build with, as rustup names it: the board's channel (`stable`,
    /// `esp`) for the person's own Rust, the full name for Liyab's own.
    pub channel: String,
    /// Folders that must be on the path while building.
    pub path_first: Vec<PathBuf>,
    /// The rustup home to use, when the toolchain is one Liyab keeps for itself.
    pub rustup_home: Option<PathBuf>,
    /// Liyab's own cargo and the home it keeps its crates in, when the toolchain is
    /// Liyab's own. Otherwise the person's cargo builds, with the person's crates.
    pub cargo: Option<PathBuf>,
    pub cargo_home: Option<PathBuf>,
    /// More of the environment the build needs: the linker of a host that links by itself.
    pub env: Vec<(String, String)>,
    /// The files as they were written, for whoever wants to see them.
    pub files: Vec<(String, String)>,
}

/// The variable cargo reads the linker of one target from: `CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER`.
pub fn linker_variable(target: &str) -> String {
    format!(
        "CARGO_TARGET_{}_LINKER",
        target.to_ascii_uppercase().replace(['-', '.'], "_")
    )
}

/// The set of crates a board's sketches are built with.
pub fn pack_of(board: &Board) -> Option<&'static str> {
    match board.family {
        Family::EspRiscv | Family::EspXtensa => Some(ESP_PACK),
        Family::Rp => Some(RP_PACK),
        Family::Stm32 => Some(STM_PACK),
        _ => None,
    }
}

/// Where the compiled crates of the board are kept, as `write` names the folder.
pub fn target_dir_for(paths: &Paths, board: &Board) -> Option<PathBuf> {
    let pack = pack_of(board)?;
    Some(paths.target_dir(&format!("{pack}-{}", board.id)))
}

/// Whether the sketch names a crate: `esp_radio::wifi`, `use esp_radio`, not `my_esp_radio`.
pub fn names(source: &str, krate: &str) -> bool {
    let bytes = source.as_bytes();
    let mut from = 0;
    while let Some(at) = source[from..].find(krate) {
        let start = from + at;
        let end = start + krate.len();
        let before = start.checked_sub(1).map(|index| bytes[index]);
        let after = bytes.get(end).copied();
        let part_of_a_word = |byte: Option<u8>| {
            byte.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        };
        if !part_of_a_word(before) && !part_of_a_word(after) && !in_a_comment(source, start) {
            return true;
        }
        from = end;
    }
    false
}

/// Whether a place in the text is after `//` on its line. Good enough for `use` lines.
fn in_a_comment(source: &str, at: usize) -> bool {
    let line_start = source[..at].rfind('\n').map(|index| index + 1).unwrap_or(0);
    source[line_start..at].contains("//")
}

fn features(list: &[&str]) -> String {
    list.iter()
        .map(|feature| format!("\"{feature}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The library shelf is also the source of truth for generated manifests. The
/// sketch carries its selection as ordinary source, not state in one user's IDE.
#[derive(Clone, Copy, Debug)]
pub struct Library {
    pub name: &'static str,
    pub version: &'static str,
    /// The features of the crate that a sketch needs. Everything else is left off, so that
    /// nothing is brought in that wants the standard library.
    pub features: &'static [&'static str],
    pub blurb: &'static str,
    /// A usable line for the body of main. Type checked by `liyab-check libraries`.
    pub sample: &'static str,
}

pub const LIBRARIES: &[Library] = &[
    Library {
        name: "heapless",
        version: "0.9.4",
        features: &[],
        blurb: "Fixed-size strings and queues in RAM.",
        sample: "let mut samples = heapless::Vec::<u16, 16>::new(); let _ = samples.push(42);",
    },
    Library {
        name: "embedded-hal",
        version: "1.0.0",
        features: &[],
        blurb: "Shared pin, SPI, delay and I2C traits.",
        sample: "let _state = embedded_hal::digital::PinState::High;",
    },
    Library {
        name: "embedded-io",
        version: "0.7.1",
        features: &[],
        blurb: "Read and write byte streams.",
        sample: "let _kind = embedded_io::ErrorKind::TimedOut;",
    },
    Library {
        name: "micromath",
        version: "2.1.0",
        features: &[],
        blurb: "Small floating-point approximations.",
        sample: "let _root = micromath::F32Ext::sqrt(2.0_f32);",
    },
    Library {
        name: "embedded-graphics",
        version: "0.8.1",
        features: &[],
        blurb: "Graphics, fonts and shapes for displays.",
        sample: "let _origin = embedded_graphics::geometry::Point::new(4, 8);",
    },
    Library {
        name: "ssd1306",
        version: "0.10.0",
        features: &["graphics"],
        blurb: "Driver for monochrome OLED screens.",
        sample: "let _size = ssd1306::size::DisplaySize128x64;",
    },
    Library {
        name: "bme280",
        version: "0.5.1",
        features: &["sync"],
        blurb: "Temperature, humidity and pressure.",
        sample: "fn celsius<E>(reading: &bme280::Measurements<E>) -> f32 { reading.temperature } let _temperature = celsius::<()>;",
    },
    Library {
        name: "byteorder",
        version: "1.5.0",
        features: &[],
        blurb: "Pack integers into radio messages.",
        sample: "use byteorder::ByteOrder; let _n = byteorder::BigEndian::read_u16(&[0x01, 0x02]);",
    },
    Library {
        name: "nb",
        version: "1.1.0",
        features: &[],
        blurb: "Nonblocking calls and WouldBlock.",
        sample: "let _busy = nb::Error::<()>::WouldBlock;",
    },
    Library {
        name: "embedded-hal-bus",
        version: "0.3.0",
        features: &[],
        blurb: "One bus, shared by several drivers.",
        sample: "let bus = core::cell::RefCell::new(()); let _one = embedded_hal_bus::i2c::RefCellDevice::new(&bus);",
    },
    Library {
        name: "serde",
        version: "1.0.230",
        features: &["derive"],
        blurb: "Structs into data, and data back.",
        sample: "#[derive(serde::Serialize, serde::Deserialize)] struct Reading { degrees: f32 } let _reading = Reading { degrees: 21.5 };",
    },
    Library {
        name: "postcard",
        version: "1.2.0",
        features: &[],
        blurb: "A struct as a few bytes, to send.",
        sample: "let mut room = [0_u8; 8]; let _bytes = postcard::to_slice(&21.5_f32, &mut room);",
    },
    Library {
        name: "portable-atomic",
        version: "1.15.0",
        features: &[],
        blurb: "Every step on an atomic, on every chip.",
        sample: "use portable_atomic::{AtomicU32, Ordering}; static PRESSES: AtomicU32 = AtomicU32::new(0); let _before = PRESSES.fetch_add(1, Ordering::Relaxed);",
    },
];

/// A crate that a sketch gets by naming it, and that needs no card on the shelf: how the
/// sketch writes it, and the line of `Cargo.toml`.
type Named = (&'static str, &'static str);

const EMBASSY_FUTURES: Named = ("embassy_futures", "embassy-futures = \"0.1.2\"");
const EMBASSY_SYNC: Named = ("embassy_sync", "embassy-sync = \"0.8.0\"");
const EMBASSY_HAL: Named = ("embassy_embedded_hal", "embassy-embedded-hal = \"0.6.0\"");
const STATIC_CELL: Named = ("static_cell", "static_cell = \"2.1.1\"");
const CRITICAL_SECTION: Named = ("critical_section", "critical-section = \"1.2.0\"");
const HAL_ASYNC: Named = ("embedded_hal_async", "embedded-hal-async = \"1.0.0\"");
const IO_ASYNC: Named = ("embedded_io_async", "embedded-io-async = \"0.7.0\"");
const PANIC_HALT: Named = ("panic_halt", "panic-halt = \"1.0\"");
/// The tasks of Embassy on an ARM Cortex-M, the processor of the RP2040 and the STM32.
const CORTEX_TASKS: Named = (
    "embassy_executor",
    "embassy-executor = { version = \"0.10.0\", features = [\"platform-cortex-m\", \"executor-thread\", \"executor-interrupt\"] }",
);

/// The crates a sketch for each family gets by naming them. A note of Lia's may use any of
/// these on any board: until 22 December 2026 `critical_section` was there for an ESP32
/// only, and `static_cell` there only beside a task.
const ESP_NAMED: &[Named] = &[
    EMBASSY_FUTURES,
    EMBASSY_SYNC,
    EMBASSY_HAL,
    STATIC_CELL,
    CRITICAL_SECTION,
    HAL_ASYNC,
    IO_ASYNC,
];
const RP_NAMED: &[Named] = &[
    PANIC_HALT,
    EMBASSY_FUTURES,
    EMBASSY_SYNC,
    EMBASSY_HAL,
    ("embassy_usb", "embassy-usb = { version = \"=0.6.0\", default-features = false }"),
    ("smart_leds", "smart-leds = \"0.4.0\""),
    STATIC_CELL,
    CRITICAL_SECTION,
    HAL_ASYNC,
    IO_ASYNC,
];
const STM_NAMED: &[Named] = &[
    PANIC_HALT,
    CORTEX_TASKS,
    EMBASSY_FUTURES,
    EMBASSY_SYNC,
    EMBASSY_HAL,
    STATIC_CELL,
    CRITICAL_SECTION,
    HAL_ASYNC,
    IO_ASYNC,
];

/// Every crate a sketch for a board of this set gets by naming it, in its own spelling.
pub fn named_crates(pack: &str) -> impl Iterator<Item = &'static str> {
    let list = match pack {
        ESP_PACK => ESP_NAMED,
        RP_PACK => RP_NAMED,
        STM_PACK => STM_NAMED,
        _ => &[],
    };
    list.iter().map(|(symbol, _)| *symbol)
}

/// Adds a line of `Cargo.toml` for a crate that has none yet.
fn declare(deps: &mut Vec<String>, line: String) {
    let crate_of = |line: &str| line.split([' ', '=']).next().map(str::to_string);
    if !deps.iter().any(|dep| crate_of(dep) == crate_of(&line)) {
        deps.push(line);
    }
}

/// The crates a sketch names beside those its chip always has: the ones Liyab knows by
/// name, then the ones on the shelf.
fn declare_named(deps: &mut Vec<String>, source: &str, pack: &str, list: &[Named]) {
    for (symbol, line) in list {
        if names(source, symbol) {
            declare(deps, line.to_string());
        }
    }
    for library in LIBRARIES.iter().filter(|library| library.selected(source)) {
        declare(deps, library.line(pack));
    }
}

impl Library {
    pub fn symbol(self) -> String {
        self.name.replace('-', "_")
    }

    /// The features for a set of crates: those of every board, and what the processors of
    /// the set need.
    ///
    /// The ESP32-C3 and the RP2040 have no instruction that reads a number, changes it and
    /// writes it back in one step, so a queue between an interrupt and the program borrows
    /// that step from the crate `portable-atomic`. On an ESP32 the crate of the chip has
    /// already said how it is done (`unsafe-assume-single-core`), and saying it a second
    /// way does not compile. On an RP2040 it is a critical section, which holds for both
    /// of its processors. An STM32 has the instruction.
    fn features_for(self, pack: &str) -> Vec<&'static str> {
        let mut wanted = self.features.to_vec();
        match (self.name, pack) {
            ("heapless", ESP_PACK) => wanted.push("portable-atomic"),
            ("heapless", RP_PACK) => wanted.push("portable-atomic-critical-section"),
            ("portable-atomic", RP_PACK) => wanted.push("critical-section"),
            _ => {}
        }
        wanted
    }

    /// The line of `Cargo.toml` that brings the crate in.
    fn line(self, pack: &str) -> String {
        let wanted = self.features_for(pack);
        let wanted = if wanted.is_empty() {
            String::new()
        } else {
            format!(", features = [{}]", features(&wanted))
        };
        format!(
            "{} = {{ version = \"={}\", default-features = false{wanted} }}",
            self.name, self.version
        )
    }

    pub fn selected(self, sketch: &str) -> bool {
        names(sketch, &self.symbol())
    }
    fn import(self) -> String {
        format!("use {} as _; // added by Liyab", self.symbol())
    }
    /// The line as it was written before the kit came to be called the Liyab libraries:
    /// a crate from this list is not one of those. A sketch that still has the old line
    /// is treated as one with the new.
    fn import_before(self) -> String {
        format!("use {} as _; // Liyab library", self.symbol())
    }
    pub fn added(self, sketch: &str) -> bool {
        let (import, before) = (self.import(), self.import_before());
        sketch.lines().any(|line| line == import || line == before)
    }

    /// Only the exact line that Liyab added may be removed. A hand-written
    /// reference still counts as a dependency even with the generated line gone.
    pub fn toggle(self, sketch: &str) -> String {
        let import = self.import();
        if self.added(sketch) {
            let before = self.import_before();
            return sketch
                .split_inclusive('\n')
                .filter(|s| {
                    let line = s.trim_end_matches(['\r', '\n']);
                    line != import && line != before
                })
                .collect();
        }
        if self.selected(sketch) {
            return sketch.to_owned();
        }
        // Keep inner crate attributes and documentation ahead of all imports.
        // The sketch is read where there is room for it (`room`). One that is not read
        // there is gone through by its lines, as one that is not Rust at the moment is.
        let offset = crate::room::read(sketch, |file| {
            file.items.first().map(|i| {
                use syn::spanned::Spanned;
                sketch
                    .split_inclusive('\n')
                    .take(i.span().start().line.saturating_sub(1))
                    .map(str::len)
                    .sum::<usize>()
            })
        })
        .flatten()
        .unwrap_or_else(|| {
            sketch
                .split_inclusive('\n')
                .take_while(|line| {
                    let s = line.trim_start();
                    s.starts_with("//") || s.starts_with("#!") || s.is_empty()
                })
                .map(str::len)
                .sum()
        });
        let (a, b) = sketch.split_at(offset);
        let nl = if sketch.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let separator = if a.is_empty() || a.ends_with('\n') {
            ""
        } else {
            nl
        };
        format!("{a}{separator}{import}{nl}{b}")
    }
}

/// The four crates every program for a chip of the ESP32 family stands on. The sketch and
/// the kit beside it name them in the same words, so that they are compiled once.
fn esp_base(chip: &str) -> Vec<String> {
    vec![
        format!(
            "esp-hal = {{ version = \"=1.2.3\", features = [{}] }}",
            features(&[chip, "unstable", "log-04"])
        ),
        format!(
            "esp-bootloader-esp-idf = {{ version = \"=0.6.0\", features = [{}] }}",
            features(&[chip, "log-04"])
        ),
        format!(
            "esp-println = {{ version = \"=0.18.0\", features = [{}] }}",
            features(&[chip, "log-04"])
        ),
        format!(
            "esp-backtrace = {{ version = \"=0.20.0\", features = [{}] }}",
            features(&[chip, "panic-handler", "println"])
        ),
    ]
}

/// `Cargo.toml` for a sketch on a chip of the ESP32 family.
pub fn esp_manifest(package: &str, chip: &str, source: &str) -> String {
    let asynchronous = names(source, "embassy_executor")
        || names(source, "esp_rtos")
        || names(source, "embassy_time");
    let radio = names(source, "esp_radio");
    let heap = radio || names(source, "esp_alloc") || names(source, "alloc");
    let mut deps = Vec::new();

    deps.extend(esp_base(chip));
    deps.push("critical-section = \"1.2.0\"".to_string());
    deps.push("log = \"0.4.27\"".to_string());
    if uses_kit(source) {
        deps.push(KIT_DEPENDENCY.to_string());
    }

    if heap {
        deps.push(format!(
            "esp-alloc = {{ version = \"=0.11.0\", features = [{}] }}",
            features(&[chip])
        ));
    }
    if asynchronous || radio {
        let mut rtos = vec![chip, "embassy", "log-04"];
        if radio {
            rtos.push("esp-radio");
        }
        if heap {
            rtos.push("esp-alloc");
        }
        deps.push(format!(
            "esp-rtos = {{ version = \"=0.4.0\", features = [{}] }}",
            features(&rtos)
        ));
        deps.push("embassy-executor = \"0.10.0\"".to_string());
        deps.push("embassy-time = \"0.5.0\"".to_string());
        deps.push("static_cell = \"2.1.1\"".to_string());
    }
    if radio {
        let mut wanted = vec![chip, "unstable", "esp-alloc", "log-04"];
        let wifi = names(source, "wifi") || names(source, "esp_now");
        if wifi {
            wanted.push("wifi");
        }
        if names(source, "esp_now") {
            wanted.push("esp-now");
        }
        if names(source, "ble") {
            wanted.push("ble");
            if wifi {
                wanted.push("coex");
            }
        }
        deps.push(format!(
            "esp-radio = {{ version = \"=1.0.0-beta.1\", features = [{}] }}",
            features(&wanted)
        ));
        deps.push("embedded-io = \"0.7.1\"".to_string());
        deps.push("embedded-io-async = \"0.7.0\"".to_string());
    }
    if names(source, "embassy_net") {
        deps.push(format!(
            "embassy-net = {{ version = \"0.9.1\", features = [{}] }}",
            features(&["tcp", "udp", "dhcpv4", "dns", "medium-ethernet"])
        ));
    }
    if names(source, "reqwless") {
        deps.push("reqwless = { version = \"0.14.0\", default-features = false }".to_string());
    }
    if names(source, "trouble_host") {
        deps.push(format!(
            "trouble-host = {{ version = \"0.7.0\", features = [{}] }}",
            features(&["default-packet-pool-mtu-255", "derive", "scan"])
        ));
    }
    if names(source, "bt_hci") {
        deps.push("bt-hci = \"0.9.0\"".to_string());
    }
    declare_named(&mut deps, source, ESP_PACK, ESP_NAMED);

    // The chips with an Xtensa processor. The others are RISC-V.
    let xtensa = matches!(chip, "esp32" | "esp32s2" | "esp32s3");
    let one_unit = if xtensa { XTENSA_ONE_UNIT } else { "" };

    format!(
        r#"# Written by Liyab for this sketch. It is a normal Cargo project: `cargo build --release`
# builds it without Liyab. The versions are a set that was built together; change one and
# the others may no longer fit.

[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"

[[bin]]
name = "{package}"
path = "src/main.rs"
test = false
bench = false

[dependencies]
{deps}

# A chip has little room and no time to waste, so even the first build is optimized for
# size. Linking is kept quick: a student presses Verify many times an hour.
[profile.release]
opt-level = "s"
lto = false
codegen-units = 16
debug = 2
incremental = false
{one_unit}
# This project stands alone, wherever its folder is: a Cargo.toml in a folder above it is
# not its workspace.
[workspace]
"#,
        deps = deps.join("\n")
    )
}

/// What a sketch for an Xtensa chip needs besides. Found by trying, on 12 December 2026: the
/// `esp` toolchain 1.95.0.0 (LLVM 21.1.3) with `opt-level = "s"` and sixteen units refuses
/// the start-up code of `xtensa-lx-rt` 0.23.0 with "invalid operand for instruction: rsr a3,
/// LBEG". The same file assembles when the crate is one unit, which is also what
/// Espressif's own template sets.
const XTENSA_ONE_UNIT: &str = r#"
# On this processor every crate the sketch stands on is compiled as one unit. Cut into
# several, the `esp` compiler refuses the start-up code written in assembly.
[profile.release.package."*"]
codegen-units = 1
"#;

/// `.cargo/config.toml`: which processor to build for, and the one flag it wants.
pub fn esp_config(board: &Board) -> String {
    match board.family {
        Family::EspXtensa => format!(
            r#"[build]
target = "{target}"
# The chip's own start-up code is used, not the C compiler's.
rustflags = ["-C", "link-arg=-nostartfiles"]

[env]
ESP_LOG = "info"

# No ready-made standard library exists for this processor, so its core is built with the
# program. That is why the first build of a board takes minutes.
[unstable]
build-std = ["core", "alloc"]
"#,
            target = board.target
        ),
        _ => format!(
            r#"[build]
target = "{target}"
# Lets a crash say where it happened.
rustflags = ["-C", "force-frame-pointers"]

[env]
ESP_LOG = "info"
"#,
            target = board.target
        ),
    }
}

const ESP_BUILD_RS: &str = r#"// Tells the linker how the chip's memory is laid out. The script comes with esp-hal.
fn main() {
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}
"#;

// ---------------------------------------------------------------------------------------
// The kit: short words for a first program, written beside the sketch that uses them.
// ---------------------------------------------------------------------------------------

/// The kit as text. It is a crate of its own, called `liyab`, and a sketch that names it
/// gets a copy in a folder beside its `src`, with a `board.rs` for the board it is for.
pub(crate) const KIT_FILES: &[(&str, &str)] = &[
    ("lib.rs", include_str!("../kit/src/lib.rs")),
    ("parts.rs", include_str!("../kit/src/parts.rs")),
    ("serial.rs", include_str!("../kit/src/serial.rs")),
    ("soft_i2c.rs", include_str!("../kit/src/soft_i2c.rs")),
    ("esp.rs", include_str!("../kit/src/esp.rs")),
    ("rp.rs", include_str!("../kit/src/rp.rs")),
    ("stm.rs", include_str!("../kit/src/stm.rs")),
    ("host.rs", include_str!("../kit/src/host.rs")),
];

/// The licence of the kit, which is written beside it: the MIT License. The application
/// has another, which does not let it be sold. The libraries are compiled into every
/// program a student builds with them, so theirs is one that leaves that program the
/// student's own. The owner decided so on 14 December 2026.
const KIT_LICENCE: &str = include_str!("../kit/LICENSE");

/// The source of one file of the kit, by its name: `parts.rs`. The guide to the
/// libraries is read from these.
pub(crate) fn kit_source(name: &str) -> Option<&'static str> {
    KIT_FILES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, text)| *text)
}

const KIT_DEPENDENCY: &str = "liyab = { path = \"liyab\" }";

/// Whether a sketch is written with the kit: `use liyab::prelude::*;`, or any other path
/// into it. The name alone is not enough: a sketch may send a message to "liyab/kitchen"
/// and have nothing to do with the kit.
pub fn uses_kit(source: &str) -> bool {
    const PATH: &str = "liyab::";
    let mut from = 0;
    while let Some(at) = source[from..].find(PATH) {
        let start = from + at;
        let before = start.checked_sub(1).map(|index| source.as_bytes()[index]);
        let part_of_a_word =
            before.is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        if !part_of_a_word && !in_a_comment(source, start) {
            return true;
        }
        from = start + PATH.len();
    }
    false
}

// ---------------------------------------------------------------------------------------
// The Liyab libraries: the kit, as the list a student picks from
// ---------------------------------------------------------------------------------------

/// The one line at the top of a sketch that brings every Liyab library in.
pub const KIT_LINE: &str = "use liyab::prelude::*;";

/// One of the Liyab libraries, as the Libraries list shows it. Together they are the kit:
/// one crate, `liyab`, that comes with the application, and `KIT_LINE` brings all of it
/// in. This is the list a student reads to find what there is, each with the few lines
/// that use it. `liyab-check libraries` builds those lines for a board.
#[derive(Clone, Copy, Debug)]
pub struct KitLibrary {
    /// The heading it stands under in the list.
    pub group: &'static str,
    pub name: &'static str,
    /// The word a sketch names to use it.
    pub word: &'static str,
    /// What else shows that a sketch uses it, where it can be used without the word.
    signs: &'static [&'static str],
    pub blurb: &'static str,
    /// Other words a student may look for it by: what the part is sold as, what it does.
    also: &'static str,
    /// What joins it to the board.
    pub wires: &'static str,
    /// The example that shows it at work.
    pub example: &'static str,
    /// Lines for inside `main`, after `let mut board = Board::start();`.
    pub sample: &'static str,
}

impl KitLibrary {
    /// Whether a sketch uses it: the sketch is written with the kit, and names the word or
    /// does what the word is for.
    pub fn used(&self, sketch: &str) -> bool {
        uses_kit(sketch)
            && (names(sketch, self.word) || self.signs.iter().any(|sign| says(sketch, sign)))
    }

    /// The words that stand alone and are this library's own: `heard` is how a `Line` is
    /// got, so it is told of on the card of the typed lines. They are the signs that are
    /// the beginning of a call and not of a word asked of the board.
    pub(crate) fn words_that_stand_alone(&self) -> impl Iterator<Item = &'static str> {
        self.signs
            .iter()
            .filter(|sign| !sign.starts_with('.'))
            .filter_map(|sign| sign.strip_suffix('('))
    }

    /// Whether it is sold or spoken of under this word, in lower case: `sg90` for the
    /// servo.
    pub fn known_as(&self, word: &str) -> bool {
        self.also.split_whitespace().any(|other| other == word)
    }

    /// Whether a search finds it. The words searched for are in lower case already, and
    /// are looked for in its name, its word, what it is for and what else it is called.
    /// A search for nothing finds everything.
    pub fn found_by(&self, query: &str) -> bool {
        format!("{} {} {} {}", self.name, self.word, self.blurb, self.also)
            .to_ascii_lowercase()
            .contains(query)
    }
}

/// Whether a sketch has a piece of text outside a comment.
fn says(source: &str, text: &str) -> bool {
    let mut from = 0;
    while let Some(at) = source[from..].find(text) {
        let start = from + at;
        if !in_a_comment(source, start) {
            return true;
        }
        from = start + text.len();
    }
    false
}

/// The heading of the libraries that need nothing but the board.
pub const KIT_BOARD_GROUP: &str = "The board";

pub const KIT_LIBRARIES: &[KitLibrary] = &[
    KitLibrary {
        group: "The board",
        name: "The board",
        word: "Board",
        signs: &[],
        blurb: "Starts the chip. Its light and button.",
        also: "start led blink first",
        wires: "nothing to wire",
        example: "kit-blink",
        sample: concat!(
            "let mut board = Board::start();\n",
            "board.led.toggle();\n",
            "wait_ms(500);",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Pins",
        word: "Pin",
        signs: &[".output(", ".input(", ".input_pullup("],
        blurb: "A pin as an output or an input.",
        also: "gpio digital output input relay pir motion",
        wires: "any pin",
        example: "kit-relay",
        sample: concat!(
            "let mut relay = board.output(PIN_A);\n",
            "relay.high();\n",
            "let door = board.input_pullup(PIN_B);\n",
            "println!(\"door open: {}\", door.is_high());",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Light",
        word: "Light",
        signs: &[".led."],
        blurb: "The light on the board, or an LED.",
        also: "led lamp rgb colour color",
        wires: "one pin",
        example: "kit-own-led",
        sample: concat!(
            "let mut lamp = Light::at(board.pin(PIN_A));\n",
            "lamp.on();",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Button",
        word: "Button",
        signs: &[".button."],
        blurb: "Each press counted once.",
        also: "push switch press key",
        wires: "one pin, to ground",
        example: "kit-button",
        sample: concat!(
            "let mut button = Button::at(board.pin(PIN_A));\n",
            "if button.was_pressed() {\n",
            "    println!(\"pressed\");\n",
            "}",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Analog input",
        word: "Analog",
        signs: &[".analog("],
        blurb: "A voltage on a pin, in millivolts.",
        also: "adc potentiometer knob soil voltage kilo milvolts microvolts millivolts",
        wires: "one analog pin",
        example: "kit-knob",
        sample: concat!(
            "let mut knob = board.analog(ANALOG);\n",
            "println!(\"{} mV\", knob.milVolts());",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Dimming and speed",
        word: "Pwm",
        signs: &[".pwm("],
        blurb: "A pin that is on part of the time.",
        also: "pwm analog output analogwrite duty duty-cycle dim dimmer fade brightness brighter darker ledc hertz frequency",
        wires: "one pin",
        example: "kit-dim",
        sample: concat!(
            "let mut lamp = board.pwm(PIN_A);\n",
            "lamp.percent(30);",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Time and printing",
        word: "println!",
        signs: &[
            "wait_ms(", "wait_us(", "deep_sleep(", "milsec(", "microsec(", "micsec(", "millis(", "micros(",
            "dec(", "hex(", "bin(", "oct(",
        ],
        blurb: "Waiting, the time, lines of text.",
        also: "delay wait sleep deepsleep restart milsec microsec milliseconds microseconds millis micros print serial random calculator dec decimal hex hexadecimal bin binary oct octal",
        wires: "nothing to wire",
        example: "kit-hello",
        sample: concat!(
            "println!(\"up for {} ms\", milsec());\n",
            "wait_ms(1000);",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Every so often",
        word: "Every",
        signs: &[],
        blurb: "Two jobs at once, with no waiting.",
        also: "milsec millis timer interval multitask non-blocking without delay rhythm two things at once",
        wires: "nothing to wire",
        example: "kit-two-things",
        sample: concat!(
            "let mut blink = Every::ms(500);\n",
            "if blink.is_due() {\n",
            "    board.led.toggle();\n",
            "}",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Typed lines",
        word: "Line",
        signs: &["heard("],
        blurb: "What you type, heard by the board.",
        also: "serial read input type typed command send keyboard listen hear heard receive",
        wires: "nothing to wire",
        example: "kit-listen",
        sample: concat!(
            "if let Some(line) = heard() {\n",
            "    println!(\"you typed {}\", line);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "Serial port",
        word: "Serial",
        signs: &[".serial("],
        blurb: "A part that talks over two wires.",
        also: "uart usart rx tx baud softwareserial hc-05 hc-06 bluetooth sim800l gsm modem esp-01 module",
        wires: "RX and TX",
        example: "kit-serial",
        sample: concat!(
            "let mut module = board.serial(RX, TX, 9600);\n",
            "module.println(\"AT\");\n",
            "if let Some(line) = module.heard() {\n",
            "    println!(\"it says {}\", line);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "The board",
        name: "The bus",
        word: "I2c",
        signs: &[".i2c("],
        blurb: "Two wires that many parts share.",
        also: "i2c iic twi sda scl scan address wire",
        wires: "SDA and SCL",
        example: "kit-i2c-scan",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "for address in bus.scan() {\n",
            "    println!(\"a part answers at 0x{:02X}\", address);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Ultrasonic",
        word: "Ultrasonic",
        signs: &[],
        blurb: "Distance by sound (HC-SR04).",
        also: "sonar range hc-sr04 hcsr04",
        wires: "two pins",
        example: "kit-ultrasonic",
        sample: concat!(
            "let mut sonar = Ultrasonic::new(board.pin(PIN_A), board.pin(PIN_B));\n",
            "if let Some(distance) = sonar.distance_mm() {\n",
            "    println!(\"{} mm\", distance);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Dht",
        word: "Dht",
        signs: &[],
        blurb: "Temperature, humidity: DHT22.",
        also: "dht11 dht22 am2302 climate",
        wires: "one pin",
        example: "kit-dht22",
        sample: concat!(
            "let mut sensor = Dht::dht22(board.pin(PIN_A));\n",
            "if let Some(climate) = sensor.read() {\n",
            "    println!(\"{}\", climate);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Ds18b20",
        word: "Ds18b20",
        signs: &[],
        blurb: "Temperature from a sealed probe.",
        also: "onewire 1-wire waterproof",
        wires: "one pin",
        example: "kit-ds18b20",
        sample: concat!(
            "let mut probe = Ds18b20::new(board.pin(PIN_A));\n",
            "if let Some(temperature) = probe.read() {\n",
            "    println!(\"{} C\", temperature);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Bh1750",
        word: "Bh1750",
        signs: &[],
        blurb: "How bright it is, in lux.",
        also: "light brightness",
        wires: "SDA and SCL",
        example: "kit-bh1750",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut sensor = Bh1750::new(&bus);\n",
            "if let Some(lux) = sensor.lux() {\n",
            "    println!(\"{} lux\", lux);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Sht31",
        word: "Sht31",
        signs: &[],
        blurb: "Temperature and humidity.",
        also: "climate sht30",
        wires: "SDA and SCL",
        example: "kit-sht31",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut sensor = Sht31::new(&bus);\n",
            "if let Some(climate) = sensor.read() {\n",
            "    println!(\"{}\", climate);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Aht20",
        word: "Aht20",
        signs: &[],
        blurb: "Temperature and humidity.",
        also: "climate aht10 aht21",
        wires: "SDA and SCL",
        example: "kit-aht20",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut sensor = Aht20::new(&bus);\n",
            "if let Some(climate) = sensor.read() {\n",
            "    println!(\"{}\", climate);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Bme280",
        word: "Bme280",
        signs: &[],
        blurb: "Temperature, humidity, pressure.",
        also: "bmp280 weather barometer altitude climate",
        wires: "SDA and SCL",
        example: "kit-bme280",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "if let Some(mut sensor) = Bme280::new(&bus) {\n",
            "    if let Some(weather) = sensor.read() {\n",
            "        println!(\"{} hPa\", weather.pressure / 100);\n",
            "    }\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Lm75",
        word: "Lm75",
        signs: &[],
        blurb: "Temperature, to half a degree.",
        also: "lm75a thermometer",
        wires: "SDA and SCL",
        example: "kit-lm75",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut sensor = Lm75::new(&bus);\n",
            "if let Some(temperature) = sensor.read() {\n",
            "    println!(\"{} C\", temperature);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Mpu6050",
        word: "Mpu6050",
        signs: &[],
        blurb: "Tilt and turning, on three axes.",
        also: "accelerometer gyroscope imu motion gy-521",
        wires: "SDA and SCL",
        example: "kit-mpu6050",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut sensor = Mpu6050::new(&bus);\n",
            "if let Some(motion) = sensor.read() {\n",
            "    println!(\"pull {:?}\", motion.pull);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Ds3231",
        word: "Ds3231",
        signs: &[],
        blurb: "The time and date, on a battery.",
        also: "rtc clock",
        wires: "SDA and SCL",
        example: "kit-clock",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut clock = Ds3231::new(&bus);\n",
            "if let Some(time) = clock.time() {\n",
            "    println!(\"{}\", time);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Gps",
        word: "Gps",
        signs: &[],
        blurb: "Where the board is, by satellite.",
        also: "neo-6m neo6m neo-7m neo-m8n nmea location position latitude longitude tracker satellite",
        wires: "RX and TX",
        example: "kit-gps",
        sample: concat!(
            "let mut gps = Gps::new(board.serial(RX, TX, 9600));\n",
            "if let Some(place) = gps.place() {\n",
            "    println!(\"{}\", place);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Hx711",
        word: "Hx711",
        signs: &[],
        blurb: "Weight, from a load cell.",
        also: "scale grams",
        wires: "two pins",
        example: "kit-hx711",
        sample: concat!(
            "let mut cell = Hx711::new(board.pin(PIN_A), board.pin(PIN_B));\n",
            "cell.tare();\n",
            "if let Some(counts) = cell.value() {\n",
            "    println!(\"{} counts\", counts);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "IrRemote",
        word: "IrRemote",
        signs: &[],
        blurb: "The buttons of an infrared remote.",
        also: "ir nec receiver vs1838",
        wires: "one pin",
        example: "kit-ir-remote",
        sample: concat!(
            "let mut remote = IrRemote::new(board.pin(PIN_A));\n",
            "if let Some(code) = remote.code(1000) {\n",
            "    println!(\"button {}\", code.command);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "RotaryEncoder",
        word: "RotaryEncoder",
        signs: &[],
        blurb: "A knob that turns without end.",
        also: "ky-040 dial",
        wires: "two pins",
        example: "kit-encoder",
        sample: concat!(
            "let mut knob = RotaryEncoder::new(board.pin(PIN_A), board.pin(PIN_B));\n",
            "if knob.poll() != 0 {\n",
            "    println!(\"at {}\", knob.position());\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Keypad",
        word: "Keypad",
        signs: &[],
        blurb: "Sixteen keys on eight pins.",
        also: "4x4 matrix numbers",
        wires: "eight pins",
        example: "kit-keypad",
        sample: concat!(
            "let mut keys = Keypad::new(\n",
            "    [board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)],\n",
            "    [board.pin(SCK), board.pin(MOSI), board.pin(MISO), board.pin(CS)],\n",
            ");\n",
            "println!(\"key {}\", keys.wait_for_key());",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Ads1115",
        word: "Ads1115",
        signs: &[],
        blurb: "Four voltages, to sixteen bits.",
        also: "adc analog converter milvolts microvolts millivolts",
        wires: "SDA and SCL",
        example: "kit-ads1115",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut converter = Ads1115::new(&bus);\n",
            "if let Some(millivolts) = converter.milVolts(0) {\n",
            "    println!(\"{} mV\", millivolts);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Sensors",
        name: "Ina219",
        word: "Ina219",
        signs: &[],
        blurb: "Voltage and current of a circuit.",
        also: "power meter amperes milliamps milamps microamps current milvolts microvolts",
        wires: "SDA and SCL",
        example: "kit-ina219",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut meter = Ina219::new(&bus);\n",
            "if let Some(milliamps) = meter.milAmps() {\n",
            "    println!(\"{} mA\", milliamps);\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Oled",
        word: "Oled",
        signs: &[],
        blurb: "Text and drawings on a small screen.",
        also: "display 128x64 0.96 ssd1306 picture drawing",
        wires: "SDA and SCL",
        example: "kit-oled",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "if let Some(mut screen) = Oled::new(&bus) {\n",
            "    screen.print(\"Liyab\");\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Lcd",
        word: "Lcd",
        signs: &[],
        blurb: "Text on 16 by 2 letters.",
        also: "display 1602 16x2 hd44780 screen",
        wires: "SDA and SCL",
        example: "kit-lcd",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "if let Some(mut screen) = Lcd::new(&bus) {\n",
            "    screen.print(\"Liyab\");\n",
            "}",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Tm1637",
        word: "Tm1637",
        signs: &[],
        blurb: "Four digits of seven segments.",
        also: "display clock numbers",
        wires: "two pins",
        example: "kit-tm1637",
        sample: concat!(
            "let mut display = Tm1637::new(board.pin(PIN_A), board.pin(PIN_B));\n",
            "display.show_number(1234);",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Max7219",
        word: "Max7219",
        signs: &[],
        blurb: "A square of 8 by 8 lights.",
        also: "matrix dot display 8x8",
        wires: "three pins",
        example: "kit-matrix",
        sample: concat!(
            "let mut lights = Max7219::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));\n",
            "lights.row(0, 0b0011_1100);",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Strip",
        word: "Strip",
        signs: &["rainbow("],
        blurb: "A row of colored lights on one wire.",
        also: "ws2812 ws2812b neopixel neopixels sk6812 led strip ring panel pixel pixels rgb addressable fastled rainbow",
        wires: "one pin",
        example: "kit-strip",
        sample: concat!(
            "let mut strip = Strip::new(board.pin(PIN_A), 8);\n",
            "strip.color(0, 0, 60, 0);\n",
            "strip.show();",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Buzzer",
        word: "Buzzer",
        signs: &[],
        blurb: "A tone of a pitch, for a time.",
        also: "sound beep piezo melody tune",
        wires: "one pin",
        example: "kit-buzzer",
        sample: concat!(
            "let mut buzzer = Buzzer::new(board.pin(PIN_A));\n",
            "buzzer.tone(440, 200);",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Servo",
        word: "Servo",
        signs: &[],
        blurb: "A hobby servo, turned to an angle.",
        also: "sg90 motor",
        wires: "one pin",
        example: "kit-servo",
        sample: concat!(
            "let mut servo = Servo::new(board.pin(PIN_A));\n",
            "servo.turn_to(90, 700);",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Motor",
        word: "Motor",
        signs: &[],
        blurb: "A DC motor: how fast, which way.",
        also: "dc-motor l298n l298 l9110s drv8833 tb6612 mx1508 h-bridge driver wheel robot car fan pump speed",
        wires: "two pins, to a driver",
        example: "kit-motor",
        sample: concat!(
            "let mut motor = Motor::new(board.pin(PIN_A), board.pin(PIN_B));\n",
            "motor.speed(60);\n",
            "wait_ms(2000);\n",
            "motor.stop();",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Stepper",
        word: "Stepper",
        signs: &[],
        blurb: "A stepper, turned by degrees.",
        also: "28byj-48 uln2003 motor",
        wires: "four pins",
        example: "kit-stepper",
        sample: concat!(
            "let mut motor = Stepper::new([board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C), board.pin(PIN_D)]);\n",
            "motor.turn(90);\n",
            "motor.release();",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "ShiftRegister",
        word: "ShiftRegister",
        signs: &[],
        blurb: "Eight outputs from three pins.",
        also: "74hc595 595 leds",
        wires: "three pins",
        example: "kit-shift-register",
        sample: concat!(
            "let mut outputs = ShiftRegister::new(board.pin(PIN_A), board.pin(PIN_B), board.pin(PIN_C));\n",
            "outputs.write(0b1010_1010);",
        ),
    },
    KitLibrary {
        group: "Displays, sound and motion",
        name: "Pcf8574",
        word: "Pcf8574",
        signs: &[],
        blurb: "Eight more pins over the bus.",
        also: "expander gpio pcf8574a",
        wires: "SDA and SCL",
        example: "kit-pcf8574",
        sample: concat!(
            "let bus = board.i2c(SDA, SCL);\n",
            "let mut pins = Pcf8574::new(&bus);\n",
            "if pins.write(0b1111_0000) {\n",
            "    println!(\"{:?}\", pins.read());\n",
            "}",
        ),
    },
];

/// One sketch with the lines of every Liyab library, each in a function of its own, so
/// that building it for a board checks all of them at once.
pub fn kit_samples_sketch() -> String {
    let mut sketch = String::from(concat!(
        "//! The lines of every Liyab library, as the Libraries list shows them.\n",
        "\n",
        "#![no_std]\n",
        "#![no_main]\n",
        "\n",
        "use liyab::prelude::*;\n",
        "\n",
        "#[entry]\n",
        "fn main() -> ! {\n",
        "    let mut board = Board::start();\n",
        "    loop {\n",
        "        board.led.toggle();\n",
        "        wait_ms(500);\n",
        "    }\n",
        "}\n",
    ));
    for (index, library) in KIT_LIBRARIES.iter().enumerate() {
        sketch.push_str(&format!(
            "\n// {}\n#[allow(dead_code, unused_variables)]\nfn lines_{}(board: &mut Board) {{\n",
            library.name,
            index + 1
        ));
        for line in library.sample.lines() {
            sketch.push_str("    ");
            sketch.push_str(line);
            sketch.push('\n');
        }
        sketch.push_str("}\n");
    }
    sketch
}

/// Whether Liyab has the kit for a board's kind of chip.
pub fn has_kit(board: &Board) -> bool {
    matches!(
        board.family,
        Family::EspRiscv | Family::EspXtensa | Family::Rp | Family::Stm32
    ) && board.wires().is_some()
}

/// The pins of a board that a sketch may take through the kit, as numbers. Where the pins
/// of a board are drawn, these are the ones drawn as usable. Where they are not, they are
/// the pins of the chip that are free on every board with it.
pub fn kit_pins(board: &Board) -> Vec<u8> {
    let mut pins: Vec<u8> = if board.has_pin_map() {
        board
            .left
            .iter()
            .chain(board.right)
            .filter(|pin| matches!(pin.kind, PinKind::Io | PinKind::InputOnly | PinKind::Careful))
            .filter_map(|pin| pin_number(pin.name))
            .collect()
    } else {
        let ranges: &[(u8, u8)] = match (board.id, board.chip_name) {
            ("rp2040-zero", _) => &[(0, 15), (17, 29)],
            (_, "rp2040") => &[(0, 22), (26, 28)],
            // Sixteen for each letter: A0 to A8 and A10, B0 and B1, B5 to B15, C13. A9 carries
            // what a sketch prints, and the others are the USB, the ST-Link and the debugger.
            ("bluepill", _) => &[(0, 8), (10, 10), (16, 17), (21, 31), (45, 45)],
            // The same, and A15 and B2 to B10 as well: this chip gives them up when asked.
            ("blackpill-f411", _) => &[(0, 8), (10, 10), (15, 15), (16, 26), (28, 31), (45, 45)],
            (_, "esp32c3") => &[(0, 10), (18, 21)],
            (_, "esp32c6") => &[(0, 23)],
            (_, "esp32") => &[(0, 0), (2, 2), (4, 5), (12, 19), (21, 23), (25, 27), (32, 36), (39, 39)],
            (_, "esp32s2") => &[(1, 18), (21, 21), (33, 40)],
            (_, "esp32s3") => &[(0, 18), (21, 21), (38, 42), (45, 48)],
            _ => &[],
        };
        ranges.iter().flat_map(|&(first, last)| first..=last).collect()
    };
    // The pins the examples are wired to are there, whatever else is.
    if let Some(wires) = board.wires() {
        pins.extend(wires.list().iter().filter_map(|(_, pin)| pin_number(pin)));
    }
    pins.sort_unstable();
    pins.dedup();
    pins
}

/// `board.rs` of the kit: what differs from board to board, as constants.
///
/// Nothing in it is of the sketch. The kit is compiled once for a board and every sketch
/// for that board is linked to the same one, so a kit that held the name of a sketch
/// would hold the name of whichever sketch was built first.
pub fn kit_board_rs(board: &Board) -> Result<String, String> {
    let wires = board
        .wires()
        .ok_or_else(|| format!("The kit has no pins set for the {} yet.", board.name))?;
    let number = |name: &str| {
        pin_number(name).ok_or_else(|| format!("'{name}' is not the name of a pin with a number."))
    };
    let mut text = String::from(
        "//! The board this copy of the kit is for. Liyab wrote this file for the board that was\n//! chosen. The rest of the kit is the same for every board.\n\n",
    );
    text += &format!("pub const NAME: &str = {:?};\n", board.name);
    let (led, lit_when_low, pixel) = match board.led {
        Some(led) => (Some(number(led.pin)?), led.lit_when_low, led.pixel),
        None => (None, false, false),
    };
    text += &format!("pub const LED: u8 = {};\n", led.unwrap_or(0));
    text += &format!("pub const HAS_LED: bool = {};\n", led.is_some());
    text += &format!("pub const LED_LIT_WHEN_LOW: bool = {lit_when_low};\n");
    text += &format!("pub const LED_IS_PIXEL: bool = {pixel};\n");
    if board.family == Family::Rp {
        text += "/// Whether the colored light takes red before green. Most take green first.\n";
        text += "pub const PIXEL_RED_FIRST: bool = false;\n";
        text += &format!(
            "pub type PixelPin = embassy_rp::peripherals::PIN_{};\n",
            if pixel { led.unwrap_or(16) } else { 16 }
        );
    }
    match board.button {
        Some(button) => {
            text += &format!("pub const BUTTON: u8 = {};\n", number(button)?);
            text += "pub const BUTTON_IS_A_PIN: bool = true;\n";
        }
        None => {
            text += "pub const BUTTON: u8 = 0;\n";
            text += "pub const BUTTON_IS_A_PIN: bool = false;\n";
        }
    }
    let pins: Vec<String> = kit_pins(board).iter().map(u8::to_string).collect();
    text += &format!("pub const PINS: &[u8] = &[{}];\n", pins.join(", "));
    for (job, pin) in wires.list() {
        text += &format!("pub const {job}: u8 = {};\n", number(pin)?);
    }
    Ok(text)
}

/// `Cargo.toml` of the kit for a board.
pub fn kit_manifest(board: &Board) -> String {
    let (default, deps) = match board.family {
        Family::Rp => (
            "\"rp\"".to_string(),
            vec![
                "cortex-m = \"0.7\"".to_string(),
                "cortex-m-rt = \"0.7\"".to_string(),
                // The kit sets the clocks of its pins and its serial ports itself, so it is
                // shown the registers of the chip.
                RP_HAL.replace("\"rp2040\"", "\"rp2040\", \"unstable-pac\""),
                format!(
                    "embassy-executor = {{ version = \"0.10.0\", features = [{}] }}",
                    features(&["platform-cortex-m", "executor-interrupt"])
                ),
                "embassy-time = \"0.5.0\"".to_string(),
                "embassy-sync = \"0.8.0\"".to_string(),
                "embassy-futures = \"0.1.2\"".to_string(),
                "embassy-usb = { version = \"=0.6.0\", default-features = false }".to_string(),
                "smart-leds = \"0.4.0\"".to_string(),
            ],
        ),
        Family::Stm32 => (
            format!(
                "\"stm\", \"{}\"",
                if board.chip_name.starts_with("stm32f1") { "stm-f1" } else { "stm-f4" }
            ),
            stm_base(board.chip_name),
        ),
        _ => (
            format!("\"esp\", \"{}\"", board.chip_name),
            esp_base(board.chip_name),
        ),
    };
    format!(
        r#"# The Liyab kit: short words for a first program. Liyab wrote this crate beside the
# sketch, for the {board}. Everything in it can be read: start with src/lib.rs.
# It is yours to build on, and what you build with it is yours: see LICENSE.

[package]
name = "liyab"
version = "0.1.0"
edition = "2024"
license = "MIT"

[lib]
path = "src/lib.rs"
test = false
doctest = false
bench = false

[features]
default = [{default}]
esp = []
rp = []
stm = []
stm-f1 = []
stm-f4 = []
host = []
esp32 = []
esp32c3 = []
esp32c6 = []
esp32s2 = []
esp32s3 = []

[dependencies]
embedded-hal = "1.0.0"
critical-section = "1.2.0"
{deps}
"#,
        board = board.name,
        deps = deps.join("\n")
    )
}

// ---------------------------------------------------------------------------------------
// The RP2040: the Raspberry Pi Pico and its relatives.
// ---------------------------------------------------------------------------------------

const RP_HAL: &str = "embassy-rp = { version = \"=0.10.0\", features = [\"rp2040\", \"time-driver\", \"critical-section-impl\"] }";

/// `Cargo.toml` for a sketch on an RP2040. A sketch written with the kit needs the kit
/// only; one that names the crates of the chip itself gets those.
pub fn rp_manifest(package: &str, source: &str) -> String {
    let kit = uses_kit(source);
    let mut deps = Vec::new();
    if kit {
        deps.push(KIT_DEPENDENCY.to_string());
    }
    let of_the_chip = ["cortex_m", "cortex_m_rt", "embassy_rp", "embassy_executor", "embassy_time"];
    if !kit || of_the_chip.iter().any(|name| names(source, name)) {
        deps.push("cortex-m = \"0.7\"".to_string());
        deps.push("cortex-m-rt = \"0.7\"".to_string());
        deps.push(RP_HAL.to_string());
        deps.push(CORTEX_TASKS.1.to_string());
        deps.push("embassy-time = \"0.5.0\"".to_string());
    }
    declare_named(&mut deps, source, RP_PACK, RP_NAMED);
    format!(
        r#"# Written by Liyab for this sketch. It is a normal Cargo project: `cargo build --release`
# builds it without Liyab. The versions are a set that was built together; change one and
# the others may no longer fit.

[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"

[[bin]]
name = "{package}"
path = "src/main.rs"
test = false
bench = false

[dependencies]
{deps}

# A chip has little room and no time to waste, so even the first build is optimized for
# size. Linking is kept quick: a student presses Verify many times an hour.
[profile.release]
opt-level = "s"
lto = false
codegen-units = 16
debug = 2
incremental = false

# This project stands alone, wherever its folder is: a Cargo.toml in a folder above it is
# not its workspace.
[workspace]
"#,
        deps = deps.join("\n")
    )
}

/// `.cargo/config.toml` for an RP2040: which processor to build for.
pub fn rp_config(board: &Board) -> String {
    format!(
        "[build]\n# The processor of this chip: an ARM Cortex-M0+.\ntarget = \"{}\"\n",
        board.target
    )
}

/// `memory.x`: where the flash and the RAM of the chip are, for the linker.
pub fn rp_memory_x(board: &Board) -> String {
    format!(
        r#"/* The memory of the {name}, as the linker needs to know it. */
MEMORY {{
    /* The first 256 bytes of the flash hold a small loader that wakes the flash chip. */
    BOOT2 : ORIGIN = 0x10000000, LENGTH = 0x100
    FLASH : ORIGIN = 0x10000100, LENGTH = {flash}K - 0x100
    RAM   : ORIGIN = 0x20000000, LENGTH = 264K
}}
"#,
        name = board.name,
        flash = board.flash_bytes / 1024
    )
}

const RP_BUILD_RS: &str = r#"// Tells the linker how the chip's memory is laid out: `memory.x`, beside this file, is
// copied to where the linker looks, and the scripts of the crates are named.
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("memory.x"), include_bytes!("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tlink-rp.x");
}
"#;

// ---------------------------------------------------------------------------------------
// The STM32: the Blue Pill and the Black Pill.
// ---------------------------------------------------------------------------------------

/// The crates under a sketch on an STM32, for a chip as `embassy-stm32` names it.
fn stm_base(chip: &str) -> Vec<String> {
    vec![
        "cortex-m = { version = \"0.7\", features = [\"critical-section-single-core\"] }".to_string(),
        "cortex-m-rt = \"0.7\"".to_string(),
        format!(
            "embassy-stm32 = {{ version = \"=0.6.0\", features = [{}] }}",
            features(&[chip, "time-driver-any", "memory-x", "unstable-pac"])
        ),
        "embassy-time = \"0.5.0\"".to_string(),
    ]
}

/// `Cargo.toml` for a sketch on an STM32. A sketch written with the kit needs the kit
/// only; one that names the crates of the chip itself gets those.
pub fn stm_manifest(package: &str, chip: &str, source: &str) -> String {
    let kit = uses_kit(source);
    let mut deps = Vec::new();
    if kit {
        deps.push(KIT_DEPENDENCY.to_string());
    }
    let of_the_chip = ["cortex_m", "cortex_m_rt", "embassy_stm32", "embassy_executor", "embassy_time"];
    if !kit || of_the_chip.iter().any(|name| names(source, name)) {
        deps.extend(stm_base(chip));
    }
    declare_named(&mut deps, source, STM_PACK, STM_NAMED);
    format!(
        r#"# Written by Liyab for this sketch. It is a normal Cargo project: `cargo build --release`
# builds it without Liyab. The versions are a set that was built together; change one and
# the others may no longer fit.

[package]
name = "{package}"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"

[[bin]]
name = "{package}"
path = "src/main.rs"
test = false
bench = false

[dependencies]
{deps}

# A chip has little room and no time to waste, so even the first build is optimized for
# size. Linking is kept quick: a student presses Verify many times an hour.
[profile.release]
opt-level = "s"
lto = false
codegen-units = 16
debug = 2
incremental = false

# This project stands alone, wherever its folder is: a Cargo.toml in a folder above it is
# not its workspace.
[workspace]
"#,
        deps = deps.join("\n")
    )
}

/// `.cargo/config.toml` for an STM32: which processor to build for.
pub fn stm_config(board: &Board) -> String {
    let processor = if board.target.starts_with("thumbv7em") {
        "an ARM Cortex-M4, with arithmetic on fractions in hardware"
    } else {
        "an ARM Cortex-M3"
    };
    format!(
        "[build]\n# The processor of this chip: {processor}.\ntarget = \"{}\"\n",
        board.target
    )
}

const STM_BUILD_RS: &str = r#"// Tells the linker how the program is laid out. `link.x` comes with cortex-m-rt, and the
// memory of the chip, `memory.x`, with embassy-stm32.
fn main() {
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
}
"#;

/// Writes a file only if it would change, so that the compiler is not made to work again
/// for nothing.
fn write_if_changed(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == text) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, text)
}

/// Writes the project for a sketch on a board. The sketch is taken as it is.
pub fn write(
    paths: &Paths,
    board: &Board,
    sketch_name: &str,
    source: &str,
    found: &Found,
) -> Result<Project, String> {
    write_with(paths, board, sketch_name, source, &Files::None, found)
}

/// The same for a sketch that has other files beside it (`data`): they are copied into the
/// project, where the sketch finds them under `../data/`.
pub fn write_with(
    paths: &Paths,
    board: &Board,
    sketch_name: &str,
    source: &str,
    other_files: &Files,
    found: &Found,
) -> Result<Project, String> {
    if !board.can_build() {
        return Err(format!("{}: {}", board.name, board.lacks));
    }
    let package = package_name(sketch_name);
    let dir = paths.build_dir(board.id, sketch_name);
    let (pack, mut files) = match board.family {
        Family::EspRiscv | Family::EspXtensa => (
            ESP_PACK,
            vec![
                ("Cargo.toml".to_string(), esp_manifest(&package, board.chip_name, source)),
                (".cargo/config.toml".to_string(), esp_config(board)),
                ("build.rs".to_string(), ESP_BUILD_RS.to_string()),
            ],
        ),
        Family::Rp => (
            RP_PACK,
            vec![
                ("Cargo.toml".to_string(), rp_manifest(&package, source)),
                (".cargo/config.toml".to_string(), rp_config(board)),
                ("build.rs".to_string(), RP_BUILD_RS.to_string()),
                ("memory.x".to_string(), rp_memory_x(board)),
            ],
        ),
        Family::Stm32 => (
            STM_PACK,
            vec![
                (
                    "Cargo.toml".to_string(),
                    stm_manifest(&package, board.chip_name, source),
                ),
                (".cargo/config.toml".to_string(), stm_config(board)),
                ("build.rs".to_string(), STM_BUILD_RS.to_string()),
            ],
        ),
        _ => {
            return Err(format!(
                "Liyab cannot write a project for the {} yet.",
                board.name
            ));
        }
    };
    files.push((
        "rust-toolchain.toml".to_string(),
        format!("# Which Rust builds this sketch. rustup reads this file and uses that one.\n[toolchain]\nchannel = \"{}\"\n", board.channel),
    ));
    files.push(("src/main.rs".to_string(), source.to_string()));
    if uses_kit(source) {
        if !has_kit(board) {
            return Err(format!("The Liyab kit is not written for the {} yet.", board.name));
        }
        files.push(("liyab/Cargo.toml".to_string(), kit_manifest(board)));
        // The licence of the kit goes with it: what is built with it is the student's.
        files.push(("liyab/LICENSE".to_string(), KIT_LICENCE.to_string()));
        files.push(("liyab/src/board.rs".to_string(), kit_board_rs(board)?));
        for (name, text) in KIT_FILES {
            files.push((format!("liyab/src/{name}"), text.to_string()));
        }
    }
    for (name, text) in &files {
        let path = name
            .split('/')
            .fold(dir.clone(), |path, part| path.join(part));
        write_if_changed(&path, text)
            .map_err(|error| format!("Could not write {}: {error}", path.display()))?;
    }
    crate::data::carry(other_files, &dir)?;
    // The versions every example was built with, before Cargo chooses any of its own.
    crate::locks::plant(&dir, pack).map_err(|error| {
        format!("Could not write the lock file in {}: {error}", dir.display())
    })?;

    // By the board and not by its chip: see `Paths::target_dir` for what went wrong when
    // two boards of one chip shared a folder.
    let target_dir = paths.target_dir(&format!("{pack}-{}", board.id));
    let mut path_first = Vec::new();
    if board.family == Family::EspXtensa {
        if let Some(bin) = &found.xtensa_bin {
            path_first.push(bin.clone());
        }
    }
    // Liyab's own Rust, when Get ready installed it, is built with through Liyab's own
    // rustup and cargo, named in full; the person's own Rust as the board's channel.
    let toolchain = found.toolchain_for(board);
    let ours = toolchain.filter(|toolchain| toolchain.ours);
    let rustup_home = ours.map(|_| paths.rustup_home());
    let cargo = ours.and(found.own_cargo.clone());
    let cargo_home = cargo.as_ref().map(|_| paths.cargo_home());
    let channel = ours.map_or_else(|| board.channel.to_string(), |toolchain| toolchain.name.clone());
    // A host that links by itself is told to: its build scripts and proc macros are then
    // linked by the rust-lld that comes with rustc, and nothing else is needed.
    let mut env = Vec::new();
    if let Some(toolchain) = toolchain.filter(|toolchain| toolchain.links_by_itself()) {
        env.push((linker_variable(&toolchain.host), "rust-lld".to_string()));
    }
    Ok(Project {
        main_rs: dir.join("src").join("main.rs"),
        elf: target_dir.join(board.target).join("release").join(&package),
        dir,
        target_dir,
        package,
        channel,
        path_first,
        rustup_home,
        cargo,
        cargo_home,
        env,
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_stm32_sketch_with_the_kit_gets_the_kit_and_one_without_gets_the_crates() {
        let with = stm_manifest("blink", "stm32f103c8", "use liyab::prelude::*;\n");
        assert!(with.contains(KIT_DEPENDENCY) && !with.contains("embassy-stm32"));
        let without = stm_manifest(
            "blink",
            "stm32f103c8",
            "use embassy_stm32::gpio::Output;\nuse panic_halt as _;\n",
        );
        assert!(without.contains("\"stm32f103c8\"") && without.contains("panic-halt"));
        assert!(!without.contains(KIT_DEPENDENCY));

        let black = crate::boards::find("blackpill-f411").unwrap();
        let kit = kit_manifest(black);
        assert!(kit.contains("default = [\"stm\", \"stm-f4\"]"), "{kit}");
        assert!(kit.contains("\"stm32f411ce\""));
        // C13 is the thirteenth pin of the third letter: 2 times 16, and 13.
        let board_rs = kit_board_rs(black).unwrap();
        assert!(board_rs.contains("pub const LED: u8 = 45;"), "{board_rs}");
        assert!(board_rs.contains("pub const BUTTON: u8 = 0;") && board_rs.contains("pub const SDA: u8 = 23;"));
        let blue = crate::boards::find("bluepill").unwrap();
        assert!(kit_manifest(blue).contains("default = [\"stm\", \"stm-f1\"]"));
        // The pin that carries what a sketch prints is not one a sketch may take.
        assert!(!kit_pins(blue).contains(&9) && kit_pins(blue).contains(&28));
        assert!(has_kit(blue) && stm_config(black).contains("thumbv7em-none-eabihf"));
    }

    #[test]
    fn a_library_is_added_to_a_sketch_that_is_not_read_as_rust() {
        // Nested deeper than is read (`room`): the line is put in by the lines of the
        // sketch, under what stands at its top, and taken out again the same way.
        let deep = format!(
            "//! Deep\n#![no_std]\n#![no_main]\nfn main() {{ let _x = {}1{}; }}\n",
            "(".repeat(400),
            ")".repeat(400)
        );
        assert!(!crate::room::fits(&deep));
        for lib in LIBRARIES {
            let changed = lib.toggle(&deep);
            assert!(lib.added(&changed), "{}", lib.name);
            assert!(changed.starts_with("//! Deep\n#![no_std]\n#![no_main]\nuse "), "{}", lib.name);
            assert_eq!(lib.toggle(&changed), deep, "{}", lib.name);
        }
    }

    #[test]
    fn adding_a_library_roundtrips_and_skips_inner_attributes() {
        let src = "//! Blink\r\n#![no_std]\r\n#![no_main]\r\nfn main() {}\r\n";
        for lib in LIBRARIES {
            let changed = lib.toggle(src);
            assert!(lib.selected(&changed) && lib.added(&changed));
            assert!(changed.starts_with("//! Blink\r\n#![no_std]\r\n#![no_main]\r\nuse "));
            assert_eq!(src, lib.toggle(&changed));
            let manifest = esp_manifest("tested", "esp32c3", &changed);
            let toml: toml::Value = toml::from_str(&manifest).unwrap();
            assert_eq!(
                toml["dependencies"][lib.name]["version"].as_str().unwrap(),
                format!("={}", lib.version)
            );
            let handwritten = format!("use {} as _;\n", lib.symbol());
            assert_eq!(handwritten, lib.toggle(&handwritten));
            // The line says who wrote it, and does not call a crate a Liyab library.
            assert!(changed.contains(&format!("use {} as _; // added by Liyab\r\n", lib.symbol())));
            // A sketch from before, with the line as it was then, loses it the same way.
            let before = format!("#![no_std]\nuse {} as _; // Liyab library\nfn main() {{}}\n", lib.symbol());
            assert!(lib.added(&before));
            assert_eq!(lib.toggle(&before), "#![no_std]\nfn main() {}\n");
        }
    }

    #[test]
    fn a_library_gets_the_features_a_sketch_needs_and_no_others() {
        let oled = esp_manifest("oled", "esp32c3", "use ssd1306::Ssd1306;\n");
        assert!(oled.contains(
            "ssd1306 = { version = \"=0.10.0\", default-features = false, features = [\"graphics\"] }"
        ));
        let air = esp_manifest("air", "esp32c3", "use bme280::i2c::BME280;\n");
        assert!(air.contains("features = [\"sync\"]"));
        assert!(toml::from_str::<toml::Value>(&oled).is_ok());
        // Without a feature of its own, a crate gets none.
        let plain = esp_manifest("plain", "esp32c3", "use nb::Error;\n");
        assert!(plain.contains("nb = { version = \"=1.1.0\", default-features = false }"), "{plain}");
    }

    /// `heapless::spsc`, the queue between an interrupt and the program, is not even there
    /// for a processor that cannot change a number in one step, unless the crate borrows
    /// that step. Seen on 22 December 2026: a note of Lia's showed one, and on an ESP32-C3
    /// it did not build.
    #[test]
    fn a_queue_of_heapless_gets_the_step_its_processor_lacks() {
        let sketch = "use heapless::spsc::Queue;\n";
        let esp = esp_manifest("queue", "esp32c3", sketch);
        assert!(esp.contains("default-features = false, features = [\"portable-atomic\"] }"), "{esp}");
        let rp = rp_manifest("queue", sketch);
        assert!(rp.contains("features = [\"portable-atomic-critical-section\"] }"), "{rp}");
        let stm = stm_manifest("queue", "stm32f411ce", sketch);
        assert!(stm.contains("heapless = { version = \"=0.9.4\", default-features = false }"), "{stm}");
    }

    /// A note of Lia's may show any of these on any board, with the Liyab libraries or
    /// without them. A `Cargo.toml` that names a crate twice is not read at all.
    #[test]
    fn every_crate_a_sketch_may_name_is_in_the_project_once() {
        type Manifest = fn(&str) -> String;
        let sets: [(&str, Manifest); 3] = [
            (ESP_PACK, |source| esp_manifest("named", "esp32c3", source)),
            (RP_PACK, |source| rp_manifest("named", source)),
            (STM_PACK, |source| stm_manifest("named", "stm32f411ce", source)),
        ];
        for (pack, manifest_of) in sets {
            let shelf = LIBRARIES.iter().map(|library| library.symbol());
            let symbols: Vec<String> = named_crates(pack).map(str::to_string).chain(shelf).collect();
            for kit in ["", "use liyab::prelude::*;\n"] {
                let one_by_one = symbols.iter().map(|symbol| (vec![symbol], format!("{kit}use {symbol} as _;\n")));
                let together = symbols.iter().map(|symbol| format!("use {symbol} as _;\n")).collect::<String>();
                let all = std::iter::once((symbols.iter().collect(), format!("{kit}{together}")));
                for (wanted, source) in one_by_one.chain(all) {
                    let manifest = manifest_of(&source);
                    let read: toml::Value =
                        toml::from_str(&manifest).unwrap_or_else(|error| panic!("{pack}: {source}{error}"));
                    let declared = &read["dependencies"];
                    for symbol in wanted {
                        assert!(
                            declared.get(symbol).or(declared.get(symbol.replace('_', "-"))).is_some(),
                            "{pack}: a sketch that names {symbol} does not get it\n{source}"
                        );
                    }
                }
            }
        }
    }

    /// Lia's notes show `embassy_time` beside the Liyab libraries. On an RP2040 such a
    /// sketch got neither the crate nor the chip's own under it.
    #[test]
    fn a_sketch_with_the_kit_that_names_a_crate_of_the_chip_gets_the_chip() {
        let kit = "use liyab::prelude::*;\n";
        for named in ["embassy_time::Instant", "embassy_executor::Spawner", "cortex_m::asm"] {
            let source = format!("{kit}use {named};\n");
            let rp = rp_manifest("both", &source);
            assert!(rp.contains(KIT_DEPENDENCY) && rp.contains("embassy-rp ="), "{named}: {rp}");
            let stm = stm_manifest("both", "stm32f411ce", &source);
            assert!(stm.contains(KIT_DEPENDENCY) && stm.contains("embassy-stm32 ="), "{named}: {stm}");
        }
    }

    #[test]
    fn radio_and_library_only_declare_a_dependency_once() {
        let manifest = esp_manifest(
            "both",
            "esp32c3",
            "use esp_radio::wifi;\nuse embedded_io as _;",
        );
        assert_eq!(manifest.matches("embedded-io =").count(), 1);
        assert!(toml::from_str::<toml::Value>(&manifest).is_ok());
    }

    const BLINK: &str =
        "use esp_hal::main;\n// use esp_radio::wifi;\n#[main]\nfn main() -> ! { loop {} }\n";
    const NOW: &str =
        "use esp_radio::esp_now::PeerInfo;\nuse embassy_executor::Spawner;\nuse esp_alloc as _;\n";

    #[test]
    fn a_crate_is_named_only_as_a_whole_word_outside_a_comment() {
        assert!(names("use esp_radio::wifi;", "esp_radio"));
        assert!(!names("use my_esp_radio::wifi;", "esp_radio"));
        assert!(!names("// use esp_radio::wifi;", "esp_radio"));
        assert!(names("let x = 1; esp_radio::init();", "esp_radio"));
    }

    #[test]
    fn a_blink_gets_only_what_a_blink_needs() {
        let manifest = esp_manifest("blink", "esp32c3", BLINK);
        assert!(manifest.contains("esp-hal = { version = \"=1.2.3\", features = [\"esp32c3\", \"unstable\", \"log-04\"] }"));
        assert!(
            !manifest.contains("esp-radio"),
            "a comment brought the radio in"
        );
        assert!(!manifest.contains("embassy"));
        assert!(manifest.contains("name = \"blink\""));
    }

    #[test]
    fn a_sketch_that_names_the_radio_gets_the_radio_and_what_it_stands_on() {
        let manifest = esp_manifest("now", "esp32s3", NOW);
        assert!(manifest.contains("esp-radio = { version = \"=1.0.0-beta.1\""));
        assert!(manifest.contains("\"esp-now\""));
        assert!(manifest.contains("\"wifi\""));
        assert!(manifest.contains("esp-alloc"));
        assert!(manifest.contains("esp-rtos = { version = \"=0.4.0\", features = [\"esp32s3\", \"embassy\", \"log-04\", \"esp-radio\", \"esp-alloc\"] }"));
        assert!(!manifest.contains("\"ble\""));
    }

    #[test]
    fn the_crates_under_a_sketch_for_xtensa_are_one_unit_each() {
        for chip in ["esp32", "esp32s2", "esp32s3"] {
            let manifest = esp_manifest("blink", chip, BLINK);
            assert!(
                manifest.contains("[profile.release.package.\"*\"]\ncodegen-units = 1"),
                "{chip}"
            );
            assert!(manifest.trim_end().ends_with("[workspace]"), "{chip}");
        }
        for chip in ["esp32c3", "esp32c6"] {
            assert!(
                !esp_manifest("blink", chip, BLINK).contains("package.\"*\""),
                "{chip} is RISC-V and builds as it is"
            );
        }
    }

    #[test]
    fn the_two_kinds_of_processor_get_their_own_flags() {
        let c3 = esp_config(crate::boards::find("esp32-c3-supermini").unwrap());
        assert!(c3.contains("riscv32imc-unknown-none-elf"));
        assert!(c3.contains("force-frame-pointers"));
        assert!(!c3.contains("build-std"));
        let s3 = esp_config(crate::boards::find("esp32-s3-devkitc-1").unwrap());
        assert!(s3.contains("xtensa-esp32s3-none-elf"));
        assert!(s3.contains("-nostartfiles"));
        assert!(s3.contains("build-std = [\"core\", \"alloc\"]"));
    }

    #[test]
    fn a_project_is_written_where_the_home_is() {
        let home = crate::test_folder("project-home");
        let paths = Paths::at(&home);
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        let project = write(&paths, board, "My Blink", BLINK, &Found::default()).unwrap();
        assert_eq!(project.package, "my-blink");
        assert!(project.main_rs.starts_with(&home));
        assert_eq!(std::fs::read_to_string(&project.main_rs).unwrap(), BLINK);
        assert!(project.dir.join("Cargo.toml").is_file());
        assert!(project.dir.join(".cargo").join("config.toml").is_file());
        assert!(
            project
                .elf
                .ends_with("riscv32imc-unknown-none-elf/release/my-blink")
                || project
                    .elf
                    .ends_with("riscv32imc-unknown-none-elf\\release\\my-blink")
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    const KIT_BLINK: &str = "#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n#[entry]\nfn main() -> ! { let mut board = Board::start(); loop { board.led.toggle(); wait_ms(500); } }\n";

    #[test]
    fn a_sketch_with_the_kit_gets_the_kit_beside_it_for_its_board() {
        let home = crate::test_folder("project-kit");
        let paths = Paths::at(&home);
        for (id, platform, light) in [
            ("esp32-c3-supermini", "\"esp\", \"esp32c3\"", "pub const LED: u8 = 8;"),
            ("esp32-s3-devkitc-1", "\"esp\", \"esp32s3\"", "pub const SDA: u8 = 8;"),
            ("rp2040-zero", "\"rp\"", "pub const LED_IS_PIXEL: bool = true;"),
            ("pico", "\"rp\"", "pub const LED: u8 = 25;"),
        ] {
            let board = crate::boards::find(id).unwrap();
            let project = write(&paths, board, "Kit Blink", KIT_BLINK, &Found::default()).unwrap();
            let read = |name: &str| std::fs::read_to_string(project.dir.join(name)).unwrap();
            let manifest = read("Cargo.toml");
            assert!(manifest.contains("liyab = { path = \"liyab\" }"), "{id}");
            assert!(toml::from_str::<toml::Value>(&manifest).is_ok(), "{id}");
            let kit: toml::Value = toml::from_str(&read("liyab/Cargo.toml")).unwrap();
            assert_eq!(kit["package"]["name"].as_str(), Some("liyab"), "{id}");
            assert!(read("liyab/Cargo.toml").contains(&format!("default = [{platform}]")), "{id}");
            let board_rs = read("liyab/src/board.rs");
            assert!(board_rs.contains(light), "{id}: {board_rs}");
            // The kit is the same for every sketch of a board: it does not know this one.
            assert!(!board_rs.contains("kit-blink") && !board_rs.contains("SKETCH"), "{id}");
            for file in ["lib.rs", "parts.rs", "serial.rs", "soft_i2c.rs", "esp.rs", "rp.rs", "host.rs"] {
                assert!(project.dir.join("liyab").join("src").join(file).is_file(), "{id} {file}");
            }
            // The kit comes with its licence, which leaves what is built with it the
            // student's own: the MIT License, in the manifest and as a file.
            assert_eq!(kit["package"]["license"].as_str(), Some("MIT"), "{id}");
            let licence = read("liyab/LICENSE");
            assert!(licence.starts_with("The Liyab libraries"), "{id}");
            assert!(licence.contains("MIT License") && licence.contains("Jan Clyde T. Talosig"), "{id}");
            assert!(licence.contains("to use, copy, modify, merge, publish, distribute, sublicense, and/or sell"), "{id}");
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn the_three_parts_that_go_into_a_sketch_have_the_licence_that_frees_it() {
        // The same words in the three places a person may look: beside the libraries,
        // beside the examples, and at the top of the repository.
        let of_the_kit = KIT_LICENCE;
        let of_the_examples = include_str!("../examples-for-boards/LICENSE");
        let at_the_top = include_str!("../../../LICENSE-MIT");
        let terms = |text: &'static str| text.split_once("MIT License\n").expect("the MIT License is in it").1;
        assert_eq!(terms(of_the_kit), terms(of_the_examples));
        assert_eq!(terms(of_the_kit), terms(at_the_top));
        for part in ["the Liyab libraries", "the examples", "the programs that the lessons show"] {
            assert!(at_the_top.contains(part), "{part}");
        }
        // And the licence of the application says so, where it says what may not be sold.
        let of_the_application = include_str!("../../../LICENSE");
        assert!(of_the_application.contains("LICENSE-MIT"));
        assert!(of_the_application.contains("PolyForm Noncommercial License 1.0.0"));
    }

    #[test]
    fn a_sketch_uses_the_kit_only_when_it_names_a_path_into_it() {
        assert!(uses_kit("use liyab::prelude::*;"));
        assert!(uses_kit("fn main() { let name = liyab::BOARD; }"));
        assert!(!uses_kit("// use liyab::prelude::*;"));
        assert!(!uses_kit("client.publish(\"liyab/kitchen/temperature\", payload)"));
        assert!(!uses_kit("use my_liyab::prelude::*;"));
        // A sketch that only talks about Liyab gets no kit, and no dependency on it.
        let manifest = esp_manifest("talk", "esp32c3", "const TOPIC: &str = \"liyab/room\";\n");
        assert!(!manifest.contains("path = \"liyab\""));
    }

    #[test]
    fn the_pins_of_the_kit_are_the_usable_ones_of_the_board() {
        let small = kit_pins(crate::boards::find("esp32-c3-supermini").unwrap());
        // The light on GPIO8 and the button on GPIO9 are pins too. The USB lines are not.
        assert_eq!(small, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 20, 21]);
        let zero = kit_pins(crate::boards::find("rp2040-zero").unwrap());
        assert!(!zero.contains(&16), "the pin of the colored light is the board's own");
        assert!(zero.contains(&29) && zero.contains(&0));
        let pico = kit_pins(crate::boards::find("pico").unwrap());
        assert!(pico.contains(&22) && pico.contains(&28) && !pico.contains(&25) && !pico.contains(&23));
        for board in crate::boards::all().iter().filter(|board| board.can_build()) {
            let pins = kit_pins(board);
            assert!(pins.iter().all(|&pin| pin < 64), "{}", board.id);
            for (job, pin) in board.wires().unwrap().list() {
                assert!(pins.contains(&pin_number(pin).unwrap()), "{} {job}", board.id);
            }
        }
    }

    #[test]
    fn a_sketch_for_an_rp2040_gets_the_crates_it_names() {
        let with_kit = rp_manifest("blink", KIT_BLINK);
        assert!(with_kit.contains("liyab = { path = \"liyab\" }"));
        assert!(!with_kit.contains("embassy-rp"), "the kit brings the crates of the chip itself");
        let bare = rp_manifest("bare", "use embassy_rp::gpio::Output;\nuse panic_halt as _;\n");
        assert!(bare.contains("embassy-rp = { version = \"=0.10.0\""));
        assert!(bare.contains("\"executor-thread\""));
        assert!(bare.contains("panic-halt"));
        assert!(!bare.contains("liyab"));
        assert!(toml::from_str::<toml::Value>(&bare).is_ok());
        let zero = crate::boards::find("rp2040-zero").unwrap();
        assert!(rp_memory_x(zero).contains("LENGTH = 2048K - 0x100"));
        assert!(rp_config(zero).contains("thumbv6m-none-eabi"));
        let home = crate::test_folder("project-rp");
        let project = write(&Paths::at(&home), zero, "bare", "use embassy_rp as _;\n", &Found::default()).unwrap();
        assert!(project.dir.join("memory.x").is_file());
        assert!(project.elf.to_string_lossy().contains("thumbv6m-none-eabi"));
        assert!(project.target_dir.ends_with("rp-2026-12-rp2040-zero"), "{:?}", project.target_dir);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn two_boards_never_share_what_the_compiler_keeps() {
        // Cargo knows a crate by its name and its place in the project, which are the same
        // for one sketch on two boards. In one folder it took the kit of the RP2040-Zero as
        // good for the Pico. So every board has a folder of its own, and the boards that
        // share a chip are the ones that matter.
        let home = crate::test_folder("project-folders");
        let paths = Paths::at(&home);
        let mut folders = std::collections::HashMap::new();
        for board in crate::boards::all().iter().filter(|board| board.can_build()) {
            let project = write(&paths, board, "Kit Blink", KIT_BLINK, &Found::default()).unwrap();
            assert!(project.elf.starts_with(&project.target_dir), "{}", board.id);
            if let Some(other) = folders.insert(project.target_dir.clone(), board.id) {
                panic!("{} and {} would share {:?}", other, board.id, project.target_dir);
            }
        }
        assert_eq!(folders.len(), 10);
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn the_kit_beside_a_sketch_is_the_same_for_every_sketch_of_a_board() {
        // Every sketch of a board is linked to one compiled kit. So the kit that is written
        // beside one sketch must be, file for file, the kit beside another.
        let home = crate::test_folder("project-one-kit");
        let paths = Paths::at(&home);
        for id in ["esp32-c3-supermini", "rp2040-zero", "bluepill"] {
            let board = crate::boards::find(id).unwrap();
            let one = write(&paths, board, "Kit Blink", KIT_BLINK, &Found::default()).unwrap();
            let other = write(&paths, board, "Another Name", KIT_BLINK, &Found::default()).unwrap();
            assert_ne!(one.dir, other.dir);
            let kit = |project: &Project| -> Vec<(String, String)> {
                project
                    .files
                    .iter()
                    .filter(|(name, _)| name.starts_with("liyab/"))
                    .cloned()
                    .collect()
            };
            assert!(kit(&one).len() > 5, "{id}");
            assert_eq!(kit(&one), kit(&other), "{id}");
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    /// The libraries of the list that a search finds, by their words.
    fn found_among(query: &str) -> Vec<&'static str> {
        KIT_LIBRARIES
            .iter()
            .filter(|library| library.found_by(query))
            .map(|library| library.word)
            .collect()
    }

    #[test]
    fn the_liyab_libraries_are_the_board_and_every_part_of_the_kit() {
        // What the kit has as a part is on the list, and the list has nothing the kit lacks.
        let parts = KIT_FILES
            .iter()
            .find(|(name, _)| *name == "parts.rs")
            .expect("the kit has its parts")
            .1;
        let parts = parts.split("#[cfg(test)]").next().unwrap();
        // What a part gives back is a type too, and is no library. Nor is what is handed to one: a Picture for the Oled.
        const VALUES: [&str; 9] = [
            "Climate", "IrCode", "Time", "Date", "Motion", "Weather", "Place", "Degrees", "Picture",
        ];
        let mut in_the_kit: Vec<&str> = parts
            .lines()
            .filter_map(|line| line.strip_prefix("pub struct "))
            .map(|rest| rest.split(|c: char| !c.is_alphanumeric()).next().unwrap())
            .filter(|name| !VALUES.contains(name))
            .collect();
        let mut listed: Vec<&str> = KIT_LIBRARIES
            .iter()
            .filter(|library| library.group != KIT_BOARD_GROUP)
            .map(|library| library.word)
            .collect();
        in_the_kit.sort_unstable();
        listed.sort_unstable();
        assert_eq!(listed, in_the_kit);
        // `Strip` came on 30 December 2026.
        assert_eq!(listed.len(), 28);
        // And eleven for the board itself: `Every` and `Line` came in build 11, `Pwm` and `Serial`
        // on 26 December 2026.
        assert_eq!(KIT_LIBRARIES.len(), 39);
        assert_eq!(found_among("without delay"), ["Every"]);
        assert_eq!(found_among("serial read"), ["Line"]);
        assert_eq!(found_among("analogwrite"), ["Pwm"]);
        assert_eq!(found_among("neo-6m"), ["Gps"]);
        assert_eq!(found_among("l298n"), ["Motor"]);
        assert_eq!(found_among("neopixel"), ["Strip"]);
        for (index, library) in KIT_LIBRARIES.iter().enumerate() {
            assert!(
                KIT_LIBRARIES[..index].iter().all(|other| other.name != library.name),
                "{} is on the list twice",
                library.name
            );
            assert!(library.blurb.ends_with('.'), "{}", library.name);
            // A line of the list has room for this much, and no more.
            assert!(library.blurb.chars().count() <= 38, "{} is said at length", library.name);
            assert!(library.found_by(""));
            assert!(library.found_by(&library.word.to_ascii_lowercase()));
        }
        // A part is found by what it is sold as, and by what it does.
        let found = found_among;
        assert_eq!(found("hc-sr04"), ["Ultrasonic"]);
        assert_eq!(found("74hc595"), ["ShiftRegister"]);
        assert_eq!(found("28byj"), ["Stepper"]);
        assert_eq!(found("humidity"), ["Dht", "Sht31", "Aht20", "Bme280"]);
        assert!(found("a part nobody makes").is_empty());
    }

    #[test]
    fn every_liyab_library_has_an_example_that_uses_it_and_lines_that_do() {
        for library in KIT_LIBRARIES {
            for family in [Family::EspRiscv, Family::EspXtensa, Family::Rp, Family::Stm32] {
                let example = crate::examples::find(family, library.example)
                    .unwrap_or_else(|| panic!("{} has no example {}", library.name, library.example));
                let board = crate::boards::all()
                    .iter()
                    .find(|board| board.family == family && board.can_build())
                    .expect("a board of each family builds");
                assert!(
                    library.used(&example.for_board(board)),
                    "{} does not use {}",
                    library.example,
                    library.name
                );
            }
            // The lines use it too, once they stand in a sketch with the line at the top.
            assert!(
                library.used(&format!("{KIT_LINE}\n{}", library.sample)),
                "the lines of {} do not use it",
                library.name
            );
            // Without that line nothing of the kit is in use, whatever the words.
            assert!(!library.used(library.sample), "{}", library.name);
            // And a word in a comment is no use of it.
            let spoken_of = format!("{KIT_LINE}\n// {}\n", library.sample.replace('\n', " "));
            assert!(!library.used(&spoken_of), "{}", library.name);
        }
    }

    #[test]
    fn the_lines_of_every_liyab_library_make_one_sketch() {
        let sketch = kit_samples_sketch();
        assert!(uses_kit(&sketch));
        assert!(syn::parse_file(&sketch).is_ok(), "the sketch of the lines is not Rust");
        for library in KIT_LIBRARIES {
            for line in library.sample.lines() {
                assert!(sketch.contains(line), "{} lost a line", library.name);
            }
        }
        assert_eq!(sketch.matches("\nfn lines_").count(), KIT_LIBRARIES.len());
        // Kept where a person can read it, and where `liyab-check build` can build it.
        let folder = crate::test_folder("kit-lines");
        std::fs::write(folder.join("kit-lines.rs"), &sketch).expect("the sketch can be written");
    }

    #[test]
    fn a_board_that_cannot_be_built_for_says_why_instead() {
        let board = crate::boards::find("pic16f877a").unwrap();
        let error = write(&Paths::at("nowhere"), board, "x", BLINK, &Found::default()).unwrap_err();
        assert!(error.contains("LLVM"));
    }
}
