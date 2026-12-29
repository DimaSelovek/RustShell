#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod rustshell;
mod acts;
mod app;
mod ask;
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
mod start;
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
  --settings    open RustShell settings, even if all islands are hidden
  --restore     close RustShell and restore Windows taskbar and folder handler
  --default-explorer register RustShell for opening ordinary folders
  --restore-explorer restore previous folder handler, without closing RustShell
  --try         start beside the Windows taskbar: nothing is hidden, no keys are taken
  --quit        end the running copy
  --version";

/// How long to wait for Explorer where there is nothing else to do.
const PATIENCE: Duration = Duration::from_secs(2);
static TRIAL_RUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

fn encode_tones(p: smooth_core::color::Palette) -> String {
    let c = |v: smooth_core::color::Color| p.solid.mix(v, v.a).hex();
    [p.dark.to_string(), p.solid.hex(), c(p.card), c(p.raised), c(p.line), c(p.accent), c(p.text), c(p.dim)].join(",")
}

fn decode_tones(s: &str) -> Option<(bool, winrust_common::style::Pal)> {
    use winrust_common::style::{Pal, rgb};
    let mut parts = s.split(',');
    let dark = parts.next()?.parse().ok()?;
    let mut next = || {
        let c = smooth_core::color::Color::parse(parts.next()?)?;
        let q = |v: f32| (v * 255.0).round() as u8;
        Some(rgb(q(c.r), q(c.g), q(c.b)))
    };
    Some((dark, Pal { bg: next()?, hover: next()?, active: next()?, line: next()?, accent: next()?, text: next()?, dim: next()? }))
}

#[test]
fn shell_palette_roundtrip() {
    use smooth_core::color::{Palette, rgb};
    for dark in [true, false] {
        for p in [Palette::new(dark, rgb(0xf99379), 0.62), Palette::material(dark, rgb(0xf99379))] {
            let (mode, native) = decode_tones(&encode_tones(p)).unwrap();
            assert_eq!(mode, dark);
            assert_ne!(native.hover, native.text);
            assert_ne!(native.bg, native.active);
            assert_ne!(native.dim, native.text);
        }
    }
}

fn tool_appearance(tasks: bool) {
    use smooth_core::color::{rgb, Color};
    use smooth_core::config::{Config, Theme};
    use winrust_common::style;
    let look = Config::load(&app::file("config.toml")).look;
    let system = util::system_look();
    let dark = match look.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::Auto => system.dark,
    };
    let seed = Color::parse(&look.accent).or_else(|| system.accent.map(rgb)).unwrap_or(rgb(0x7aa2f7));
    let fallback = |mode| decode_tones(&encode_tones(look.palette(mode, seed))).unwrap().1;
    let (mut light, mut night) = (fallback(false), fallback(true));
    let dark = if let Some((mode, pal)) = std::env::var("RUSTSHELL_TONES").ok().and_then(|v| decode_tones(&v)) {
        if mode { night = pal; } else { light = pal; }
        mode
    } else { dark };
    style::set_shell_tones(light, night, dark);
    if system.transparency && util::win11() {
        winrust_common::mica::configure(if tasks { look.mica_tasks } else { look.mica_files });
    }
}

fn main() {
    // Each role owns its own Win32 event loop. Dispatch before taking the shell mutex.
    let args: Vec<String> = winrust_common::launch::args().skip(1).collect();
    if let Some(first) = args.first() {
        let files = || { tool_appearance(false); rust_explorer::run() };
        match first.as_str() {
            "--tasks" | "--real-taskmgr" => { tool_appearance(true); return rtaskmgr_win32::run(); }
            "--files" | "--bin" | "--new-window" => return files(),
            s if std::path::Path::new(s).is_absolute() || s.starts_with("/select,") => return files(),
            _ => {}
        }
    }
    let arg = |i: usize| args.get(i).map_or("", |s| s.as_str());
    let first = arg(0);
    if !matches!(first, "" | "--try" | "--quit" | "--restore" | "--guard" | "--watch" | "--handover" | "--default-explorer" | "--restore-explorer" | "--settings" | "--install" | "--uninstall" | "--claude-statusline" | "--render" | "--version" | "--help" | "-h" | "/?") {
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
    smooth_core::i18n::set_language(util::system_look().language);
    match first {
        "" | "--try" | "--settings" => run(first == "--try", first == "--settings"),
        "--render" => {
            if let Err(e) = render::run(&args[1..]) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        "--guard" => guard::detach(arg(1).parse().unwrap_or(0)),
        "--watch" => guard::watch(arg(1).parse().unwrap_or(0)),
        "--handover" => update::hand_over(arg(1).parse().unwrap_or(0), arg(2), &args[3.min(args.len())..]),
        "--default-explorer" => end(install::set_default_explorer(true)),
        "--restore-explorer" => end(install::set_default_explorer(false)),
        "--quit" | "--restore" => {
            // Come back only when it is gone, so that whatever follows can start a new one.
            if let Some(pid) = win::call(win::Call::Quit) {
                if !guard::ended(pid, Duration::from_secs(8)) && first == "--quit" {
                    std::process::exit(1);
                }
            }
            if first == "--restore" {
                guard::give_back();
                end(install::set_default_explorer(false));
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

fn run(trial: bool, open_settings: bool) {
    let since = Instant::now();
    while !guard::alone() {
        // One that is about to end no longer answers. Then this one takes its place.
        if win::call(if open_settings { win::Call::Settings } else { win::Call::Show }).is_some() || since.elapsed() > Duration::from_secs(5) {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let var = |k: &str| std::env::var(k).ok();
    let screens = var("SMOOTH_SCREEN").map_or(0, |s| s.split(',').filter_map(|n| n.trim().parse::<u32>().ok()).filter(|n| *n < 32).fold(0, |bits, n| bits | 1 << n));
    if !trial && screens == 0 && taskbar::hidden() { taskbar::give_back(PATIENCE); }
    // Never hide Explorer until a second process has a handle to this one.
    let trial = trial || screens != 0 || taskbar::hidden() || !guard::start();
    TRIAL_RUN.store(trial, std::sync::atomic::Ordering::Relaxed);
    let how = app::Run { trial, hands_off: var("SMOOTH_TEST").is_some(), screens };
    if !trial && !how.hands_off { install::mend_autostart(); }
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        let text = format!("{} {}\n{p}\n{}\n", smooth_core::APP, env!("CARGO_PKG_VERSION"), std::backtrace::Backtrace::force_capture());
        let _ = std::fs::write(util::data_dir().join("crash.txt"), text);
        before(p);
        panicked()
    }));
    match std::panic::catch_unwind(|| app::start(how, open_settings)) {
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

/// Ends what cannot go on, without going back up the stack: the code for that would be a third of the program.
fn panicked() -> ! {
    // Our own threads have names, and each does one thing. That one stops then, the rest goes on.
    if std::thread::current().name().is_some_and(|n| n != "main") {
        util::end_thread();
    }
    smooth_core::store::finish_writing();
    if !TRIAL_RUN.load(std::sync::atomic::Ordering::Relaxed) { taskbar::give_back(PATIENCE); }
    util::end_process(guard::PANIC)
}
