use crossbeam_channel::{Receiver, Sender};
use global_hotkey::{hotkey::{Code, HotKey, Modifiers}, GlobalHotKeyEvent, GlobalHotKeyManager};
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::*;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy)]
pub enum TriggerEvent {
    Fired,
}

static HOOK_TX: OnceLock<Sender<TriggerEvent>> = OnceLock::new();

unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 && wparam.0 as u32 == WM_MBUTTONDOWN {
        if let Some(tx) = HOOK_TX.get() {
            let _ = tx.send(TriggerEvent::Fired);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

pub fn start_mouse_middle_hook(tx: Sender<TriggerEvent>) {
    HOOK_TX.set(tx).ok();
    std::thread::spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0);
        if hook.is_err() { return; }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

pub struct HotkeyState {
    pub _manager: Option<GlobalHotKeyManager>,
    pub rx: Receiver<TriggerEvent>,
}

fn parse_keyboard(s: &str) -> Option<(Option<Modifiers>, Code)> {
    let mut mods = Modifiers::empty();
    let mut code = None;
    for part in s.split('+') {
        match part.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "shift" => mods |= Modifiers::SHIFT,
            "alt" => mods |= Modifiers::ALT,
            "win" | "super" => mods |= Modifiers::SUPER,
            _ => { code = code_from_name(part.trim()); }
        }
    }
    code.map(|c| (if mods.is_empty() { None } else { Some(mods) }, c))
}

fn code_from_name(name: &str) -> Option<Code> {
    let up = name.to_ascii_uppercase();
    match up.as_str() {
        "SPACE" => Some(Code::Space),
        "ENTER" => Some(Code::Enter),
        "TAB" => Some(Code::Tab),
        "ESC" | "ESCAPE" => Some(Code::Escape),
        "`" | "BACKQUOTE" => Some(Code::Backquote),
        "A" => Some(Code::KeyA), "B" => Some(Code::KeyB), "C" => Some(Code::KeyC),
        "D" => Some(Code::KeyD), "E" => Some(Code::KeyE), "F" => Some(Code::KeyF),
        "G" => Some(Code::KeyG), "H" => Some(Code::KeyH), "I" => Some(Code::KeyI),
        "J" => Some(Code::KeyJ), "K" => Some(Code::KeyK), "L" => Some(Code::KeyL),
        "M" => Some(Code::KeyM), "N" => Some(Code::KeyN), "O" => Some(Code::KeyO),
        "P" => Some(Code::KeyP), "Q" => Some(Code::KeyQ), "R" => Some(Code::KeyR),
        "S" => Some(Code::KeyS), "T" => Some(Code::KeyT), "U" => Some(Code::KeyU),
        "V" => Some(Code::KeyV), "W" => Some(Code::KeyW), "X" => Some(Code::KeyX),
        "Y" => Some(Code::KeyY), "Z" => Some(Code::KeyZ),
        _ => None,
    }
}

pub fn setup(trigger: &str) -> HotkeyState {
    let (tx, rx) = crossbeam_channel::unbounded();

    if trigger.eq_ignore_ascii_case("MouseMiddle") {
        start_mouse_middle_hook(tx);
        return HotkeyState { _manager: None, rx };
    }

    let manager = GlobalHotKeyManager::new().ok();
    if let Some(m) = &manager {
        if let Some((mods, code)) = parse_keyboard(trigger) {
            let hk = HotKey::new(mods, code);
            let _ = m.register(hk);
        }
    }

    std::thread::spawn(move || {
        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            if receiver.try_recv().is_ok() {
                let _ = tx.send(TriggerEvent::Fired);
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    });

    HotkeyState { _manager: manager, rx }
}
