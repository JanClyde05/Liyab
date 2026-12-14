//! UF2: the file a board takes when it shows up as a drive.
//!
//! The Raspberry Pi Pico family, and many boards with an Adafruit or a TinyUF2 bootloader,
//! are programmed with no tool at all: hold a button, the board appears as a small USB
//! drive, and a `.uf2` file copied onto it becomes the program. This module makes that file
//! from what the compiler made (an ELF file), and finds the drive.
//!
//! The format is Microsoft's (github.com/microsoft/uf2): blocks of 512 bytes, each carrying
//! up to 476 bytes of the program and the address they belong at.

use std::path::{Path, PathBuf};

const MAGIC_START_0: u32 = 0x0A32_4655;
const MAGIC_START_1: u32 = 0x9E5D_5157;
const MAGIC_END: u32 = 0x0AB1_6F30;
/// The flag that says: the word after the count of blocks names the family of the chip.
const HAS_FAMILY: u32 = 0x0000_2000;
/// How much of the program one block carries. Bootloaders of flash chips want whole pages.
const PAGE: usize = 256;

/// The family numbers a bootloader checks before it accepts a file.
pub mod family {
    pub const RP2040: u32 = 0xE48B_FF56;
    /// RP2350 running its ARM cores, as a secure image.
    pub const RP2350_ARM_S: u32 = 0xE48B_FF59;
}

fn word(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..at + 4)?;
    Some(u32::from_le_bytes([four[0], four[1], four[2], four[3]]))
}

fn half(bytes: &[u8], at: usize) -> Option<u16> {
    let two = bytes.get(at..at + 2)?;
    Some(u16::from_le_bytes([two[0], two[1]]))
}

/// The parts of an ELF file that go into flash: where each goes, and its bytes.
pub(crate) fn loaded_parts(elf: &[u8]) -> Result<Vec<(u32, &[u8])>, String> {
    let not_elf = "What the compiler made is not a program file this board can take.";
    if elf.get(..4) != Some(b"\x7fELF") || elf.get(4) != Some(&1) || elf.get(5) != Some(&1) {
        return Err(not_elf.to_string());
    }
    let table = word(elf, 0x1C).ok_or(not_elf)? as usize;
    let size = half(elf, 0x2A).ok_or(not_elf)? as usize;
    let count = half(elf, 0x2C).ok_or(not_elf)? as usize;
    let mut parts = Vec::new();
    for index in 0..count {
        let at = table + index * size;
        let kind = word(elf, at).ok_or(not_elf)?;
        let offset = word(elf, at + 4).ok_or(not_elf)? as usize;
        let address = word(elf, at + 12).ok_or(not_elf)?;
        let length = word(elf, at + 16).ok_or(not_elf)? as usize;
        // 1 is PT_LOAD: a piece that is put into the chip's memory. A piece with no bytes
        // in the file is RAM that starts empty, and is not sent.
        if kind != 1 || length == 0 {
            continue;
        }
        let bytes = elf.get(offset..offset + length).ok_or(not_elf)?;
        parts.push((address, bytes));
    }
    if parts.is_empty() {
        return Err("The program has nothing in it to put on the board.".to_string());
    }
    Ok(parts)
}

/// A UF2 file for a program, for the chips of one family.
///
/// Only what lies in `flash` (first address, one past the last) is sent: a program for a
/// flash chip also describes its RAM, and that is not the bootloader's business.
pub fn from_elf(elf: &[u8], family: u32, flash: (u32, u32)) -> Result<Vec<u8>, String> {
    // Gather the program into whole pages, in the order of their addresses.
    let mut pages: std::collections::BTreeMap<u32, [u8; PAGE]> = std::collections::BTreeMap::new();
    for (address, bytes) in loaded_parts(elf)? {
        if address < flash.0 || address >= flash.1 {
            continue;
        }
        for (index, byte) in bytes.iter().enumerate() {
            let at = address + index as u32;
            let page = pages.entry(at & !(PAGE as u32 - 1)).or_insert([0; PAGE]);
            page[at as usize % PAGE] = *byte;
        }
    }
    if pages.is_empty() {
        return Err("Nothing in the program is meant for the flash memory of this board.".to_string());
    }
    let total = pages.len() as u32;
    let mut file = Vec::with_capacity(pages.len() * 512);
    for (number, (address, page)) in pages.iter().enumerate() {
        let mut block = [0u8; 512];
        let head = [
            MAGIC_START_0,
            MAGIC_START_1,
            HAS_FAMILY,
            *address,
            PAGE as u32,
            number as u32,
            total,
            family,
        ];
        for (index, value) in head.iter().enumerate() {
            block[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        block[32..32 + PAGE].copy_from_slice(page);
        block[508..].copy_from_slice(&MAGIC_END.to_le_bytes());
        file.extend_from_slice(&block);
    }
    Ok(file)
}

/// The UF2 file of a program for an RP2040, whose flash begins at 0x10000000.
pub fn for_rp2040(elf: &[u8]) -> Result<Vec<u8>, String> {
    from_elf(elf, family::RP2040, (0x1000_0000, 0x1100_0000))
}

/// A board that is waiting for a UF2 file: its drive, and what it says it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drive {
    pub root: PathBuf,
    /// The line `Model:` of its INFO_UF2.TXT, such as "Raspberry Pi RP2".
    pub model: String,
    /// The line `Board-ID:` of the same file, such as "RPI-RP2". Empty when it has none.
    pub board_id: String,
}

impl Drive {
    /// Whether it is the loader of an RP2040: the chip of the Pico and of the RP2040-Zero.
    /// A program is copied only onto a drive of the chip it was built for. Other boards
    /// show up as such a drive too, an ESP32-S3 with the right loader among them.
    pub fn is_rp2040(&self) -> bool {
        self.board_id == "RPI-RP2"
    }
}

/// What a folder says about itself, if it is the drive of a board in its bootloader.
pub fn drive_at(root: &Path) -> Option<Drive> {
    let info = std::fs::read_to_string(root.join("INFO_UF2.TXT")).ok()?;
    let line_of = |name: &str| -> Option<String> {
        info.lines()
            .find_map(|line| line.strip_prefix(name))
            .map(|rest| rest.trim().to_string())
    };
    Some(Drive {
        root: root.to_path_buf(),
        model: line_of("Model:").unwrap_or_else(|| "a board".to_string()),
        board_id: line_of("Board-ID:").unwrap_or_default(),
    })
}

#[cfg(windows)]
unsafe extern "system" {
    fn SetErrorMode(mode: u32) -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
}

/// Every board that is waiting for a file right now.
pub fn drives() -> Vec<Drive> {
    let mut found = Vec::new();
    #[cfg(windows)]
    {
        const NO_BOX_ABOUT_A_MISSING_DISK: u32 = 0x0001;
        const REMOVABLE: u32 = 2;
        // Such a board is a removable drive. Only those are looked at, so that a drive on
        // the network is not waited for, and an empty card reader is not asked for a card.
        let before = unsafe { SetErrorMode(NO_BOX_ABOUT_A_MISSING_DISK) };
        for letter in b'D'..=b'Z' {
            let text = format!("{}:\\", letter as char);
            let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
            if unsafe { GetDriveTypeW(wide.as_ptr()) } != REMOVABLE {
                continue;
            }
            if let Some(drive) = drive_at(Path::new(&text)) {
                found.push(drive);
            }
        }
        unsafe { SetErrorMode(before) };
    }
    #[cfg(not(windows))]
    for base in ["/media", "/run/media", "/Volumes"] {
        let Ok(entries) = std::fs::read_dir(base) else { continue };
        for entry in entries.flatten() {
            if let Some(drive) = drive_at(&entry.path()) {
                found.push(drive);
            }
            // On Linux the drive is one folder further in, under the name of the user.
            if let Ok(inner) = std::fs::read_dir(entry.path()) {
                found.extend(inner.flatten().filter_map(|inner| drive_at(&inner.path())));
            }
        }
    }
    found
}

/// Waits for a board of the wanted kind to show up as a drive, but no longer than so
/// long. This is the time somebody has to hold the button and plug the cable in after
/// pressing Upload.
pub fn wait_for_drive(at_most: std::time::Duration, wanted: fn(&Drive) -> bool) -> Option<Drive> {
    let until = std::time::Instant::now() + at_most;
    loop {
        if let Some(drive) = drives().into_iter().find(wanted) {
            return Some(drive);
        }
        if std::time::Instant::now() >= until {
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
}

/// What to tell somebody whose board is not showing up as a drive.
pub const NO_DRIVE: &str = "No board is waiting for a program. Hold the button marked BOOT, press and let go of RESET (or plug the cable in), then let go of BOOT: the board appears as a drive. Then upload again.";

/// Makes the UF2 file of a program, beside the program. Gives where it is, its bytes, and
/// a sentence about it.
pub fn make(elf: &Path, family: u32, flash: (u32, u32)) -> Result<(PathBuf, Vec<u8>, String), String> {
    let program = std::fs::read(elf)
        .map_err(|error| format!("Could not read {}: {error}", elf.display()))?;
    let file = from_elf(&program, family, flash)?;
    let beside = elf.with_extension("uf2");
    std::fs::write(&beside, &file)
        .map_err(|error| format!("Could not write {}: {error}", beside.display()))?;
    let said = format!(
        "Made {} ({} blocks, {} kB of program).",
        beside.display(),
        file.len() / 512,
        file.len() / 512 * PAGE / 1024
    );
    Ok((beside, file, said))
}

/// Copies the UF2 file of a program onto a board that is waiting. Gives back the
/// sentences to show: what was made, and where it went.
pub fn copy_to(drive: &Drive, elf: &Path, family: u32, flash: (u32, u32)) -> Result<Vec<String>, String> {
    let (beside, file, made) = make(elf, family, flash)?;
    let name = beside.file_name().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("sketch.uf2"));
    if let Err(error) = std::fs::write(drive.root.join(&name), &file) {
        // A board restarts the moment it has the last block, and its drive goes with it.
        // The computer may then say the copy failed when all of it arrived. If the drive
        // is gone, the board took the program.
        if drive_at(&drive.root).is_some() {
            return Err(format!(
                "Could not copy the program onto {}: {error}",
                drive.root.display()
            ));
        }
    }
    Ok(vec![
        made,
        format!(
            "Copied onto {} ({}). The board restarts by itself and runs it.",
            drive.root.display(),
            drive.model
        ),
    ])
}

/// What to tell somebody whose drive is of another kind of board than the program is for.
pub fn not_for(drive: &Drive, chip: &str) -> String {
    format!(
        "A board is waiting as a drive ({}), but it is not one with the {chip}, and this program is for the {chip}. Nothing was copied.",
        drive.model
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small ELF file with one piece for flash and one for RAM.
    fn elf_with(flash_bytes: &[u8], flash_at: u32) -> Vec<u8> {
        let mut file = vec![0u8; 52 + 2 * 32];
        file[..4].copy_from_slice(b"\x7fELF");
        file[4] = 1; // 32 bits
        file[5] = 1; // little endian
        file[0x1C..0x20].copy_from_slice(&52u32.to_le_bytes());
        file[0x2A..0x2C].copy_from_slice(&32u16.to_le_bytes());
        file[0x2C..0x2E].copy_from_slice(&2u16.to_le_bytes());
        let data_at = file.len() as u32;
        let mut header = |index: usize, offset: u32, address: u32, length: u32| {
            let at = 52 + index * 32;
            file[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
            file[at + 4..at + 8].copy_from_slice(&offset.to_le_bytes());
            file[at + 8..at + 12].copy_from_slice(&address.to_le_bytes());
            file[at + 12..at + 16].copy_from_slice(&address.to_le_bytes());
            file[at + 16..at + 20].copy_from_slice(&length.to_le_bytes());
        };
        header(0, data_at, flash_at, flash_bytes.len() as u32);
        // RAM that is filled from the file: it must not be sent to the bootloader.
        header(1, data_at + flash_bytes.len() as u32, 0x2000_0000, 4);
        file.extend_from_slice(flash_bytes);
        file.extend_from_slice(&[9, 9, 9, 9]);
        file
    }

    #[test]
    fn a_program_becomes_whole_pages_with_their_addresses() {
        let program: Vec<u8> = (0..300u32).map(|n| (n % 251) as u8).collect();
        let uf2 = for_rp2040(&elf_with(&program, 0x1000_0000)).unwrap();
        // 300 bytes are two pages of 256, and each page is one block of 512.
        assert_eq!(uf2.len(), 1024);
        for (number, block) in uf2.chunks(512).enumerate() {
            assert_eq!(word(block, 0), Some(MAGIC_START_0));
            assert_eq!(word(block, 4), Some(MAGIC_START_1));
            assert_eq!(word(block, 8), Some(HAS_FAMILY));
            assert_eq!(word(block, 12), Some(0x1000_0000 + number as u32 * 256));
            assert_eq!(word(block, 16), Some(256));
            assert_eq!(word(block, 20), Some(number as u32));
            assert_eq!(word(block, 24), Some(2));
            assert_eq!(word(block, 28), Some(family::RP2040));
            assert_eq!(word(block, 508), Some(MAGIC_END));
        }
        // Read the program back out of the blocks: nothing is lost and the rest is zero.
        let back: Vec<u8> = uf2.chunks(512).flat_map(|block| block[32..288].to_vec()).collect();
        assert_eq!(&back[..300], &program[..]);
        assert!(back[300..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn a_piece_that_starts_inside_a_page_lands_at_the_right_place_in_it() {
        let uf2 = for_rp2040(&elf_with(&[0xAA, 0xBB], 0x1000_01FE)).unwrap();
        assert_eq!(uf2.len(), 512);
        assert_eq!(word(&uf2, 12), Some(0x1000_0100));
        assert_eq!(&uf2[32 + 0xFE..32 + 0x100], &[0xAA, 0xBB]);
    }

    #[test]
    fn what_is_not_a_program_is_refused_in_words() {
        assert!(for_rp2040(b"not a program").unwrap_err().contains("not a program file"));
        // A program that has nothing for the flash of this chip: all of it is elsewhere.
        let elsewhere = elf_with(&[1, 2, 3], 0x0800_0000);
        assert!(for_rp2040(&elsewhere).unwrap_err().contains("flash"));
    }

    #[test]
    fn a_program_is_copied_onto_the_drive_as_a_file_beside_its_own() {
        let folder = crate::test_folder("uf2-copy");
        let drive_folder = folder.join("drive");
        std::fs::create_dir_all(&drive_folder).unwrap();
        std::fs::write(drive_folder.join("INFO_UF2.TXT"), "Model: Raspberry Pi RP2\r\n").unwrap();
        let elf = folder.join("blink");
        std::fs::write(&elf, elf_with(&[1, 2, 3, 4], 0x1000_0000)).unwrap();
        let drive = drive_at(&drive_folder).unwrap();
        let said = copy_to(&drive, &elf, family::RP2040, (0x1000_0000, 0x1020_0000)).unwrap();
        assert!(said[0].starts_with("Made ") && said[0].contains("1 blocks"), "{said:?}");
        assert!(said[1].contains("Raspberry Pi RP2"), "{said:?}");
        // The file is kept beside the program, and the same bytes are on the drive.
        let kept = std::fs::read(folder.join("blink.uf2")).unwrap();
        assert_eq!(kept.len(), 512);
        assert_eq!(std::fs::read(drive_folder.join("blink.uf2")).unwrap(), kept);
        // A program that is not one is refused before anything is copied.
        std::fs::write(&elf, b"not a program").unwrap();
        assert!(copy_to(&drive, &elf, family::RP2040, (0x1000_0000, 0x1020_0000)).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_drive_is_known_by_the_file_its_bootloader_keeps_on_it() {
        let folder = crate::test_folder("uf2-drive");
        std::fs::create_dir_all(&folder).unwrap();
        assert_eq!(drive_at(&folder), None);
        std::fs::write(
            folder.join("INFO_UF2.TXT"),
            "UF2 Bootloader v3.0\r\nModel: Raspberry Pi RP2\r\nBoard-ID: RPI-RP2\r\n",
        )
        .unwrap();
        assert_eq!(drive_at(&folder).unwrap().model, "Raspberry Pi RP2");
        assert!(drive_at(&folder).unwrap().is_rp2040());
        // The drive of another kind of board is known for what it is, and is not taken
        // for an RP2040: a program for one chip must not be offered to another.
        std::fs::write(
            folder.join("INFO_UF2.TXT"),
            "TinyUF2 Bootloader 0.18\r\nModel: ESP32-S3 Super Mini\r\nBoard-ID: ESP32S3-SuperMini\r\n",
        )
        .unwrap();
        let other = drive_at(&folder).unwrap();
        assert!(!other.is_rp2040());
        assert!(not_for(&other, "RP2040").contains("ESP32-S3 Super Mini"));
        // The second Pico has another chip, and says so.
        std::fs::write(folder.join("INFO_UF2.TXT"), "Model: Raspberry Pi RP2350\r\nBoard-ID: RP2350\r\n").unwrap();
        assert!(!drive_at(&folder).unwrap().is_rp2040());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
