//! Give each of Lia's frames its own compressed stream. The IDE does not need
//! a video player, enormous GPU textures, or a copy of any full sheet.
use miniz_oxide::deflate::compress_to_vec;
use std::env;
use std::fs::{self, File};
use std::io::BufReader;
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
fn hand_over_the_voice() {
    let bank = Path::new("../../assets/lia.bank");
    println!("cargo:rerun-if-changed=../../assets/lia.bank");
    let given = if bank.is_file() {
        std::path::absolute(bank).unwrap()
    } else {
        let empty = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("no-lia.bank");
        fs::write(&empty, [0u8; 4]).unwrap();
        println!("cargo:warning=assets/lia.bank is not there: this Liyab is built without Lia's voice, and looks for lia.bank beside the program when it runs");
        empty
    };
    println!("cargo:rustc-env=LIA_BANK={}", given.display());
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
