//! Liyab: write Rust for a microcontroller, build it and put it on the board, with Lia
//! teaching beside the editor. Created by Jan Clyde T. Talosig.
//!
//! Run without arguments for the application. The options below work it without a person,
//! to check a change and to take pictures of it:
//!
//! ```text
//! liyab [--script FILE]     commands that work it as a user would, one a line: `script.rs`
//!       [--do "A; B; C"]    the same, given on the command line
//!       [--aside]           its window off the edge of the screen and not the one in front,
//!                           for a run nobody watches while somebody works at the computer
//!       [--windowed]        open in a window. Without it Liyab fills the whole screen when
//!                           a person opens it, and has its own buttons to put it away, to
//!                           step down into a window (F11) and to close
//!       [--size WIDTHxHEIGHT]   the size of the window, in points
//!       [--icon FILE]       write the mark as a Windows icon file, and end
//!       [--logos FOLDER]    write the pictures of the Microsoft Store package, each the
//!                           mark as the code draws it, into a folder, and end
//!       [--voice-check [N] [--as-before] [--hard]]
//!                           open the sound device as Lia's voice does and play one line
//!                           through it at no loudness, with N threads keeping the
//!                           processor busy (four when not said) at the priority a build
//!                           has, or at the ordinary one with `--hard`; say what the
//!                           device gave and how evenly it was served, and end.
//!                           `--as-before` leaves the thread that fills the device at
//!                           the priority it had up to build 7.
//!       [--uf2 FILE [BYTES [PORT]]]
//!                           make the UF2 file of a built program and copy it onto a board
//!                           that is waiting as a drive, saying each step, and end. BYTES is
//!                           the size of the board's flash. When no drive is there and PORT
//!                           is a Pico-family board that is running, it is first asked to
//!                           become one. The Upload button runs this.
//!       [--sounds FOLDER]   write every sound of the opening and the closing, and each
//!                           of the two whole, as WAV files into a folder, and end
//!       [--choose open FOLDER ANSWER | --choose save FOLDER NAME ANSWER]
//!                           show the window of Windows that chooses a file, alone, as
//!                           File, Open and File, Save as show it, write what was
//!                           chosen in it into the file ANSWER, and end.
//!                           `tools\files-window.ps1` answers that window without a
//!                           hand, to see that Windows is asked rightly
//!       [--recycle FILE ANSWER]
//!                           put a file in the Recycle Bin of Windows, as deleting a
//!                           sketch from the Sketches list does, write into the file
//!                           ANSWER how that went, and end. `tools\recycle-bin.ps1`
//!                           looks in the bin for it and takes it back
//!       [--version]         say the version, and end
//! ```
//!
//! `LIYAB_HOME` names the folder Liyab keeps everything in. The tests set it.

// No console window behind the application on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod aside;
mod autoplay;
mod files;
mod fit_code;
mod for_the_eye;
mod guide;
mod highlight;
mod highlight_web;
mod icons;
mod intro;
mod menus;
mod motion;
mod outro;
mod script;
mod settings;
mod sound;
mod strip_show;
mod studio;
mod table;
mod theme;
mod ui_chats;
mod ui_data;
mod ui_editor;
mod ui_find;
mod ui_frame;
mod ui_lia;
mod ui_offer;
mod ui_peek;
mod ui_ready;
mod ui_serial;
mod voice;
mod widgets;
mod wiring;

use app::{App, Args};
use eframe::egui_wgpu::{self, wgpu};
use std::sync::Arc;

/// Whether a real graphics card of this computer has Direct3D 12: asked of Direct3D
/// itself, before the window is made.
#[cfg(windows)]
fn a_card_has_direct() -> bool {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::DX12,
        flags: wgpu::InstanceFlags::empty(),
        backend_options: wgpu::BackendOptions::from_env_or_default(),
    });
    instance
        .enumerate_adapters(wgpu::Backends::DX12)
        .iter()
        .any(|adapter| adapter.get_info().device_type != wgpu::DeviceType::Cpu)
}

#[cfg(not(windows))]
fn a_card_has_direct() -> bool {
    false
}

/// How the window is drawn. Direct3D 12 alone where a card has it: it is the interface
/// Windows itself relies on, and asking for the others as well only loads their drivers.
/// Memory on the card is asked for a little at a time: the usual 256 MB at a time is right
/// for a game and wasted on an editor.
fn graphics() -> egui_wgpu::WgpuConfiguration {
    let mut setup = egui_wgpu::WgpuSetupCreateNew::default();
    // `WGPU_BACKEND` still overrides the choice, for a machine where it turns out wrong.
    if wgpu::Backends::from_env().is_none() && a_card_has_direct() {
        setup.instance_descriptor.backends = wgpu::Backends::DX12;
    }
    let usual = setup.device_descriptor.clone();
    setup.device_descriptor = Arc::new(move |adapter| wgpu::DeviceDescriptor {
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..usual(adapter)
    });
    egui_wgpu::WgpuConfiguration {
        wgpu_setup: egui_wgpu::WgpuSetup::CreateNew(setup),
        ..Default::default()
    }
}

struct Window {
    aside: bool,
    size: Option<[f32; 2]>,
}

fn stop(message: String) -> ! {
    eprintln!("{message}");
    std::process::exit(2);
}

/// Shows the window of Windows that chooses a file, alone, and writes what was chosen in
/// it into a file: a program that is made for a window has no console to say it on.
/// `open FOLDER ANSWER` or `save FOLDER NAME ANSWER`. Ends with 0 when a file was
/// chosen, with 1 when the window was closed without one.
fn choose_alone(words: &[String]) -> i32 {
    let (chosen, answer) = match words {
        [what, folder, answer] if what == "open" => {
            (files::choose_to_open(std::path::Path::new(folder)), answer)
        }
        [what, folder, name, answer] if what == "save" => {
            (files::choose_to_save(std::path::Path::new(folder), name), answer)
        }
        _ => stop("--choose is written as `--choose open FOLDER ANSWER` or `--choose save FOLDER NAME ANSWER`".to_string()),
    };
    let (said, code) = match chosen {
        Some(path) => (format!("chosen: {}\n", path.display()), 0),
        None => ("nothing was chosen\n".to_string(), 1),
    };
    if let Err(error) = std::fs::write(answer, said) {
        stop(format!("{answer}: {error}"));
    }
    code
}

/// Writes every sound of the opening and the closing, and the two scenes whole, as
/// files to listen to. Says each file and how long it is.
fn write_sounds(folder: &str) -> i32 {
    const RATE: u32 = 44_100;
    let folder = std::path::Path::new(folder);
    if let Err(error) = std::fs::create_dir_all(folder) {
        println!("{}: {error}", folder.display());
        return 1;
    }
    let mut files: Vec<(String, Vec<f32>)> = sound::ALL
        .iter()
        .map(|sound| (sound.file(), sound::make(*sound, RATE)))
        .collect();
    files.push((
        "the-opening".to_string(),
        sound::mix(intro::sounds(), intro::wall(intro::LENGTH) + 1.6, RATE),
    ));
    files.push((
        "the-closing".to_string(),
        sound::mix(&outro::sounds(), outro::LENGTH + 1.2, RATE),
    ));
    // The opening is played slower than it is counted. For whoever draws what is heard:
    // each twentieth of a second of its own count, and the second it is played at.
    let mut clock = String::from("moment seconds\n");
    let mut step = 0;
    while step as f32 * 0.05 <= intro::LENGTH + 0.001 {
        let moment = step as f32 * 0.05;
        clock.push_str(&format!("{moment:.2} {:.3}\n", intro::wall(moment)));
        step += 1;
    }
    let clock_file = folder.join("the-opening-clock.txt");
    if let Err(error) = std::fs::write(&clock_file, clock) {
        println!("{}: {error}", clock_file.display());
        return 1;
    }
    for (name, samples) in files {
        let file = folder.join(format!("{name}.wav"));
        if let Err(error) = std::fs::write(&file, sound::wav(&samples, RATE)) {
            println!("{}: {error}", file.display());
            return 1;
        }
        println!("{:<16} {:.2} s", format!("{name}.wav"), samples.len() as f32 / RATE as f32);
    }
    0
}

fn parse_args() -> (Args, Window) {
    let mut args = Args::default();
    let mut window = Window {
        aside: false,
        size: None,
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--version" => {
                println!("{} {}", liyab_core::FULL_NAME, env!("CARGO_PKG_VERSION"));
                // A Liyab built without her recordings says so, and where it looks for them.
                if !voice::has_voice() {
                    println!("Lia's recordings are not in this program. With lia.bank beside it, she speaks.");
                }
                // And one built without her encoder: she then says what she finds by its words
                // without weighing what the question means, as before Round 16.
                if !liyab_core::tutor::gate_at_work() {
                    println!("Lia's encoder is not in this program. With lia-sense.bin beside it, she weighs what a question means.");
                }
                // Or without the second network, which reads a question together with a note.
                if !liyab_core::tutor::judge_at_work() {
                    println!("Lia's judge is not in this program. With lia-check.bin beside it, she reads a note with the question before she says it.");
                }
                std::process::exit(0);
            }
            "--script" => {
                let file = words.next().unwrap_or_else(|| stop("--script needs the name of a file".to_string()));
                let text = std::fs::read_to_string(&file).unwrap_or_else(|error| stop(format!("{file}: {error}")));
                args.commands.extend(script::parse(&text).unwrap_or_else(|error| stop(format!("{file}: {error}"))));
            }
            "--do" => {
                let text = words.next().unwrap_or_else(|| stop("--do needs commands".to_string()));
                args.commands.extend(script::parse(&text).unwrap_or_else(|error| stop(error)));
            }
            "--uf2" => {
                let file = words.next().unwrap_or_else(|| stop("--uf2 needs the program to send".to_string()));
                let flash = words.next().and_then(|word| word.parse::<u32>().ok()).unwrap_or(2 * 1024 * 1024);
                let port = words.next().unwrap_or_default();
                std::process::exit(send_uf2(&file, flash, &port));
            }
            "--sounds" => {
                let folder = words.next().unwrap_or_else(|| stop("--sounds needs the name of a folder".to_string()));
                std::process::exit(write_sounds(&folder));
            }
            "--choose" => {
                let rest: Vec<String> = words.by_ref().collect();
                std::process::exit(choose_alone(&rest));
            }
            "--recycle" => {
                let file = words.next().unwrap_or_else(|| stop("--recycle needs the file to put in the bin".to_string()));
                let answer = words.next().unwrap_or_else(|| stop("--recycle needs a file to write the answer into".to_string()));
                let (said, code) = match files::recycle(std::path::Path::new(&file)) {
                    Ok(()) => ("in the Recycle Bin\n".to_string(), 0),
                    Err(why) => (format!("{why}\n"), 1),
                };
                std::fs::write(&answer, said).unwrap_or_else(|error| stop(format!("{answer}: {error}")));
                std::process::exit(code);
            }
            "--icon" => {
                let file = words.next().unwrap_or_else(|| stop("--icon needs the name of a file".to_string()));
                std::fs::write(&file, icons::ico()).unwrap_or_else(|error| stop(format!("{file}: {error}")));
                std::process::exit(0);
            }
            "--logos" => {
                let folder = words.next().unwrap_or_else(|| stop("--logos needs a folder".to_string()));
                let folder = std::path::PathBuf::from(folder);
                std::fs::create_dir_all(&folder).unwrap_or_else(|error| stop(format!("{}: {error}", folder.display())));
                for (name, _, _, png) in icons::store_logos() {
                    let file = folder.join(name);
                    std::fs::write(&file, png).unwrap_or_else(|error| stop(format!("{}: {error}", file.display())));
                }
                std::process::exit(0);
            }
            "--voice-check" => {
                let rest: Vec<String> = words.by_ref().collect();
                let busy = rest.iter().find_map(|word| word.parse::<usize>().ok()).unwrap_or(4);
                let lifted = !rest.iter().any(|word| word == "--as-before");
                let hard = rest.iter().any(|word| word == "--hard");
                match voice::check_line("a-button/0", busy, lifted, hard) {
                    Ok(report) => {
                        println!("{report}");
                        std::process::exit(0);
                    }
                    Err(problem) => {
                        println!("{problem}");
                        std::process::exit(1);
                    }
                }
            }
            "--aside" => window.aside = true,
            "--windowed" => args.plain_window = true,
            "--size" => {
                let text = words.next().unwrap_or_default();
                let size = text.split_once('x').and_then(|(width, height)| Some([width.parse::<f32>().ok()?, height.parse::<f32>().ok()?]));
                window.size = Some(size.unwrap_or_else(|| stop(format!("--size is written as 1280x720, not `{text}`"))));
            }
            other => stop(format!("`{other}` is not an option of Liyab. See the top of main.rs for the ones there are.")),
        }
    }
    (args, window)
}

/// Puts a program on a board that takes it as a file, saying each step as it is done.
/// The board has twenty seconds to show up as a drive: time to hold its button and plug
/// the cable in after pressing Upload.
fn send_uf2(file: &str, flash_bytes: u32, port: &str) -> i32 {
    use liyab_core::ports::Asked;
    use liyab_core::uf2;
    use std::io::Write;
    // The program is made into its file before the board is asked for anything. A board
    // must not be left waiting as a drive for a program that is not there: a wrong name
    // left one so on 14 December 2026.
    let flash = (0x1000_0000, 0x1000_0000 + flash_bytes);
    if let Err(problem) = uf2::make(std::path::Path::new(file), uf2::family::RP2040, flash) {
        println!("{problem}");
        println!("The board was not asked for anything, and runs what it ran.");
        return 1;
    }
    let waiting = uf2::drives().into_iter().any(|drive| drive.is_rp2040());
    let mut asked = false;
    if !port.is_empty() && !waiting {
        // A board that is running a program of the kit, or MicroPython, restarts as a drive
        // when it is asked. A port that is anything else is left alone.
        match liyab_core::ports::ask_for_the_loader(port) {
            Ok(Asked::At1200Baud) => {
                asked = true;
                println!("Asked the board on {port} to restart as a drive.");
            }
            Ok(Asked::MicroPython) => {
                asked = true;
                println!("The board on {port} runs MicroPython. Asked it to restart as a drive. This program takes MicroPython's place on the board. To have MicroPython again, copy its UF2 file onto the board the same way.");
            }
            Ok(Asked::NotSuchABoard) => {}
            Err(problem) => println!("{problem}"),
        }
    }
    if asked {
        println!("Waiting for its drive.");
    } else if !waiting {
        println!("Looking for a board that is waiting for a program. Hold its BOOT button and plug it in now, if it is not in yet.");
    }
    let _ = std::io::stdout().flush();
    let Some(drive) = uf2::wait_for_drive(std::time::Duration::from_secs(20), uf2::Drive::is_rp2040) else {
        // A drive of another kind of board is not written to. It is said that it is there.
        match uf2::drives().first() {
            Some(other) => println!("{}", uf2::not_for(other, "RP2040")),
            None => println!("{}", uf2::NO_DRIVE),
        }
        return 1;
    };
    println!("Found {} ({}).", drive.root.display(), drive.model);
    match uf2::copy_to(&drive, std::path::Path::new(file), uf2::family::RP2040, flash) {
        Ok(said) => {
            for line in said {
                println!("{line}");
            }
            0
        }
        Err(problem) => {
            println!("{problem}");
            1
        }
    }
}

/// Keeps what a fault said in a file in Liyab's home: a window that vanishes without a
/// word cannot be mended.
fn keep_faults() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |fault| {
        let home = liyab_core::paths::Paths::find().home;
        let _ = std::fs::create_dir_all(&home);
        let _ = std::fs::write(
            home.join("last-fault.txt"),
            format!("{} {}\n{fault}\n", liyab_core::FULL_NAME, env!("CARGO_PKG_VERSION")),
        );
        usual(fault);
    }));
}

fn main() -> eframe::Result {
    let (args, window) = parse_args();
    keep_faults();
    const ICON: usize = 64;
    let icon = eframe::egui::IconData {
        rgba: icons::window_icon(ICON),
        width: ICON as u32,
        height: ICON as u32,
    };
    let mut args = args;
    args.plain_window |= window.aside || window.size.is_some();
    // A window that a script runs off the screen never takes the keyboard: see `aside`.
    aside::asked_for(window.aside);
    let scripted = !args.commands.is_empty();
    let size = window.size.unwrap_or([1280.0, 720.0]);
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title(liyab_core::FULL_NAME)
        .with_inner_size(size)
        // Small enough for a 1366 by 768 screen set to 125 %, which leaves 1093 by 558.
        .with_min_inner_size([960.0, 540.0])
        .with_icon(Arc::new(icon));
    if window.aside {
        // Off the edge of the screen, where it is in nobody's way, and never the window
        // in front: whoever works at the computer meanwhile cannot type into it.
        viewport = viewport
            .with_position([-size[0] - 160.0, 24.0])
            .with_active(false)
            .with_clamp_size_to_monitor_size(false);
    } else if !scripted && window.size.is_none() {
        viewport = viewport.with_maximized(true);
    }
    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: graphics(),
        ..Default::default()
    };
    let ended = eframe::run_native(
        liyab_core::NAME,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, args)))),
    );
    if app::script_failed() {
        // A script expected the window to say something and it said something else, or a
        // picture the script asked for did not come.
        std::process::exit(3);
    }
    ended
}
