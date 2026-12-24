use std::path::Path;
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

pub fn open_folder(path: &str) {
    if path.is_empty() { return; }
    let _ = Command::new("explorer.exe").arg(path).spawn();
}

pub fn launch_program(path: &str) {
    if path.is_empty() { return; }
    if Path::new(path).exists() {
        let _ = Command::new(path).spawn();
    } else {
        let _ = Command::new("cmd").args(["/C", "start", "", path]).spawn();
    }
}

pub fn open_clsid(clsid: &str) {
    let arg = format!("shell:::{clsid}");
    let _ = Command::new("explorer.exe").arg(arg).spawn();
}

pub fn launch_as_admin(path: &str) {
    let verb = to_wide("runas");
    let file = to_wide(path);
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}