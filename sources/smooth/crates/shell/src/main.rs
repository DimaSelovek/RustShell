#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod rustshell;
mod acts;
mod app;
mod clips;
mod drop;
mod guard;
mod icons;
mod input;
mod install;
mod jobs;
mod layout;
mod overlay;
mod pick;
mod render;
mod search;
mod state;
mod surface;
mod take;
mod ui;
mod uia;
mod update;
mod views;
mod win;

use smooth_platform::{taskbar, util};
use std::time::{Duration, Instant};
use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
use windows::Win32::UI::HiDpi::*;

const HELP: &str = "RustShell [option]
  (nothing)     apply the saved Start, taskbar and Alt+Tab choices
  --files [path] open the file manager
  --tasks       open the task manager
  --restore     close RustShell and restore the Windows taskbar
  --try         start beside the Windows taskbar: nothing is hidden, no keys are taken
  --quit        end the running copy
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);

fn tool_appearance() {
    use smooth_core::color::{rgb, Color};
    use smooth_core::config::{Config, Design, Theme};
    use winrust_common::style::{self, Pal};
    let look = Config::load(&app::file("config.toml")).look;
    if look.design != Design::Material { return; }
    let system = util::system_look();
    let dark = match look.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => system.dark,
    };
    let seed = Color::parse(&look.accent).or_else(|| system.accent.map(rgb)).unwrap_or(rgb(0x7aa2f7));
    let native = |c: Color| {
        let byte = |v: f32| (v * 255.0).round() as u8;
        style::rgb(byte(c.r), byte(c.g), byte(c.b))
    };
    let palette = |dark| {
        let p = look.palette(dark, seed);
        Pal {
            bg: native(p.solid), hover: native(p.card), active: native(p.raised),
            line: native(p.solid.mix(p.text, 0.15)), accent: native(p.accent),
            text: native(p.text), dim: native(p.dim),
        }
    };
    style::set_shell_tones(palette(false), palette(true), dark);
}

fn main() {
    // Each role owns its own Win32 event loop. Dispatch before taking the shell mutex.
    let args: Vec<String> = winrust_common::launch::args().skip(1).collect();
    if let Some(first) = args.first() {
        let files = || { tool_appearance(); rust_explorer::run() };
        match first.as_str() {
            "--tasks" | "--real-taskmgr" => { tool_appearance(); return rtaskmgr_win32::run(); }
            "--files" | "--bin" | "--new-window" => return files(),
            s if std::path::Path::new(s).is_absolute() || s.starts_with("/select,") => return files(),
            _ => {}
        }
    }
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if !matches!(first, "" | "--try" | "--quit" | "--restore" | "--guard" | "--watch" | "--handover" | taskbar::PLACE | "--render" | "--version" | "--help" | "-h" | "/?") {
        std::process::exit(2);
    }
    if matches!(first, "--render" | "--help" | "-h" | "/?" | "--version") {
        // A program without a console can still write to the one it was started from.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
    let end = |r: windows::core::Result<()>| {
        if let Err(e) = r {
            install::failed(&e);
            std::process::exit(1);
        }
    };
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    smooth_core::i18n::set_language(util::system_language());
    match first {
        "" | "--try" => run(first == "--try"),
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        taskbar::PLACE => taskbar::place(&args[1..]),
        "--handover" => update::hand_over(arg(1).parse().unwrap_or(0), arg(2), &args[3.min(args.len())..]),
        "--quit" | "--restore" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                if !guard::ended(pid, Duration::from_secs(8)) && first == "--quit" {
                    std::process::exit(1);
                }
            }
            if first == "--restore" {
                taskbar::restore();
                end(install::set_autostart(false));
                if taskbar::hidden() || win::there() { std::process::exit(1); }
            }
        }
        "--install" => end(install::install()),
        "--uninstall" => end(install::uninstall()),
        "--claude-statusline" => install::claude_line(),
        "--version" => println!("RustShell {}", env!("CARGO_PKG_VERSION")),
        "--help" | "-h" | "/?" => println!("{HELP}"),
        other => {
            eprintln!("unknown option: {other}\n{HELP}");
            std::process::exit(2);
        }
    }
}

fn run(trial: bool) {
    let since = Instant::now();
    while !guard::alone() {
        // The other copy may be about to end. Then this one takes its place.
        match win::call(win::Call::Show) {
            Some(pid) if !guard::ended(pid, Duration::from_millis(1500)) => return,
            _ if since.elapsed() > Duration::from_secs(5) => return,
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    if taskbar::hidden() { taskbar::give_back(PATIENCE); }
    // Never hide Explorer until a second process has a handle to this one.
    let trial = trial || screens != 0 || taskbar::hidden() || !guard::start();
    let how = app::Run { trial, hands_off: var("SMOOTH_TEST").is_some(), screens };
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
    }));
    match std::panic::catch_unwind(|| app::start(how)) {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            if !trial { taskbar::give_back(PATIENCE); }
            install::failed(&e);
            std::process::exit(1);
        }
        Err(_) => {
            if !trial { taskbar::give_back(PATIENCE); }
            std::process::exit(guard::PANIC as i32);
        }
    }
}
