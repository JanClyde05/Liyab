//! The program as files that the tools for an STM32 open.
//!
//! What the compiler makes is an ELF file with no ending to its name. STM32CubeProgrammer
//! chooses a file by its ending, and the loader that is in every STM32 takes a program as
//! one flat piece. So after a build for such a board Liyab writes two files beside the
//! program: the same file with the ending `.elf`, and the flat piece as `.bin`, which
//! belongs where the flash memory of the chip begins.
//!
//! Liyab does not put either of them on a board. That still wants an ST-Link, or the serial
//! loader of the chip, and a tool for it.

use crate::uf2::loaded_parts;
use std::path::{Path, PathBuf};

/// The program as one flat piece, as it lies in flash from `flash.0` on. `flash` is the
/// first address of the flash memory and one past its last.
///
/// What lies between two parts is filled with 0xFF, which is how erased flash reads. What
/// is meant for RAM is left out, as it is for a UF2 file.
pub fn from_elf(elf: &[u8], flash: (u32, u32)) -> Result<Vec<u8>, String> {
    let room = flash.1.saturating_sub(flash.0) as usize;
    let mut image: Vec<u8> = Vec::new();
    for (address, bytes) in loaded_parts(elf)? {
        if address < flash.0 || address >= flash.1 {
            continue;
        }
        let at = (address - flash.0) as usize;
        let end = at + bytes.len();
        if end > room {
            return Err(format!(
                "The program is {} bytes too long for the flash memory of this board.",
                end - room
            ));
        }
        if image.len() < end {
            image.resize(end, 0xFF);
        }
        image[at..end].copy_from_slice(bytes);
    }
    if image.is_empty() {
        return Err("Nothing in the program is meant for the flash memory of this board.".to_string());
    }
    Ok(image)
}

/// The two files that were written beside a program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Files {
    /// The program as the compiler made it, under a name that ends in `.elf`.
    pub elf: PathBuf,
    /// The program as one flat piece.
    pub bin: PathBuf,
    /// How long the flat piece is.
    pub bytes: usize,
    /// The address the flat piece belongs at.
    pub at: u32,
}

/// Writes the two files beside the program that was built.
pub fn write_beside(program: &Path, flash: (u32, u32)) -> Result<Files, String> {
    let made = std::fs::read(program)
        .map_err(|error| format!("Could not read {}: {error}", program.display()))?;
    let image = from_elf(&made, flash)?;
    let elf = program.with_extension("elf");
    let bin = program.with_extension("bin");
    std::fs::write(&elf, &made).map_err(|error| format!("Could not write {}: {error}", elf.display()))?;
    std::fs::write(&bin, &image).map_err(|error| format!("Could not write {}: {error}", bin.display()))?;
    Ok(Files { elf, bin, bytes: image.len(), at: flash.0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small ELF file: where each of its parts goes, and the bytes of the part.
    fn elf_of(parts: &[(u32, &[u8])]) -> Vec<u8> {
        let mut file = vec![0u8; 52 + 32 * parts.len()];
        file[..4].copy_from_slice(b"\x7fELF");
        file[4] = 1; // 32 bits
        file[5] = 1; // little endian
        file[0x1C..0x20].copy_from_slice(&52u32.to_le_bytes());
        file[0x2A..0x2C].copy_from_slice(&32u16.to_le_bytes());
        file[0x2C..0x2E].copy_from_slice(&(parts.len() as u16).to_le_bytes());
        for (index, (address, bytes)) in parts.iter().enumerate() {
            let at = 52 + 32 * index;
            let offset = file.len() as u32;
            file[at..at + 4].copy_from_slice(&1u32.to_le_bytes());
            file[at + 4..at + 8].copy_from_slice(&offset.to_le_bytes());
            file[at + 8..at + 12].copy_from_slice(&address.to_le_bytes());
            file[at + 12..at + 16].copy_from_slice(&address.to_le_bytes());
            file[at + 16..at + 20].copy_from_slice(&(bytes.len() as u32).to_le_bytes());
            file.extend_from_slice(bytes);
        }
        file
    }

    const FLASH: (u32, u32) = (0x0800_0000, 0x0801_0000);

    #[test]
    fn the_parts_lie_where_they_belong_and_a_gap_reads_as_erased_flash() {
        let elf = elf_of(&[(0x0800_0000, &[1, 2, 3, 4]), (0x0800_0008, &[9, 9])]);
        assert_eq!(
            from_elf(&elf, FLASH).unwrap(),
            [1, 2, 3, 4, 0xFF, 0xFF, 0xFF, 0xFF, 9, 9]
        );
        // The order of the parts in the file does not matter.
        let turned = elf_of(&[(0x0800_0008, &[9, 9]), (0x0800_0000, &[1, 2, 3, 4])]);
        assert_eq!(from_elf(&turned, FLASH).unwrap(), from_elf(&elf, FLASH).unwrap());
    }

    #[test]
    fn what_is_meant_for_ram_is_left_out() {
        let elf = elf_of(&[(0x0800_0000, &[1, 2]), (0x2000_0000, &[7, 7, 7])]);
        assert_eq!(from_elf(&elf, FLASH).unwrap(), [1, 2]);
        let only_ram = elf_of(&[(0x2000_0000, &[7, 7, 7])]);
        assert!(from_elf(&only_ram, FLASH).unwrap_err().contains("flash memory"));
    }

    #[test]
    fn a_program_too_long_for_the_flash_is_refused_in_words() {
        let elf = elf_of(&[(0x0800_0000, &[0; 12])]);
        let said = from_elf(&elf, (0x0800_0000, 0x0800_0008)).unwrap_err();
        assert_eq!(said, "The program is 4 bytes too long for the flash memory of this board.");
        assert!(from_elf(b"not a program", FLASH).is_err());
    }

    #[test]
    fn both_files_are_written_beside_the_program() {
        let folder = crate::test_folder("flat");
        let program = folder.join("blink");
        let elf = elf_of(&[(0x0800_0000, &[1, 2, 3, 4]), (0x2000_0000, &[7])]);
        std::fs::write(&program, &elf).unwrap();
        let files = write_beside(&program, FLASH).unwrap();
        assert_eq!(files.elf, folder.join("blink.elf"));
        assert_eq!(files.bin, folder.join("blink.bin"));
        assert_eq!((files.bytes, files.at), (4, 0x0800_0000));
        assert_eq!(std::fs::read(&files.elf).unwrap(), elf);
        assert_eq!(std::fs::read(&files.bin).unwrap(), [1, 2, 3, 4]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_board_knows_where_its_flash_begins_when_liyab_makes_its_file() {
        let at = |id: &str| crate::boards::find(id).unwrap().flash_at();
        assert_eq!(at("bluepill"), Some(0x0800_0000));
        assert_eq!(at("blackpill-f411"), Some(0x0800_0000));
        assert_eq!(at("rp2040-zero"), Some(0x1000_0000));
        assert_eq!(at("esp32-c3-supermini"), None);
    }
}
