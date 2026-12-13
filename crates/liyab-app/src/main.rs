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
//!       [--version]         say the version, and end
//! ```
//!
//! `LIYAB_HOME` names the folder Liyab keeps everything in. The tests set it.

// No console window behind the application on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod highlight;
mod icons;
mod intro;
mod motion;
mod outro;
mod script;
mod settings;
mod studio;
mod theme;
mod ui_editor;
mod ui_frame;
mod ui_lia;
mod voice;
mod widgets;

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
            "--icon" => {
                let file = words.next().unwrap_or_else(|| stop("--icon needs the name of a file".to_string()));
                std::fs::write(&file, icons::ico()).unwrap_or_else(|error| stop(format!("{file}: {error}")));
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
    use liyab_core::uf2;
    use std::io::Write;
    if !port.is_empty() && uf2::drives().is_empty() {
        // A board that is running a program of the kit restarts as a drive when it is asked.
        // A port that is anything else is left alone.
        match liyab_core::ports::ask_for_the_loader(port) {
            Ok(true) => println!("Asked the board on {port} to restart as a drive."),
            Ok(false) => {}
            Err(problem) => println!("{problem}"),
        }
    }
    println!("Looking for a board that is waiting for a program. Hold its BOOT button and plug it in now, if it is not in yet.");
    let _ = std::io::stdout().flush();
    let Some(drive) = uf2::wait_for_drive(std::time::Duration::from_secs(20)) else {
        println!("{}", uf2::NO_DRIVE);
        return 1;
    };
    println!("Found {} ({}).", drive.root.display(), drive.model);
    let flash = (0x1000_0000, 0x1000_0000 + flash_bytes);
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
