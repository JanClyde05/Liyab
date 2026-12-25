//! The boards Liyab knows, and what it knows about each.
//!
//! A board is listed with what stands between a student and a light that blinks: the chip
//! on it, the compiler that chip needs, how a program gets in, which pin has the light.
//! How far Liyab has come with a board is its [`Standing`], and the word on the screen is
//! the same word as here: nothing is called ready that was not built.
//!
//! A pin map is drawn only where two sources agree on it (`docs/RESEARCH.md`): a wrong
//! pin on the screen is worse than none.

/// The kind of processor, which decides the compiler and the crates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// ESP32-C2, C3, C5, C6, H2, P4: RISC-V, and the Rust that rustup hands out.
    EspRiscv,
    /// ESP32, S2, S3: Xtensa, and the `esp` toolchain.
    EspXtensa,
    Avr,
    Rp,
    Stm32,
    Nrf,
    /// PIC32MX: MIPS.
    Pic32,
    Other,
    /// A chip nothing compiles Rust for.
    NoRust,
}

impl Family {
    /// The short name lessons and examples use for a family.
    pub fn key(self) -> &'static str {
        match self {
            Family::EspRiscv | Family::EspXtensa => "esp",
            Family::Avr => "avr",
            Family::Rp => "rp",
            Family::Stm32 => "stm32",
            Family::Nrf => "nrf",
            Family::Pic32 => "pic32",
            Family::Other => "other",
            Family::NoRust => "none",
        }
    }
}

/// How far Liyab has come with a board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// Liyab writes the project and builds it, and that was run for this board: every
    /// example, with `liyab-check examples --board <id>`. `docs/TESTS.md` has the runs.
    Builds,
    /// Liyab writes the project. Nobody has built it yet. No board stands here now; a
    /// new one starts here until its examples have been built.
    Written,
    /// Rust can program it and what it needs is known. Liyab has no recipe yet.
    Listed,
    /// No Rust compiler exists for the chip.
    NoRust,
}

impl Standing {
    pub fn word(self) -> &'static str {
        match self {
            Standing::Builds => "Builds",
            Standing::Written => "Not tried yet",
            Standing::Listed => "Planned",
            Standing::NoRust => "Rust cannot",
        }
    }

    /// The sentence of a board that stands there. A board that builds and has run on a
    /// real one says more: [`Board::standing_sentence`].
    pub fn sentence(self) -> &'static str {
        match self {
            Standing::Builds => "Liyab writes the project for this board and builds it. An upload to a real board has not been tried yet.",
            Standing::Written => "Liyab writes the project for this board. Nobody has built it yet.",
            Standing::Listed => "Rust can program this chip and what it needs is known. Liyab cannot build for it yet.",
            Standing::NoRust => "No Rust compiler exists for this chip.",
        }
    }

    /// The sentence for all the boards that stand there, over their group in the list.
    pub fn of_the_group(self) -> &'static str {
        match self {
            Standing::Builds => "Liyab writes the project for these boards and builds it. The Board tab of each says whether a real one has run a program.",
            other => other.sentence(),
        }
    }
}

/// How a program gets onto the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upload {
    /// Over the board's own USB or its USB-to-serial chip, with `espflash`.
    Espflash,
    /// `ravedude`, which drives `avrdude` and knows the board by this name.
    Ravedude(&'static str),
    /// `avrdude` through a programmer, for a chip with no bootloader.
    Avrdude {
        programmer: &'static str,
        part: &'static str,
    },
    /// Hold a button, and the board is a drive: copy a UF2 file onto it.
    Uf2,
    /// A debug probe, with `probe-rs`. The name is the chip as probe-rs knows it.
    ProbeRs(&'static str),
    /// A HEX file and a programmer of the maker's.
    Hex,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinKind {
    Power,
    Ground,
    /// An ordinary pin.
    Io,
    /// Reads only: it cannot drive anything.
    InputOnly,
    /// Usable, with something to know first. The note says what.
    Careful,
    /// Taken by something on the board.
    Taken,
    /// Reset, enable.
    Control,
    NotConnected,
}

#[derive(Clone, Copy, Debug)]
pub struct Pin {
    pub name: &'static str,
    pub kind: PinKind,
    pub note: &'static str,
}

const fn pin(name: &'static str, kind: PinKind, note: &'static str) -> Pin {
    Pin { name, kind, note }
}

const fn io(name: &'static str) -> Pin {
    pin(name, PinKind::Io, "")
}

/// The number in the name of a pin: 8 for `GPIO8`, 25 for `GP25`. A pin that is not a
/// numbered one, such as `3V3` or `GND`, has none.
///
/// An STM32 names a pin by a letter and a number, and has sixteen pins for each letter:
/// `PA5` is 5, `PB5` is 21, `PC13` is 45.
pub fn pin_number(name: &str) -> Option<u8> {
    if let [b'P', port @ b'A'..=b'K', digit, ..] = name.as_bytes() {
        if digit.is_ascii_digit() {
            let pin: u8 = name[2..].parse().ok()?;
            return (pin < 16).then(|| (port - b'A') * 16 + pin);
        }
    }
    name.trim_start_matches(|letter: char| !letter.is_ascii_digit())
        .parse()
        .ok()
}

/// The light a first program blinks.
#[derive(Clone, Copy, Debug)]
pub struct Led {
    /// The pin as the HAL names it: `GPIO8`, `d13`, `PIN_25`.
    pub pin: &'static str,
    /// Whether the light is on when the pin is low.
    pub lit_when_low: bool,
    /// Whether it is on the board. If not, an LED and a resistor go on this pin.
    pub on_board: bool,
    /// Whether it is a colored light that wants data (a WS2812) and not just a level.
    pub pixel: bool,
}

/// A USB device that this board shows up as.
#[derive(Clone, Copy, Debug)]
pub struct Usb {
    pub vid: u16,
    pub pid: u16,
}

const fn usb(vid: u16, pid: u16) -> Usb {
    Usb { vid, pid }
}

/// Where the parts of the examples go on a board.
///
/// Every example and every lesson wires a part the same way on one board, so that what
/// was wired for one lesson is still right for the next. On a small board some jobs share
/// a pin: the two bus wires of I2C are also the clock and the data out of SPI, the serial
/// pair is also the data in and the chip select of SPI, and the second analog pin is also
/// the fourth spare pin. No example uses two jobs that share.
#[derive(Clone, Copy, Debug)]
pub struct Wires {
    /// The data and the clock of the I2C bus.
    pub sda: &'static str,
    pub scl: &'static str,
    /// Two pins that can measure a voltage, both on the first converter.
    pub analog: &'static str,
    pub analog_b: &'static str,
    /// Four spare pins, for whatever a part needs: a trigger, an echo, a data line.
    pub pin_a: &'static str,
    pub pin_b: &'static str,
    pub pin_c: &'static str,
    pub pin_d: &'static str,
    /// The four wires of SPI.
    pub sck: &'static str,
    pub mosi: &'static str,
    pub miso: &'static str,
    pub cs: &'static str,
    /// A serial port for a module, apart from the one the computer listens on.
    pub rx: &'static str,
    pub tx: &'static str,
    /// The largest number the converter gives: 4095 with twelve bits, 8191 with thirteen.
    pub adc_max: u16,
}

impl Wires {
    /// Every job with its pin, in the order a student meets them.
    pub fn list(&self) -> [(&'static str, &'static str); 14] {
        [
            ("SDA", self.sda),
            ("SCL", self.scl),
            ("ANALOG", self.analog),
            ("ANALOG_B", self.analog_b),
            ("PIN_A", self.pin_a),
            ("PIN_B", self.pin_b),
            ("PIN_C", self.pin_c),
            ("PIN_D", self.pin_d),
            ("SCK", self.sck),
            ("MOSI", self.mosi),
            ("MISO", self.miso),
            ("CS", self.cs),
            ("RX", self.rx),
            ("TX", self.tx),
        ]
    }
}

/// Both ESP32-C3 boards. Thirteen pins come out, the light, the button and a strapping
/// pin take three, so SPI shares with I2C and with the serial pair.
const WIRES_C3_SUPERMINI: Wires = Wires {
    sda: "GPIO6",
    scl: "GPIO7",
    analog: "GPIO3",
    analog_b: "GPIO1",
    pin_a: "GPIO5",
    pin_b: "GPIO10",
    pin_c: "GPIO0",
    pin_d: "GPIO1",
    sck: "GPIO6",
    mosi: "GPIO7",
    miso: "GPIO20",
    cs: "GPIO21",
    rx: "GPIO20",
    tx: "GPIO21",
    adc_max: 4095,
};

/// On the DevKitM-1 GPIO20 and GPIO21 go to the USB-to-serial chip, so a module's serial
/// port is on GPIO18 and GPIO19.
const WIRES_C3_DEVKITM: Wires = Wires {
    miso: "GPIO18",
    cs: "GPIO19",
    rx: "GPIO18",
    tx: "GPIO19",
    ..WIRES_C3_SUPERMINI
};

const WIRES_C6_DEVKITC: Wires = Wires {
    sda: "GPIO6",
    scl: "GPIO7",
    analog: "GPIO3",
    analog_b: "GPIO2",
    pin_a: "GPIO18",
    pin_b: "GPIO19",
    pin_c: "GPIO20",
    pin_d: "GPIO21",
    sck: "GPIO22",
    mosi: "GPIO23",
    miso: "GPIO0",
    cs: "GPIO1",
    rx: "GPIO11",
    tx: "GPIO1",
    adc_max: 4095,
};

/// The pins the ESP32 has always used for these jobs.
const WIRES_ESP32_DEVKIT: Wires = Wires {
    sda: "GPIO21",
    scl: "GPIO22",
    analog: "GPIO34",
    analog_b: "GPIO35",
    pin_a: "GPIO25",
    pin_b: "GPIO26",
    pin_c: "GPIO27",
    pin_d: "GPIO33",
    sck: "GPIO18",
    mosi: "GPIO23",
    miso: "GPIO19",
    cs: "GPIO5",
    rx: "GPIO16",
    tx: "GPIO17",
    adc_max: 4095,
};

const WIRES_S3_DEVKITC: Wires = Wires {
    sda: "GPIO8",
    scl: "GPIO9",
    analog: "GPIO1",
    analog_b: "GPIO2",
    pin_a: "GPIO5",
    pin_b: "GPIO6",
    pin_c: "GPIO7",
    pin_d: "GPIO15",
    sck: "GPIO12",
    mosi: "GPIO11",
    miso: "GPIO13",
    cs: "GPIO10",
    rx: "GPIO18",
    tx: "GPIO17",
    adc_max: 4095,
};

/// The pins printed on the S2 Mini for these jobs. Its converter has thirteen bits.
const WIRES_S2_MINI: Wires = Wires {
    sda: "GPIO33",
    scl: "GPIO35",
    analog: "GPIO3",
    analog_b: "GPIO5",
    pin_a: "GPIO16",
    pin_b: "GPIO17",
    pin_c: "GPIO18",
    pin_d: "GPIO21",
    sck: "GPIO7",
    mosi: "GPIO11",
    miso: "GPIO9",
    cs: "GPIO12",
    rx: "GPIO37",
    tx: "GPIO39",
    adc_max: 8191,
};

/// The boards with an RP2040. The pins are the ones the Pico's own examples use for these
/// jobs, and they are on the edge of every such board.
const WIRES_RP2040: Wires = Wires {
    sda: "GP4",
    scl: "GP5",
    analog: "GP26",
    analog_b: "GP27",
    pin_a: "GP2",
    pin_b: "GP3",
    pin_c: "GP6",
    pin_d: "GP7",
    sck: "GP10",
    mosi: "GP11",
    miso: "GP12",
    cs: "GP13",
    rx: "GP1",
    tx: "GP0",
    adc_max: 4095,
};

/// The Blue Pill and the Black Pill: two boards of one shape, with the same names on the
/// same edges. The bus is on the pins the first I2C of the chip has, the four of SPI on
/// those of its first SPI, and the serial pair on its second serial port, because the
/// first one carries what a sketch prints.
const WIRES_STM32_PILL: Wires = Wires {
    sda: "PB7",
    scl: "PB6",
    analog: "PA1",
    analog_b: "PB0",
    pin_a: "PB12",
    pin_b: "PB13",
    pin_c: "PB14",
    pin_d: "PB15",
    sck: "PA5",
    mosi: "PA7",
    miso: "PA6",
    cs: "PA4",
    rx: "PA3",
    tx: "PA2",
    adc_max: 4095,
};

#[derive(Clone, Copy, Debug)]
pub struct Board {
    pub id: &'static str,
    pub name: &'static str,
    pub chip: &'static str,
    pub family: Family,
    pub standing: Standing,
    /// The chip as the crates name it: the feature of `esp-hal`, the `target-cpu` of AVR.
    pub chip_name: &'static str,
    pub target: &'static str,
    /// The toolchain: `stable`, `esp`, or a nightly of a date.
    pub channel: &'static str,
    /// One sentence for somebody choosing.
    pub about: &'static str,
    pub upload: Upload,
    pub led: Option<Led>,
    /// A button on the board a program can read, as the HAL names its pin.
    pub button: Option<&'static str>,
    pub usb: &'static [Usb],
    pub flash_bytes: u32,
    /// The headers, from the end of the board with the USB socket to the other end.
    pub left: &'static [Pin],
    pub right: &'static [Pin],
    /// What to know before wiring.
    pub cautions: &'static [&'static str],
    /// What Liyab still lacks for it, or why Rust cannot do it.
    pub lacks: &'static str,
    /// What a real board of this kind has done with a program Liyab built, and when: a
    /// sentence for the Board tab. Empty where none was ever plugged in.
    /// `docs/HARDWARE.md` is the record.
    pub ran: &'static str,
}

impl Board {
    pub fn can_build(&self) -> bool {
        matches!(self.standing, Standing::Builds | Standing::Written)
    }

    /// Whether a real board of this kind has run a program Liyab built.
    pub fn has_run(&self) -> bool {
        !self.ran.is_empty()
    }

    /// How far Liyab has come with this board, in a sentence or two. Where a real one
    /// has run a program, that is said in place of "not tried yet".
    pub fn standing_sentence(&self) -> String {
        if self.standing == Standing::Builds && self.has_run() {
            format!("Liyab writes the project for this board and builds it. {}", self.ran)
        } else {
            self.standing.sentence().to_string()
        }
    }

    /// Whether Liyab can put a built program on this board itself.
    pub fn can_upload(&self) -> bool {
        self.can_build() && matches!(self.upload, Upload::Espflash | Upload::Uf2)
    }

    /// Where the flash memory of the chip begins, for the families whose program Liyab
    /// itself turns into a file: a UF2 for the RP2040, a flat piece for an STM32.
    pub fn flash_at(&self) -> Option<u32> {
        match self.family {
            Family::Rp => Some(0x1000_0000),
            Family::Stm32 => Some(0x0800_0000),
            _ => None,
        }
    }

    pub fn has_pin_map(&self) -> bool {
        !self.left.is_empty()
    }

    /// Where the parts of the examples go on this board. None for a board Liyab does not
    /// build for yet.
    pub fn wires(&self) -> Option<&'static Wires> {
        Some(match self.id {
            "esp32-c3-supermini" => &WIRES_C3_SUPERMINI,
            "esp32-c3-devkitm-1" => &WIRES_C3_DEVKITM,
            "esp32-c6-devkitc-1" => &WIRES_C6_DEVKITC,
            "esp32-devkit-v1" => &WIRES_ESP32_DEVKIT,
            "esp32-s3-devkitc-1" => &WIRES_S3_DEVKITC,
            "esp32-s2-mini" => &WIRES_S2_MINI,
            "rp2040-zero" | "pico" => &WIRES_RP2040,
            "bluepill" | "blackpill-f411" => &WIRES_STM32_PILL,
            _ => return None,
        })
    }

    /// A pin as the library of the chip names it: `GPIO8` stays `GPIO8` on an ESP32, and
    /// `GP25` is `PIN_25` on an RP2040.
    pub fn hal_pin(&self, name: &str) -> String {
        match (self.family, pin_number(name)) {
            (Family::Rp, Some(number)) => format!("PIN_{number}"),
            _ => name.to_string(),
        }
    }

    /// The three rows of switches through which a program drives the pins of this
    /// board's chip, each by its address: the row that says what every pin is driven
    /// to, the row in which a 1 drives a pin high, and the row in which a 1 drives it
    /// low. They hold the pins numbered below 32, one bit a pin, at the place of its
    /// number. `None` for a chip that keeps its pins another way: an STM32 has a set of
    /// rows for every port of sixteen pins.
    ///
    /// The addresses are read out of the crates that name the registers of each chip, as
    /// they lie on the computer this was written on: esp32c3 0.34.0, esp32c6 0.25.0,
    /// esp32 0.42.0, esp32s2 0.33.0 and esp32s3 0.37.0 (the block GPIO, and in it `out`
    /// at 0x04, `out_w1ts` at 0x08, `out_w1tc` at 0x0c), and rp-pac 7.0.0 (the block SIO
    /// at 0xd000_0000, and in it the pins at 0x10: the value, set at 0x04, clear at
    /// 0x08). Those of the ESP32-C3 were then read and written on a real chip, on 14
    /// December 2026: a 1 written to 0x6000_4008 showed in the row at 0x6000_4004.
    pub fn pin_rows(&self) -> Option<PinRows> {
        let block = match self.chip_name {
            "esp32c3" | "esp32s3" => 0x6000_4000,
            "esp32c6" => 0x6009_1000,
            "esp32" => 0x3FF4_4000,
            "esp32s2" => 0x3F40_4000,
            "rp2040" => {
                return Some(PinRows {
                    out: 0xD000_0010,
                    set: 0xD000_0014,
                    clear: 0xD000_0018,
                })
            }
            _ => return None,
        };
        Some(PinRows {
            out: block + 0x04,
            set: block + 0x08,
            clear: block + 0x0C,
        })
    }

    /// The pin a program can drive by writing to those rows itself, once the libraries
    /// have started the board: its name, its number, and whether it is the pin of the
    /// light. It is the light where the light is a plain one, which the libraries make
    /// an output as they start. Where the light wants data, as a colored one does, it
    /// is pin A, which the sketch asks the libraries to make an output.
    pub fn raw_pin(&self) -> Option<(&'static str, u8, bool)> {
        self.pin_rows()?;
        let plain = self.led.filter(|led| !led.pixel).map(|led| (led.pin, true));
        let (name, is_light) = plain.or_else(|| self.wires().map(|wires| (wires.pin_a, false)))?;
        let number = pin_number(name).filter(|number| *number < 32)?;
        Some((name, number, is_light))
    }

    /// What goes where a sketch says `{{LED}}`, `{{LED_ON}}`, `{{LED_OFF}}`, `{{BUTTON}}`,
    /// and where it names a job of [`Wires`]: `{{SDA}}`, `{{ANALOG}}`, `{{PIN_A}}`.
    /// `{{ADC_MAX}}` is the largest number the converter of the chip gives.
    ///
    /// For the lessons that write to the chip with no library between, there are the
    /// addresses of [`Board::pin_rows`], `{{PINS_OUT}}`, `{{PINS_SET}}` and
    /// `{{PINS_CLEAR}}`, and the pin of [`Board::raw_pin`]: `{{RAW_PIN}}` is its number,
    /// `{{RAW_PIN_NAME}}` says which pin it is, and `{{RAW_SETUP}}` is the three lines in
    /// which the libraries start the board and make that pin an output. Three lines on
    /// every board, so that a lesson lights the same lines whatever board is chosen.
    pub fn fill(&self, text: &str) -> String {
        let led = self.led.map(|led| led.pin).unwrap_or("GPIO2");
        let low = self.led.map(|led| led.lit_when_low).unwrap_or(false);
        let (on, off) = if low {
            ("Level::Low", "Level::High")
        } else {
            ("Level::High", "Level::Low")
        };
        let mut filled = text
            .replace("{{LED}}", led)
            .replace("{{LED_ON}}", on)
            .replace("{{LED_OFF}}", off)
            .replace("{{BUTTON}}", self.button.unwrap_or("GPIO9"))
            .replace("{{BOARD}}", self.name)
            .replace("{{CHIP}}", self.chip);
        if let Some(wires) = self.wires() {
            for (job, pin) in wires.list() {
                filled = filled.replace(&format!("{{{{{job}}}}}"), pin);
                filled = filled.replace(&format!("{{{{{job}_HAL}}}}"), &self.hal_pin(pin));
            }
            filled = filled.replace("{{ADC_MAX}}", &wires.adc_max.to_string());
        }
        if let (Some(rows), Some((name, number, is_light))) = (self.pin_rows(), self.raw_pin()) {
            let address = |at: u32| format!("0x{:04X}_{:04X}", at >> 16, at & 0xFFFF);
            let (which, setup) = if is_light {
                (
                    format!("{name}, the pin of the light"),
                    "    // The libraries start the chip. In starting it they made the pin of\n    // the light an output: that is all they do here.\n    let _board = Board::start();",
                )
            } else {
                (
                    format!("{name}, pin A of this board"),
                    "    // The libraries start the chip and make pin A an output. That is all.\n    let mut board = Board::start();\n    let _pin = board.output(PIN_A);",
                )
            };
            filled = filled
                .replace("{{PINS_OUT}}", &address(rows.out))
                .replace("{{PINS_SET}}", &address(rows.set))
                .replace("{{PINS_CLEAR}}", &address(rows.clear))
                .replace("{{RAW_PIN}}", &number.to_string())
                .replace("{{RAW_PIN_NAME}}", &which)
                .replace("{{RAW_SETUP}}", setup);
        }
        filled
    }
}

/// The addresses of the three rows of switches for the pins of a chip: see
/// [`Board::pin_rows`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PinRows {
    /// What every pin is driven to. Reading it shows the switches as they stand.
    pub out: u32,
    /// A 1 written here drives the pin at that place high. A 0 changes nothing.
    pub set: u32,
    /// A 1 written here drives the pin at that place low. A 0 changes nothing.
    pub clear: u32,
}

const ESP_NATIVE_USB: Usb = usb(0x303A, 0x1001);
const CP210X: Usb = usb(0x10C4, 0xEA60);
const CH340: Usb = usb(0x1A86, 0x7523);
const CH343: Usb = usb(0x1A86, 0x55D3);
const CH9102: Usb = usb(0x1A86, 0x55D4);
const FOUR_MB: u32 = 4 * 1024 * 1024;

const STRAP: &str = "Decides how the chip starts. Leave it free while the board powers up.";
const STRAP_AND_ADC1: &str =
    "Decides how the chip starts. Leave it free while the board powers up. Can measure a voltage (ADC1).";
/// The converters by the datasheets: on an ESP32-C6 GPIO0 to 6 are on the first, on an ESP32-S3 GPIO1 to
/// 10 are on the first and 11 to 20 on the second, which the radio of an ESP32 shares.
const ADC1: &str = "Can measure a voltage (ADC1).";
const ADC2: &str = "Can measure a voltage while Wi-Fi is off (ADC2).";
const USB_LINE: &str = "A line of the chip's own USB.";

const C3_SUPERMINI_LEFT: &[Pin] = &[
    io("GPIO5"),
    io("GPIO6"),
    io("GPIO7"),
    pin(
        "GPIO8",
        PinKind::Careful,
        "The blue light is on this pin, lit when it is low. It also decides how the chip starts.",
    ),
    pin(
        "GPIO9",
        PinKind::Careful,
        "The BOOT button is on this pin. It also decides how the chip starts.",
    ),
    io("GPIO10"),
    pin("GPIO20", PinKind::Io, "RX of the first serial port."),
    pin("GPIO21", PinKind::Io, "TX of the first serial port."),
];
const C3_SUPERMINI_RIGHT: &[Pin] = &[
    pin("5V", PinKind::Power, "From the USB socket."),
    pin("GND", PinKind::Ground, ""),
    pin(
        "3V3",
        PinKind::Power,
        "What the chip runs on. Its pins are 3.3 V: 5 V on one harms it.",
    ),
    pin("GPIO4", PinKind::Io, "Can measure a voltage (ADC1)."),
    pin("GPIO3", PinKind::Io, "Can measure a voltage (ADC1)."),
    pin("GPIO2", PinKind::Careful, STRAP),
    pin("GPIO1", PinKind::Io, "Can measure a voltage (ADC1)."),
    pin("GPIO0", PinKind::Io, "Can measure a voltage (ADC1)."),
];

const S3_DEVKITC_LEFT: &[Pin] = &[
    pin("3V3", PinKind::Power, ""),
    pin("3V3", PinKind::Power, ""),
    pin("RST", PinKind::Control, "Low restarts the chip."),
    pin("GPIO4", PinKind::Io, ADC1),
    pin("GPIO5", PinKind::Io, ADC1),
    pin("GPIO6", PinKind::Io, ADC1),
    pin("GPIO7", PinKind::Io, ADC1),
    pin("GPIO15", PinKind::Io, ADC2),
    pin("GPIO16", PinKind::Io, ADC2),
    pin("GPIO17", PinKind::Io, ADC2),
    pin("GPIO18", PinKind::Io, ADC2),
    pin("GPIO8", PinKind::Io, ADC1),
    pin("GPIO3", PinKind::Careful, STRAP_AND_ADC1),
    pin("GPIO46", PinKind::Careful, STRAP),
    pin("GPIO9", PinKind::Io, ADC1),
    pin("GPIO10", PinKind::Io, ADC1),
    pin("GPIO11", PinKind::Io, ADC2),
    pin("GPIO12", PinKind::Io, ADC2),
    pin("GPIO13", PinKind::Io, ADC2),
    pin("GPIO14", PinKind::Io, ADC2),
    pin("5V", PinKind::Power, "From the USB socket."),
    pin("GND", PinKind::Ground, ""),
];
const S3_DEVKITC_RIGHT: &[Pin] = &[
    pin("GND", PinKind::Ground, ""),
    pin(
        "GPIO43",
        PinKind::Io,
        "TX of the first serial port, which the UART socket uses.",
    ),
    pin(
        "GPIO44",
        PinKind::Io,
        "RX of the first serial port, which the UART socket uses.",
    ),
    pin("GPIO1", PinKind::Io, ADC1),
    pin("GPIO2", PinKind::Io, ADC1),
    io("GPIO42"),
    io("GPIO41"),
    io("GPIO40"),
    io("GPIO39"),
    pin(
        "GPIO38",
        PinKind::Careful,
        "The color light of a board marked v1.1 is on this pin.",
    ),
    pin(
        "GPIO37",
        PinKind::Careful,
        "Taken by the memory on modules with 8 MB of PSRAM (N8R8, N16R8).",
    ),
    pin(
        "GPIO36",
        PinKind::Careful,
        "Taken by the memory on modules with 8 MB of PSRAM (N8R8, N16R8).",
    ),
    pin(
        "GPIO35",
        PinKind::Careful,
        "Taken by the memory on modules with 8 MB of PSRAM (N8R8, N16R8).",
    ),
    pin(
        "GPIO0",
        PinKind::Careful,
        "The BOOT button is on this pin. It also decides how the chip starts.",
    ),
    pin("GPIO45", PinKind::Careful, STRAP),
    pin(
        "GPIO48",
        PinKind::Careful,
        "The color light of a board marked v1.0 is on this pin.",
    ),
    io("GPIO47"),
    io("GPIO21"),
    pin("GPIO20", PinKind::Taken, USB_LINE),
    pin("GPIO19", PinKind::Taken, USB_LINE),
    pin("GND", PinKind::Ground, ""),
    pin("GND", PinKind::Ground, ""),
];

const C6_DEVKITC_LEFT: &[Pin] = &[
    pin("3V3", PinKind::Power, ""),
    pin("RST", PinKind::Control, "Low restarts the chip."),
    pin("GPIO4", PinKind::Careful, STRAP_AND_ADC1),
    pin("GPIO5", PinKind::Careful, STRAP_AND_ADC1),
    pin("GPIO6", PinKind::Io, ADC1),
    io("GPIO7"),
    pin("GPIO0", PinKind::Io, ADC1),
    pin("GPIO1", PinKind::Io, ADC1),
    pin(
        "GPIO8",
        PinKind::Careful,
        "The color light is on this pin. It also decides how the chip starts.",
    ),
    io("GPIO10"),
    io("GPIO11"),
    pin("GPIO2", PinKind::Io, ADC1),
    pin("GPIO3", PinKind::Io, ADC1),
    pin("5V", PinKind::Power, "From the USB socket."),
    pin("GND", PinKind::Ground, ""),
    pin("NC", PinKind::NotConnected, ""),
];
const C6_DEVKITC_RIGHT: &[Pin] = &[
    pin("GND", PinKind::Ground, ""),
    pin("GPIO16", PinKind::Io, "TX of the first serial port."),
    pin("GPIO17", PinKind::Io, "RX of the first serial port."),
    pin("GPIO15", PinKind::Careful, STRAP),
    io("GPIO23"),
    io("GPIO22"),
    io("GPIO21"),
    io("GPIO20"),
    io("GPIO19"),
    io("GPIO18"),
    pin(
        "GPIO9",
        PinKind::Careful,
        "The BOOT button is on this pin. It also decides how the chip starts.",
    ),
    pin("GND", PinKind::Ground, ""),
    pin("GPIO13", PinKind::Taken, USB_LINE),
    pin("GPIO12", PinKind::Taken, USB_LINE),
    pin("GND", PinKind::Ground, ""),
    pin("NC", PinKind::NotConnected, ""),
];

const ANALOG_PIN: &str = "Can measure a voltage.";

/// The Raspberry Pi Pico, with the USB socket at the top: pins 1 to 20 down the left, and
/// 40 to 21 down the right.
const PICO_LEFT: &[Pin] = &[
    pin("GP0", PinKind::Io, "TX of the first serial port."),
    pin("GP1", PinKind::Io, "RX of the first serial port."),
    pin("GND", PinKind::Ground, ""),
    io("GP2"),
    io("GP3"),
    io("GP4"),
    io("GP5"),
    pin("GND", PinKind::Ground, ""),
    io("GP6"),
    io("GP7"),
    io("GP8"),
    io("GP9"),
    pin("GND", PinKind::Ground, ""),
    io("GP10"),
    io("GP11"),
    io("GP12"),
    io("GP13"),
    pin("GND", PinKind::Ground, ""),
    io("GP14"),
    io("GP15"),
];
const PICO_RIGHT: &[Pin] = &[
    pin("VBUS", PinKind::Power, "5 V from the USB socket."),
    pin("VSYS", PinKind::Power, "The supply of the board: 1.8 to 5.5 V go in here."),
    pin("GND", PinKind::Ground, ""),
    pin("3V3_EN", PinKind::Control, "Low switches the 3.3 V supply off."),
    pin("3V3", PinKind::Power, "What the chip runs on. Its pins are 3.3 V: 5 V on one harms it."),
    pin("ADC_VREF", PinKind::Power, "What the converter measures against."),
    pin("GP28", PinKind::Io, ANALOG_PIN),
    pin("GND", PinKind::Ground, "The quiet ground of the converter."),
    pin("GP27", PinKind::Io, ANALOG_PIN),
    pin("GP26", PinKind::Io, ANALOG_PIN),
    pin("RUN", PinKind::Control, "Low restarts the chip."),
    io("GP22"),
    pin("GND", PinKind::Ground, ""),
    io("GP21"),
    io("GP20"),
    io("GP19"),
    io("GP18"),
    pin("GND", PinKind::Ground, ""),
    io("GP17"),
    io("GP16"),
];

const NO_PINS: &[Pin] = &[];

const fn listed(
    id: &'static str,
    name: &'static str,
    chip: &'static str,
    family: Family,
    target: &'static str,
    channel: &'static str,
    upload: Upload,
    about: &'static str,
    lacks: &'static str,
    usb: &'static [Usb],
) -> Board {
    Board {
        id,
        name,
        chip,
        family,
        standing: if matches!(family, Family::NoRust) {
            Standing::NoRust
        } else {
            Standing::Listed
        },
        chip_name: "",
        target,
        channel,
        about,
        upload,
        led: None,
        button: None,
        usb,
        flash_bytes: 0,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[],
        lacks,
        ran: "",
    }
}

const AVR_LACKS: &str = "It needs a nightly Rust of a fixed date and the AVR linker, which comes with the Arduino IDE. Liyab has no recipe for this family yet.";
const STM_LACKS: &str = "Liyab builds for it, and cannot put the program on the board yet. That wants an ST-Link and a tool that Liyab does not drive. Verify leaves two files for such a tool beside the program: one that ends in .elf, which STM32CubeProgrammer and probe-rs open, and the same program as one flat piece, which ends in .bin and belongs at address 0x08000000.";
const ARM_LACKS: &str = "It needs only the Rust that rustup hands out, with one more target. Liyab has no recipe for this family yet.";
const PICO_W_LACKS: &str = "Its light and its radio are on a second chip, which wants a driver and files of its own. Liyab does not write those yet. A program built for the Raspberry Pi Pico runs on it, without the light.";
const PICO2_LACKS: &str = "It needs one more target of Rust (thumbv8m.main-none-eabihf) and the RP2350 side of the same crates. The recipe of the Pico is close, but nobody has built it here yet.";
const TWO_MB: u32 = 2 * 1024 * 1024;
const PICO_USB: &[Usb] = &[usb(0x2E8A, 0x0003), usb(0x2E8A, 0x000A), usb(0x2E8A, 0x0005)];
const PIC8_WHY: &str = "Rust is compiled through LLVM, and LLVM has no part for the 8-bit PIC processor. Nobody can compile Rust for it today. Kislap runs this chip with programs in C; in Rust, the PIC32 is the PIC to take.";

static BOARDS: &[Board] = &[
    Board {
        id: "esp32-c3-supermini",
        name: "ESP32-C3 Super Mini",
        chip: "ESP32-C3",
        family: Family::EspRiscv,
        standing: Standing::Builds,
        chip_name: "esp32c3",
        target: "riscv32imc-unknown-none-elf",
        channel: "stable",
        about: "Small and cheap, with Wi-Fi and Bluetooth. Plugs in by USB-C with no other chip in between: a good first board.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO8", lit_when_low: true, on_board: true, pixel: false }),
        button: Some("GPIO9"),
        usb: &[ESP_NATIVE_USB],
        flash_bytes: FOUR_MB,
        left: C3_SUPERMINI_LEFT,
        right: C3_SUPERMINI_RIGHT,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "GPIO2, GPIO8 and GPIO9 decide how the chip starts. Nothing should pull them high or low while the board powers up.",
            "The blue light is on when GPIO8 is low, not when it is high.",
        ],
        lacks: "",
        ran: "A real one has run a program of the Liyab libraries, on 14 December 2026: Upload put it there with espflash in under three seconds, what it printed came back over USB, and it did what was typed to it in the serial monitor.",
    },
    Board {
        id: "esp32-c3-devkitm-1",
        name: "ESP32-C3-DevKitM-1",
        chip: "ESP32-C3",
        family: Family::EspRiscv,
        standing: Standing::Builds,
        chip_name: "esp32c3",
        target: "riscv32imc-unknown-none-elf",
        channel: "stable",
        about: "Espressif's own board for the ESP32-C3. Its light is a color LED that wants data, not just a level, so a first blink uses an LED of your own.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO4", lit_when_low: false, on_board: false, pixel: false }),
        button: Some("GPIO9"),
        usb: &[CP210X, ESP_NATIVE_USB],
        flash_bytes: FOUR_MB,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "GPIO2, GPIO8 and GPIO9 decide how the chip starts.",
            "Its socket is a serial adapter, not the USB of the chip. What a sketch prints comes through it, but a sketch does not hear what is typed in the serial monitor yet.",
        ],
        lacks: "",
        ran: "",
    },
    Board {
        id: "esp32-c6-devkitc-1",
        name: "ESP32-C6-DevKitC-1",
        chip: "ESP32-C6",
        family: Family::EspRiscv,
        standing: Standing::Builds,
        chip_name: "esp32c6",
        target: "riscv32imac-unknown-none-elf",
        channel: "stable",
        about: "Wi-Fi 6, Bluetooth, and the radio of Thread and Zigbee on one chip.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO10", lit_when_low: false, on_board: false, pixel: false }),
        button: Some("GPIO9"),
        usb: &[ESP_NATIVE_USB, CP210X, CH343],
        flash_bytes: 8 * 1024 * 1024,
        left: C6_DEVKITC_LEFT,
        right: C6_DEVKITC_RIGHT,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "GPIO4, GPIO5, GPIO8, GPIO9 and GPIO15 decide how the chip starts.",
            "GPIO12 and GPIO13 are the USB lines.",
        ],
        lacks: "",
        ran: "",
    },
    Board {
        id: "esp32-devkit-v1",
        name: "ESP32 DevKit V1 (WROOM-32)",
        chip: "ESP32",
        family: Family::EspXtensa,
        standing: Standing::Builds,
        chip_name: "esp32",
        target: "xtensa-esp32-none-elf",
        channel: "esp",
        about: "The ESP32 most kits come with: 30 or 38 pins, a USB-to-serial chip, a blue light on GPIO2.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO2", lit_when_low: false, on_board: true, pixel: false }),
        button: Some("GPIO0"),
        usb: &[CP210X, CH340, CH9102],
        flash_bytes: FOUR_MB,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "GPIO34, 35, 36 and 39 only read. They cannot light or drive anything, and have no pull-up inside.",
            "GPIO0, 2, 5, 12 and 15 decide how the chip starts. GPIO12 held high at power-up stops it from starting at all.",
            "GPIO6 to GPIO11 belong to the flash memory. Never use them.",
            "The pins of the second converter (GPIO0, 2, 4, 12 to 15, 25 to 27) cannot measure a voltage while Wi-Fi is on.",
            "If an upload stops at 'Connecting...', hold BOOT until it goes on.",
        ],
        lacks: "",
        ran: "",
    },
    Board {
        id: "esp32-s3-devkitc-1",
        name: "ESP32-S3-DevKitC-1",
        chip: "ESP32-S3",
        family: Family::EspXtensa,
        standing: Standing::Builds,
        chip_name: "esp32s3",
        target: "xtensa-esp32s3-none-elf",
        channel: "esp",
        about: "Two cores, Wi-Fi, Bluetooth, its own USB, and room for a camera or a display.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO4", lit_when_low: false, on_board: false, pixel: false }),
        button: Some("GPIO0"),
        usb: &[ESP_NATIVE_USB, CP210X, CH343],
        flash_bytes: 8 * 1024 * 1024,
        left: S3_DEVKITC_LEFT,
        right: S3_DEVKITC_RIGHT,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "GPIO0, 3, 45 and 46 decide how the chip starts.",
            "GPIO19 and GPIO20 are the USB lines.",
            "On modules with 8 MB of PSRAM, GPIO35, 36 and 37 belong to the memory.",
            "The light on the board is a color LED that wants data, on GPIO48 or GPIO38 by the board's version. A first blink uses an LED of your own.",
        ],
        lacks: "",
        ran: "",
    },
    Board {
        id: "esp32-s2-mini",
        name: "ESP32-S2 Mini (Lolin)",
        chip: "ESP32-S2",
        family: Family::EspXtensa,
        standing: Standing::Builds,
        chip_name: "esp32s2",
        target: "xtensa-esp32s2-none-elf",
        channel: "esp",
        about: "One core, Wi-Fi, no Bluetooth, its own USB. Its light is on GPIO15.",
        upload: Upload::Espflash,
        led: Some(Led { pin: "GPIO15", lit_when_low: false, on_board: true, pixel: false }),
        button: Some("GPIO0"),
        usb: &[],
        flash_bytes: FOUR_MB,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Its pins work at 3.3 V.",
            "To upload, hold the button marked 0, press RST, then let go: the chip then waits for a program.",
            "A sketch does not hear what is typed in the serial monitor on this board yet.",
        ],
        lacks: "",
        ran: "",
    },
    listed("arduino-uno", "Arduino Uno (ATmega328P)", "ATmega328P", Family::Avr, "avr-none", "nightly-2026-10-31", Upload::Ravedude("uno"),
        "The board most people begin on: 5 V, 14 digital pins, 6 analog inputs, 32 kB for the program.", AVR_LACKS,
        &[usb(0x2341, 0x0043), usb(0x2341, 0x0001), usb(0x2A03, 0x0043), CH340]),
    listed("arduino-nano", "Arduino Nano (ATmega328P)", "ATmega328P", Family::Avr, "avr-none", "nightly-2026-10-31", Upload::Ravedude("nano"),
        "The Uno's chip on a board that fits a breadboard.", AVR_LACKS, &[usb(0x0403, 0x6001), CH340]),
    listed("arduino-mega2560", "Arduino Mega 2560", "ATmega2560", Family::Avr, "avr-none", "nightly-2026-10-31", Upload::Ravedude("mega2560"),
        "54 digital pins and four serial ports.", AVR_LACKS, &[usb(0x2341, 0x0042), usb(0x2341, 0x0010), CH340]),
    listed("attiny85", "ATtiny85 (the chip, with a programmer)", "ATtiny85", Family::Avr, "avr-none", "nightly-2026-10-31",
        Upload::Avrdude { programmer: "usbasp", part: "attiny85" },
        "Eight legs, five pins to use, 8 kB for the program. It has no USB: a programmer puts the program in.", AVR_LACKS, &[usb(0x16C0, 0x05DC)]),
    listed("digispark", "Digispark (ATtiny85 with USB)", "ATtiny85", Family::Avr, "avr-none", "nightly-2026-10-31", Upload::None,
        "An ATtiny85 on a board that plugs straight into USB, with a small loader that takes 2 kB of its 8.", AVR_LACKS, &[usb(0x16D0, 0x0753)]),
    Board {
        id: "rp2040-zero",
        name: "Waveshare RP2040-Zero",
        chip: "RP2040",
        family: Family::Rp,
        standing: Standing::Builds,
        chip_name: "rp2040",
        target: "thumbv6m-none-eabi",
        channel: "stable",
        about: "The chip of the Raspberry Pi Pico on a board the size of a thumbnail, with a colored light. Hold BOOT while plugging it in and it is a drive.",
        upload: Upload::Uf2,
        led: Some(Led { pin: "GP16", lit_when_low: false, on_board: true, pixel: true }),
        button: None,
        usb: PICO_USB,
        flash_bytes: TWO_MB,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "Its light is a colored one on GP16. It wants data and not just a level: the Liyab kit drives it, as `board.led`.",
            "GP0 to GP15 and GP26 to GP29 are on the edges of the board. GP17 to GP25 are small pads underneath.",
            "The BOOT button is not on a pin. A program can still read it, slowly, as `board.button`.",
            "Upload asks a board that runs a program of the Liyab libraries, or MicroPython, to restart as a drive by itself. Any other: hold BOOT, press and let go of RESET, then let go of BOOT, and it shows up as a drive.",
        ],
        lacks: "",
        ran: "A real one has run a program of the Liyab libraries, on 13 and 14 December 2026: Upload put it there with no finger on a button, it printed over USB and read the BOOT button, its light showed red, green and blue as the program named them, and it did what was typed to it in the serial monitor.",
    },
    Board {
        id: "pico",
        name: "Raspberry Pi Pico",
        chip: "RP2040",
        family: Family::Rp,
        standing: Standing::Builds,
        chip_name: "rp2040",
        target: "thumbv6m-none-eabi",
        channel: "stable",
        about: "Two cores, 2 MB of flash, and pins that can be programmed as small machines of their own. Hold BOOTSEL while plugging it in and it is a drive.",
        upload: Upload::Uf2,
        led: Some(Led { pin: "GP25", lit_when_low: false, on_board: true, pixel: false }),
        button: None,
        usb: PICO_USB,
        flash_bytes: TWO_MB,
        left: PICO_LEFT,
        right: PICO_RIGHT,
        cautions: &[
            "Its pins work at 3.3 V. 5 V on a pin harms the chip.",
            "Its green light is on GP25, which is not on the headers.",
            "The BOOTSEL button is not on a pin. A program can still read it, slowly, as `board.button`.",
            "To upload, hold BOOTSEL while plugging the cable in: the board shows up as a drive.",
        ],
        lacks: "",
        ran: "",
    },
    listed("pico-w", "Raspberry Pi Pico W", "RP2040", Family::Rp, "thumbv6m-none-eabi", "stable", Upload::Uf2,
        "The Pico with Wi-Fi and Bluetooth. Its light is on the radio chip, not on a pin of the RP2040.", PICO_W_LACKS, PICO_USB),
    listed("pico2", "Raspberry Pi Pico 2 (RP2350)", "RP2350", Family::Rp, "thumbv8m.main-none-eabihf", "stable", Upload::Uf2,
        "The second Pico: faster, with arithmetic on fractions in hardware, and RISC-V cores beside the ARM ones.", PICO2_LACKS, &[usb(0x2E8A, 0x000F)]),
    Board {
        id: "bluepill",
        name: "STM32 Blue Pill (STM32F103C8)",
        chip: "STM32F103C8",
        family: Family::Stm32,
        standing: Standing::Builds,
        chip_name: "stm32f103c8",
        target: "thumbv7m-none-eabi",
        channel: "stable",
        about: "A cheap ARM board with many timers and a CAN bus. Liyab builds for it with the kit. Putting the program on it wants an ST-Link.",
        upload: Upload::ProbeRs("STM32F103C8"),
        led: Some(Led { pin: "PC13", lit_when_low: true, on_board: true, pixel: false }),
        button: Some("PA0"),
        usb: &[usb(0x0483, 0x3748)],
        flash_bytes: 64 * 1024,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Treat every pin as a 3.3 V one. Some bear 5 V and some do not, and the board does not say which.",
            "A pin has a letter and a number: A0 to A15, B0 to B15, C13 to C15. In a sketch they are written PA0, PB12, PC13.",
            "Its light is on C13 and is lit when the pin is low.",
            "It has no button a program can read. `board.button` reads A0: wire a button from A0 to ground.",
            "What a sketch prints leaves pin A9 at 115200 baud, and what is typed to it comes in on pin A10. A USB-to-serial adapter carries both: A9 to the RX of the adapter, A10 to its TX, ground to ground.",
            "A11 and A12 are the USB lines, A13 and A14 are for the ST-Link, and A15, B3 and B4 belong to the debugger when the chip starts. The kit leaves all of them alone.",
            "Many boards sold as Blue Pills carry a copy of the chip. Most behave the same. Some do not.",
        ],
        lacks: STM_LACKS,
        ran: "",
    },
    Board {
        id: "blackpill-f411",
        name: "STM32 Black Pill (STM32F411CE)",
        chip: "STM32F411CE",
        family: Family::Stm32,
        standing: Standing::Builds,
        chip_name: "stm32f411ce",
        target: "thumbv7em-none-eabihf",
        channel: "stable",
        about: "A faster ARM board, with arithmetic on fractions in hardware and a button of its own. Liyab builds for it with the kit. Putting the program on it wants an ST-Link.",
        upload: Upload::ProbeRs("STM32F411CEUx"),
        led: Some(Led { pin: "PC13", lit_when_low: true, on_board: true, pixel: false }),
        button: Some("PA0"),
        usb: &[usb(0x0483, 0xDF11), usb(0x0483, 0x3748)],
        flash_bytes: 512 * 1024,
        left: NO_PINS,
        right: NO_PINS,
        cautions: &[
            "Treat every pin as a 3.3 V one. Some bear 5 V and some do not, and the board does not say which.",
            "A pin has a letter and a number: A0 to A15, B0 to B15, C13 to C15. In a sketch they are written PA0, PB12, PC13.",
            "Its light is on C13 and is lit when the pin is low.",
            "Its button, marked KEY, is on A0 and reads low while it is held.",
            "What a sketch prints leaves pin A9 at 115200 baud, and what is typed to it comes in on pin A10. A USB-to-serial adapter carries both: A9 to the RX of the adapter, A10 to its TX, ground to ground.",
            "A11 and A12 are the USB lines, and A13 and A14 are for the ST-Link. The kit leaves them alone.",
            "Held BOOT0 while NRST is pressed, the chip waits for a program over its own USB. Liyab does not send one that way yet.",
        ],
        lacks: STM_LACKS,
        ran: "",
    },
    listed("microbit-v2", "BBC micro:bit v2 (nRF52833)", "nRF52833", Family::Nrf, "thumbv7em-none-eabihf", "stable", Upload::ProbeRs("nRF52833_xxAA"),
        "25 lights, two buttons, a compass, a microphone, Bluetooth, and a debug probe already on the board. The book Discovery is written for it.", ARM_LACKS, &[usb(0x0D28, 0x0204)]),
    listed("nrf52840-dk", "nRF52840 DK", "nRF52840", Family::Nrf, "thumbv7em-none-eabihf", "stable", Upload::ProbeRs("nRF52840_xxAA"),
        "Nordic's board for Bluetooth, with a debug probe on it.", ARM_LACKS, &[usb(0x1366, 0x1015), usb(0x1366, 0x0105)]),
    listed("pic32mx", "PIC32MX (MIPS)", "PIC32MX", Family::Pic32, "mipsel-unknown-none", "nightly", Upload::Hex,
        "The 32-bit PIC. It is the PIC that Rust can program.",
        "It needs nightly Rust, a linker script for the exact part, and a HEX file made for the maker's programmer. The crates are kiffie's pic32-hal. Not built here yet.",
        &[usb(0x04D8, 0x900A)]),
    listed("pic16f877a", "PIC16F877A", "PIC16F877A", Family::NoRust, "", "", Upload::None,
        "The 8-bit PIC of many school laboratories.", PIC8_WHY, &[usb(0x04D8, 0x900A)]),
    listed("pic16f84a", "PIC16F84A", "PIC16F84A", Family::NoRust, "", "", Upload::None,
        "A small 8-bit PIC, in many first lessons.", PIC8_WHY, &[]),
    listed("pic18f4550", "PIC18F4550", "PIC18F4550", Family::NoRust, "", "", Upload::None,
        "An 8-bit PIC with USB.", PIC8_WHY, &[]),
    listed("esp8266-nodemcu", "ESP8266 NodeMCU", "ESP8266", Family::NoRust, "", "", Upload::None,
        "The Wi-Fi chip before the ESP32.",
        "The Rust work for this chip stopped years ago, and the toolchain for the ESP32 family does not build for it. In Rust, take an ESP32-C3: it costs about the same.",
        &[CP210X, CH340]),
];

pub fn all() -> &'static [Board] {
    BOARDS
}

pub fn find(id: &str) -> Option<&'static Board> {
    BOARDS.iter().find(|board| board.id == id)
}

/// The boards a USB device may be. Many boards share a USB-to-serial chip, so this is a
/// list to choose from, with the ones Liyab can build for first.
pub fn with_usb(vid: u16, pid: u16) -> Vec<&'static Board> {
    let mut found: Vec<&'static Board> = BOARDS
        .iter()
        .filter(|board| board.usb.iter().any(|usb| usb.vid == vid && usb.pid == pid))
        .collect();
    found.sort_by_key(|board| !board.can_build());
    found
}

/// What a USB device is, in words, when it is a known one.
pub fn usb_name(vid: u16, pid: u16) -> Option<&'static str> {
    Some(match (vid, pid) {
        (0x303A, 0x1001) => "the USB of an ESP32 chip",
        (0x303A, 0x0002) => "an ESP32-S2 waiting for a program",
        (0x10C4, 0xEA60) => "a CP210x USB-to-serial chip",
        (0x1A86, 0x7523) => "a CH340 USB-to-serial chip",
        (0x1A86, 0x7522) => "a CH340K USB-to-serial chip",
        (0x1A86, 0x55D3) => "a CH343 USB-to-serial chip",
        (0x1A86, 0x55D4) => "a CH9102 USB-to-serial chip",
        (0x0403, 0x6001) => "an FT232 USB-to-serial chip",
        (0x067B, 0x2303) => "a PL2303 USB-to-serial chip",
        (0x2341, 0x0043) | (0x2341, 0x0001) | (0x2A03, 0x0043) => "an Arduino Uno",
        (0x2341, 0x0042) | (0x2341, 0x0010) => "an Arduino Mega 2560",
        (0x2341, 0x8036) | (0x2341, 0x0036) => "an Arduino Leonardo",
        (0x2E8A, 0x0003) => "a Raspberry Pi Pico waiting for a program",
        (0x2E8A, 0x000F) => "a Raspberry Pi Pico 2 waiting for a program",
        (0x2E8A, 0x000A) | (0x2E8A, 0x0009) => "a Raspberry Pi Pico running a program",
        (0x2E8A, 0x0005) => "a Raspberry Pi Pico running MicroPython",
        (0x2E8A, 0x000C) => "a Raspberry Pi Debug Probe",
        (0x0483, 0x3748) => "an ST-Link V2",
        (0x0483, 0x374B) | (0x0483, 0x3752) => "an ST-Link V2-1",
        (0x0483, 0xDF11) => "an STM32 waiting for a program over USB",
        (0x0D28, 0x0204) => "a micro:bit",
        (0x16D0, 0x0753) => "a Digispark",
        (0x16C0, 0x05DC) => "a USBasp programmer",
        (0x1781, 0x0C9F) => "a USBtinyISP programmer",
        (0x04D8, 0x900A) => "a PICkit 3",
        (0x04D8, 0x9012) => "a PICkit 4",
        (0x1366, _) => "a J-Link debug probe",
        _ => return None,
    })
}

/// A place in a program that is still to be filled for a board, such as `{{LED}}`. The two braces
/// of a text that prints one are none: `"{{\"lit\": true}}"`.
#[cfg(test)]
pub(crate) fn gap_in(text: &str) -> Option<&str> {
    let is_a_job = |letter: u8| letter.is_ascii_uppercase() || letter.is_ascii_digit() || letter == b'_';
    text.split("{{")
        .skip(1)
        .filter_map(|rest| rest.split_once("}}"))
        .map(|(name, _)| name)
        .find(|name| !name.is_empty() && name.bytes().all(is_a_job))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_board_has_its_own_name() {
        let mut ids: Vec<&str> = all().iter().map(|board| board.id).collect();
        ids.sort_unstable();
        let count = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), count, "two boards share an id");
    }

    #[test]
    fn the_rows_of_switches_of_every_chip_are_where_its_register_crate_has_them() {
        // Board, the row that is read, and the pin a sketch drives through it. The
        // addresses are the ones the crates of the chips have (see `Board::pin_rows`):
        // a wrong one here is a program that writes to a place it knows nothing of.
        for (id, out, name, number, is_light) in [
            ("esp32-c3-supermini", 0x6000_4004u32, "GPIO8", 8u8, true),
            ("esp32-c3-devkitm-1", 0x6000_4004, "GPIO4", 4, true),
            ("esp32-c6-devkitc-1", 0x6009_1004, "GPIO10", 10, true),
            ("esp32-devkit-v1", 0x3FF4_4004, "GPIO2", 2, true),
            ("esp32-s3-devkitc-1", 0x6000_4004, "GPIO4", 4, true),
            ("esp32-s2-mini", 0x3F40_4004, "GPIO15", 15, true),
            // The light of the RP2040-Zero wants data, so there it is pin A.
            ("rp2040-zero", 0xD000_0010, "GP2", 2, false),
            ("pico", 0xD000_0010, "GP25", 25, true),
        ] {
            let board = find(id).unwrap();
            let rows = board.pin_rows().unwrap();
            assert_eq!(rows.out, out, "{id}");
            // The row that sets comes straight after the row that is read, and the row
            // that clears after that, on every one of these chips.
            assert_eq!((rows.set, rows.clear), (out + 4, out + 8), "{id}");
            assert_eq!(board.raw_pin(), Some((name, number, is_light)), "{id}");
        }
        // An STM32 has rows for every port, and no lesson writes to them yet.
        for id in ["bluepill", "blackpill-f411"] {
            assert_eq!(find(id).unwrap().pin_rows(), None);
            assert_eq!(find(id).unwrap().raw_pin(), None);
        }
        // What a sketch of such a lesson becomes: the addresses written in, and three
        // lines in which the libraries start the board, on every board.
        let sketch = "const PINS: *const u32 = {{PINS_OUT}} as *const u32;\nconst SET: *mut u32 = {{PINS_SET}} as *mut u32;\nconst CLEAR: *mut u32 = {{PINS_CLEAR}} as *mut u32;\n// {{RAW_PIN_NAME}}\nconst SWITCH: u32 = 1 << {{RAW_PIN}};\n{{RAW_SETUP}}\n";
        let small = find("esp32-c3-supermini").unwrap().fill(sketch);
        assert!(small.contains("0x6000_4004 as *const u32"), "{small}");
        assert!(small.contains("0x6000_4008 as *mut u32") && small.contains("0x6000_400C as *mut u32"));
        assert!(small.contains("// GPIO8, the pin of the light") && small.contains("1 << 8;"));
        assert!(small.contains("let _board = Board::start();"));
        let zero = find("rp2040-zero").unwrap().fill(sketch);
        assert!(zero.contains("0xD000_0010 as *const u32") && zero.contains("0xD000_0014 as *mut u32"));
        assert!(zero.contains("// GP2, pin A of this board") && zero.contains("1 << 2;"));
        assert!(zero.contains("let _pin = board.output(PIN_A);"));
        for board in all().iter().filter(|board| board.pin_rows().is_some()) {
            let filled = board.fill(sketch);
            assert!(!filled.contains("{{"), "{}: {filled}", board.id);
            assert_eq!(filled.lines().count(), small.lines().count(), "{}", board.id);
        }
    }

    #[test]
    fn a_board_that_builds_says_how() {
        for board in all().iter().filter(|board| board.can_build()) {
            assert!(
                !board.chip_name.is_empty(),
                "{} names no chip for the crates",
                board.id
            );
            assert!(!board.target.is_empty(), "{} names no target", board.id);
            assert!(!board.channel.is_empty(), "{} names no toolchain", board.id);
            assert!(
                board.led.is_some(),
                "{} has no pin for a first light",
                board.id
            );
            // What a board lacks, when it builds, is the upload and nothing else.
            assert_eq!(
                board.lacks.is_empty(),
                board.can_upload(),
                "{} says the wrong thing about what it lacks",
                board.id
            );
        }
    }

    #[test]
    fn a_board_that_does_not_build_says_why() {
        for board in all().iter().filter(|board| !board.can_build()) {
            assert!(
                board.lacks.len() > 40,
                "{} does not say what is missing",
                board.id
            );
        }
    }

    #[test]
    fn a_board_that_has_run_says_so_and_no_other_does() {
        // Two kinds of board have had a program of Liyab's on them: `docs/HARDWARE.md` is
        // the record. A board goes on this list when a real one has run something, and
        // not before.
        let ran: Vec<&str> = all()
            .iter()
            .filter(|board| board.has_run())
            .map(|board| board.id)
            .collect();
        assert_eq!(ran, ["esp32-c3-supermini", "rp2040-zero"]);
        for board in all() {
            let sentence = board.standing_sentence();
            if board.has_run() {
                assert!(board.can_upload(), "{} ran, and cannot be uploaded to", board.id);
                assert!(!sentence.contains("not been tried"), "{sentence}");
                assert!(sentence.contains("December 2026"), "{} does not say when", board.id);
            } else {
                assert_eq!(sentence, board.standing.sentence(), "{}", board.id);
            }
        }
        // The group of the boards that build no longer says that none was tried.
        assert!(!Standing::Builds.of_the_group().contains("not been tried"));
    }

    #[test]
    fn the_two_headers_of_a_pin_map_are_the_same_length() {
        for board in all().iter().filter(|board| board.has_pin_map()) {
            assert_eq!(board.left.len(), board.right.len(), "{}", board.id);
        }
    }

    #[test]
    fn a_careful_pin_says_what_to_be_careful_of() {
        for board in all() {
            for pin in board.left.iter().chain(board.right) {
                if matches!(pin.kind, PinKind::Careful | PinKind::Taken) {
                    assert!(!pin.note.is_empty(), "{} {}", board.id, pin.name);
                }
            }
        }
    }

    #[test]
    fn the_light_of_a_sketch_is_the_light_of_the_board() {
        let board = find("esp32-c3-supermini").unwrap();
        let filled = board.fill("Output::new(peripherals.{{LED}}, {{LED_OFF}}, config)");
        assert_eq!(
            filled,
            "Output::new(peripherals.GPIO8, Level::High, config)"
        );
    }

    #[test]
    fn a_pin_of_an_stm32_is_numbered_by_its_letter_and_its_number() {
        assert_eq!(pin_number("PA5"), Some(5));
        assert_eq!(pin_number("PB5"), Some(21));
        assert_eq!(pin_number("PC13"), Some(45));
        assert_eq!(pin_number("PA16"), None);
        // The names of the other chips are read as they were.
        assert_eq!(pin_number("GPIO8"), Some(8));
        assert_eq!(pin_number("GP25"), Some(25));
        assert_eq!(pin_number("PIN_25"), Some(25));
        assert_eq!(pin_number("GND"), None);
        assert_eq!(pin_number("3V3"), None);
    }

    #[test]
    fn every_board_that_builds_says_where_the_parts_go() {
        for board in all().iter().filter(|board| board.can_build()) {
            let wires = board
                .wires()
                .unwrap_or_else(|| panic!("{} has no pins for the examples", board.id));
            let light = board.led.map(|led| led.pin).unwrap_or("");
            let button = board.button.unwrap_or("");
            for (job, pin) in wires.list() {
                // GPIO8 and GP25, or the letter and number of an STM32: PB7.
                let named_right = match board.family {
                    Family::Stm32 => pin.starts_with("PA") || pin.starts_with("PB"),
                    _ => pin.starts_with("GP"),
                };
                assert!(named_right, "{} {job} is '{pin}'", board.id);
                assert!(pin_number(pin).is_some(), "{} {job} is '{pin}'", board.id);
                assert!(
                    pin != light && pin != button,
                    "{} puts {job} on the pin of its light or its button",
                    board.id
                );
                // Where the pins of a board are drawn, a part goes on an ordinary one.
                if board.has_pin_map() {
                    let drawn = board
                        .left
                        .iter()
                        .chain(board.right)
                        .find(|drawn| drawn.name == pin)
                        .unwrap_or_else(|| panic!("{} has no pin {pin} for {job}", board.id));
                    assert_eq!(
                        drawn.kind,
                        PinKind::Io,
                        "{} {job} is on {pin}: {}",
                        board.id,
                        drawn.note
                    );
                }
            }
            assert!(wires.adc_max == 4095 || wires.adc_max == 8191, "{}", board.id);
        }
        assert!(find("arduino-uno").unwrap().wires().is_none());
    }

    #[test]
    fn jobs_an_example_uses_together_are_on_different_pins() {
        // The jobs that share a pin on the smallest board are: I2C with the clock and the
        // data out of SPI, the serial pair with the data in and the chip select of SPI, and
        // the second analog pin with the fourth spare pin. Everything else is apart.
        for board in all().iter().filter(|board| board.can_build()) {
            let w = board.wires().unwrap();
            let groups: [&[&str]; 4] = [
                &[w.sda, w.scl, w.analog, w.analog_b, w.pin_a, w.pin_b, w.pin_c, w.rx, w.tx],
                &[w.sda, w.scl, w.analog, w.pin_a, w.pin_b, w.pin_c, w.pin_d, w.rx, w.tx],
                &[w.sck, w.mosi, w.miso, w.cs, w.analog, w.analog_b, w.pin_a, w.pin_b, w.pin_c],
                &[w.sck, w.mosi, w.miso, w.cs, w.analog, w.pin_a, w.pin_b, w.pin_c, w.pin_d],
            ];
            for group in groups {
                let mut pins = group.to_vec();
                pins.sort_unstable();
                let count = pins.len();
                pins.dedup();
                assert_eq!(pins.len(), count, "{}: two jobs share a pin in {group:?}", board.id);
            }
        }
    }

    #[test]
    fn a_sketch_gets_the_pins_of_its_board_for_every_job() {
        let small = find("esp32-c3-supermini").unwrap();
        assert_eq!(
            small.fill("with_sda(peripherals.{{SDA}}).with_scl(peripherals.{{SCL}})"),
            "with_sda(peripherals.GPIO6).with_scl(peripherals.GPIO7)"
        );
        let old = find("esp32-devkit-v1").unwrap();
        assert_eq!(old.fill("{{ANALOG}} {{ADC_MAX}}"), "GPIO34 4095");
        assert_eq!(find("esp32-s2-mini").unwrap().fill("{{ADC_MAX}}"), "8191");
        for board in all().iter().filter(|board| board.can_build()) {
            let every_job = "{{SDA}} {{SCL}} {{ANALOG}} {{ANALOG_B}} {{PIN_A}} {{PIN_B}} {{PIN_C}} {{PIN_D}} {{SCK}} {{MOSI}} {{MISO}} {{CS}} {{RX}} {{TX}} {{ADC_MAX}}";
            assert!(!board.fill(every_job).contains("{{"), "{}", board.id);
        }
    }

    #[test]
    fn a_pin_is_known_by_the_number_in_its_name() {
        assert_eq!(pin_number("GPIO8"), Some(8));
        assert_eq!(pin_number("GP25"), Some(25));
        assert_eq!(pin_number("PIN_16"), Some(16));
        assert_eq!(pin_number("3V3"), None);
        assert_eq!(pin_number("GND"), None);
        let zero = find("rp2040-zero").unwrap();
        assert_eq!(zero.hal_pin("GP16"), "PIN_16");
        assert_eq!(zero.fill("{{PIN_A}} is p.{{PIN_A_HAL}}"), "GP2 is p.PIN_2");
        assert_eq!(find("esp32-c3-supermini").unwrap().fill("{{SDA_HAL}}"), "GPIO6");
    }

    #[test]
    fn the_boards_with_an_rp2040_are_ones_liyab_writes_a_project_for() {
        for id in ["rp2040-zero", "pico"] {
            let board = find(id).unwrap();
            assert!(board.can_build(), "{id}");
            assert_eq!(board.upload, Upload::Uf2);
            assert_eq!(board.target, "thumbv6m-none-eabi");
        }
        assert!(find("rp2040-zero").unwrap().led.unwrap().pixel);
        assert!(!find("pico").unwrap().led.unwrap().pixel);
        // A board waiting for a program and a board running one are both found by USB.
        assert!(with_usb(0x2E8A, 0x0003).iter().any(|board| board.id == "rp2040-zero"));
    }

    #[test]
    fn the_esp32_on_usb_is_found_by_its_numbers() {
        let found = with_usb(0x303A, 0x1001);
        assert!(found.iter().any(|board| board.id == "esp32-c3-supermini"));
        assert!(found[0].can_build());
        assert!(usb_name(0x303A, 0x1001).is_some());
    }
}
