use crossbeam_channel::{Receiver, Sender};
use muda::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct TrayState {
    pub _icon: Option<TrayIcon>,
    pub rx: Receiver<TrayEvent>,
}

#[derive(Debug, Clone, Copy)]
pub enum TrayEvent {
    Quit,
}

pub fn setup(enabled: bool) -> TrayState {
    let (tx, rx) = crossbeam_channel::unbounded();
    if !enabled {
        return TrayState { _icon: None, rx };
    }

    // 一个 16x16 的纯色图标（后续换成资源文件）
    let rgba = vec![0u8; 16 * 16 * 4];
    let icon = Icon::from_rgba(rgba, 16, 16).ok();

    let menu = Menu::new();
    let quit = MenuItem::with_id("quit", "退出 KMRun", true, None);
    let _ = menu.append(&quit);

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("KMRun")
        .with_icon(icon.unwrap_or_else(|| Icon::from_rgba(vec![255; 16*16*4], 16, 16).unwrap()))
        .build();

    // 转发菜单事件
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        loop {
            if let Ok(ev) = rx.try_recv() {
                if ev.id.0 == "quit" {
                    let _ = tx.send(TrayEvent::Quit);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    });

    TrayState { _icon: tray.ok(), rx }
}