//! Give each of Lia's frames its own compressed stream. The IDE does not need
//! a video player, enormous GPU textures, or a copy of any full sheet.
use miniz_oxide::deflate::compress_to_vec;
use std::env;
use std::fs::{self, File};
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

/// Every sheet has twelve tiles a row, in the order the frames are played.
const COLUMNS: usize = 12;

/// Packs one sheet of `assets/lia`. A sheet may end with empty tiles that only
/// fill its last row: a tile with nothing in it is not a frame of Lia.
fn pack(name: &str, tile_w: usize, tile_h: usize) {
    let path = format!("../../assets/lia/{name}.png");
    println!("cargo:rerun-if-changed={path}");
    let decoder = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let info = reader.info();
    assert_eq!(info.color_type, png::ColorType::Indexed);
    assert_eq!(info.bit_depth, png::BitDepth::Eight);
    assert_eq!(info.width as usize, tile_w * COLUMNS, "{name}: width");
    assert_eq!(info.height as usize % tile_h, 0, "{name}: whole rows");
    assert_eq!(info.trns.as_deref(), Some(&[0][..]));
    let rows = info.height as usize / tile_h;
    let palette = info.palette.as_deref().unwrap().to_vec();
    assert_eq!(palette.len(), 256 * 3);
    let stride = tile_w * COLUMNS;
    let mut indices = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut indices).unwrap();
    let tile = |frame: usize| {
        let origin = frame / COLUMNS * tile_h * stride + frame % COLUMNS * tile_w;
        let mut tile = Vec::with_capacity(tile_w * tile_h);
        for row in 0..tile_h {
            let left = origin + row * stride;
            tile.extend_from_slice(&indices[left..left + tile_w]);
        }
        tile
    };
    let mut frames = rows * COLUMNS;
    while frames > 0 && tile(frames - 1).iter().all(|index| *index == 0) {
        frames -= 1;
    }
    assert!(frames > (rows - 1) * COLUMNS, "{name}: an empty row");
    // RGB palette, the number of frames, absolute 32-bit byte offsets, then the
    // DEFLATE-compressed palette indices in frame order. Index zero is transparent.
    let mut pack = palette;
    pack.extend_from_slice(&u32::try_from(frames).unwrap().to_le_bytes());
    let offsets = pack.len();
    pack.resize(offsets + (frames + 1) * 4, 0);
    for frame in 0..=frames {
        let start = offsets + frame * 4;
        let offset = u32::try_from(pack.len()).unwrap();
        pack[start..start + 4].copy_from_slice(&offset.to_le_bytes());
        if frame < frames {
            pack.extend_from_slice(&compress_to_vec(&tile(frame), 5));
        }
    }
    let out = env::var_os("OUT_DIR").unwrap();
    fs::write(Path::new(&out).join(name), pack).unwrap();
}

/// The program file carries the mark, and says what it is and who made it: what a
/// folder, the taskbar and the Details of the file show. `assets/liyab.ico` is written
/// by `liyab --icon`, and a test holds it to the mark the code draws.
fn dress_the_program_file() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let icon = "../../assets/liyab.ico";
    println!("cargo:rerun-if-changed={icon}");
    let creator = env!("CARGO_PKG_AUTHORS");
    let mut resource = winresource::WindowsResource::new();
    resource
        .set_icon(icon)
        .set("ProductName", "Liyab IDE")
        .set("FileDescription", "Liyab IDE")
        .set("CompanyName", creator)
        .set("LegalCopyright", &format!("Created by {creator}"));
    // A computer without the resource compiler still builds Liyab, with a plain file.
    if let Err(error) = resource.compile() {
        println!("cargo:warning=the program file has no icon: {error}");
    }
}

/// Lia's recordings are one large file, `assets/lia.bank`, which is made by
/// `tools/make_lia.py` and is not in the repository. When it is there it is built into
/// the program, so that Liyab is one file to start. When it is not, Liyab is built with
/// an empty bank, and looks for `lia.bank` beside the program when it runs.
///
/// On Windows the linker gets it, and the compiler never sees it. With `include_bytes!`
/// rustc kept the 320 MB several times over, and on 26 December 2026 a build ended with
/// "out of memory" on a computer that had 13 GB to give.
fn hand_over_the_voice() {
    println!("cargo:rustc-check-cfg=cfg(bank_is_linked)");
    let bank = Path::new("../../assets/lia.bank");
    println!("cargo:rerun-if-changed=../../assets/lia.bank");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let given = if bank.is_file() {
        std::path::absolute(bank).unwrap()
    } else {
        let empty = out.join("no-lia.bank");
        fs::write(&empty, [0u8; 4]).unwrap();
        println!("cargo:warning=assets/lia.bank is not there: this Liyab is built without Lia's voice, and looks for lia.bank beside the program when it runs");
        empty
    };
    let windows = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let machine = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") if windows => Some(0x8664u16),
        Ok("aarch64") if windows => Some(0xAA64),
        _ => None,
    };
    let Some(machine) = machine else {
        println!("cargo:rustc-env=LIA_BANK={}", given.display());
        return;
    };
    let object = out.join("lia-bank.obj");
    let bytes = as_an_object(&given, &object, machine).unwrap();
    println!("cargo:rustc-link-arg={}", object.display());
    println!("cargo:rustc-env=LIA_BANK_BYTES={bytes}");
    println!("cargo:rustc-cfg=bank_is_linked");
}

/// Writes an object file that holds a file and nothing else, under the name `LIA_BANK`:
/// a head, one section of data that is only read, the bytes, and one symbol for the
/// first of them. Gives how many bytes there are.
fn as_an_object(given: &Path, object: &Path, machine: u16) -> std::io::Result<u64> {
    const HEADS: u32 = 20 + 40;
    let mut from = File::open(given)?;
    let bytes = from.metadata()?.len();
    let padded = u32::try_from(bytes.next_multiple_of(4)).expect("a section holds less than 4 GB");
    let mut head = Vec::new();
    // The head of the file: the machine, one section, no time, where the symbols begin
    // and how many there are.
    head.extend_from_slice(&machine.to_le_bytes());
    head.extend_from_slice(&1u16.to_le_bytes());
    head.extend_from_slice(&0u32.to_le_bytes());
    head.extend_from_slice(&(HEADS + padded).to_le_bytes());
    head.extend_from_slice(&1u32.to_le_bytes());
    head.extend_from_slice(&[0; 4]);
    // The head of the section: its name, its size and where its bytes begin.
    head.extend_from_slice(b".rdata\0\0");
    head.extend_from_slice(&[0; 8]);
    head.extend_from_slice(&padded.to_le_bytes());
    head.extend_from_slice(&HEADS.to_le_bytes());
    head.extend_from_slice(&[0; 12]);
    // Data with a value, that can be read, on a multiple of sixteen bytes.
    head.extend_from_slice(&0x4050_0040u32.to_le_bytes());
    let mut to = std::io::BufWriter::new(File::create(object)?);
    to.write_all(&head)?;
    std::io::copy(&mut from, &mut to)?;
    to.write_all(&vec![0; padded as usize - bytes as usize])?;
    // The symbol: eight letters, at the start of section 1, seen from outside. After it
    // an empty table for longer names.
    to.write_all(b"LIA_BANK")?;
    to.write_all(&0u32.to_le_bytes())?;
    to.write_all(&1u16.to_le_bytes())?;
    to.write_all(&0u16.to_le_bytes())?;
    to.write_all(&[2, 0])?;
    to.write_all(&4u32.to_le_bytes())?;
    to.flush()?;
    Ok(bytes)
}

fn main() {
    hand_over_the_voice();
    // The two approved takes: every angle of her, and her face.
    pack("body", 240, 360);
    pack("close", 272, 240);
    // What she does beside the editor, on the camera of the body take.
    pack("idle", 240, 360);
    pack("glance", 240, 360);
    pack("present", 240, 360);
    dress_the_program_file();
}
