//! A second, tiny process that waits for the first one to end. However that happens, the
//! Windows taskbar comes back.
use smooth_platform::{taskbar, util};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::*;
use windows::Win32::System::Threading::*;

/// What a program that has panicked ends with.
pub const PANIC: u32 = 101;

fn spawn(how: &str, pid: u32) {
    if let Ok(exe) = std::env::current_exe() {
        // Its own process group, so closing a console does not take it along.
        let _ = Command::new(exe).args([how, &pid.to_string()]).creation_flags(CREATE_NEW_PROCESS_GROUP.0 | DETACHED_PROCESS.0).spawn();
    }
}
fn ready(pid: u32) -> HSTRING {
    HSTRING::from(format!("Local\\RustShellReady-{pid}"))
}
pub fn start() -> bool {
    let pid = std::process::id();
    unsafe {
        let Ok(event) = CreateEventW(None, true, false, &ready(pid)) else { return false };
        spawn("--guard", pid);
        let ok = WaitForSingleObject(event, 3000) == WAIT_OBJECT_0;
        let _ = CloseHandle(event);
        ok
    }
}
/// The guard is started by a process that ends at once. That way it belongs to nobody, and
/// "End process tree" in Task Manager does not reach it.
pub fn detach(pid: u32) {
    spawn("--watch", pid);
}

/// The guard itself.
pub fn watch(pid: u32) {
    unsafe {
        let Ok(event) = OpenEventW(EVENT_MODIFY_STATE, false, &ready(pid)) else { return };
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else {
            let _ = CloseHandle(event);
            return;
        };
        let _ = SetEvent(event);
        let _ = CloseHandle(event);
        // Holds almost nothing in memory while it waits.
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);

        let ended = WaitForSingleObject(p, INFINITE) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        if !ended { return; }
    }
    // Recovery only. A crash must never relaunch the shell over the restored desktop.
    let second = Duration::from_secs(1);
    // Explorer itself may be down, or just starting. Wait until there is a taskbar to give back,
    // unless another copy has taken over.
    for _ in 0..600 {
        if !taskbar::hidden() || running() {
            break;
        }
        taskbar::restore();
        if !taskbar::hidden() {
            std::thread::sleep(second * 2);
            if !running() { taskbar::settle(); }
            break;
        }
        std::thread::sleep(second);
    }
}

/// Each data folder has its own instance.
fn name() -> HSTRING {
    let id = util::data_dir().to_string_lossy().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    HSTRING::from(format!("Local\\SmoothShell-{id:016x}"))
}
fn running() -> bool {
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &name()).map(|m| CloseHandle(m)).is_ok() }
}
/// `true` when this is the only instance using this data folder.
pub fn alone() -> bool {
    unsafe {
        let Ok(m) = CreateMutexW(None, false, &name()) else { return false };
        // Kept open until the process ends, but not if it belongs to somebody else: it would outlive them.
        let ours = GetLastError() != ERROR_ALREADY_EXISTS;
        if !ours {
            let _ = CloseHandle(m);
        }
        ours
    }
}
/// Wait for a process to end, but not for longer than that.
pub fn ended(pid: u32, time: Duration) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return true };
        let gone = WaitForSingleObject(p, time.as_millis() as u32) == WAIT_OBJECT_0;
        let _ = CloseHandle(p);
        gone
    }
}
